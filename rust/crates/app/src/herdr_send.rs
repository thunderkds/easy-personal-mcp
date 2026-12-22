//! T198 (FR-168, DDR-0015): the owner's text goes into the herdr pane a Claude session runs in, so a slash command or a
//! skill runs as if it was typed there. Only the page's Send calls this; nothing here runs by itself.
//!
//! - **The pane**: from the session's process, never from a folder name. Its environment names the pane and the socket of
//!   the herdr it was started in; `pane.process_info` must then list the pid in the foreground. A pane that was moved has a
//!   new id: the answer names it, and when herdr does not know the old id the panes it calls agents are asked the same.
//! - **The call**: herdr's local socket, one JSON line each way. Not the CLI: the text would be in an argument list. The
//!   socket is the owner's own and so is the process behind it. `agent.prompt` types the text and Enter, and refuses while
//!   the agent asks something, so no dialog is answered by accident.
//! - **The screen**: herdr does not know every menu of Claude Code as a question (`/model`, `/config`: seen with herdr 0.9.5),
//!   and a text typed over a draft would join it. So the pane is read first ([`prompt`]): only an empty prompt takes a text.
//!   What was read is looked at and dropped.
//! - **The text** is held for the request only: no log line, no file, no error text with it (NFR-002).

use crate::answer_bridge::{check_reply_text, key_body, only, own_uid, peer_uid};
use crate::api::{self, Api};
use crate::session_procs::{ProcInfo, checked};
use crate::writes::fail;
use axum::extract::{Path as RoutePath, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use serde_json::{Value, json};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

/// How long herdr may take to say what runs in a pane.
const ASK: Duration = Duration::from_millis(500);
/// How long it may take to type a text.
const TYPE: Duration = Duration::from_secs(10);
/// The longest answer that is read.
const ANSWER_MAX: u64 = 4 * 1024 * 1024;
/// The longest environment that is read.
const ENV_MAX: u64 = 1024 * 1024;
/// At most this many agent panes are asked for a moved session.
const PANES_MAX: usize = 64;

const NOT_HERE: &str = "that session is not in front in a herdr pane now, so nothing was sent";
const BLOCKED: &str = "Claude asks something in that pane: answer it first. Nothing was sent";
const MENU: &str =
    "a menu or a question is open in that terminal: close it there first. Nothing was sent";
const DRAFT: &str = "there is unsent text in that terminal's prompt: send or clear it there first. Nothing was sent";
const REFUSED: &str = "herdr did not take the text. Nothing was sent";
const UNKNOWN: &str =
    "it is not known whether the text arrived: look at the conversation before you send it again";

/// Why a call to herdr gave nothing.
#[derive(Debug, PartialEq, Eq)]
enum CallFail {
    /// Nothing left this process.
    NotSent,
    /// The request left, no answer that can be read came back.
    NoAnswer,
    /// herdr's own error code.
    Refused(String),
}

/// One request on the socket at `path`: the `result` of its answer.
fn call(path: &Path, method: &str, params: &Value, wait: Duration) -> Result<Value, CallFail> {
    let own = own_uid();
    let meta = fs::symlink_metadata(path).map_err(|_| CallFail::NotSent)?;
    if !meta.file_type().is_socket() || meta.uid() != own {
        return Err(CallFail::NotSent);
    }
    let mut stream = UnixStream::connect(path).map_err(|_| CallFail::NotSent)?;
    if peer_uid(&stream) != Some(own)
        || stream.set_read_timeout(Some(wait)).is_err()
        || stream.set_write_timeout(Some(wait)).is_err()
    {
        return Err(CallFail::NotSent);
    }
    let line = format!(
        "{}\n",
        json!({"id": "easy-personal", "method": method, "params": params})
    );
    // a write that fails half way may have reached herdr
    stream
        .write_all(line.as_bytes())
        .map_err(|_| CallFail::NoAnswer)?;
    let mut answer = Vec::new();
    BufReader::new(stream.take(ANSWER_MAX))
        .read_until(b'\n', &mut answer)
        .map_err(|_| CallFail::NoAnswer)?;
    let mut answer: Value = serde_json::from_slice(&answer).map_err(|_| CallFail::NoAnswer)?;
    if let Some(code) = answer["error"]["code"].as_str() {
        return Err(CallFail::Refused(code.to_string()));
    }
    match answer["result"].take() {
        Value::Null => Err(CallFail::NoAnswer),
        result => Ok(result),
    }
}

/// The pane id and the socket an environment block names (`/proc/<pid>/environ`).
fn place(environ: &[u8]) -> Option<(String, PathBuf)> {
    let get = |key: &[u8]| {
        environ
            .split(|b| *b == 0)
            .find_map(|entry| entry.strip_prefix(key)?.strip_prefix(b"="))
            .and_then(|v| std::str::from_utf8(v).ok())
    };
    let pane = get(b"HERDR_PANE_ID").filter(|p| !p.is_empty() && p.len() <= 64)?;
    let socket = Path::new(get(b"HERDR_SOCKET_PATH")?);
    socket
        .is_absolute()
        .then(|| (pane.to_string(), socket.to_path_buf()))
}

fn place_of(pid: i32) -> Option<(String, PathBuf)> {
    if pid <= 1 || std::env::var_os("EASY_PERSONAL_HERDR").is_some_and(|v| v == "off") {
        return None;
    }
    let mut raw = Vec::new();
    fs::File::open(format!("/proc/{pid}/environ"))
        .ok()?
        .take(ENV_MAX)
        .read_to_end(&mut raw)
        .ok()?;
    let found = place(&raw)?;
    // a test never asks the owner's herdr, also when the tests run in one of its panes
    if cfg!(test) && !found.1.starts_with(std::env::temp_dir()) {
        return None;
    }
    Some(found)
}

/// The id `pane` has now, when `pid` is in its foreground. herdr also answers for the id from before a move, but types only
/// into the one it has now.
fn holds(socket: &Path, pane: &str, pid: i32) -> Option<String> {
    let answer = call(socket, "pane.process_info", &json!({"pane_id": pane}), ASK).ok()?;
    let info = &answer["process_info"];
    let mut front = info["foreground_processes"].as_array()?.iter();
    front.any(|p| p["pid"] == pid).then_some(())?;
    Some(info["pane_id"].as_str()?.to_string())
}

#[derive(Debug, PartialEq, Eq)]
enum Prompt {
    /// In view, empty or with Claude Code's own dim hint.
    Open,
    /// In view with a text the owner has not sent.
    Draft,
    /// Not in view: a menu, a question, another screen.
    Hidden,
}

/// Claude Code's prompt on a screen with its ANSI styles: from the line that starts with `❯` right under a line of `─` to
/// the next line of `─`; a draft can have more lines, the first one empty. The marker of a menu is indented, and that of a
/// sent message has no such line above it.
fn prompt(screen: &str) -> Prompt {
    let mut above_is_rule = false;
    let mut found = Prompt::Hidden;
    let mut typed: Option<bool> = None; // inside the box: does it hold a text?
    for line in screen.lines() {
        let (all, strong) = plain(line);
        let rule = all.starts_with("──────────");
        if above_is_rule && all.starts_with('❯') {
            typed = Some(!strong.replacen('❯', "", 1).trim().is_empty());
        } else if rule {
            match typed.take() {
                Some(true) => found = Prompt::Draft,
                Some(false) => found = Prompt::Open,
                None => {}
            }
        } else if let Some(typed) = &mut typed {
            *typed |= !strong.trim().is_empty();
        }
        above_is_rule = rule;
    }
    found
}

/// A line without its escape sequences, and the part of it that is not dim (SGR 2).
fn plain(line: &str) -> (String, String) {
    let (mut all, mut strong, mut dim) = (String::new(), String::new(), false);
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            all.push(c);
            if !dim {
                strong.push(c);
            }
            continue;
        }
        if chars.next() != Some('[') {
            continue;
        }
        let mut params = String::new();
        let end = loop {
            match chars.next() {
                Some(c) if ('@'..='~').contains(&c) => break Some(c),
                Some(c) => params.push(c),
                None => break None,
            }
        };
        if end != Some('m') {
            continue;
        }
        let mut codes = params.split(';');
        while let Some(code) = codes.next() {
            match code {
                "" | "0" | "22" => dim = false,
                "2" => dim = true,
                // a color: `38;2;r;g;b` or `38;5;n`; its numbers are no styles
                "38" | "48" | "58" => {
                    let skip = if codes.next() == Some("2") { 3 } else { 1 };
                    for _ in 0..skip {
                        codes.next();
                    }
                }
                _ => {}
            }
        }
    }
    (all, strong)
}

/// The socket and the pane the process is in front of now.
fn find(pid: i32) -> Option<(PathBuf, String)> {
    let (pane, socket) = place_of(pid)?;
    if let Some(now) = holds(&socket, &pane, pid) {
        return Some((socket, now));
    }
    let agents = call(&socket, "agent.list", &json!({}), ASK).ok()?;
    let moved = agents["agents"]
        .as_array()?
        .iter()
        .filter_map(|a| a["pane_id"].as_str())
        .filter(|id| *id != pane)
        .take(PANES_MAX)
        .find_map(|id| holds(&socket, id, pid))?;
    Some((socket, moved))
}

/// Does this process take text through herdr now?
pub(crate) fn in_herdr(pid: i32) -> bool {
    find(pid).is_some()
}

/// Types `text` and Enter into the session's own prompt. `ready` runs when the prompt can take it, right before. One text at
/// a time: two pages must not both find the prompt empty.
fn send(
    info: &ProcInfo,
    text: &str,
    ready: impl FnOnce(),
) -> Result<(), (StatusCode, &'static str)> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let _held = checked(info).map_err(|why| (StatusCode::CONFLICT, why))?;
    let (socket, pane) = find(info.pid).ok_or((StatusCode::CONFLICT, NOT_HERE))?;
    let look = json!({"pane_id": pane, "source": "visible", "format": "ansi", "strip_ansi": false});
    let screen =
        call(&socket, "pane.read", &look, ASK).map_err(|_| (StatusCode::CONFLICT, REFUSED))?;
    match prompt(screen["read"]["text"].as_str().unwrap_or("")) {
        Prompt::Open => {}
        Prompt::Draft => return Err((StatusCode::CONFLICT, DRAFT)),
        Prompt::Hidden => return Err((StatusCode::CONFLICT, MENU)),
    }
    ready();
    let params = json!({"target": pane, "text": text});
    match call(&socket, "agent.prompt", &params, TYPE) {
        Ok(_) => Ok(()),
        Err(CallFail::Refused(code)) if code == "agent_blocked" => {
            Err((StatusCode::CONFLICT, BLOCKED))
        }
        Err(CallFail::Refused(_) | CallFail::NotSent) => Err((StatusCode::CONFLICT, REFUSED)),
        Err(CallFail::NoAnswer) => Err((StatusCode::BAD_GATEWAY, UNKNOWN)),
    }
}

/// `POST /api/live/sessions/{id}/send` `{text, confirmed: true}`: the text goes into the prompt of a session in a herdr
/// pane. 200 `{ok: true}`; 400 a bad body or text; 404 no process file for that session; 409 an app session, one that is
/// not in front in a herdr pane, or one that asks something; 502 it is not known whether it arrived.
pub(crate) async fn send_route(
    State(api): State<Api>,
    RoutePath(id): RoutePath<String>,
    req: Request,
) -> Response {
    let (text, body) = match key_body(req, "text").await {
        Ok(parts) => parts,
        Err(answer) => return answer,
    };
    if let Err(answer) = only(&body, &["text", "confirmed"]) {
        return answer;
    }
    if let Err(why) = check_reply_text(&text) {
        return fail(StatusCode::BAD_REQUEST, why);
    }
    // an escape could end the paste and press keys
    if text
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return fail(
            StatusCode::BAD_REQUEST,
            "text must not hold control characters",
        );
    }
    if id.is_empty() || id.len() > 200 {
        return fail(StatusCode::BAD_REQUEST, "session id is not valid");
    }
    let done = tokio::task::spawn_blocking(move || {
        let found = api.answers.proc_of(&id);
        if api.answers.is_app_session(&id) || found.as_ref().is_some_and(ProcInfo::is_sdk) {
            return Err((
                StatusCode::CONFLICT,
                "that is an app session: write to it in its own panel",
            ));
        }
        let info = found.ok_or((
            StatusCode::NOT_FOUND,
            "no running terminal session has that id",
        ))?;
        send(&info, &text, || api.answers.release_session(&id))
    })
    .await
    .unwrap_or(Err((StatusCode::INTERNAL_SERVER_ERROR, api::INTERNAL)));
    match done {
        Ok(()) => api::respond(StatusCode::OK, &json!({"ok": true})),
        Err((status, why)) => fail(status, why),
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;
    use std::process::{Child, Command, Stdio};
    use std::sync::Arc;

    /// A folder, a fake herdr on a socket in it, and the requests it got.
    struct Fake {
        dir: PathBuf,
        got: Arc<Mutex<Vec<Value>>>,
        /// pane id -> foreground pid
        panes: Arc<Mutex<Vec<(String, u32)>>>,
        /// The id from before a move -> the id now. As herdr 0.9.5: a question about the old id is answered with the new
        /// one, a text for the old id is refused.
        moved: Arc<Mutex<Vec<(String, String)>>>,
        screen: Arc<Mutex<String>>,
        /// The answer to `agent.prompt`; `None` closes without one.
        prompt: Arc<Mutex<Option<Value>>>,
    }

    impl Fake {
        fn new(tag: &str) -> Fake {
            let dir = std::env::temp_dir().join(format!("ep-herdr-{tag}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            let fake = Fake {
                dir,
                got: Arc::default(),
                panes: Arc::default(),
                moved: Arc::default(),
                screen: Arc::new(Mutex::new(EMPTY.to_string())),
                prompt: Arc::new(Mutex::new(Some(
                    json!({"result": {"type": "agent_prompted"}}),
                ))),
            };
            let listener = UnixListener::bind(fake.socket()).unwrap();
            let (got, panes, moved, screen, prompt) = (
                Arc::clone(&fake.got),
                Arc::clone(&fake.panes),
                Arc::clone(&fake.moved),
                Arc::clone(&fake.screen),
                Arc::clone(&fake.prompt),
            );
            std::thread::spawn(move || {
                for stream in listener.incoming() {
                    let Ok(mut stream) = stream else { return };
                    let mut line = String::new();
                    if BufReader::new(&stream).read_line(&mut line).is_err() {
                        continue;
                    }
                    let Ok(asked) = serde_json::from_str::<Value>(&line) else {
                        continue;
                    };
                    let old = |id: &Value| {
                        let all = moved.lock().unwrap();
                        all.iter().find(|m| *id == m.0).map(|m| m.1.clone())
                    };
                    let answer = match asked["method"].as_str().unwrap() {
                        "pane.process_info" => {
                            let all = panes.lock().unwrap();
                            let id = &asked["params"]["pane_id"];
                            let id = old(id).map_or_else(|| id.clone(), Value::from);
                            let found = all.iter().find(|p| id == p.0);
                            Some(match found {
                                Some((now, pid)) => json!({"result": {"process_info": {
                                    "pane_id": now, "foreground_processes": [{"pid": pid, "name": "claude"}]}}}),
                                None => json!({"error": {"code": "pane_not_found"}}),
                            })
                        }
                        "agent.list" => {
                            let all = panes.lock().unwrap();
                            let ids: Vec<Value> =
                                all.iter().map(|p| json!({"pane_id": p.0})).collect();
                            Some(json!({"result": {"agents": ids}}))
                        }
                        "pane.read" => {
                            Some(json!({"result": {"read": {"text": *screen.lock().unwrap()}}}))
                        }
                        _ if old(&asked["params"]["target"]).is_some() => {
                            Some(json!({"error": {"code": "agent_not_found"}}))
                        }
                        _ => prompt.lock().unwrap().clone(),
                    };
                    got.lock().unwrap().push(asked);
                    if let Some(answer) = answer {
                        let _ = stream.write_all(format!("{answer}\n").as_bytes());
                    }
                }
            });
            fake
        }
        fn socket(&self) -> PathBuf {
            self.dir.join("herdr.sock")
        }
        /// A process named `claude` whose environment names `pane` of this herdr.
        fn claude(&self, pane: &str) -> Child {
            let bin = self.dir.join("claude");
            if !bin.exists() {
                fs::copy("/bin/sh", &bin).unwrap();
            }
            for _ in 0..100 {
                match Command::new(&bin)
                    .args(["-c", "read line"])
                    .env("HERDR_PANE_ID", pane)
                    .env("HERDR_SOCKET_PATH", self.socket())
                    .stdin(Stdio::piped())
                    .stdout(Stdio::null())
                    .spawn()
                {
                    Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    child => {
                        let mut child = child.unwrap();
                        // right after the start the environment of the new program may not be there yet
                        for _ in 0..500 {
                            let raw = fs::read(format!("/proc/{}/environ", child.id()));
                            if raw.is_ok_and(|raw| place(&raw).is_some()) {
                                return child;
                            }
                            std::thread::sleep(Duration::from_millis(2));
                        }
                        let _ = child.kill();
                        let _ = child.wait();
                        panic!("no environment");
                    }
                }
            }
            panic!("claude stayed busy");
        }
        fn put(&self, pane: &str, pid: u32) {
            self.panes.lock().unwrap().push((pane.to_string(), pid));
        }
        fn prompts(&self) -> Vec<Value> {
            let got = self.got.lock().unwrap();
            let typed = got.iter().filter(|r| r["method"] == "agent.prompt");
            typed.map(|r| r["params"].clone()).collect()
        }
    }
    impl Drop for Fake {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    fn end(mut child: Child) {
        child.kill().unwrap();
        child.wait().unwrap();
    }

    use crate::session_procs::tests::info_of;

    // Screens of Claude Code 2.1.354 as herdr 0.9.5 gives them (recorded 2026-12-22, shortened).
    const RULE: &str = "\x1b[0m\x1b[38;2;136;136;136m──────────────────────────\x1b[0m";
    const EMPTY: &str =
        "● Done\n──────────────────────────\n❯\n──────────────────────────\n  status";

    /// The prompt takes a text only when it is in view and empty; a hint of Claude Code is not a draft.
    #[test]
    fn only_an_empty_prompt_in_view_is_open() {
        let at = |line: &str| prompt(&format!("❯ old message\n{RULE}\n{line}\n{RULE}\n  status"));
        assert_eq!(prompt(EMPTY), Prompt::Open);
        for open in [
            "❯\u{a0}",
            "❯\u{a0}\x1b[0m\x1b[2mTry \"edit <filepath> to…\"\x1b[0m",
            "\x1b[0m\x1b[38;2;168;168;168m❯\u{a0}\x1b[0m\x1b[2mPress up to edit queued messages\x1b[0m",
        ] {
            assert_eq!(at(open), Prompt::Open, "{open:?}");
        }
        for draft in [
            "❯\u{a0}my draft",
            "❯\u{a0}\x1b[38;2;177;185;249m/wake\x1b[0m",
            "❯\u{a0}\x1b[2mdim\x1b[22m not",
        ] {
            assert_eq!(at(draft), Prompt::Draft, "{draft:?}");
        }
        assert_eq!(at("❯\u{a0}\n  the second line of a draft"), Prompt::Draft);
        assert_eq!(at("❯\u{a0}\n\n  the third"), Prompt::Draft);
        assert_eq!(at("❯\u{a0}\n"), Prompt::Open);
        for hidden in [
            "▔▔▔▔▔▔▔▔▔▔▔▔\n  Select model\n  ❯ 5.  Haiku 5.5 ✔\n",
            "──────────────\n Trust this folder?\n ❯ No, exit\n",
            "❯ a sent message\n● Claude\n",
            "──────────────\n❯ \n no end of the box\n",
            "",
        ] {
            assert_eq!(prompt(hidden), Prompt::Hidden, "{hidden:?}");
        }
    }

    /// A menu or a draft in the terminal: nothing is typed, and the owner is told what to do.
    #[test]
    fn nothing_is_typed_into_a_menu_or_onto_a_draft() {
        let fake = Fake::new("menu");
        let child = fake.claude("w1:p1");
        fake.put("w1:p1", child.id());
        for (screen, why) in [
            ("▔▔▔▔\n  Select model\n  ❯ 5.  Haiku".to_string(), MENU),
            (format!("{RULE}\n❯ half a tho\n{RULE}"), DRAFT),
        ] {
            *fake.screen.lock().unwrap() = screen;
            assert_eq!(
                send(&info_of(&child), "hi", || panic!("the hold must stay")),
                Err((StatusCode::CONFLICT, why))
            );
        }
        assert!(fake.prompts().is_empty());
        end(child);
    }

    /// AC 1, 6: the text goes as typed to the pane that holds the pid; the process counts as one in herdr.
    #[test]
    fn a_text_goes_to_the_pane_of_the_process_as_typed() {
        let fake = Fake::new("typed");
        let child = fake.claude("w1:p1");
        fake.put("w1:p1", child.id());
        let info = info_of(&child);
        assert!(in_herdr(info.pid));
        let mut ready = false;
        assert_eq!(send(&info, "/wake now\n\"x\"", || ready = true), Ok(()));
        assert!(ready, "a hold is handed back when the text goes");
        assert_eq!(
            fake.prompts(),
            [json!({"target": "w1:p1", "text": "/wake now\n\"x\""})]
        );
        end(child);
    }

    /// AC 3: a pane that holds another process gets nothing.
    #[test]
    fn a_pane_with_another_process_in_front_gets_nothing() {
        let fake = Fake::new("other");
        let child = fake.claude("w1:p1");
        fake.put("w1:p1", 1);
        let info = info_of(&child);
        assert!(!in_herdr(info.pid));
        assert_eq!(
            send(&info, "hi", || panic!("the hold must stay")),
            Err((StatusCode::CONFLICT, NOT_HERE))
        );
        assert!(fake.prompts().is_empty());
        end(child);
    }

    /// A moved pane has a new id; the process is found in it.
    #[test]
    fn a_moved_pane_is_found_by_the_process() {
        let fake = Fake::new("moved");
        let child = fake.claude("w1:p1");
        fake.put("w3:p8", 1);
        fake.put("w2:p9", child.id());
        assert_eq!(send(&info_of(&child), "hi", || ()), Ok(()));
        assert_eq!(fake.prompts()[0]["target"], "w2:p9");
        end(child);
    }

    /// herdr still answers for the id a pane had before a move, but types only into the id it has now.
    #[test]
    fn a_moved_pane_whose_old_id_still_answers_gets_the_text_by_its_new_id() {
        let fake = Fake::new("moved-alias");
        let child = fake.claude("w1:p1");
        fake.put("w2:p2", child.id());
        let ids = ("w1:p1".to_string(), "w2:p2".to_string());
        fake.moved.lock().unwrap().push(ids);
        assert_eq!(send(&info_of(&child), "hi", || ()), Ok(()));
        assert_eq!(fake.prompts()[0]["target"], "w2:p2");
        end(child);
    }

    /// AC 4, 6: herdr's refusal, any other error and a lost answer each say what is known; nothing is tried twice.
    #[test]
    fn a_refusal_and_a_lost_answer_are_told_apart_and_never_retried() {
        let fake = Fake::new("refused");
        let child = fake.claude("w1:p1");
        fake.put("w1:p1", child.id());
        let info = info_of(&child);
        for (answer, want) in [
            (
                Some(json!({"error": {"code": "agent_blocked", "message": "x"}})),
                (StatusCode::CONFLICT, BLOCKED),
            ),
            (
                Some(json!({"error": {"code": "agent_not_found"}})),
                (StatusCode::CONFLICT, REFUSED),
            ),
            (None, (StatusCode::BAD_GATEWAY, UNKNOWN)),
        ] {
            *fake.prompt.lock().unwrap() = answer;
            assert_eq!(send(&info, "hi", || ()), Err(want));
        }
        assert_eq!(fake.prompts().len(), 3);
        end(child);
    }

    /// A process file that names a reused pid (another start time) or a gone process sends nothing.
    #[test]
    fn a_process_that_is_not_the_session_gets_nothing() {
        let fake = Fake::new("reused");
        let child = fake.claude("w1:p1");
        fake.put("w1:p1", child.id());
        let mut info = info_of(&child);
        info.proc_start = "1".into();
        assert!(send(&info, "hi", || ()).is_err());
        let gone = info_of(&child);
        end(child);
        assert!(send(&gone, "hi", || ()).is_err());
        assert!(fake.prompts().is_empty());
    }

    /// The environment block: both names are needed, the socket path is absolute, and no other name is taken for them.
    #[test]
    fn the_environment_names_the_pane_and_the_socket() {
        assert_eq!(
            place(b"A=1\0HERDR_PANE_ID=w1:p2\0HERDR_SOCKET_PATH=/x/h.sock\0"),
            Some(("w1:p2".to_string(), PathBuf::from("/x/h.sock")))
        );
        for bad in [
            &b"HERDR_PANE_ID=w1:p2\0"[..],
            b"HERDR_PANE_ID=w1:p2\0HERDR_SOCKET_PATH=h.sock\0",
            b"HERDR_PANE_ID=\0HERDR_SOCKET_PATH=/x\0",
            b"XHERDR_PANE_ID=w1:p2\0HERDR_SOCKET_PATH=/x\0",
            b"",
        ] {
            assert_eq!(place(bad), None);
        }
    }

    /// A path that is no socket of the owner is not connected to.
    #[test]
    fn a_file_or_a_missing_path_is_not_a_socket() {
        let fake = Fake::new("nosock");
        let file = fake.dir.join("file");
        fs::write(&file, "x").unwrap();
        for path in [file, fake.dir.join("missing")] {
            assert_eq!(
                call(&path, "agent.list", &json!({}), ASK),
                Err(CallFail::NotSent)
            );
        }
    }
}
