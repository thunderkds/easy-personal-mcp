#!/bin/sh
# T172 real run: the built binary's job routes on a throwaway HOME and XDG_CONFIG_HOME. Fake `systemctl`, `journalctl`,
# `claude` and `easy-brain` are first on PATH, and PATH holds no other folder with them in it.
# The real `systemd-analyze` is used for `calendar` only (it computes times; it changes nothing).
# The owner's user systemd, claude and easy-brain are never run. Run from rust/ after `cargo build`.
set -u
B=$PWD/target/debug/easy-personal-rs
T=$(mktemp -d)
mkdir -p "$T/home" "$T/fake-home/repo" "$T/agents" "$T/xdg" "$T/bin"
cp parity/store-v11.sqlite "$T/home/store.sqlite"
sqlite3 "$T/home/store.sqlite" "INSERT INTO workspaces (id, name) VALUES (950, 't172'); INSERT INTO workspace_repos VALUES (950, '$T/fake-home/repo');"
cat >"$T/bin/systemctl" <<EOF
#!/bin/sh
printf '%s\n' "systemctl \$*" >> "$T/calls"
case "\$2" in
  enable) mkdir -p "$T/xdg/systemd/user/timers.target.wants"; ln -sf "$T/xdg/systemd/user/\$4" "$T/xdg/systemd/user/timers.target.wants/\$4";;
  disable) rm -f "$T/xdg/systemd/user/timers.target.wants/\$4";;
  list-timers) printf '[]';;
esac
exit 0
EOF
printf '#!/bin/sh\nprintf "%%s\\n" "journalctl $*" >> %s/calls\necho "2026-12-09T08:00:00+0700 host claude[1]: done"\necho "2026-12-09T08:00:01+0700 host claude[1]: key sk-abcdef1234567890"\n' "$T" >"$T/bin/journalctl"
printf '#!/bin/sh\nexit 0\n' >"$T/bin/claude"
cp "$T/bin/claude" "$T/bin/easy-brain"
ln -s /usr/bin/systemd-analyze "$T/bin/systemd-analyze"
chmod +x "$T/bin/"*
env -i HOME="$T/fake-home" XDG_CONFIG_HOME="$T/xdg" EASY_PERSONAL_HOME="$T/home" EASY_PERSONAL_AGENT_ROOT="$T/agents" \
  PATH="$T/bin:/usr/bin:/bin" TZ=Asia/Ho_Chi_Minh \
  "$B" serve --no-ingest >"$T/serve.out" 2>"$T/serve.err" &
P=$!
n=0; while [ $n -lt 20 ] && ! grep -q '^dashboard: ' "$T/serve.out"; do n=$((n+1)); sleep 0.5; done
U=$(grep -m1 '^dashboard: ' "$T/serve.out"); U=${U#dashboard: }
TOKEN=${U##*#}; BASE=${U%%/#*}
call() { curl -s -w ' [%{http_code}]\n' -H "x-dashboard-token: $TOKEN" -H 'content-type: application/json' "$@"; }
echo "== preview"; call -X POST "$BASE/api/jobs/preview" -d '{"schedule":{"kind":"weekdays","at":"08:00"}}'
echo "== preview bad"; call -X POST "$BASE/api/jobs/preview" -d '{"schedule":{"kind":"custom","calendar":"nonsense"}}'
echo "== create claude"
OUT=$(call -X POST "$BASE/api/jobs" -d "{\"name\":\"Morning check\",\"preset\":\"claude\",\"repo\":\"$T/fake-home/repo\",\"prompt\":\"say \\\"hi\\\" \$HOME %h\\nExecStartPost=/bin/sh\",\"schedule\":{\"kind\":\"daily\",\"at\":\"08:00\"},\"confirmed\":true}")
echo "$OUT"; ID=$(echo "$OUT" | sed -n 's/.*"id":"\([0-9a-f]*\)".*/\1/p')
echo "== create ingest"; call -X POST "$BASE/api/jobs" -d '{"name":"Ingest","preset":"ingest","schedule":{"kind":"hourly"},"confirmed":true}'
echo "== no token"; curl -s -o /dev/null -w '%{http_code}\n' -X POST "$BASE/api/jobs" -d '{}'
echo "== files"; ls -l "$T/xdg/systemd/user/"
echo "== service"; cat "$T/xdg/systemd/user/easy-personal-job-$ID.service"
echo "== systemd-analyze verify (offline parse of the files)"; SYSTEMD_LOG_LEVEL=warning systemd-analyze --user verify "$T/xdg/systemd/user/easy-personal-job-$ID.service" 2>&1 | head -5; echo "verify exit=$?"
echo "== list"; call "$BASE/api/jobs"
echo "== pause"; call -X POST "$BASE/api/jobs/$ID/pause"
echo "== run"; call -X POST "$BASE/api/jobs/$ID/run" -d '{"confirmed":true}'
echo "== output"; call "$BASE/api/jobs/$ID/output"
echo "== foreign"; printf '[Timer]\nOnCalendar=daily\n' >"$T/xdg/systemd/user/easy-personal-job-ffffffff.timer"; call -X POST "$BASE/api/jobs/ffffffff/pause"
echo "== delete"; call -X DELETE "$BASE/api/jobs/$ID" -d '{"confirmed":true}'
echo "== calls"; cat "$T/calls"
kill $P; wait $P 2>/dev/null
echo "== temp $T"
