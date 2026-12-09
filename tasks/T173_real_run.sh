#!/bin/sh
# T173 real run: the built binary serves this branch's web build on a throwaway HOME and XDG_CONFIG_HOME, with T172's fake
# `systemctl`, `journalctl`, `claude` and `easy-brain` and a fake `crontab` with one line first on PATH (the real `systemd-analyze` only for `calendar`).
# Headless Chrome, driven by T173_drive.mjs, makes, pauses, runs and deletes a job on the Scheduled screen at 375 and 1280.
# The owner's user systemd, claude and easy-brain are never run. Run from rust/ after `cargo build` and `npm run build` (vite writes to src/easy_personal/dashboard/static).
# Usage: sh ../tasks/T173_real_run.sh <screenshot dir>
set -u
SHOTS=$1
B=$PWD/target/debug/easy-personal-rs
WEB=$(cd ../src/easy_personal/dashboard/static && pwd)  # vite's outDir (web/vite.config.js)
DRIVE=$(cd ../tasks && pwd)/T173_drive.mjs
T=$(mktemp -d)
mkdir -p "$T/home" "$T/fake-home/repo" "$T/agents" "$T/xdg" "$T/bin" "$T/chrome"
cp parity/store-v11.sqlite "$T/home/store.sqlite"
sqlite3 "$T/home/store.sqlite" "INSERT INTO workspaces (id, name) VALUES (950, 't173'); INSERT INTO workspace_repos VALUES (950, '$T/fake-home/repo');"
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
# one foreign job (a cron line), so the read-only table of jobs made elsewhere shows at 375 (UX-18)
printf '#!/bin/sh\necho "0 7 * * 1-5 /usr/local/bin/claude -p tidy"\n' >"$T/bin/crontab"
ln -s /usr/bin/systemd-analyze "$T/bin/systemd-analyze"
chmod +x "$T/bin/systemctl" "$T/bin/journalctl" "$T/bin/claude" "$T/bin/easy-brain" "$T/bin/crontab"
env -i HOME="$T/fake-home" XDG_CONFIG_HOME="$T/xdg" EASY_PERSONAL_HOME="$T/home" EASY_PERSONAL_AGENT_ROOT="$T/agents" \
  PATH="$T/bin:/usr/bin:/bin" TZ=Asia/Ho_Chi_Minh \
  "$B" serve --no-ingest --static-dir "$WEB" >"$T/serve.out" 2>"$T/serve.err" &
P=$!
n=0; while [ $n -lt 20 ] && ! grep -q '^dashboard: ' "$T/serve.out"; do n=$((n+1)); sleep 0.5; done
U=$(grep -m1 '^dashboard: ' "$T/serve.out"); U=${U#dashboard: }
for W in 1280 375; do
  google-chrome --headless=new --disable-gpu --no-first-run --user-data-dir="$T/chrome/$W" --remote-debugging-port=9333 about:blank >"$T/chrome-$W.log" 2>&1 &
  C=$!
  n=0; while [ $n -lt 20 ] && ! curl -s http://127.0.0.1:9333/json/version >/dev/null; do n=$((n+1)); sleep 0.5; done
  echo "== width $W"
  node "$DRIVE" 9333 "$U" "$SHOTS" "$W"; echo "drive exit=$?"
  kill $C; wait $C 2>/dev/null
done
echo "== calls"; cat "$T/calls"
echo "== unit files left"; ls "$T/xdg/systemd/user/" 2>&1
kill $P; wait $P 2>/dev/null
echo "== temp $T"
