//! `POST /api/note` (T164): the top bar's Note button adds one note through the owner's own installed easy-note. This app keeps
//! no note: no store row, no file, no copy.
//!
//! `POST {"text": "...", "confirmed": true}` runs `easy-note add -- <text>`. It sits behind the guard in `server.rs` and uses the
//! body rules of `writes.rs` (content type 415, size 413, JSON object 400); any other field is a 400.
//!
//! - The text is one argument of an argument list, after `--`, so a text that starts with `-e` or `--help` is a note and no
//!   flag. Never a shell, never standard input: that is `/dev/null`, as easy-note reads it when it has no text.
//! - The program is found as `brain_routes.rs` finds `easy-brain` (T144): the first executable regular file `easy-note` on
//!   `PATH`, else in `~/.cargo/bin`, else in `~/.local/bin`.
//! - It runs in the home folder, so a note does not take this app's own folder as its repo, with this app's environment as it is
//!   (easy-note picks its own notes folder). In a process group of its own, for at most 10 s: then the whole group is killed. One
//!   run at a time (409). Its output goes to `/dev/null` and is never read; the text is in no log and no answer.
//! - `{"saved": true}` only on exit code 0 in time. Else the error says the note was not saved, or, after the limit, that it is
//!   not known.

use crate::agent_routes::object;
use crate::api::{Api, INTERNAL};
use crate::claude_cli::{is_executable, kill_group, which};
use crate::writes::fail;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use easy_personal_core::brain::MAX_REQUEST_CHARS;
use serde_json::{Value, json};
use std::ffi::OsString;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Mutex, TryLockError};
use std::time::{Duration, Instant};

const PROGRAM: &str = "easy-note";
/// Under the home folder, in this order, when `PATH` has none.
const HOME_BINS: [&str; 2] = [".cargo/bin", ".local/bin"];
const LIMIT: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(10);

const NOT_FOUND: &str = "easy-note was not found on the PATH, in ~/.cargo/bin or in ~/.local/bin; install it first. The note was not saved";
const BUSY: &str = "a note is already being saved; try again in a moment";
const NOT_RUN: &str = "easy-note could not be started. The note was not saved";
const NOT_SAVED: &str =
    "easy-note did not take it. The note was not saved; run easy-note add in a terminal to see why";
const TOO_SLOW: &str = "easy-note did not finish in time and was stopped. It is not known whether the note was saved: look at your notes before you send it again";
const UNCONFIRMED: &str = "confirmed must be true: this runs easy-note on your computer";

/// Where easy-note is, and the one run at a time.
pub(crate) struct Note {
    /// The home folder: where the program is looked for after `PATH`, and the folder it runs in.
    home: Option<PathBuf>,
    /// The `PATH` the program is looked up on.
    search: Option<OsString>,
    limit: Duration,
    run: Mutex<()>,
}

impl Note {
    /// The real one: this process's `HOME` and `PATH`.
    pub(crate) fn system() -> Self {
        Note::new(
            std::env::var_os("HOME").map(PathBuf::from),
            std::env::var_os("PATH"),
            LIMIT,
        )
    }

    /// An empty `home` is none.
    pub(crate) fn new(home: Option<PathBuf>, search: Option<OsString>, limit: Duration) -> Self {
        Note {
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

    /// Runs `easy-note add -- <text>`; Ok only when it exited 0 in time.
    fn save(&self, text: &str) -> Result<(), (StatusCode, &'static str)> {
        let _one = match self.run.try_lock() {
            Ok(one) => one,
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(TryLockError::WouldBlock) => return Err((StatusCode::CONFLICT, BUSY)),
        };
        let program = self
            .program()
            .ok_or((StatusCode::SERVICE_UNAVAILABLE, NOT_FOUND))?;
        let mut command = Command::new(program);
        command
            .args(["add", "--", text])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0); // its own group: the limit kills what it started too
        if let Some(home) = &self.home {
            command.current_dir(home);
        }
        let mut child = command
            .spawn()
            .map_err(|_| (StatusCode::BAD_GATEWAY, NOT_RUN))?;
        let deadline = Instant::now() + self.limit;
        loop {
            if let Ok(Some(ended)) = child.try_wait() {
                return if ended.success() {
                    Ok(())
                } else {
                    Err((StatusCode::BAD_GATEWAY, NOT_SAVED))
                };
            }
            if Instant::now() >= deadline {
                kill_group(&mut child);
                return Err((StatusCode::GATEWAY_TIMEOUT, TOO_SLOW));
            }
            std::thread::sleep(POLL);
        }
    }
}

/// Why a text is not sent, or None. A text with a NUL cannot be an argument: its start fails, so it is not saved (502).
fn bad_text(text: &str) -> Option<&'static str> {
    if text.trim().is_empty() {
        Some("text must not be empty")
    } else if text.chars().count() > MAX_REQUEST_CHARS {
        Some("text must be at most 8,000 characters")
    } else {
        None
    }
}

/// `POST /api/note` `{"text": "...", "confirmed": true}` -> `{"saved": true}`.
pub(crate) async fn add(State(api): State<Api>, req: Request) -> Response {
    let mut body = match object(req, false).await {
        Ok(body) => body,
        Err(answer) => return answer,
    };
    if body.keys().any(|k| k != "text" && k != "confirmed") {
        return fail(StatusCode::BAD_REQUEST, "unknown field");
    }
    let Some(Value::String(text)) = body.remove("text") else {
        return fail(StatusCode::BAD_REQUEST, "text must be a string");
    };
    if let Some(why) = bad_text(&text) {
        return fail(StatusCode::BAD_REQUEST, why);
    }
    if body.get("confirmed") != Some(&Value::Bool(true)) {
        return fail(StatusCode::BAD_REQUEST, UNCONFIRMED);
    }
    match tokio::task::spawn_blocking(move || api.note.save(&text)).await {
        Ok(Ok(())) => crate::api::respond(StatusCode::OK, &json!({ "saved": true })),
        Ok(Err((status, words))) => fail(status, words),
        Err(_) => fail(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL),
    }
}

/// Every test has a temp home and a `PATH` of its own, with a fake program: the installed easy-note is never run.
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
    const PATH: &str = "/api/note";
    /// What the fake keeps in `$D`, its temp folder: its arguments split by NUL, its standard input, its folder; then it runs the tail.
    const KEEPS: &str = r#"printf '%s\0' "$@" > "$D/args"; cat > "$D/stdin"; pwd -P > "$D/cwd""#;

    struct Home(PathBuf);

    impl Home {
        fn bare() -> Home {
            static N: AtomicUsize = AtomicUsize::new(0);
            let n = N.fetch_add(1, Ordering::SeqCst);
            let dir = std::env::temp_dir().join(format!("ep-t164-{}-{n}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            Home(dir.canonicalize().unwrap())
        }

        /// A temp home whose fake in `pathdir` keeps what it got and then runs `tail`.
        fn new(tail: &str) -> Home {
            let home = Home::bare();
            home.put("pathdir", &format!("{KEEPS}\n{tail}"));
            home
        }

        fn put(&self, bin: &str, script: &str) -> PathBuf {
            let file = self.0.join(bin).join(PROGRAM);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            // the fake writes only into this temp folder, named in full: never the real `HOME`
            let dir = self.0.display();
            fs::write(&file, format!("#!/bin/sh\nD='{dir}'\n{script}\n")).unwrap();
            fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
            file
        }

        fn note(&self, limit: Duration) -> Note {
            let search = format!("/nonexistent-t164::{}", self.0.join("pathdir").display());
            Note::new(Some(self.0.clone()), Some(search.into()), limit)
        }

        fn app_with(&self, note: Note) -> Router {
            let api = Api::new(|| Err(StoreError::NoStore), || 0).with_note(note);
            router(TOKEN.into(), PORT, api)
        }

        fn app(&self) -> Router {
            self.app_with(self.note(LIMIT))
        }

        /// The arguments the fake got, or None when it never ran.
        fn args(&self) -> Option<Vec<String>> {
            let raw = fs::read(self.0.join("args")).ok()?;
            let text = String::from_utf8(raw).unwrap();
            Some(
                text.strip_suffix('\0')
                    .unwrap_or(&text)
                    .split('\0')
                    .map(str::to_string)
                    .collect(),
            )
        }

        fn ran(&self) -> bool {
            self.0.join("args").exists()
        }
    }

    impl Drop for Home {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn request(method: &str) -> axum::http::request::Builder {
        Request::builder()
            .method(method)
            .uri(PATH)
            .header("content-type", "application/json")
    }

    fn good(method: &str) -> axum::http::request::Builder {
        request(method)
            .header("host", format!("127.0.0.1:{PORT}"))
            .header("x-dashboard-token", TOKEN)
    }

    async fn send(app: &Router, request: axum::http::request::Builder, body: &str) -> (u16, Value) {
        let request = request.body(Body::from(body.to_string())).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status().as_u16();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    async fn add(app: &Router, text: &str) -> (u16, Value) {
        let body = json!({"text": text, "confirmed": true}).to_string();
        send(app, good("POST"), &body).await
    }

    #[tokio::test]
    async fn the_text_is_one_argument_after_add_and_a_double_dash_whatever_it_holds() {
        for text in [
            "buy milk",
            "two\nlines\r\nand a tab\t",
            r#"quotes " ' ` and $(id) and $HOME"#,
            "; rm -rf x && echo no",
            "-e",
            "-e open the editor",
            "--help",
            "-- already",
            "  spaces around  ",
            "😀 #tag",
        ] {
            let home = Home::new("");
            assert_eq!(
                add(&home.app(), text).await,
                (200, json!({"saved": true})),
                "{text:?}"
            );
            assert_eq!(home.args().unwrap(), ["add", "--", text], "{text:?}");
            assert_eq!(
                fs::read(home.0.join("stdin")).unwrap(),
                b"",
                "standard input is empty"
            );
            let cwd = fs::read_to_string(home.0.join("cwd")).unwrap();
            assert_eq!(
                Path::new(cwd.trim_end()),
                home.0,
                "it runs in the home folder"
            );
        }
    }

    #[tokio::test]
    async fn no_easy_note_anywhere_is_a_clear_error_and_nothing_runs() {
        let home = Home::bare();
        let note = Note::new(
            Some(home.0.clone()),
            Some("/nonexistent-t164".into()),
            LIMIT,
        );
        let (status, answer) = add(&home.app_with(note), "hello").await;
        assert_eq!((status, answer), (503, json!({"error": NOT_FOUND})));
        assert!(NOT_FOUND.contains("easy-note") && NOT_FOUND.contains("~/.local/bin"));
        let none = Note::new(None, None, LIMIT);
        assert!(none.search.is_none() && none.home.is_none());
    }

    #[test]
    fn the_program_is_looked_for_on_path_then_in_cargo_bin_then_in_local_bin() {
        let home = Home::bare();
        let note = home.note(LIMIT);
        assert_eq!(note.program(), None);
        let local = home.put(".local/bin", "");
        assert_eq!(note.program(), Some(local));
        let cargo = home.put(".cargo/bin", "");
        assert_eq!(note.program(), Some(cargo));
        let on_path = home.put("pathdir", "");
        assert_eq!(note.program(), Some(on_path));
        // a folder or a file that is not executable is no program
        let other = Home::bare();
        fs::create_dir_all(other.0.join("pathdir/easy-note")).unwrap();
        fs::create_dir_all(other.0.join(".cargo/bin")).unwrap();
        fs::write(other.0.join(".cargo/bin/easy-note"), "#!/bin/sh\n").unwrap();
        assert_eq!(other.note(LIMIT).program(), None);
    }

    #[tokio::test]
    async fn a_failed_run_is_not_saved_and_the_output_is_in_no_answer() {
        let home = Home::new("echo OUTMARK; echo ERRMARK >&2; exit 1");
        let (status, answer) = add(&home.app(), "hello").await;
        assert_eq!((status, answer.clone()), (502, json!({"error": NOT_SAVED})));
        assert!(NOT_SAVED.contains("not saved"));
        assert!(home.ran());
        let home = Home::new("echo OUTMARK; echo ERRMARK >&2");
        let (status, answer2) = add(&home.app(), "hello").await;
        assert_eq!(status, 200);
        assert!(!format!("{answer}{answer2}").contains("MARK"));
    }

    #[tokio::test]
    async fn a_text_with_a_nul_cannot_be_an_argument_and_is_not_saved() {
        let home = Home::new("");
        let body = json!({"text": "a\u{0}b", "confirmed": true}).to_string();
        assert_eq!(
            send(&home.app(), good("POST"), &body).await,
            (502, json!({"error": NOT_RUN}))
        );
        assert!(!home.ran());
    }

    #[tokio::test]
    async fn a_program_that_cannot_start_is_not_saved() {
        let home = Home::bare();
        // executable, but no interpreter: the start fails
        let file = home.0.join("pathdir/easy-note");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "#!/nonexistent-t164/sh\n").unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(
            add(&home.app(), "hello").await,
            (502, json!({"error": NOT_RUN}))
        );
    }

    fn runs(pid_file: &Path) -> bool {
        let pid = fs::read_to_string(pid_file).unwrap();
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
        let tail = "sleep 30 & echo $! > \"$D/grandchild\"; echo $$ > \"$D/pid\"; wait";
        // on a loaded machine the shell may not get to its last line in time: then a longer limit (T079)
        for limit in [1, 2, 4, 8].map(Duration::from_secs) {
            let home = Home::new(tail);
            let started = Instant::now();
            let got = add(&home.app_with(home.note(limit)), "hello").await;
            assert_eq!(got, (504, json!({"error": TOO_SLOW})));
            assert!(TOO_SLOW.contains("not known"));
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
        let home = Home::new(
            "n=0; while [ ! -e \"$D/go\" ] && [ $n -lt 150 ]; do n=$((n+1)); sleep 0.05; done",
        );
        let app = home.app();
        let first = tokio::spawn({
            let app = app.clone();
            async move { add(&app, "first").await }
        });
        let deadline = Instant::now() + Duration::from_secs(8);
        while !home.ran() {
            assert!(Instant::now() < deadline, "the fake never started");
            tokio::time::sleep(POLL).await;
        }
        assert_eq!(add(&app, "second").await, (409, json!({"error": BUSY})));
        fs::write(home.0.join("go"), "").unwrap();
        assert_eq!(first.await.unwrap(), (200, json!({"saved": true})));
        assert_eq!(
            home.args().unwrap(),
            ["add", "--", "first"],
            "the refused call ran nothing"
        );
        assert_eq!(add(&app, "third").await.0, 200);
    }

    #[tokio::test]
    async fn a_refused_call_never_runs_the_program() {
        let home = Home::new("");
        let app = home.app();
        let host = format!("127.0.0.1:{PORT}");
        let fine = r#"{"text":"hello","confirmed":true}"#;
        for (label, refused) in [
            ("no token", request("POST").header("host", &host)),
            (
                "wrong token",
                request("POST")
                    .header("host", &host)
                    .header("x-dashboard-token", "x"),
            ),
            (
                "wrong host",
                request("POST")
                    .header("host", "localhost:1")
                    .header("x-dashboard-token", TOKEN),
            ),
            (
                "foreign origin",
                good("POST").header("origin", "http://evil.invalid"),
            ),
        ] {
            assert_eq!(send(&app, refused, fine).await.0, 403, "{label}");
        }
        let long = json!({"text": "😀".repeat(8_001), "confirmed": true}).to_string();
        for body in [
            long.as_str(),
            r#"{"text":"hello"}"#,
            r#"{"text":"hello","confirmed":false}"#,
            r#"{"text":"hello","confirmed":"true"}"#,
            r#"{"text":"hello","confirmed":1}"#,
            r#"{"confirmed":true}"#,
            r#"{"text":null,"confirmed":true}"#,
            r#"{"text":["hello"],"confirmed":true}"#,
            r#"{"text":"","confirmed":true}"#,
            r#"{"text":" \n\t ","confirmed":true}"#,
            r#"{"text":"hello","confirmed":true,"args":["ls"]}"#,
            r#"{"text":"hello","confirmed":true,"program":"/bin/sh"}"#,
            r#"["hello"]"#,
            "{",
            "",
        ] {
            let (status, answer) = send(&app, good("POST"), body).await;
            assert_eq!(status, 400, "{body}");
            assert!(answer["error"].is_string(), "{body}");
        }
        let form = Request::builder()
            .method("POST")
            .uri(PATH)
            .header("host", &host)
            .header("x-dashboard-token", TOKEN)
            .header("content-type", "text/plain");
        assert_eq!(send(&app, form, fine).await.0, 415);
        let huge = json!({"text": "x".repeat(2 << 20), "confirmed": true}).to_string();
        assert_eq!(send(&app, good("POST"), &huge).await.0, 413);
        assert_eq!(send(&app, good("GET"), "").await.0, 405);
        assert!(!home.ran(), "the fake never ran");
        let longest = "😀".repeat(8_000);
        assert_eq!(add(&app, &longest).await, (200, json!({"saved": true})));
        assert_eq!(home.args().unwrap(), ["add", "--", longest.as_str()]);
    }
}
