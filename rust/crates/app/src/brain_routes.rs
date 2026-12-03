//! The Brain page's routes (DDR-0012): `GET /api/brain` (T143, FR-142) and `POST /api/brain/state` (T144, FR-144).
//!
//! `GET` is the core's read of four files of `~/.easy-brain/` plus `program`: whether an `easy-brain` program was found.
//!
//! `POST {"on": bool, "confirmed": true}` runs the installed `easy-brain on` or `easy-brain off`. It sits behind the guard in
//! `server.rs` and uses the body rules of `writes.rs` (content type 415, size 413, JSON object 400). The page picks one of two
//! fixed words; it never names the program, and no other field is taken.
//!
//! - The program is the first executable regular file `easy-brain` on `PATH`, else in `~/.cargo/bin`, else in `~/.local/bin`
//!   (an app started from the menu has neither on its `PATH`, T114).
//! - It runs with one argument, never a shell, in a process group of its own, for at most 10 s: then the whole group is
//!   killed. One run at a time (409). Its output goes to `/dev/null` and is never read (NFR-002).
//! - The answer is the state read again from `config.json`, and a success only when that is the wanted one: the exit code
//!   decides nothing. This app writes no file of easy-brain.

#![allow(clippy::result_large_err)]

use crate::agent_routes::object;
use crate::api::{Api, INTERNAL, error_body, respond};
use crate::claude_cli::{is_executable, kill_group, which};
use crate::transcript_route::answer;
use crate::writes::fail;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use easy_personal_core::brain;
use serde_json::{Value, json};
use std::ffi::OsString;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Mutex, TryLockError};
use std::time::{Duration, Instant};

const PROGRAM: &str = "easy-brain";
/// Under the home folder, in this order, when `PATH` has none.
const HOME_BINS: [&str; 2] = [".cargo/bin", ".local/bin"];
const LIMIT: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(10);

const NOT_FOUND: &str =
    "easy-brain was not found on the PATH, in ~/.cargo/bin or in ~/.local/bin; install it first";
const BUSY: &str = "easy-brain is already being turned on or off; try again in a moment";
const NOT_RUN: &str = "easy-brain could not be started";
const TOO_SLOW: &str = "easy-brain did not finish in time and was stopped";
const UNCHANGED: &str =
    "easy-brain ran, but its state did not change; run it in a terminal to see why";

/// Where easy-brain is, and the one run at a time.
pub(crate) struct Brain {
    /// The folder that holds `.easy-brain/`, also the program's `HOME`, so both mean the same files.
    home: Option<PathBuf>,
    /// The `PATH` the program is looked up on.
    search: Option<OsString>,
    limit: Duration,
    run: Mutex<()>,
}

impl Brain {
    /// The real one: this process's `HOME` and `PATH`.
    pub(crate) fn system() -> Self {
        Brain::new(
            std::env::var_os("HOME").map(PathBuf::from),
            std::env::var_os("PATH"),
            LIMIT,
        )
    }

    /// An empty `home` is none.
    pub(crate) fn new(home: Option<PathBuf>, search: Option<OsString>, limit: Duration) -> Self {
        Brain {
            home: home.filter(|home| !home.as_os_str().is_empty()),
            search,
            limit,
            run: Mutex::new(()),
        }
    }

    fn program(&self) -> Option<PathBuf> {
        which(self.search.as_deref(), PROGRAM).or_else(|| {
            let home = self.home.as_ref()?;
            HOME_BINS
                .iter()
                .map(|bin| home.join(bin).join(PROGRAM))
                .find(|path| is_executable(path))
        })
    }

    fn read(&self, now: i64) -> Value {
        brain::read(self.home.as_deref(), now)
    }

    /// Runs `easy-brain on` or `easy-brain off`; the state it left, or the status and text of the failure.
    fn turn(&self, on: bool, now: i64) -> Result<&'static str, (StatusCode, &'static str)> {
        let _one = match self.run.try_lock() {
            Ok(one) => one,
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(TryLockError::WouldBlock) => return Err((StatusCode::CONFLICT, BUSY)),
        };
        let program = self
            .program()
            .ok_or((StatusCode::SERVICE_UNAVAILABLE, NOT_FOUND))?;
        let wanted = if on { "on" } else { "off" };
        let mut command = Command::new(program);
        command
            .arg(wanted)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0); // its own group: the limit kills what it started too
        if let Some(home) = &self.home {
            command.env("HOME", home);
        }
        let mut child = command
            .spawn()
            .map_err(|_| (StatusCode::BAD_GATEWAY, NOT_RUN))?;
        let deadline = Instant::now() + self.limit;
        while !matches!(child.try_wait(), Ok(Some(_))) {
            if Instant::now() >= deadline {
                kill_group(&mut child);
                return Err((StatusCode::GATEWAY_TIMEOUT, TOO_SLOW));
            }
            std::thread::sleep(POLL);
        }
        // compared with the wanted state, not the old one: it may have been there already
        if self.read(now)["config"]["state"] == wanted {
            Ok(wanted)
        } else {
            Err((StatusCode::BAD_GATEWAY, UNCHANGED))
        }
    }
}

/// `GET /api/brain`: always a 200; each part says itself when it has no data.
pub(crate) async fn get(State(api): State<Api>) -> Response {
    let now = api.now();
    let read = move || {
        let mut body = api.brain.read(now);
        body["program"] = json!(api.brain.program().is_some());
        body
    };
    match tokio::task::spawn_blocking(read).await {
        Ok(body) => answer(StatusCode::OK, &body),
        Err(_) => respond(StatusCode::INTERNAL_SERVER_ERROR, &error_body(INTERNAL)),
    }
}

/// `POST /api/brain/state` `{"on": bool, "confirmed": true}` -> `{"state": "on" | "off"}`.
pub(crate) async fn state(State(api): State<Api>, req: Request) -> Response {
    let body = match object(req, false).await {
        Ok(body) => body,
        Err(answer) => return answer,
    };
    if body.keys().any(|k| k != "on" && k != "confirmed") {
        return fail(StatusCode::BAD_REQUEST, "unknown field");
    }
    let Some(&Value::Bool(on)) = body.get("on") else {
        return fail(StatusCode::BAD_REQUEST, "on must be true or false");
    };
    if body.get("confirmed") != Some(&Value::Bool(true)) {
        return fail(
            StatusCode::BAD_REQUEST,
            "confirmed must be true: this runs easy-brain on your computer",
        );
    }
    let now = api.now();
    match tokio::task::spawn_blocking(move || api.brain.turn(on, now)).await {
        Ok(Ok(state)) => respond(StatusCode::OK, &json!({ "state": state })),
        Ok(Err((status, text))) => fail(status, text),
        Err(_) => fail(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL),
    }
}

/// Every test has a temp home and a `PATH` of its own, with a fake program: the installed easy-brain is never run.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::server::router;
    use axum::Router;
    use axum::body::Body;
    use easy_personal_core::store::StoreError;
    use http_body_util::BodyExt;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tower::ServiceExt;

    const TOKEN: &str = "test-token";
    const PORT: u16 = 4242;
    const ON: &str = r#"{"on":true,"confirmed":true}"#;
    const OFF: &str = r#"{"on":false,"confirmed":true}"#;
    /// What easy-brain does with its switch: one field of `config.json`.
    const WRITES: &str =
        r#"printf '{"v":1,"repos":[],"state":"%s"}' "$1" > "$HOME/.easy-brain/config.json""#;

    struct Home(PathBuf);

    impl Home {
        /// A temp home with `config.json` (on), and a fake in `pathdir` that logs its arguments and then runs `tail`.
        fn new(tail: &str) -> Home {
            let home = Home::bare();
            home.put("pathdir", tail);
            home
        }

        fn bare() -> Home {
            static N: AtomicUsize = AtomicUsize::new(0);
            let n = N.fetch_add(1, Ordering::SeqCst);
            let dir = std::env::temp_dir().join(format!("ep-t144-{}-{n}", std::process::id()));
            fs::create_dir_all(dir.join(".easy-brain")).unwrap();
            let home = Home(dir);
            home.config(r#"{"v":1,"repos":[],"state":"on"}"#);
            home
        }

        fn config(&self, text: &str) {
            fs::write(self.0.join(".easy-brain/config.json"), text).unwrap();
        }

        fn put(&self, bin: &str, tail: &str) -> PathBuf {
            let file = self.0.join(bin).join(PROGRAM);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            let log =
                "for a in \"$0\" \"$#\" \"$@\"; do printf '%s\\n' \"$a\" >> \"$HOME/log\"; done";
            fs::write(&file, format!("#!/bin/sh\n{log}\n{tail}\n")).unwrap();
            fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
            file
        }

        fn brain(&self, limit: Duration) -> Brain {
            let search = format!("/nonexistent-t144::{}", self.0.join("pathdir").display());
            Brain::new(Some(self.0.clone()), Some(search.into()), limit)
        }

        fn app_with(&self, limit: Duration) -> Router {
            let api = Api::new(|| Err(StoreError::NoStore), || 0).with_brain(self.brain(limit));
            router(TOKEN.into(), PORT, api)
        }

        fn app(&self) -> Router {
            self.app_with(LIMIT)
        }

        /// The lines the fake wrote: its path, the number of arguments, the arguments.
        fn log(&self) -> Vec<String> {
            let text = fs::read_to_string(self.0.join("log")).unwrap_or_default();
            text.lines().map(str::to_string).collect()
        }

        fn ran(&self, bin: &str, word: &str) -> Vec<String> {
            let path = self.0.join(bin).join(PROGRAM);
            vec![path.display().to_string(), "1".into(), word.into()]
        }
    }

    impl Drop for Home {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    async fn send(app: &Router, request: axum::http::request::Builder, body: &str) -> (u16, Value) {
        let request = request.body(Body::from(body.to_string())).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status().as_u16();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    fn request(method: &str, path: &str) -> axum::http::request::Builder {
        Request::builder()
            .method(method)
            .uri(path)
            .header("content-type", "application/json")
    }

    fn good(method: &str, path: &str) -> axum::http::request::Builder {
        request(method, path)
            .header("host", format!("127.0.0.1:{PORT}"))
            .header("x-dashboard-token", TOKEN)
    }

    async fn post(app: &Router, body: &str) -> (u16, Value) {
        send(app, good("POST", "/api/brain/state"), body).await
    }

    async fn read(app: &Router) -> Value {
        send(app, good("GET", "/api/brain"), "").await.1
    }

    #[tokio::test]
    async fn the_switch_runs_the_program_with_one_word_and_answers_the_state_it_wrote() {
        let home = Home::new(WRITES);
        let app = home.app();
        assert_eq!(post(&app, OFF).await, (200, json!({"state": "off"})));
        assert_eq!(home.log(), home.ran("pathdir", "off"));
        assert_eq!(read(&app).await["config"]["state"], "off");
        assert_eq!(post(&app, ON).await, (200, json!({"state": "on"})));
        assert_eq!(home.log()[3..], home.ran("pathdir", "on"));
        assert_eq!(read(&app).await["config"]["state"], "on");
    }

    #[tokio::test]
    async fn a_request_that_is_not_the_confirmed_one_never_runs_the_program() {
        let home = Home::new(WRITES);
        let app = home.app();
        let host = format!("127.0.0.1:{PORT}");
        let path = "/api/brain/state";
        for (label, refused) in [
            ("no token", request("POST", path).header("host", &host)),
            (
                "wrong token",
                request("POST", path)
                    .header("host", &host)
                    .header("x-dashboard-token", "x"),
            ),
            (
                "wrong host",
                request("POST", path)
                    .header("host", "localhost:1")
                    .header("x-dashboard-token", TOKEN),
            ),
            (
                "foreign origin",
                good("POST", path).header("origin", "http://evil.invalid"),
            ),
        ] {
            assert_eq!(send(&app, refused, OFF).await.0, 403, "{label}");
        }
        for body in [
            r#"{"on":false}"#,
            r#"{"on":false,"confirmed":false}"#,
            r#"{"on":false,"confirmed":"true"}"#,
            r#"{"on":false,"confirmed":1}"#,
            r#"{"confirmed":true}"#,
            r#"{"on":"off","confirmed":true}"#,
            r#"{"on":0,"confirmed":true}"#,
            r#"{"on":null,"confirmed":true}"#,
            r#"{"on":false,"confirmed":true,"program":"/bin/sh"}"#,
            r#"{"on":false,"confirmed":true,"args":["status"]}"#,
            r#"[false,true]"#,
            "{",
            "",
        ] {
            let (status, answer) = post(&app, body).await;
            assert_eq!(status, 400, "{body}");
            assert!(answer["error"].is_string(), "{body}");
        }
        let form = Request::builder()
            .method("POST")
            .uri(path)
            .header("host", &host)
            .header("x-dashboard-token", TOKEN)
            .header("content-type", "text/plain");
        assert_eq!(send(&app, form, OFF).await.0, 415);
        assert_eq!(send(&app, good("GET", path), "").await.0, 405);
        assert_eq!(home.log(), Vec::<String>::new(), "the fake never ran");
    }

    #[tokio::test]
    async fn the_program_is_looked_for_on_path_then_in_cargo_bin_then_in_local_bin() {
        let home = Home::bare();
        let app = home.app();
        assert_eq!(read(&app).await["program"], false);
        assert_eq!(post(&app, OFF).await, (503, json!({"error": NOT_FOUND})));
        assert_eq!(read(&app).await["config"]["state"], "on");
        for bin in [".local/bin", ".cargo/bin", "pathdir"] {
            let _ = fs::remove_file(home.0.join("log"));
            home.put(bin, WRITES);
            assert_eq!(read(&app).await["program"], true, "{bin}");
            assert_eq!(post(&app, OFF).await.0, 200, "{bin}");
            assert_eq!(home.log(), home.ran(bin, "off"), "{bin} comes before");
        }
    }

    #[test]
    fn a_folder_a_plain_file_no_home_and_an_empty_path_entry_give_no_program() {
        let home = Home::bare();
        fs::create_dir_all(home.0.join(".cargo/bin").join(PROGRAM)).unwrap();
        let plain = home.put(".local/bin", "");
        fs::set_permissions(&plain, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(home.brain(LIMIT).program(), None);
        // with no home nothing is joined to a relative path, and an empty entry is not the current folder
        for search in ["", ":", "::"] {
            let brain = Brain::new(None, Some(search.into()), LIMIT);
            assert_eq!(brain.program(), None, "{search:?}");
        }
        // an empty `HOME` is no home: joined, it would give `.cargo/bin/easy-brain` under the current folder
        assert_eq!(Brain::new(Some(PathBuf::new()), None, LIMIT).home, None);
        let exe = home.put("pathdir", "");
        assert_eq!(home.brain(LIMIT).program(), Some(exe));
    }

    #[tokio::test]
    async fn a_program_that_changes_nothing_or_cannot_start_is_an_error_whatever_it_exits_with() {
        for tail in ["exit 0", "exit 3"] {
            let home = Home::new(tail);
            let app = home.app();
            assert_eq!(post(&app, OFF).await, (502, json!({"error": UNCHANGED})));
            assert_eq!(home.log(), home.ran("pathdir", "off"));
            assert_eq!(read(&app).await["config"]["state"], "on");
        }
        let broken = Home::new("rm \"$HOME/.easy-brain/config.json\"");
        assert_eq!(
            post(&broken.app(), OFF).await,
            (502, json!({"error": UNCHANGED}))
        );
        let home = Home::new("");
        fs::write(
            home.0.join("pathdir").join(PROGRAM),
            "#!/nonexistent/t144\n",
        )
        .unwrap();
        assert_eq!(
            post(&home.app(), OFF).await,
            (502, json!({"error": NOT_RUN}))
        );
    }

    #[tokio::test]
    async fn a_state_that_is_already_the_wanted_one_is_a_success() {
        let home = Home::new("exit 0");
        home.config(r#"{"v":1,"repos":[],"state":"off"}"#);
        assert_eq!(post(&home.app(), OFF).await, (200, json!({"state": "off"})));
        // easy-brain's own rule: no `state` is on
        home.config(r#"{"v":1,"repos":[]}"#);
        assert_eq!(post(&home.app(), ON).await, (200, json!({"state": "on"})));
    }

    fn runs(pid_file: &Path) -> bool {
        let pid = fs::read_to_string(pid_file).unwrap();
        // a zombie its new parent has not reaped yet runs no more
        fs::read_to_string(format!("/proc/{}/stat", pid.trim())).is_ok_and(|stat| {
            !stat
                .rsplit(')')
                .next()
                .unwrap()
                .trim_start()
                .starts_with('Z')
        })
    }

    #[tokio::test]
    async fn a_slow_program_is_killed_at_the_limit_with_what_it_started() {
        let tail = "sleep 30 & echo $! > \"$HOME/grandchild\"; echo $$ > \"$HOME/pid\"; wait";
        // on a loaded machine the shell may not get to its last line in time: then a longer limit (T079)
        for limit in [1, 2, 4, 8].map(Duration::from_secs) {
            let home = Home::new(tail);
            let started = Instant::now();
            let got = post(&home.app_with(limit), OFF).await;
            assert_eq!(got, (504, json!({"error": TOO_SLOW})));
            assert!(started.elapsed() < limit + Duration::from_secs(10));
            if !home.0.join("pid").exists() {
                continue;
            }
            let deadline = Instant::now() + Duration::from_secs(5);
            for file in ["pid", "grandchild"] {
                while runs(&home.0.join(file)) {
                    assert!(Instant::now() < deadline, "{file} still runs");
                    std::thread::sleep(POLL);
                }
            }
            return;
        }
        panic!("the fake never got to its last line");
    }

    #[test]
    fn the_limit_is_ten_seconds() {
        assert_eq!(LIMIT, Duration::from_secs(10));
    }

    #[tokio::test]
    async fn a_second_call_during_a_run_is_a_409_and_the_next_one_runs() {
        let home = Home::new(&format!(
            "n=0; while [ ! -e \"$HOME/go\" ] && [ $n -lt 150 ]; do n=$((n+1)); sleep 0.05; done\n{WRITES}"
        ));
        let app = home.app();
        let first = tokio::spawn({
            let app = app.clone();
            async move { post(&app, OFF).await }
        });
        let deadline = Instant::now() + Duration::from_secs(8);
        while home.log().len() < 3 {
            assert!(Instant::now() < deadline, "the fake never started");
            tokio::time::sleep(POLL).await;
        }
        assert_eq!(post(&app, ON).await, (409, json!({"error": BUSY})));
        fs::write(home.0.join("go"), "").unwrap();
        assert_eq!(first.await.unwrap(), (200, json!({"state": "off"})));
        assert_eq!(home.log().len(), 3, "the refused call ran nothing");
        assert_eq!(post(&app, ON).await.0, 200);
    }

    #[tokio::test]
    async fn the_programs_output_is_in_no_answer() {
        for tail in [WRITES, "exit 1"] {
            let home = Home::new(&format!("echo OUTMARK; echo ERRMARK >&2\n{tail}"));
            let app = home.app();
            let (_, answer) = post(&app, OFF).await;
            let all = format!("{answer}{}", read(&app).await);
            assert!(!all.contains("MARK"), "{all}");
            assert_eq!(home.log(), home.ran("pathdir", "off"), "it did run");
        }
    }
}
