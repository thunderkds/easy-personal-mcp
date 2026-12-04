//! The Brain page's routes (DDR-0012): `GET /api/brain` (T143, FR-142), `POST /api/brain/state` (T144, FR-144),
//! `POST /api/brain/request` (T148, FR-148) and `POST /api/brain/answer` (T149, FR-149).
//!
//! `GET` is the core's read of four files of `~/.easy-brain/` and its `requests/` and `questions/` plus `program`: whether an `easy-brain` program was found, and
//! `chat` (T145, FR-145): the id of the newest session of the live list that was started in `~/.easy-brain/home`, else null.
//!
//! `POST {"on": bool, "confirmed": true}` runs the installed `easy-brain on` or `easy-brain off`. It sits behind the guard in
//! `server.rs` and uses the body rules of `writes.rs` (content type 415, size 413, JSON object 400). The page picks one of two
//! fixed words; it never names the program, and no other field is taken.
//!
//! - The program is the first executable regular file `easy-brain` on `PATH`, else in `~/.cargo/bin`, else in `~/.local/bin`
//!   (an app started from the menu has neither on its `PATH`, T114).
//! - It runs with fixed arguments, never a shell, in a process group of its own, for at most 10 s: then the whole group is
//!   killed. One run at a time (409). Its output goes to `/dev/null` and is never read (NFR-002).
//! - The answer is the state read again from `config.json`, and a success only when that is the wanted one: the exit code
//!   decides nothing. This app writes no file of easy-brain.
//!
//! `POST {"text": "...", "confirmed": true}` runs `easy-brain request add -` by the same rules, the text on standard input only. It
//! answers the id of the new file in `requests/` that holds this text. The file decides, also when the run failed or was
//! stopped; else the error says whether the request is in the list.
//!
//! `POST {"id": "Q7", "hash": "...", "option": 2, "confirmed": true}`, or `"text": "..."` in place of `option`, runs `easy-brain
//! answer Q7 --hash <hash> --option 2`, or `... -` with the text on standard input, by the same rules. It answers that question
//! or none: its file is read anew first, and a question that is not open, has another hash, is for the owner to do by hand, or
//! whose text or whole command the page does not show is refused before anything runs. Each argument is made from a value this
//! file checked. Success is read back from the question's file.

#![allow(clippy::result_large_err)]

use crate::agent_routes::object;
use crate::api::{Api, INTERNAL, error_body, respond};
use crate::claude_cli::{is_executable, kill_group, which};
use crate::transcript_route::answer;
use crate::writes::fail;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use easy_personal_core::brain::{self, Bad, MAX_REQUEST_CHARS, NoReply, Reply, Saved, request_key};
use easy_personal_core::memgraph::transcript_start_folder;
use serde_json::{Value, json};
use std::ffi::OsString;
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

const PROGRAM: &str = "easy-brain";
/// The brain chat's folder, under the home folder.
const CHAT_FOLDER: &str = ".easy-brain/home";
/// Under the home folder, in this order, when `PATH` has none.
const HOME_BINS: [&str; 2] = [".cargo/bin", ".local/bin"];
const LIMIT: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(10);

const NOT_FOUND: &str =
    "easy-brain was not found on the PATH, in ~/.cargo/bin or in ~/.local/bin; install it first";
const BUSY: &str = "easy-brain is already running for this page; try again in a moment";
const NOT_RUN: &str = "easy-brain could not be started";
const TOO_SLOW: &str = "easy-brain did not finish in time and was stopped";
const UNCHANGED: &str =
    "easy-brain ran, but its state did not change; run it in a terminal to see why";

const UNCONFIRMED: &str = "confirmed must be true: this runs easy-brain on your computer";

const REFUSED: &str = "easy-brain did not take it; it refuses one when a Claude session started this app: then close it and start the app from the menu";
const NO_REQUESTS: &str = "easy-brain has no requests/ folder; update easy-brain, and this works once the updated one has run";
const UNREADABLE: &str =
    "easy-brain's requests/ folder cannot be read: it must be a real folder that you own";
/// Ends every error after which the request is surely not there.
const NOT_LISTED: &str = "The request is not in the list";
const NOT_KNOWN: &str = "It is not known whether the request is in the list, because easy-brain's requests cannot be read; look at the list before you send it again";

/// Ends every error after which the answer is surely not saved.
const NOT_SAVED: &str = "The answer was not saved";
const NOT_KNOWN_ANSWER: &str = "It is not known whether the answer was saved, because the question cannot be read now; look at it again before you answer";
const OTHER_SAVED: &str =
    "the question was answered or closed another way at the same moment; this answer was not saved";
const GONE: &str = "this question is gone: it was closed. Nothing was sent";
const UNREAD: &str = "this question cannot be read now. Nothing was sent";

/// The status and the words of an answer that is refused before anything runs.
fn refusal(why: NoReply) -> Failed {
    let words = match why {
        NoReply::Gone => GONE,
        NoReply::Unread => UNREAD,
        NoReply::Answered => "this question is already answered. Nothing was sent",
        NoReply::Closed => "this question was closed. Nothing was sent",
        NoReply::Changed => "this question was changed: read it again. Nothing was sent",
        NoReply::ByHand => "this is for you to do by hand: it takes no answer. Nothing was sent",
        NoReply::Hidden => {
            "this question looks like it holds a secret: answer it in the brain chat. Nothing was sent"
        }
        NoReply::NoYes => {
            "a Yes needs the whole command, shown as it is: look at the window. Nothing was sent"
        }
        NoReply::NoOption => "this question has no such option. Nothing was sent",
    };
    let status = if why == NoReply::NoOption {
        StatusCode::BAD_REQUEST
    } else {
        StatusCode::CONFLICT
    };
    (status, words)
}

/// The status and the text of a failure.
type Failed = (StatusCode, &'static str);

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

    /// The first of `listed` (session id, transcript file) that was started in the chat's folder. The start folder decides,
    /// not the project: that is the whole home folder when the home folder is a git repo, and it moves with a `cd`.
    fn chat(&self, listed: Vec<(String, String)>) -> Option<String> {
        let home = self.home.as_ref()?;
        let real = home.canonicalize(); // Claude Code writes the real path, also when `HOME` is a link
        let folders: Vec<PathBuf> = [Some(home), real.as_ref().ok()]
            .into_iter()
            .flatten()
            .map(|home| home.join(CHAT_FOLDER))
            .collect();
        listed
            .into_iter()
            .find(|(_, file)| {
                transcript_start_folder(file)
                    .is_some_and(|start| folders.iter().any(|f| f == Path::new(&start)))
            })
            .map(|(id, _)| id)
    }

    fn read(&self, now: i64) -> Value {
        brain::read(self.home.as_deref(), now)
    }

    /// The one run at a time: held over the run and the look at what it wrote.
    fn one(&self) -> Result<MutexGuard<'_, ()>, Failed> {
        match self.run.try_lock() {
            Ok(one) => Ok(one),
            Err(TryLockError::Poisoned(poisoned)) => Ok(poisoned.into_inner()),
            Err(TryLockError::WouldBlock) => Err((StatusCode::CONFLICT, BUSY)),
        }
    }

    /// Runs easy-brain with `args` and `input` on its standard input (none: empty). Ok when it ended by itself, whatever its
    /// exit code. The caller holds [`Brain::one`].
    fn run(&self, args: &[&str], input: Option<&str>) -> Result<(), Failed> {
        let program = self
            .program()
            .ok_or((StatusCode::SERVICE_UNAVAILABLE, NOT_FOUND))?;
        let mut command = Command::new(program);
        command
            .args(args)
            .stdin(if input.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0); // its own group: the limit kills what it started too
        if let Some(home) = &self.home {
            command.env("HOME", home);
        }
        let mut child = command
            .spawn()
            .map_err(|_| (StatusCode::BAD_GATEWAY, NOT_RUN))?;
        if let (Some(mut stdin), Some(input)) = (child.stdin.take(), input) {
            // at most 32,000 bytes, less than a pipe holds, so this does not wait; a program that does not read it is no error
            let _ = stdin.write_all(input.as_bytes());
        }
        let deadline = Instant::now() + self.limit;
        while !matches!(child.try_wait(), Ok(Some(_))) {
            if Instant::now() >= deadline {
                kill_group(&mut child);
                return Err((StatusCode::GATEWAY_TIMEOUT, TOO_SLOW));
            }
            std::thread::sleep(POLL);
        }
        Ok(())
    }

    /// Runs `easy-brain on` or `easy-brain off`; the state it left, or the status and text of the failure.
    fn turn(&self, on: bool, now: i64) -> Result<&'static str, Failed> {
        let _one = self.one()?;
        let wanted = if on { "on" } else { "off" };
        self.run(&[wanted], None)?;
        // compared with the wanted state, not the old one: it may have been there already
        if self.read(now)["config"]["state"] == wanted {
            Ok(wanted)
        } else {
            Err((StatusCode::BAD_GATEWAY, UNCHANGED))
        }
    }

    /// Runs `easy-brain request add -`; the id of the request it wrote, or the status and text of the failure.
    fn add(&self, text: &str) -> Result<String, (StatusCode, String)> {
        let not_listed = |(status, cause): Failed| (status, format!("{cause}. {NOT_LISTED}"));
        let _one = self.one().map_err(not_listed)?;
        let home = self.home.as_deref();
        let last = brain::last_request(home).map_err(|bad| {
            let cause = if bad == Bad::Missing {
                NO_REQUESTS
            } else {
                UNREADABLE
            };
            not_listed((StatusCode::SERVICE_UNAVAILABLE, cause))
        })?;
        let ran = self.run(&["request", "add", "-"], Some(text));
        let failed = ran.err().unwrap_or((StatusCode::BAD_GATEWAY, REFUSED));
        match brain::find_request(home, last, text) {
            Ok(Some(id)) => Ok(id),
            Ok(None) => Err(not_listed(failed)),
            Err(_) => Err((failed.0, NOT_KNOWN.into())),
        }
    }

    /// Runs `easy-brain answer` for question `n`, whose content the owner saw as `hash`; Ok when the question now holds this answer.
    fn reply(&self, n: u64, hash: &str, reply: &Reply) -> Result<(), (StatusCode, String)> {
        let not_saved = |(status, cause): Failed| (status, format!("{cause}. {NOT_SAVED}"));
        let _one = self.one().map_err(not_saved)?;
        let home = self.home.as_deref();
        brain::takes_reply(home, n, hash, reply).map_err(|why| {
            let (status, words) = refusal(why);
            (status, words.to_string())
        })?;
        let id = format!("Q{n}");
        let ran = match reply {
            Reply::Option(option) => {
                let option = option.to_string();
                self.run(&["answer", &id, "--hash", hash, "--option", &option], None)
            }
            Reply::Text(text) => self.run(&["answer", &id, "--hash", hash, "-"], Some(text)),
        };
        let failed = ran.err().unwrap_or((StatusCode::BAD_GATEWAY, REFUSED));
        match brain::saved_reply(home, n, hash, reply) {
            Saved::This => Ok(()),
            Saved::Nothing => Err(not_saved(failed)),
            Saved::Another => Err((StatusCode::CONFLICT, OTHER_SAVED.into())),
            Saved::NotKnown => Err((failed.0, NOT_KNOWN_ANSWER.into())),
        }
    }
}

/// Why a text of the owner is not sent, or None.
fn bad_text(text: &str) -> Option<&'static str> {
    if request_key(text).is_empty() {
        Some("text must not be empty")
    } else if text.chars().count() > MAX_REQUEST_CHARS {
        Some("text must be at most 8,000 characters")
    } else {
        None
    }
}

/// `GET /api/brain`: always a 200; each part says itself when it has no data.
pub(crate) async fn get(State(api): State<Api>) -> Response {
    let now = api.now();
    let read = move || {
        let mut body = api.brain.read(now);
        body["program"] = json!(api.brain.program().is_some());
        body["chat"] = json!(api.brain.chat(api.live_listed_files()));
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
        return fail(StatusCode::BAD_REQUEST, UNCONFIRMED);
    }
    let now = api.now();
    match tokio::task::spawn_blocking(move || api.brain.turn(on, now)).await {
        Ok(Ok(state)) => respond(StatusCode::OK, &json!({ "state": state })),
        Ok(Err((status, text))) => fail(status, text),
        Err(_) => fail(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL),
    }
}

/// `POST /api/brain/request` `{"text": "...", "confirmed": true}` -> `{"id": "R<n>"}`.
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
    match tokio::task::spawn_blocking(move || api.brain.add(&text)).await {
        Ok(Ok(id)) => respond(StatusCode::OK, &json!({ "id": id })),
        Ok(Err((status, text))) => fail(status, &text),
        Err(_) => fail(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL),
    }
}

/// `POST /api/brain/answer` `{"id": "Q<n>", "hash": "...", "option": n | "text": "...", "confirmed": true}` -> `{"id": "Q<n>"}`.
pub(crate) async fn reply(State(api): State<Api>, req: Request) -> Response {
    let body = match object(req, false).await {
        Ok(body) => body,
        Err(answer) => return answer,
    };
    let known = ["id", "hash", "option", "text", "confirmed"];
    if body.keys().any(|k| !known.contains(&k.as_str())) {
        return fail(StatusCode::BAD_REQUEST, "unknown field");
    }
    let id = body.get("id").and_then(Value::as_str).unwrap_or_default();
    let Some(n) = brain::question_number(id) else {
        return fail(StatusCode::BAD_REQUEST, "id must be the id of a question");
    };
    let hash = body.get("hash").and_then(Value::as_str).unwrap_or_default();
    if hash.len() != 16 || !hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return fail(
            StatusCode::BAD_REQUEST,
            "hash must be the hash of the question",
        );
    }
    let reply = match (body.get("option"), body.get("text")) {
        (Some(option), None) => match option.as_u64() {
            Some(option) => Reply::Option(option),
            None => return fail(StatusCode::BAD_REQUEST, "option must be a number"),
        },
        (None, Some(Value::String(text))) => match bad_text(text) {
            None => Reply::Text(text.clone()),
            Some(why) => return fail(StatusCode::BAD_REQUEST, why),
        },
        _ => {
            return fail(
                StatusCode::BAD_REQUEST,
                "give either option, a number, or text, a string",
            );
        }
    };
    if body.get("confirmed") != Some(&Value::Bool(true)) {
        return fail(StatusCode::BAD_REQUEST, UNCONFIRMED);
    }
    let hash = hash.to_string();
    match tokio::task::spawn_blocking(move || api.brain.reply(n, &hash, &reply)).await {
        Ok(Ok(())) => respond(StatusCode::OK, &json!({ "id": format!("Q{n}") })),
        Ok(Err((status, text))) => fail(status, &text),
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
    use easy_personal_core::live::{LiveTail, Root};
    use easy_personal_core::prices::PriceTable;
    use easy_personal_core::store::StoreError;
    use http_body_util::BodyExt;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::Arc;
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

    // ---- T145: the brain chat in the live list (FR-145) ----

    /// 2026-01-19T23:46:40Z in microseconds.
    const NOW: i64 = 1_768_866_400_000_000;

    /// One transcript: a main-thread record in each of `cwds`, the newest `secs_ago` old, with no open call and no ended turn.
    fn transcript(home: &Home, id: &str, secs_ago: i64, cwds: &[&Path]) {
        let folder = home.0.join("projects/p");
        fs::create_dir_all(&folder).unwrap();
        let mut text = String::new();
        for (i, cwd) in cwds.iter().enumerate() {
            let before = secs_ago + (cwds.len() - 1 - i) as i64;
            let at = jiff::Timestamp::from_microsecond(NOW - before * 1_000_000).unwrap();
            let line = json!({"type": "assistant", "sessionId": id, "cwd": cwd, "timestamp": at.to_string(),
                "message": {"id": format!("m{i}"), "model": "x", "content": [{"type": "text", "text": "hi"}]}});
            text.push_str(&format!("{line}\n"));
        }
        fs::write(folder.join(format!("{id}.jsonl")), text).unwrap();
    }

    /// `chat` of `GET /api/brain` with a live tail that has read the transcripts of `home`; `at` is the `HOME` of the app.
    async fn chat_at(home: &Home, at: &Path) -> Value {
        let mut tail = LiveTail::new(PriceTable::shipped().unwrap());
        let roots = [Root {
            account: None,
            projects: home.0.join("projects"),
        }];
        tail.poll_once(&roots, NOW, None);
        let api = Api::new(|| Err(StoreError::NoStore), || NOW)
            .with_brain(Brain::new(Some(at.into()), Some("".into()), LIMIT))
            .with_live(Some(Arc::new(Mutex::new(tail))), Arc::default());
        read(&router(TOKEN.into(), PORT, api)).await["chat"].take()
    }

    async fn chat(home: &Home) -> Value {
        chat_at(home, &home.0).await
    }

    #[tokio::test]
    async fn the_chat_is_the_newest_listed_session_started_in_the_brains_folder() {
        let home = Home::bare();
        let folder = home.0.join(".easy-brain/home");
        fs::create_dir_all(&folder).unwrap();
        assert_eq!(chat(&home).await, Value::Null, "no session");
        transcript(&home, "chat-old", 90, &[&folder]);
        assert_eq!(chat(&home).await, "chat-old");
        transcript(&home, "chat-new", 30, &[&folder]);
        transcript(&home, "chat-mid", 60, &[&folder]);
        transcript(&home, "elsewhere", 1, &[&home.0]);
        assert_eq!(chat(&home).await, "chat-new");
    }

    #[tokio::test]
    async fn a_session_in_another_folder_named_home_is_not_the_chat() {
        let home = Home::bare();
        let folder = home.0.join(".easy-brain/home");
        for (i, other) in [
            PathBuf::from("/x/home"),
            PathBuf::from("/x/.easy-brain/home"),
            home.0.join("home"),
            home.0.join(".easy-brain"),
            folder.join("sub"),
        ]
        .iter()
        .enumerate()
        {
            transcript(&home, &format!("other-{i}"), 5, &[other]);
        }
        assert_eq!(chat(&home).await, Value::Null);
    }

    #[tokio::test]
    async fn the_start_folder_decides_also_when_the_home_folder_is_a_git_repo() {
        let home = Home::bare();
        let folder = home.0.join(".easy-brain/home");
        fs::create_dir_all(&folder).unwrap();
        let git = Command::new("git")
            .args(["init", "-q"])
            .arg(&home.0)
            .status();
        assert!(git.unwrap().success());
        transcript(&home, "in-the-repo", 1, &[&home.0]);
        transcript(&home, "moved-in", 2, &[Path::new("/x"), &folder]);
        assert_eq!(chat(&home).await, Value::Null);
        transcript(&home, "moved-out", 9, &[&folder, Path::new("/x")]);
        assert_eq!(chat(&home).await, "moved-out");
    }

    #[tokio::test]
    async fn a_session_the_live_list_does_not_show_is_not_the_chat() {
        let home = Home::bare();
        let folder = home.0.join(".easy-brain/home");
        transcript(&home, "quiet", 301, &[&folder]);
        assert_eq!(chat(&home).await, Value::Null);
        transcript(&home, "quiet", 299, &[&folder]);
        assert_eq!(chat(&home).await, "quiet");
    }

    /// Claude Code writes the real path, also when `HOME` is a link.
    #[tokio::test]
    async fn a_home_that_is_a_link_is_the_same_folder() {
        let home = Home::bare();
        let real = home.0.canonicalize().unwrap();
        transcript(&home, "chat", 5, &[&real.join(".easy-brain/home")]);
        let link = home.0.join("link");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        assert_eq!(chat_at(&home, &link).await, "chat");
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

    // ---- T148: the request box (FR-148) ----

    const ADD: &str = "/api/brain/request";
    /// The fake saves its standard input and then copies the file this test prepared, as easy-brain would write it.
    const SAVES: &str = r#"cat > "$HOME/stdin"; cp "$HOME/next.json" "$HOME/.easy-brain/requests/$(cat "$HOME/next")""#;

    impl Home {
        /// A home with an empty `requests/`, whose fake runs `tail`.
        fn box_with(tail: &str) -> Home {
            let home = Home::new(tail);
            fs::create_dir(home.0.join(".easy-brain/requests")).unwrap();
            home
        }

        /// What the fake writes next: `R<n>.json` with this text.
        fn next(&self, n: u64, text: &str) {
            fs::write(self.0.join("next"), format!("R{n}.json")).unwrap();
            fs::write(self.0.join("next.json"), a_request(n, text)).unwrap();
        }

        fn put_request(&self, n: u64, text: &str) {
            let file = self.0.join(format!(".easy-brain/requests/R{n}.json"));
            fs::write(file, a_request(n, text)).unwrap();
        }

        fn stdin(&self) -> String {
            fs::read_to_string(self.0.join("stdin")).unwrap()
        }
    }

    fn a_request(n: u64, text: &str) -> String {
        json!({"v": 1, "id": format!("R{n}"), "at": "2026-12-04T05:00:00Z", "text": text, "state": "sent",
               "taken_at": null, "taken_by": null, "done_at": null, "answer": null})
        .to_string()
    }

    async fn add(app: &Router, text: &str) -> (u16, Value) {
        let body = json!({"text": text, "confirmed": true}).to_string();
        send(app, good("POST", ADD), &body).await
    }

    fn said(answer: &Value) -> &str {
        answer["error"].as_str().unwrap()
    }

    #[tokio::test]
    async fn a_request_goes_in_on_standard_input_only_and_its_id_is_answered() {
        for text in [
            "Start T40 first.\nThen \"tell\" me 'what' is left; $(id) `id` \\ $HOME",
            "--help",
            "- a list\n- é 😀",
        ] {
            let home = Home::box_with(SAVES);
            home.next(1, text);
            let app = home.app();
            assert_eq!(add(&app, text).await, (200, json!({"id": "R1"})));
            let path = home.0.join("pathdir").join(PROGRAM).display().to_string();
            assert_eq!(home.log(), [path.as_str(), "3", "request", "add", "-"]);
            assert_eq!(home.stdin(), text);
            assert_eq!(read(&app).await["requests"]["list"][0]["text"], text);
        }
    }

    #[tokio::test]
    async fn the_file_decides_and_not_the_exit_code() {
        let nothing = Home::box_with("cat > \"$HOME/stdin\"; exit 0");
        let (status, answer) = add(&nothing.app(), "hello").await;
        assert_eq!(status, 502);
        assert!(
            said(&answer).contains("start the app from the menu"),
            "{answer}"
        );
        assert!(said(&answer).ends_with(NOT_LISTED), "{answer}");
        assert!(!answer.to_string().contains("hello"));

        let home = Home::box_with(&format!("{SAVES}; exit 1"));
        home.next(1, "hello");
        assert_eq!(add(&home.app(), "hello").await, (200, json!({"id": "R1"})));

        let unread = Home::box_with("exit 0"); // it never reads its input
        assert_eq!(add(&unread.app(), &"😀".repeat(8_000)).await.0, 502);
    }

    #[tokio::test]
    async fn a_run_that_is_stopped_at_the_limit_is_a_success_only_when_the_file_is_there() {
        let limit = Duration::from_secs(2);
        let home = Home::box_with("cat > \"$HOME/stdin\"; sleep 30");
        let (status, answer) = add(&home.app_with(limit), "hello").await;
        assert_eq!(status, 504);
        assert_eq!(said(&answer), format!("{TOO_SLOW}. {NOT_LISTED}"));

        let home = Home::box_with(&format!("{SAVES}; sleep 30"));
        home.next(1, "hello");
        assert_eq!(
            add(&home.app_with(limit), "hello").await,
            (200, json!({"id": "R1"}))
        );
    }

    #[tokio::test]
    async fn only_a_higher_id_with_the_same_text_is_this_request() {
        // the same text was sent before, and the new run writes nothing
        let home = Home::box_with("exit 0");
        home.put_request(4, "again");
        assert_eq!(add(&home.app(), "again").await.0, 502);
        // sent twice on purpose: the new id; a broken file before the run does not matter
        let home = Home::box_with(SAVES);
        home.put_request(4, "again");
        fs::write(home.0.join(".easy-brain/requests/R5.json"), "{").unwrap();
        home.next(6, "again");
        assert_eq!(add(&home.app(), "again").await, (200, json!({"id": "R6"})));
        // another program added another text at the same moment
        let home = Home::box_with(SAVES);
        home.next(1, "other");
        assert_eq!(add(&home.app(), "mine").await.0, 502);
        // easy-brain removes hidden characters and the white space at the end
        let home = Home::box_with(SAVES);
        home.next(1, "a b\nc");
        assert_eq!(
            add(&home.app(), "a\u{200b} b\r\nc \n\n").await,
            (200, json!({"id": "R1"}))
        );
        // a text that looks like a secret is sent as typed and found, and only its display is hidden
        let home = Home::box_with(SAVES);
        home.next(1, "use sk-abc123");
        let app = home.app();
        assert_eq!(add(&app, "use sk-abc123").await, (200, json!({"id": "R1"})));
        assert_eq!(home.stdin(), "use sk-abc123");
        assert_eq!(
            read(&app).await["requests"]["list"][0]["text"],
            json!({"hidden": true})
        );
    }

    #[tokio::test]
    async fn when_the_list_cannot_be_read_after_the_run_the_error_says_it_is_not_known() {
        for tail in [
            "rm -r \"$HOME/.easy-brain/requests\"",
            "printf '{' > \"$HOME/.easy-brain/requests/R1.json\"",
        ] {
            let home = Home::box_with(tail);
            let (status, answer) = add(&home.app(), "hello").await;
            assert_eq!((status, said(&answer)), (502, NOT_KNOWN), "{tail}");
        }
    }

    #[tokio::test]
    async fn a_refused_request_never_runs_the_program() {
        let home = Home::box_with(SAVES);
        home.next(1, "hello");
        let app = home.app();
        let host = format!("127.0.0.1:{PORT}");
        let fine = r#"{"text":"hello","confirmed":true}"#;
        for (label, refused) in [
            ("no token", request("POST", ADD).header("host", &host)),
            (
                "wrong host",
                request("POST", ADD)
                    .header("host", "localhost:1")
                    .header("x-dashboard-token", TOKEN),
            ),
            (
                "foreign origin",
                good("POST", ADD).header("origin", "http://evil.invalid"),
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
            r#"{"confirmed":true}"#,
            r#"{"text":null,"confirmed":true}"#,
            r#"{"text":["hello"],"confirmed":true}"#,
            r#"{"text":"","confirmed":true}"#,
            r#"{"text":" \n\t ","confirmed":true}"#,
            r#"{"text":"\u200b \u0007","confirmed":true}"#,
            r#"{"text":"hello","confirmed":true,"args":["list"]}"#,
            r#"{"text":"hello","confirmed":true,"program":"/bin/sh"}"#,
            "{",
            "",
        ] {
            let (status, answer) = send(&app, good("POST", ADD), body).await;
            assert_eq!(status, 400, "{answer}");
        }
        assert_eq!(send(&app, good("GET", ADD), "").await.0, 405);
        assert_eq!(home.log(), Vec::<String>::new(), "the fake never ran");
        let longest = "😀".repeat(8_000);
        home.next(1, &longest);
        assert_eq!(add(&app, &longest).await, (200, json!({"id": "R1"})));
    }

    #[tokio::test]
    async fn an_easy_brain_without_requests_and_no_program_are_refused_without_a_run() {
        let old = Home::new(SAVES);
        let (status, answer) = add(&old.app(), "hello").await;
        assert_eq!(status, 503);
        assert!(said(&answer).contains("update easy-brain"), "{answer}");
        assert!(said(&answer).ends_with(NOT_LISTED), "{answer}");
        std::os::unix::fs::symlink(&old.0, old.0.join(".easy-brain/requests")).unwrap();
        let (status, answer) = add(&old.app(), "hello").await;
        assert_eq!(status, 503);
        assert!(!said(&answer).contains("update"), "{answer}");
        assert_eq!(old.log(), Vec::<String>::new(), "the fake never ran");

        let none = Home::bare();
        fs::create_dir(none.0.join(".easy-brain/requests")).unwrap();
        let (status, answer) = add(&none.app(), "hello").await;
        assert_eq!(status, 503);
        assert_eq!(said(&answer), format!("{NOT_FOUND}. {NOT_LISTED}"));
    }

    #[tokio::test]
    async fn a_request_during_a_switch_is_a_409_and_runs_nothing() {
        let home = Home::box_with(&format!(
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
        let (status, answer) = add(&app, "hello").await;
        assert_eq!(
            (status, said(&answer)),
            (409, format!("{BUSY}. {NOT_LISTED}").as_str())
        );
        fs::write(home.0.join("go"), "").unwrap();
        assert_eq!(first.await.unwrap(), (200, json!({"state": "off"})));
        assert_eq!(home.log().len(), 3, "the refused call ran nothing");
    }

    #[tokio::test]
    async fn the_output_of_request_add_is_in_no_answer() {
        for tail in [SAVES, "exit 1"] {
            let home = Home::box_with(&format!("echo OUTMARK; echo ERRMARK >&2\n{tail}"));
            home.next(1, "hello");
            let app = home.app();
            let (_, answer) = add(&app, "hello").await;
            assert!(!format!("{answer}{}", read(&app).await).contains("MARK"));
            assert_eq!(home.log().len(), 5, "it did run");
        }
    }

    // ---- T149: the approval box (FR-149) ----

    const ANSWER: &str = "/api/brain/answer";
    /// The fake saves its standard input (if any) and then copies the file this test prepared, as easy-brain would write it.
    const ANSWERS: &str =
        r#"cat > "$HOME/stdin"; cp "$HOME/next.json" "$HOME/.easy-brain/questions/Q7.json""#;

    /// Q7, open, with these fields changed and the hash of its content.
    fn a_question(changes: &[(&str, Value)]) -> Value {
        let mut data = json!({"v": 1, "id": "Q7", "repo": "kit", "ticket": "T1", "window": "kit/T1", "question": "Merge T1?",
            "options": ["Merge it", "Wait"], "recommended": 1, "owner_only": false, "prompt": null, "command": null, "hash": "",
            "since": "2026-12-04T05:00:00Z", "state": "open", "option": null, "answer": null, "answered_at": null, "closed_at": null});
        for (key, value) in changes {
            data[*key] = value.clone();
        }
        let content = [
            "repo",
            "ticket",
            "question",
            "options",
            "recommended",
            "owner_only",
            "prompt",
            "command",
        ];
        let content: Vec<&Value> = content.iter().map(|key| &data[*key]).collect();
        let hash = json!(content)
            .to_string()
            .bytes()
            .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
            });
        data["hash"] = json!(format!("{hash:016x}"));
        data
    }

    fn answered(key: &str, value: Value) -> Value {
        let at = json!("2026-12-04T05:01:00Z");
        a_question(&[
            ("state", json!("answered")),
            (key, value),
            ("answered_at", at),
        ])
    }

    impl Home {
        /// A home with this one question, whose fake runs `tail`.
        fn asks(question: &Value, tail: &str) -> Home {
            let home = Home::new(tail);
            fs::create_dir(home.0.join(".easy-brain/questions")).unwrap();
            home.put_question(question);
            home
        }

        fn put_question(&self, question: &Value) {
            let file = self.0.join(".easy-brain/questions/Q7.json");
            fs::write(file, question.to_string()).unwrap();
        }

        /// What the fake writes next.
        fn writes(&self, question: &Value) {
            fs::write(self.0.join("next.json"), question.to_string()).unwrap();
        }
    }

    /// The call of the page for `question` with this answer: `("option", n)` or `("text", words)`.
    async fn reply(app: &Router, question: &Value, (key, value): (&str, Value)) -> (u16, Value) {
        let body = json!({"id": "Q7", "hash": question["hash"], key: value, "confirmed": true});
        send(app, good("POST", ANSWER), &body.to_string()).await
    }

    #[tokio::test]
    async fn an_option_runs_answer_with_the_id_the_hash_and_its_number() {
        let question = a_question(&[]);
        let home = Home::asks(&question, ANSWERS);
        home.writes(&answered("option", json!(2)));
        let app = home.app();
        assert_eq!(
            reply(&app, &question, ("option", json!(2))).await,
            (200, json!({"id": "Q7"}))
        );
        let path = home.0.join("pathdir").join(PROGRAM).display().to_string();
        let hash = question["hash"].as_str().unwrap();
        assert_eq!(
            home.log(),
            [&path, "6", "answer", "Q7", "--hash", hash, "--option", "2"]
        );
        assert_eq!(home.stdin(), "");
        let card = &read(&app).await["questions"]["list"][0];
        assert_eq!(
            (&card["state"], &card["answer"]),
            (&json!("answered"), &json!("Wait"))
        );
    }

    #[tokio::test]
    async fn a_free_text_goes_in_on_standard_input_only() {
        let question = a_question(&[("options", json!([])), ("recommended", json!(null))]);
        for text in [
            "Neither.\nFirst \"ask\" 'T2'; $(id) `id` \\ $HOME",
            "--option 1",
            "- é 😀",
            "use sk-abc123",
        ] {
            let home = Home::asks(&question, ANSWERS);
            let mut saved = question.clone();
            (saved["state"], saved["answer"]) = (json!("answered"), json!(text));
            home.writes(&saved);
            assert_eq!(
                reply(&home.app(), &question, ("text", json!(text))).await,
                (200, json!({"id": "Q7"}))
            );
            let path = home.0.join("pathdir").join(PROGRAM).display().to_string();
            let hash = question["hash"].as_str().unwrap();
            assert_eq!(
                home.log(),
                [&path, "5", "answer", "Q7", "--hash", hash, "-"]
            );
            assert_eq!(home.stdin(), text);
        }
        // easy-brain removes hidden characters and the white space at the end
        let home = Home::asks(&question, ANSWERS);
        let mut saved = question.clone();
        (saved["state"], saved["answer"]) = (json!("closed"), json!("a b\nc"));
        home.writes(&saved);
        let typed = json!("a\u{200b} b\r\nc \n\n");
        assert_eq!(
            reply(&home.app(), &question, ("text", typed)).await.0,
            200,
            "also when the brain closed it at once"
        );
    }

    #[tokio::test]
    async fn the_file_decides_about_an_answer_and_not_the_exit_code() {
        let question = a_question(&[]);
        let merge = || ("option", json!(1));
        let nothing = Home::asks(&question, "exit 0");
        let (status, said_no) = reply(&nothing.app(), &question, merge()).await;
        assert_eq!(status, 502);
        assert_eq!(said(&said_no), format!("{REFUSED}. {NOT_SAVED}"));

        let home = Home::asks(&question, &format!("{ANSWERS}; exit 1"));
        home.writes(&answered("option", json!(1)));
        assert_eq!(reply(&home.app(), &question, merge()).await.0, 200);

        // the owner answered in the chat at the same moment
        for other in [
            answered("option", json!(2)),
            answered("answer", json!("1")),
            a_question(&[("state", json!("closed"))]),
            a_question(&[
                ("question", json!("Delete T1?")),
                ("state", json!("answered")),
                ("option", json!(1)),
            ]),
        ] {
            let home = Home::asks(&question, ANSWERS);
            home.writes(&other);
            let (status, answer) = reply(&home.app(), &question, merge()).await;
            assert_eq!((status, said(&answer)), (409, OTHER_SAVED), "{other}");
        }
        for tail in [
            "rm \"$HOME/.easy-brain/questions/Q7.json\"",
            "printf '{' > \"$HOME/.easy-brain/questions/Q7.json\"",
        ] {
            let home = Home::asks(&question, tail);
            let (status, answer) = reply(&home.app(), &question, merge()).await;
            assert_eq!((status, said(&answer)), (502, NOT_KNOWN_ANSWER), "{tail}");
        }
    }

    #[tokio::test]
    async fn an_answer_stopped_at_the_limit_is_a_success_only_when_it_is_saved() {
        let limit = Duration::from_secs(2);
        let question = a_question(&[]);
        let home = Home::asks(&question, "sleep 30");
        let (status, answer) = reply(&home.app_with(limit), &question, ("option", json!(1))).await;
        assert_eq!(status, 504);
        assert_eq!(said(&answer), format!("{TOO_SLOW}. {NOT_SAVED}"));
        assert_eq!(home.log().len(), 8, "it did run");

        let home = Home::asks(&question, &format!("{ANSWERS}; sleep 30"));
        home.writes(&answered("option", json!(1)));
        let got = reply(&home.app_with(limit), &question, ("option", json!(1))).await;
        assert_eq!(got, (200, json!({"id": "Q7"})));
    }

    #[tokio::test]
    async fn a_question_that_cannot_take_this_answer_is_a_409_and_nothing_runs() {
        let shown = a_question(&[]);
        let permission = |command: Value| {
            let options = json!(["Yes, run it this once", "No, do not run it"]);
            a_question(&[
                ("options", options),
                ("recommended", json!(null)),
                ("prompt", json!("k")),
                ("command", command),
            ])
        };
        let closed = a_question(&[
            ("state", json!("closed")),
            ("closed_at", json!("2026-12-04T05:01:00Z")),
        ]);
        let changed = a_question(&[("question", json!("Delete T1?"))]);
        let by_hand = a_question(&[("owner_only", json!(true))]);
        let secret = a_question(&[("question", json!("Use sk-abc123?"))]);
        let secret_name = a_question(&[("repo", json!("sk-abc123"))]);
        let (no_command, unseen) = (permission(json!(null)), permission(json!("ls\u{200b}")));
        let one = || ("option", json!(1));
        let words = || ("text", json!("hello"));
        for (label, now, seen, with, status, word) in [
            (
                "answered",
                &answered("option", json!(1)),
                &shown,
                one(),
                409,
                "already answered",
            ),
            ("closed", &closed, &shown, one(), 409, "closed"),
            ("another hash", &changed, &shown, one(), 409, "changed"),
            ("by hand", &by_hand, &by_hand, one(), 409, "by hand"),
            ("by hand, text", &by_hand, &by_hand, words(), 409, "by hand"),
            ("secret", &secret, &secret, one(), 409, "in the brain chat"),
            (
                "secret, text",
                &secret,
                &secret,
                words(),
                409,
                "in the brain chat",
            ),
            (
                "secret name",
                &secret_name,
                &secret_name,
                one(),
                409,
                "in the brain chat",
            ),
            (
                "yes, no command",
                &no_command,
                &no_command,
                one(),
                409,
                "Yes",
            ),
            ("yes, not exact", &unseen, &unseen, one(), 409, "Yes"),
            (
                "option 0",
                &shown,
                &shown,
                ("option", json!(0)),
                400,
                "option",
            ),
            (
                "option 3 of 2",
                &shown,
                &shown,
                ("option", json!(3)),
                400,
                "option",
            ),
        ] {
            let home = Home::asks(now, ANSWERS);
            home.writes(&answered("option", json!(1)));
            let app = home.app();
            let (got, answer) = reply(&app, seen, with).await;
            assert_eq!(got, status, "{label}: {answer}");
            assert!(said(&answer).contains(word), "{label}: {answer}");
            assert!(!answer.to_string().contains("sk-"), "{label}");
            assert_eq!(
                home.log(),
                Vec::<String>::new(),
                "{label}: the fake never ran"
            );
        }
        // the other option and the owner's words are fine without the command
        for with in [("option", json!(2)), ("text", json!("later"))] {
            let home = Home::asks(&no_command, ANSWERS);
            let mut saved = no_command.clone();
            let key = if with.0 == "text" { "answer" } else { "option" };
            (saved["state"], saved[key]) = (json!("answered"), with.1.clone());
            home.writes(&saved);
            assert_eq!(reply(&home.app(), &no_command, with).await.0, 200);
        }

        let home = Home::asks(&shown, ANSWERS);
        fs::remove_file(home.0.join(".easy-brain/questions/Q7.json")).unwrap();
        let (status, answer) = reply(&home.app(), &shown, one()).await;
        assert_eq!((status, said(&answer)), (409, GONE), "unknown");
        fs::write(home.0.join(".easy-brain/questions/Q7.json"), "{").unwrap();
        let (status, answer) = reply(&home.app(), &shown, one()).await;
        assert_eq!((status, said(&answer)), (409, UNREAD), "broken");
        assert_eq!(home.log(), Vec::<String>::new());
    }

    #[tokio::test]
    async fn an_answer_that_is_not_the_confirmed_one_never_runs_the_program() {
        let question = a_question(&[]);
        let home = Home::asks(&question, ANSWERS);
        home.writes(&answered("option", json!(1)));
        let app = home.app();
        let fine = json!({"id": "Q7", "hash": question["hash"], "option": 1, "confirmed": true});
        let host = format!("127.0.0.1:{PORT}");
        for (label, refused) in [
            ("no token", request("POST", ANSWER).header("host", &host)),
            (
                "wrong host",
                request("POST", ANSWER)
                    .header("host", "localhost:1")
                    .header("x-dashboard-token", TOKEN),
            ),
            (
                "foreign origin",
                good("POST", ANSWER).header("origin", "http://evil.invalid"),
            ),
        ] {
            let status = send(&app, refused, &fine.to_string()).await.0;
            assert_eq!(status, 403, "{label}");
        }
        let long = json!("😀".repeat(8_001));
        for (key, value) in [
            ("confirmed", json!(false)),
            ("confirmed", json!("true")),
            ("confirmed", json!(null)),
            ("id", json!("Q1 --x")),
            ("id", json!("../R1")),
            ("id", json!("Q07")),
            ("id", json!("Q+7")),
            ("id", json!("Q0")),
            ("id", json!("R7")),
            ("id", json!("-Q7")),
            ("id", json!("Q7\n")),
            ("id", json!(7)),
            ("hash", json!("--option")),
            ("hash", json!("")),
            ("hash", json!("221D663B33BE9E86")),
            ("hash", json!("221d663b33be9e8")),
            ("hash", json!("221d663b33be9e86 ")),
            ("hash", json!(null)),
            ("option", json!("1")),
            ("option", json!(1.5)),
            ("option", json!(-1)),
            ("option", json!(null)),
            ("text", json!("also a text")),
            ("text", json!(null)),
            ("program", json!("/bin/sh")),
        ] {
            let mut body = fine.clone();
            body[key] = value.clone();
            let (status, answer) = send(&app, good("POST", ANSWER), &body.to_string()).await;
            assert_eq!(status, 400, "{key} {value}");
            assert!(answer["error"].is_string());
        }
        for text in [json!(""), json!(" \n\u{200b}"), json!(["x"]), long] {
            assert_eq!(reply(&app, &question, ("text", text)).await.0, 400);
        }
        for key in ["id", "hash", "option", "confirmed"] {
            let mut body = fine.clone();
            body.as_object_mut().unwrap().remove(key);
            let status = send(&app, good("POST", ANSWER), &body.to_string()).await.0;
            assert_eq!(status, 400, "no {key}");
        }
        assert_eq!(send(&app, good("GET", ANSWER), "").await.0, 405);
        assert_eq!(home.log(), Vec::<String>::new(), "the fake never ran");
        let got = send(&app, good("POST", ANSWER), &fine.to_string()).await;
        assert_eq!(got.0, 200, "the one all these differ from");
    }

    #[tokio::test]
    async fn no_program_and_a_run_that_is_going_save_no_answer() {
        let question = a_question(&[]);
        let none = Home::bare();
        fs::create_dir(none.0.join(".easy-brain/questions")).unwrap();
        none.put_question(&question);
        let (status, answer) = reply(&none.app(), &question, ("option", json!(1))).await;
        assert_eq!(status, 503);
        assert_eq!(said(&answer), format!("{NOT_FOUND}. {NOT_SAVED}"));

        let home = Home::asks(
            &question,
            &format!(
                "n=0; while [ ! -e \"$HOME/go\" ] && [ $n -lt 150 ]; do n=$((n+1)); sleep 0.05; done\n{WRITES}"
            ),
        );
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
        let (status, answer) = reply(&app, &question, ("option", json!(1))).await;
        assert_eq!(status, 409);
        assert_eq!(said(&answer), format!("{BUSY}. {NOT_SAVED}"));
        fs::write(home.0.join("go"), "").unwrap();
        assert_eq!(first.await.unwrap().0, 200);
        assert_eq!(home.log().len(), 3, "the refused call ran nothing");
    }

    #[tokio::test]
    async fn the_output_of_answer_is_in_no_answer() {
        let question = a_question(&[]);
        for tail in [ANSWERS, "exit 1"] {
            let home = Home::asks(
                &question,
                &format!("echo OUTMARK; echo ERRMARK >&2\n{tail}"),
            );
            home.writes(&answered("option", json!(1)));
            let app = home.app();
            let (_, answer) = reply(&app, &question, ("option", json!(1))).await;
            assert!(!format!("{answer}{}", read(&app).await).contains("MARK"));
            assert_eq!(home.log().len(), 8, "it did run");
        }
    }
}
