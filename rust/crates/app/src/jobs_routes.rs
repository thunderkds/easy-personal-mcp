//! Scheduled jobs the app makes itself (T172, FR-159, DDR-0013): `GET /api/jobs` (the list of `jobs.rs` plus the app's own
//! jobs), `POST /api/jobs`, `PUT /api/jobs/{id}`, `POST /api/jobs/{id}/pause|resume|run`, `DELETE /api/jobs/{id}`,
//! `GET /api/jobs/{id}/output` and `POST /api/jobs/preview`.
//!
//! - A job is two unit files in the user unit folder, written by `jobs_write.rs` (mode 0600, a temporary file renamed). Every
//!   write route first checks that the job is the app's own and unchanged (`jobs_write::read_own`); a timer the app did not
//!   make, or one changed by hand, is a 409 and nothing runs.
//! - The only programs started are the calls of [`allowed`]: `systemctl --user` with a fixed verb on a unit of the app,
//!   `systemd-analyze calendar` and `journalctl --user -u` of a service of the app. Each is an argument list (never a
//!   shell), found on `PATH`, with stdin on `/dev/null`, in a process group of its own, killed with its group after
//!   [`LIMIT`]. Its output is read only for the calendar check and the output route, capped.
//! - One write at a time: a second one is a 409. The writes sit behind the guard in `server.rs` and use the body rules of
//!   `writes.rs`; a refused body starts nothing and writes nothing.
//! - The job's settings with its prompt, and its journal output on request, are shown on the Jobs page only (NFR-002's
//!   ninth exception): a secret-looking prompt is refused, a secret-looking output line is hidden, nothing is logged.

use crate::agent_routes::object;
use crate::api::{Api, INTERNAL, respond};
use crate::writes::fail;
use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use easy_personal_core::jobs::ProcessEnv;
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

/// The longest one call may take; then its whole process group is killed.
pub(crate) const LIMIT: Duration = Duration::from_secs(10);

/// Where the unit files are, how the tools and programs are found, and the one write at a time.
pub(crate) struct Jobs {
    env: ProcessEnv,
    search: Option<OsString>,
    home: Option<PathBuf>,
    units: Option<PathBuf>,
    exe: Option<PathBuf>,
    limit: Duration,
    write: Mutex<()>,
}

impl Jobs {
    /// The real one: this process's environment, its `PATH` and `HOME`, the user unit folder and this program.
    pub(crate) fn system() -> Self {
        let home = std::env::var_os("HOME")
            .filter(|h| !h.is_empty())
            .map(PathBuf::from);
        Jobs {
            env: ProcessEnv::inherited(),
            search: std::env::var_os("PATH"),
            home,
            units: crate::schedule_cmd::unit_dir().ok(),
            exe: std::env::current_exe().ok(),
            limit: LIMIT,
            write: Mutex::new(()),
        }
    }

    /// A test's: the tools and programs on `search` only.
    #[cfg(test)]
    pub(crate) fn new(
        home: Option<PathBuf>,
        search: OsString,
        units: Option<PathBuf>,
        exe: Option<PathBuf>,
        limit: Duration,
    ) -> Self {
        Jobs {
            env: ProcessEnv::only_path(search.clone()),
            search: Some(search),
            home,
            units,
            exe,
            limit,
            write: Mutex::new(()),
        }
    }
}

/// Whether `argv` (tool first) is one of the calls this module may make.
pub(crate) fn allowed(argv: &[&str]) -> bool {
    let _ = argv;
    false
}

/// The next runs in `systemd-analyze calendar` output, as UTC times.
pub(crate) fn utc_runs(text: &str) -> Vec<String> {
    let _ = text;
    Vec::new()
}

fn todo() -> Response {
    let _ = (INTERNAL, respond as fn(_, _) -> _);
    fail(StatusCode::NOT_IMPLEMENTED, "not yet")
}

/// `GET /api/jobs`.
pub(crate) async fn list(State(api): State<Api>) -> Response {
    let _ = api;
    todo()
}

/// `POST /api/jobs`.
pub(crate) async fn create(State(api): State<Api>, req: Request) -> Response {
    let _ = (api, object(req, false).await);
    todo()
}

/// `PUT /api/jobs/{id}`.
pub(crate) async fn edit(State(api): State<Api>, Path(id): Path<String>, req: Request) -> Response {
    let _ = (api, id, req);
    todo()
}

/// `POST /api/jobs/{id}/pause`.
pub(crate) async fn pause(State(api): State<Api>, Path(id): Path<String>, req: Request) -> Response {
    let _ = (api, id, req);
    todo()
}

/// `POST /api/jobs/{id}/resume`.
pub(crate) async fn resume(State(api): State<Api>, Path(id): Path<String>, req: Request) -> Response {
    let _ = (api, id, req);
    todo()
}

/// `POST /api/jobs/{id}/run`.
pub(crate) async fn run(State(api): State<Api>, Path(id): Path<String>, req: Request) -> Response {
    let _ = (api, id, req);
    todo()
}

/// `DELETE /api/jobs/{id}`.
pub(crate) async fn delete(State(api): State<Api>, Path(id): Path<String>, req: Request) -> Response {
    let _ = (api, id, req);
    todo()
}

/// `GET /api/jobs/{id}/output`.
pub(crate) async fn output(State(api): State<Api>, Path(id): Path<String>) -> Response {
    let _ = (api, id);
    todo()
}

/// `POST /api/jobs/preview`.
pub(crate) async fn preview(State(api): State<Api>, req: Request) -> Response {
    let _ = (api, req);
    todo()
}

/// Every test has a temp home, a temp unit folder and a `PATH` of fakes that log their argument lists: the owner's user
/// systemd, `claude` and `easy-brain` are never run.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::server::router;
    use axum::Router;
    use axum::body::Body;
    use easy_personal_core::jobs_write::{MARKER, read_own};
    use http_body_util::BodyExt;
    use serde_json::{Value, json};
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tower::ServiceExt;

    const TOKEN: &str = "test-token";
    const PORT: u16 = 4242;
    const ID: &str = "0a1b2c3d";
    const ANALYZE: &str = "  Original form: x\nNormalized form: x\n    Next elapse: Thu 2026-12-10 08:00:00 +07\n       (in UTC): Thu 2026-12-10 01:00:00 UTC\n       From now: 1h left\n   Iteration #2: Fri 2026-12-11 08:00:00 +07\n       (in UTC): Fri 2026-12-11 01:00:00 UTC\n       From now: 1 day left\n   Iteration #3: Sat 2026-12-12 08:00:00 +07\n       (in UTC): Sat 2026-12-12 01:00:00 UTC\n       From now: 2 days left\n";

    /// A temp world: `bin/` with fake `systemctl`, `systemd-analyze`, `journalctl`, `claude`, `easy-brain`; `units/`; a store
    /// with a workspace repo and two Claude accounts. Each fake appends `tool args` (NUL-split) to `log`.
    struct World {
        root: PathBuf,
    }

    impl World {
        fn new() -> World {
            static N: AtomicUsize = AtomicUsize::new(0);
            let n = N.fetch_add(1, Ordering::SeqCst);
            let root = std::env::temp_dir().join(format!("ep-t172-{}-{n}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("bin")).unwrap();
            fs::create_dir_all(root.join("repo")).unwrap();
            let root = root.canonicalize().unwrap();
            let world = World { root };
            let d = world.root.display().to_string();
            // systemctl: `enable --now X` makes the wants link and `disable --now X` removes it, as systemd does;
            // `$D/fail-<verb>` makes that verb fail; `list-timers` and `show` answer `$D/timers.json` and `$D/show.txt`
            world.fake(
                "systemctl",
                &format!(
                    r#"D='{d}'
printf '%s\0' systemctl "$@" >> "$D/log"; printf '\n' >> "$D/log"
[ -e "$D/fail-$2" ] && exit 1
case "$2" in
  enable) mkdir -p "$D/units/timers.target.wants"; ln -sf "$D/units/$4" "$D/units/timers.target.wants/$4";;
  disable) rm -f "$D/units/timers.target.wants/$4";;
  list-timers) [ -e "$D/timers.json" ] && cat "$D/timers.json" || printf '[]';;
  show) [ -e "$D/show.txt" ] && cat "$D/show.txt";;
esac
exit 0"#
                ),
            );
            world.fake(
                "systemd-analyze",
                &format!(
                    r#"D='{d}'
printf '%s\0' systemd-analyze "$@" >> "$D/log"; printf '\n' >> "$D/log"
case "$4" in *bad*) echo "Failed to parse" >&2; exit 1;; *never*) printf '    Next elapse: never\n'; exit 0;; esac
cat <<'END'
{ANALYZE}END"#
                ),
            );
            world.fake(
                "journalctl",
                &format!(
                    r#"D='{d}'
printf '%s\0' journalctl "$@" >> "$D/log"; printf '\n' >> "$D/log"
i=0; while [ $i -lt 60 ]; do i=$((i+1)); echo "line $i"; done
echo "token sk-abcdef123456 leaked"
exit 0"#
                ),
            );
            for program in ["claude", "easy-brain"] {
                world.fake(
                    program,
                    &format!("printf '%s\\0' {program} \"$@\" >> '{d}/log'; exit 0"),
                );
            }
            world.fake(
                "easy-personal-rs",
                &format!("printf '%s\\0' ep \"$@\" >> '{d}/log'; exit 0"),
            );
            let store = world.root.join("data/store.sqlite");
            fs::create_dir_all(store.parent().unwrap()).unwrap();
            drop(easy_personal_core::writer::open_for_write(&store).unwrap());
            let conn = rusqlite::Connection::open(&store).unwrap();
            conn.execute_batch(&format!(
                "INSERT INTO agent_accounts (id, provider, folder, label, status, config_dir_env) VALUES \
                 (1, 'claude', '/acc/.claude', 'home', 'confirmed', NULL), \
                 (2, 'claude', '/acc/.claude-work', 'work', 'confirmed', '/acc/.claude-work'), \
                 (4, 'codex', '/acc/.codex', 'cx', 'confirmed', NULL); \
                 INSERT INTO workspaces (id, name) VALUES (50, 'acme'); \
                 INSERT INTO workspace_repos VALUES (50, '{}');",
                world.repo()
            ))
            .unwrap();
            world
        }

        fn fake(&self, name: &str, body: &str) {
            let path = self.root.join("bin").join(name);
            fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }

        fn repo(&self) -> String {
            self.root.join("repo").display().to_string()
        }

        fn units(&self) -> PathBuf {
            self.root.join("units")
        }

        fn jobs(&self) -> Jobs {
            Jobs::new(
                Some(self.root.clone()),
                self.root.join("bin").into_os_string(),
                Some(self.units()),
                Some(self.root.join("bin/easy-personal-rs")),
                Duration::from_secs(5),
            )
        }

        fn app(&self) -> Router {
            let store = self.root.join("data/store.sqlite");
            let api = Api::new(move || Ok(store.clone()), || 0).with_jobs(self.jobs());
            router(TOKEN.into(), PORT, api)
        }

        /// Each call the fakes logged, as its argument list.
        fn calls(&self) -> Vec<Vec<String>> {
            let text = fs::read_to_string(self.root.join("log")).unwrap_or_default();
            text.lines()
                .filter(|l| !l.is_empty())
                .map(|l| {
                    l.trim_end_matches('\0')
                        .split('\0')
                        .map(str::to_string)
                        .collect()
                })
                .collect()
        }

        fn systemctl_calls(&self) -> Vec<String> {
            self.calls()
                .into_iter()
                .filter(|c| c[0] == "systemctl")
                .map(|c| c[1..].join(" "))
                .filter(|c| !c.starts_with("--user list-timers") && !c.starts_with("--user show "))
                .collect()
        }

        fn clear_log(&self) {
            let _ = fs::remove_file(self.root.join("log"));
        }

        fn files(&self) -> Vec<String> {
            let mut names: Vec<String> = fs::read_dir(self.units())
                .map(|d| {
                    d.flatten()
                        .map(|e| e.file_name().to_string_lossy().into_owned())
                        .collect()
                })
                .unwrap_or_default();
            names.sort();
            names
        }

        fn read(&self, name: &str) -> String {
            fs::read_to_string(self.units().join(name)).unwrap()
        }
    }

    impl Drop for World {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn request(method: &str, uri: &str) -> axum::http::request::Builder {
        Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .header("host", format!("127.0.0.1:{PORT}"))
            .header("x-dashboard-token", TOKEN)
    }

    async fn send(app: &Router, method: &str, uri: &str, body: &str) -> (u16, Value) {
        let request = request(method, uri).body(Body::from(body.to_string())).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status().as_u16();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    fn claude_body(world: &World) -> Value {
        json!({
            "name": "Morning check", "preset": "claude", "repo": world.repo(),
            "prompt": "look at the board", "schedule": {"kind": "daily", "at": "08:00"}, "confirmed": true,
        })
    }

    async fn create(world: &World, app: &Router, body: &Value) -> String {
        let (status, answer) = send(app, "POST", "/api/jobs", &body.to_string()).await;
        assert_eq!(status, 201, "{answer}");
        let id = answer["id"].as_str().unwrap().to_string();
        assert!(easy_personal_core::jobs_write::valid_id(&id));
        let _ = world;
        id
    }

    #[test]
    fn only_the_fixed_calls_on_the_apps_own_units_are_allowed() {
        let t = format!("easy-personal-job-{ID}.timer");
        let s = format!("easy-personal-job-{ID}.service");
        for ok in [
            vec!["systemctl", "--user", "show-environment"],
            vec!["systemctl", "--user", "daemon-reload"],
            vec!["systemctl", "--user", "enable", "--now", &t],
            vec!["systemctl", "--user", "disable", "--now", &t],
            vec!["systemctl", "--user", "restart", &t],
            vec!["systemctl", "--user", "start", "--no-block", &s],
            vec!["systemd-analyze", "calendar", "--iterations=3", "--", "daily"],
            vec!["journalctl", "--user", "-u", &s, "-n", "50", "--no-pager", "-o", "short-iso"],
        ] {
            assert!(allowed(&ok), "{ok:?}");
        }
        for bad in [
            vec!["systemctl", "enable", "--now", &t],
            vec!["systemctl", "--user", "enable", "--now", "other.timer"],
            vec!["systemctl", "--user", "enable", "--now", "easy-personal-job-../../x.timer"],
            vec!["systemctl", "--user", "enable", "--now", &s],
            vec!["systemctl", "--user", "start", "--no-block", &t],
            vec!["systemctl", "--user", "start", &s],
            vec!["systemctl", "--user", "stop", &t],
            vec!["systemctl", "--user", "daemon-reload", "x"],
            vec!["systemctl", "--user", "enable", "--now", &t, "other.timer"],
            vec!["systemd-analyze", "calendar", "daily"],
            vec!["systemd-analyze", "verify", "--", "x"],
            vec!["journalctl", "--user", "-u", "other.service", "-n", "50", "--no-pager", "-o", "short-iso"],
            vec!["journalctl", "-u", &s, "-n", "50", "--no-pager", "-o", "short-iso"],
            vec!["sh", "-c", "id"],
            vec![],
        ] {
            assert!(!allowed(&bad), "{bad:?}");
        }
    }

    #[tokio::test]
    async fn create_writes_two_private_files_reloads_and_enables_the_timer() {
        let world = World::new();
        let app = world.app();
        let id = create(&world, &app, &claude_body(&world)).await;
        let (service, timer) = (
            format!("easy-personal-job-{id}.service"),
            format!("easy-personal-job-{id}.timer"),
        );
        assert_eq!(world.files(), [service.clone(), timer.clone(), "timers.target.wants".into()]);
        for name in [&service, &timer] {
            let mode = fs::metadata(world.units().join(name)).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600, "{name}");
        }
        let saved = read_own(&id, &world.read(&service), &world.read(&timer)).unwrap();
        assert_eq!(
            saved.exec,
            [world.root.join("bin/claude").display().to_string(), "-p".into(), "look at the board".into()]
        );
        assert_eq!(saved.dir, Some(world.repo()));
        assert_eq!(saved.config_dir, None);
        assert!(world.read(&timer).contains("\nOnCalendar=*-*-* 08:00:00\nPersistent=true\n"));
        assert_eq!(
            world.systemctl_calls(),
            ["--user show-environment", "--user daemon-reload", &format!("--user enable --now {timer}")]
        );
        let analyze: Vec<Vec<String>> = world.calls().into_iter().filter(|c| c[0] == "systemd-analyze").collect();
        assert_eq!(analyze, [["systemd-analyze", "calendar", "--iterations=3", "--", "*-*-* 08:00:00"]]);
        assert!(!world.calls().iter().any(|c| c[0] == "claude"), "create runs nothing of the job");
    }

    #[tokio::test]
    async fn a_named_account_is_resolved_to_its_folder_and_the_other_presets_need_no_store() {
        let world = World::new();
        let app = world.app();
        let mut body = claude_body(&world);
        body["account"] = json!("work");
        let id = create(&world, &app, &body).await;
        let service = world.read(&format!("easy-personal-job-{id}.service"));
        assert!(service.contains("\nEnvironment=\"CLAUDE_CONFIG_DIR=/acc/.claude-work\"\n"), "{service}");
        let timer = world.read(&format!("easy-personal-job-{id}.timer"));
        assert_eq!(read_own(&id, &service, &timer).unwrap().spec.account.as_deref(), Some("2"));
        for (preset, program, arg) in [("ingest", "bin/easy-personal-rs", "ingest"), ("brain-next", "bin/easy-brain", "next")] {
            let body = json!({"name": preset, "preset": preset, "schedule": {"kind": "hourly"}, "confirmed": true});
            let id = create(&world, &app, &body).await;
            let service = world.read(&format!("easy-personal-job-{id}.service"));
            let saved = read_own(&id, &service, &world.read(&format!("easy-personal-job-{id}.timer"))).unwrap();
            assert_eq!(saved.exec, [world.root.join(program).display().to_string(), arg.to_string()]);
            assert_eq!(saved.dir, None);
        }
    }

    #[tokio::test]
    async fn a_refused_body_runs_nothing_and_writes_nothing() {
        let world = World::new();
        let app = world.app();
        let good = claude_body(&world);
        let with = |key: &str, value: Value| {
            let mut b = good.clone();
            b[key] = value;
            b.to_string()
        };
        let mut no_confirm = good.clone();
        no_confirm.as_object_mut().unwrap().remove("confirmed");
        for (body, want) in [
            (no_confirm.to_string(), 400),
            (with("confirmed", json!(false)), 400),
            (with("confirmed", json!("true")), 400),
            (with("command", json!("/bin/sh -c id")), 400),
            (with("preset", json!("sh")), 400),
            (with("repo", json!("/not/registered")), 400),
            (with("account", json!("nobody")), 400),
            (with("account", json!("cx")), 400),
            (with("prompt", json!("")), 400),
            (with("prompt", json!("x".repeat(8_001))), 400),
            (with("prompt", json!("a\u{0}b")), 400),
            (with("prompt", json!("key sk-abcdef123456")), 400),
            (with("name", json!("a\nb")), 400),
            (with("schedule", json!({"kind": "daily", "at": "25:00"})), 400),
            ("[1]".to_string(), 400),
            ("{".to_string(), 400),
        ] {
            let (status, answer) = send(&app, "POST", "/api/jobs", &body).await;
            assert_eq!(status, want, "{body} {answer}");
            assert!(answer["error"].is_string(), "{body}");
        }
        assert!(world.calls().is_empty(), "{:?}", world.calls());
        assert!(world.files().is_empty());
        // a schedule systemd refuses, or one that never runs: the calendar check ran, nothing else
        for calendar in ["bad one", "never again"] {
            let body = with("schedule", json!({"kind": "custom", "calendar": calendar}));
            assert_eq!(send(&app, "POST", "/api/jobs", &body).await.0, 400, "{calendar}");
        }
        assert!(world.calls().iter().all(|c| c[0] == "systemd-analyze"));
        assert!(world.files().is_empty());
        // the repo folder is registered but gone
        fs::remove_dir_all(world.root.join("repo")).unwrap();
        assert_eq!(send(&app, "POST", "/api/jobs", &good.to_string()).await.0, 400);
        assert!(world.files().is_empty());
    }

    #[tokio::test]
    async fn a_refused_request_never_reaches_the_route() {
        let world = World::new();
        let app = world.app();
        let body = claude_body(&world).to_string();
        let host = format!("127.0.0.1:{PORT}");
        for (method, uri) in [
            ("POST", "/api/jobs".to_string()),
            ("PUT", format!("/api/jobs/{ID}")),
            ("POST", format!("/api/jobs/{ID}/pause")),
            ("POST", format!("/api/jobs/{ID}/resume")),
            ("POST", format!("/api/jobs/{ID}/run")),
            ("DELETE", format!("/api/jobs/{ID}")),
            ("POST", "/api/jobs/preview".to_string()),
        ] {
            for refused in [
                Request::builder().method(method).uri(&uri).header("host", &host),
                Request::builder()
                    .method(method)
                    .uri(&uri)
                    .header("host", "evil.invalid:1")
                    .header("x-dashboard-token", TOKEN),
                request(method, &uri).header("origin", "http://evil.invalid"),
            ] {
                let refused = refused
                    .header("content-type", "application/json")
                    .body(Body::from(body.clone()))
                    .unwrap();
                let status = app.clone().oneshot(refused).await.unwrap().status().as_u16();
                assert_eq!(status, 403, "{method} {uri}");
            }
        }
        assert!(world.calls().is_empty());
        assert!(world.files().is_empty());
    }

    #[tokio::test]
    async fn two_jobs_cannot_share_a_name() {
        let world = World::new();
        let app = world.app();
        create(&world, &app, &claude_body(&world)).await;
        let (status, answer) = send(&app, "POST", "/api/jobs", &claude_body(&world).to_string()).await;
        assert_eq!(status, 409, "{answer}");
        assert_eq!(world.files().len(), 3);
    }

    #[tokio::test]
    async fn no_user_systemd_refuses_the_create_and_a_failed_enable_keeps_nothing() {
        let world = World::new();
        let app = world.app();
        fs::write(world.root.join("fail-show-environment"), "").unwrap();
        let (status, answer) = send(&app, "POST", "/api/jobs", &claude_body(&world).to_string()).await;
        assert_eq!(status, 503, "{answer}");
        assert!(answer["error"].as_str().unwrap().contains("systemd"));
        assert!(world.files().is_empty());
        fs::remove_file(world.root.join("fail-show-environment")).unwrap();
        fs::write(world.root.join("fail-enable"), "").unwrap();
        world.clear_log();
        let (status, _) = send(&app, "POST", "/api/jobs", &claude_body(&world).to_string()).await;
        assert_eq!(status, 502);
        assert!(world.files().iter().all(|f| f == "timers.target.wants"), "{:?}", world.files());
        let calls = world.systemctl_calls();
        assert_eq!(calls.last().unwrap(), "--user daemon-reload", "{calls:?}");
    }

    #[tokio::test]
    async fn pause_resume_run_and_delete_make_their_one_call_each() {
        let world = World::new();
        let app = world.app();
        let id = create(&world, &app, &claude_body(&world)).await;
        let timer = format!("easy-personal-job-{id}.timer");
        let service = format!("easy-personal-job-{id}.service");
        let base = format!("/api/jobs/{id}");
        world.clear_log();
        assert_eq!(send(&app, "POST", &format!("{base}/pause"), "").await, (200, json!({"paused": true})));
        assert_eq!(world.systemctl_calls(), [format!("--user disable --now {timer}")]);
        world.clear_log();
        assert_eq!(send(&app, "POST", &format!("{base}/resume"), "{}").await, (200, json!({"paused": false})));
        assert_eq!(world.systemctl_calls(), [format!("--user enable --now {timer}")]);
        world.clear_log();
        assert_eq!(send(&app, "POST", &format!("{base}/run"), "").await.0, 400, "run needs confirmed");
        assert!(world.calls().is_empty());
        assert_eq!(
            send(&app, "POST", &format!("{base}/run"), r#"{"confirmed":true}"#).await,
            (202, json!({"started": true}))
        );
        assert_eq!(world.systemctl_calls(), [format!("--user start --no-block {service}")]);
        world.clear_log();
        assert_eq!(send(&app, "DELETE", &base, "{}").await.0, 400, "delete needs confirmed");
        assert!(world.calls().is_empty());
        assert_eq!(
            send(&app, "DELETE", &base, r#"{"confirmed":true}"#).await,
            (200, json!({"deleted": true}))
        );
        assert_eq!(
            world.systemctl_calls(),
            [format!("--user disable --now {timer}"), "--user daemon-reload".to_string()]
        );
        assert!(!world.units().join(&timer).exists() && !world.units().join(&service).exists());
        assert_eq!(send(&app, "POST", &format!("{base}/pause"), "").await.0, 404);
    }

    #[tokio::test]
    async fn edit_rewrites_the_files_and_restarts_only_a_running_timer() {
        let world = World::new();
        let app = world.app();
        let id = create(&world, &app, &claude_body(&world)).await;
        let timer = format!("easy-personal-job-{id}.timer");
        let mut body = claude_body(&world);
        body["prompt"] = json!("a new prompt");
        body["schedule"] = json!({"kind": "weekly", "day": "fri", "at": "17:30"});
        world.clear_log();
        assert_eq!(send(&app, "PUT", &format!("/api/jobs/{id}"), &body.to_string()).await, (200, json!({"id": id})));
        let saved = read_own(&id, &world.read(&format!("easy-personal-job-{id}.service")), &world.read(&timer)).unwrap();
        assert_eq!(saved.spec.prompt.as_deref(), Some("a new prompt"));
        assert!(world.read(&timer).contains("\nOnCalendar=Fri *-*-* 17:30:00\n"));
        assert_eq!(world.systemctl_calls(), ["--user daemon-reload".to_string(), format!("--user restart {timer}")]);
        // the same name as itself is fine; paused, it is not restarted
        send(&app, "POST", &format!("/api/jobs/{id}/pause"), "").await;
        body["prompt"] = json!("third");
        world.clear_log();
        assert_eq!(send(&app, "PUT", &format!("/api/jobs/{id}"), &body.to_string()).await.0, 200);
        assert_eq!(world.systemctl_calls(), ["--user daemon-reload"]);
        // a failed reload puts the old files back
        let before = (world.read(&format!("easy-personal-job-{id}.service")), world.read(&timer));
        fs::write(world.root.join("fail-daemon-reload"), "").unwrap();
        body["prompt"] = json!("fourth");
        assert_eq!(send(&app, "PUT", &format!("/api/jobs/{id}"), &body.to_string()).await.0, 502);
        assert_eq!((world.read(&format!("easy-personal-job-{id}.service")), world.read(&timer)), before);
    }

    #[tokio::test]
    async fn a_foreign_or_hand_edited_job_is_never_changed() {
        let world = World::new();
        let app = world.app();
        let id = create(&world, &app, &claude_body(&world)).await;
        let timer_path = world.units().join(format!("easy-personal-job-{id}.timer"));
        let edited = world.read(&format!("easy-personal-job-{id}.timer")).replace("08:00", "09:00");
        fs::write(&timer_path, &edited).unwrap();
        // a timer with the prefix that the app never wrote
        fs::write(world.units().join(format!("easy-personal-job-{ID}.timer")), "[Timer]\nOnCalendar=daily\n").unwrap();
        fs::write(world.units().join(format!("easy-personal-job-{ID}.service")), "[Service]\nExecStart=/bin/true\n").unwrap();
        world.clear_log();
        for target in [id.as_str(), ID] {
            let base = format!("/api/jobs/{target}");
            for (method, uri, body) in [
                ("PUT", base.clone(), claude_body(&world).to_string()),
                ("POST", format!("{base}/pause"), String::new()),
                ("POST", format!("{base}/resume"), String::new()),
                ("POST", format!("{base}/run"), r#"{"confirmed":true}"#.to_string()),
                ("DELETE", base.clone(), r#"{"confirmed":true}"#.to_string()),
            ] {
                let (status, answer) = send(&app, method, &uri, &body).await;
                assert_eq!(status, 409, "{method} {uri} {answer}");
                assert!(answer["error"].as_str().unwrap().contains("read-only"), "{answer}");
            }
            assert_eq!(send(&app, "GET", &format!("{base}/output"), "").await.0, 409);
        }
        assert!(world.systemctl_calls().is_empty(), "{:?}", world.systemctl_calls());
        assert_eq!(fs::read_to_string(&timer_path).unwrap(), edited);
        // a bad id never names a file
        for bad in ["..%2F..%2Fx", "0A1B2C3D", "zzzzzzzz", "0a1b2c3"] {
            assert_eq!(send(&app, "POST", &format!("/api/jobs/{bad}/pause"), "").await.0, 404, "{bad}");
        }
        assert!(world.systemctl_calls().is_empty());
        // the list shows both as the app's but read-only, with the reason
        let (status, list) = send(&app, "GET", "/api/jobs", "").await;
        assert_eq!(status, 200);
        let own: Vec<&Value> = list["jobs"].as_array().unwrap().iter().filter(|j| j["own"] == true).collect();
        assert_eq!(own.len(), 2, "{list}");
        for row in own {
            assert_eq!(row["editable"], false, "{row}");
            assert!(row["reason"].is_string(), "{row}");
            assert!(row.get("settings").is_none(), "{row}");
        }
    }

    #[tokio::test]
    async fn the_list_adds_the_apps_jobs_with_their_state_and_keeps_the_others() {
        let world = World::new();
        let app = world.app();
        let id = create(&world, &app, &claude_body(&world)).await;
        let paused = create(&world, &app, &json!({"name": "ingest", "preset": "ingest", "schedule": {"kind": "hourly"}, "confirmed": true})).await;
        send(&app, "POST", &format!("/api/jobs/{paused}/pause"), "").await;
        fs::write(
            world.root.join("timers.json"),
            format!(
                r#"[{{"unit":"easy-personal-job-{id}.timer","activates":"easy-personal-job-{id}.service","next":1765328400000000,"last":1765242000000000}},{{"unit":"other.timer","activates":"other.service","next":0,"last":0}}]"#
            ),
        )
        .unwrap();
        fs::write(
            world.root.join("show.txt"),
            format!("Id=easy-personal-job-{id}.service\nExecMainStatus=1\n\nId=other.service\nExecStart={{ path=/x/claude ; argv[]=/x/claude -p secret ; ignore_errors=no }}\nExecMainStatus=0\n\nId=other.timer\nTimersCalendar={{ OnCalendar=daily ; next_elapse=0 }}\n"),
        )
        .unwrap();
        let (status, list) = send(&app, "GET", "/api/jobs", "").await;
        assert_eq!(status, 200, "{list}");
        let rows = list["jobs"].as_array().unwrap();
        let other = rows.iter().find(|r| r["name"] == "other.timer").unwrap();
        assert!(other.get("own").is_none());
        assert_eq!(other["command"], "claude");
        let mine = rows.iter().find(|r| r["id"] == json!(id)).unwrap();
        assert_eq!(mine["own"], true);
        assert_eq!(mine["editable"], true);
        assert_eq!(mine["name"], "Morning check");
        assert_eq!(mine["command"], "claude");
        assert_eq!(mine["schedule"], "*-*-* 08:00:00");
        assert_eq!(mine["paused"], false);
        assert_eq!(mine["next_run"], "2025-12-10T01:00:00Z");
        assert_eq!(mine["last_run"], "2025-12-09T01:00:00Z");
        assert_eq!(mine["last_exit"], 1);
        assert_eq!(mine["last_result"], "failed");
        assert_eq!(mine["settings"]["prompt"], "look at the board");
        assert_eq!(mine["settings"]["repo"], json!(world.repo()));
        let ingest = rows.iter().find(|r| r["id"] == json!(paused)).unwrap();
        assert_eq!((ingest["paused"].clone(), ingest["command"].clone()), (json!(true), json!("easy-personal")));
        assert_eq!(ingest["next_run"], Value::Null);
        assert_eq!(ingest["last_result"], Value::Null);
        assert!(!list.to_string().contains("secret"), "a foreign command's arguments never leave");
    }

    #[tokio::test]
    async fn the_output_is_the_last_fifty_lines_with_a_secret_hidden() {
        let world = World::new();
        let app = world.app();
        let id = create(&world, &app, &claude_body(&world)).await;
        world.clear_log();
        let (status, answer) = send(&app, "GET", &format!("/api/jobs/{id}/output"), "").await;
        assert_eq!(status, 200, "{answer}");
        let lines = answer["lines"].as_array().unwrap();
        assert_eq!(lines.len(), 50);
        assert_eq!(lines[0], "line 12");
        assert_eq!(lines[49], "(hidden: looks like a secret)");
        assert!(!answer.to_string().contains("sk-"));
        let service = format!("easy-personal-job-{id}.service");
        assert_eq!(
            world.calls(),
            [["journalctl", "--user", "-u", service.as_str(), "-n", "50", "--no-pager", "-o", "short-iso"]]
        );
        assert_eq!(send(&app, "GET", &format!("/api/jobs/{ID}/output"), "").await.0, 404);
    }

    #[tokio::test]
    async fn the_preview_gives_the_calendar_and_the_next_three_runs() {
        let world = World::new();
        let app = world.app();
        let (status, answer) = send(
            &app,
            "POST",
            "/api/jobs/preview",
            r#"{"schedule":{"kind":"weekdays","at":"08:00"}}"#,
        )
        .await;
        assert_eq!(status, 200, "{answer}");
        assert_eq!(
            answer,
            json!({"calendar": "Mon..Fri *-*-* 08:00:00", "next": ["2026-12-10T01:00:00Z", "2026-12-11T01:00:00Z", "2026-12-12T01:00:00Z"]})
        );
        for body in [r#"{"schedule":{"kind":"custom","calendar":"bad"}}"#, r#"{"schedule":{"kind":"custom","calendar":"never"}}"#, r#"{"schedule":{"kind":"x"}}"#, r#"{"schedule":{"kind":"hourly"},"x":1}"#, "{}"] {
            assert_eq!(send(&app, "POST", "/api/jobs/preview", body).await.0, 400, "{body}");
        }
        assert!(world.systemctl_calls().is_empty());
        assert!(world.files().is_empty());
    }

    #[test]
    fn the_calendar_reader_takes_the_utc_lines_or_the_utc_elapse_lines() {
        assert_eq!(
            utc_runs(ANALYZE),
            ["2026-12-10T01:00:00Z", "2026-12-11T01:00:00Z", "2026-12-12T01:00:00Z"]
        );
        let utc_zone = "Normalized form: daily\n    Next elapse: Thu 2026-12-10 00:00:00 UTC\n       From now: 1h left\n   Iteration #2: Fri 2026-12-11 00:00:00 UTC\n";
        assert_eq!(utc_runs(utc_zone), ["2026-12-10T00:00:00Z", "2026-12-11T00:00:00Z"]);
        assert!(utc_runs("    Next elapse: never\n").is_empty());
        assert!(MARKER.starts_with("# "));
    }

    #[tokio::test]
    async fn a_second_write_during_a_write_is_a_409() {
        let world = World::new();
        let app = world.app();
        let id = create(&world, &app, &claude_body(&world)).await;
        let d = world.root.display().to_string();
        // systemctl waits for `$D/go` while a write runs
        world.fake(
            "systemctl",
            &format!("D='{d}'\ntouch \"$D/started\"; n=0; while [ ! -e \"$D/go\" ] && [ $n -lt 100 ]; do n=$((n+1)); sleep 0.05; done; exit 0"),
        );
        let first = tokio::spawn({
            let app = app.clone();
            let uri = format!("/api/jobs/{id}/pause");
            async move { send(&app, "POST", &uri, "").await }
        });
        while !world.root.join("started").exists() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert_eq!(send(&app, "POST", &format!("/api/jobs/{id}/resume"), "").await.0, 409);
        fs::write(world.root.join("go"), "").unwrap();
        assert_eq!(first.await.unwrap().0, 200);
    }
}
