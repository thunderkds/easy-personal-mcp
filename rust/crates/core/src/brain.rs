//! What the Brain page shows of easy-brain (T143, FR-142, FR-143, DDR-0012): four files of `~/.easy-brain/` and its folders
//! `requests/` (T148, FR-148) and `questions/` (T149, FR-149) in format `v` 1 (easy-brain `docs/format.md`), read anew for each call. **The eighth exception of NFR-002**: the answer is the only place
//! the report, window, branch and repo names, the text and answer of a request, and the texts of a question go, and a name that looks like a secret is only a mark there (T147, FR-147).
//! Nothing is written, no program runs here, and no other file there is opened.
//!
//! The folder and each file are opened without following a symlink and judged on the open handle (a real folder, a regular
//! file, owned by this user), so a file replaced during the read is read whole, old or new. Each file answers on its own:
//! `ok`, `missing`, `unsupported` (`v` is another version) or `unreadable` (the open rules, the size cap, not JSON, or a
//! field the format requires is missing or of another type). A field the page does not show is never looked at, so session
//! ids, folders, commits, a request's `taken_by` and a question's `window` cannot reach the answer. `loop.json` `last` (at most
//! 200 characters, a mark when it looks like a secret) and `every` are read since T184 (FR-161).
//!
//! [`takes_aim`] and [`window_state`] (T150, FR-150) read one window for a start or a stop, and [`chat_program`] the name of the
//! chat's program, which is only compared with the processes that run.
//!
//! T184 (FR-161, DDR-0014): [`next_rows`] turns what `easy-brain next` printed into typed rows, and [`said_lines`] the lines an
//! action printed into what the page shows; both under the same secret check. [`repo_names`] and [`has_window`] read the
//! files anew for the checks of an action.
//!
//! T186 (FR-161): [`setting`] turns what each settings command of easy-brain printed into one field of the Settings card, under
//! the same check.

use crate::board::read_capped;
use crate::live::{clean_block, hidden};
use crate::repo_diff::visible;
use crate::report_files::sys;
use crate::secret::looks_secret;
use jiff::Timestamp;
use serde_json::{Map, Value, json};
use std::fs::{File, Metadata};
use std::io::{ErrorKind, Read, Seek, SeekFrom};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

const FOLDER: &str = ".easy-brain";
const MAX_BYTES: u64 = 1024 * 1024;
/// `restarts.jsonl` only grows: its last bytes are read, whatever its size.
const TAIL_BYTES: u64 = 64 * 1024;
const MAX_LIST: usize = 100;
const MAX_RESTARTS: usize = 10;
const MAX_REPORT_CHARS: usize = 4_000;
/// A longer name is cut; easy-brain's names are folder names and git refs.
const MAX_NAME_CHARS: usize = 300;
/// `loop.json` `last` is at most this long (easy-brain `docs/format.md`).
const MAX_LAST_CHARS: usize = 200;
/// The lines an action printed, and their characters, that the page gets (FR-161).
const MAX_SAID_LINES: usize = 40;
const MAX_SAID_CHARS: usize = 8 * 1024;
/// easy-brain's own rule: two turns of `/loop 5m`.
const STOPPED_AFTER_S: i64 = 600;
/// The file can be written just after the caller took `now`; a time further ahead than this is a wrong clock.
const AHEAD_S: i64 = 60;

const REQUESTS: &str = "requests";
const MAX_REQUESTS: usize = 20;
/// easy-brain's own limit of a request's text and of its answer.
pub const MAX_REQUEST_CHARS: usize = 8_000;

const QUESTIONS: &str = "questions";
const MAX_QUESTIONS: usize = 50;
/// The fields that are the content of a question, in the order of its hash.
const CONTENT: [&str; 8] = [
    "repo",
    "ticket",
    "question",
    "options",
    "recommended",
    "owner_only",
    "prompt",
    "command",
];

/// Why a file or a folder gives no data.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bad {
    Missing,
    Unsupported,
    Unreadable,
}

impl Bad {
    /// `{"status": ...}`, as each part of the read says it.
    pub fn json(self) -> Value {
        json!({"status": match self {
            Bad::Missing => "missing",
            Bad::Unsupported => "unsupported",
            Bad::Unreadable => "unreadable",
        }})
    }
}

type Read1<T> = Result<T, Bad>;

/// `{folder, config, loop, checkpoint, restarts, requests, questions}` of `<home>/.easy-brain/`, each with its `status`. `now`: microseconds since
/// the epoch. `home` is `None` when no home folder is known.
pub fn read(home: Option<&Path>, now_micros: i64) -> Value {
    read_as(home, now_micros, me())
}

/// This process's user: the owner of `/proc/self`.
fn me() -> Option<u32> {
    std::fs::metadata("/proc/self").ok().map(|m| m.uid())
}

fn read_as(home: Option<&Path>, now_micros: i64, me: Option<u32>) -> Value {
    let dir = open_folder(home, me);
    let part = |read: &dyn Fn(&File) -> Read1<Value>| match &dir {
        Ok(dir) => read(dir).unwrap_or_else(Bad::json),
        Err(bad) => bad.json(),
    };
    json!({
        "folder": match &dir { Ok(_) => json!("ok"), Err(bad) => bad.json()["status"].clone() },
        "config": part(&|dir| config(&object(dir, "config.json", me)?)),
        "loop": part(&|dir| heartbeat(&object(dir, "loop.json", me)?, now_micros)),
        "checkpoint": part(&|dir| checkpoint(&object(dir, "checkpoint.json", me)?)),
        "restarts": part(&|dir| restarts(dir, me)),
        "requests": part(&|dir| requests(dir, me)),
        "questions": part(&|dir| questions(dir, me)),
    })
}

fn open_error(error: &std::io::Error) -> Bad {
    if error.kind() == ErrorKind::NotFound {
        Bad::Missing
    } else {
        Bad::Unreadable
    }
}

fn open_folder(home: Option<&Path>, me: Option<u32>) -> Read1<File> {
    let home = home.ok_or(Bad::Missing)?.to_str().ok_or(Bad::Unreadable)?;
    own_folder(
        sys::open_root(home).and_then(|home| sys::open_dir_at(&home, FOLDER)),
        me,
    )
}

fn own_folder(opened: std::io::Result<File>, me: Option<u32>) -> Read1<File> {
    let dir = opened.map_err(|e| open_error(&e))?;
    let meta = dir.metadata().map_err(|_| Bad::Unreadable)?;
    if Some(meta.uid()) == me {
        Ok(dir)
    } else {
        Err(Bad::Unreadable)
    }
}

fn open_file(dir: &File, name: &str, me: Option<u32>) -> Read1<(File, Metadata)> {
    let file = sys::open_file_at(dir, name).map_err(|e| open_error(&e))?;
    let meta = file.metadata().map_err(|_| Bad::Unreadable)?;
    if meta.is_file() && Some(meta.uid()) == me {
        Ok((file, meta))
    } else {
        Err(Bad::Unreadable)
    }
}

/// The JSON object of a whole file in format `v` 1.
fn object(dir: &File, name: &str, me: Option<u32>) -> Read1<Map<String, Value>> {
    let (file, meta) = open_file(dir, name, me)?;
    let bytes = read_capped(file, &meta, MAX_BYTES).ok_or(Bad::Unreadable)?;
    versioned(&bytes)
}

fn versioned(bytes: &[u8]) -> Read1<Map<String, Value>> {
    let Ok(Value::Object(data)) = serde_json::from_slice(bytes) else {
        return Err(Bad::Unreadable);
    };
    match data.get("v") {
        Some(v) if v.as_i64() == Some(1) => Ok(data),
        Some(_) => Err(Bad::Unsupported),
        None => Err(Bad::Unreadable),
    }
}

/// A required field as `take` reads it.
fn field<'a, T>(
    data: &'a Map<String, Value>,
    key: &str,
    take: impl Fn(&'a Value) -> Option<T>,
) -> Read1<T> {
    data.get(key).and_then(take).ok_or(Bad::Unreadable)
}

/// The secret check of a text as written and with the hidden characters left out: a zero-width mark must not split a key past it.
fn secret(text: &str) -> bool {
    let plain: String = text.chars().filter(|&c| !hidden(c)).collect();
    looks_secret(text) || looks_secret(&plain)
}

/// The same of a text with line breaks. Word by word too: without its line breaks, the word before a key would hide the key's start.
fn secret_block(text: &str) -> bool {
    secret(text) || text.split_whitespace().any(secret)
}

/// A window, repo, ticket or branch name, or `{"hidden": true}` when the whole of it looks like a secret (FR-147).
fn name(value: &Value) -> Option<Value> {
    if secret(value.as_str()?) {
        return Some(json!({"hidden": true}));
    }
    word(value).map(Value::from)
}

/// A text on one line, hidden characters as visible escapes.
fn word(value: &Value) -> Option<String> {
    Some(
        visible(value.as_str()?)
            .chars()
            .take(MAX_NAME_CHARS)
            .collect(),
    )
}

/// `take`, or null for a null.
fn nullable<T: Into<Value>>(
    take: impl Fn(&Value) -> Option<T>,
) -> impl Fn(&Value) -> Option<Value> {
    move |value| match value {
        Value::Null => Some(Value::Null),
        _ => take(value).map(Into::into),
    }
}

fn time(value: &Value) -> Option<Timestamp> {
    value.as_str()?.parse().ok()
}

/// A time easy-brain may write later (T187): the time, or null when the field is null, missing (an older easy-brain) or not a time. It never makes
/// its file unreadable.
fn later_time(data: &Map<String, Value>, key: &str) -> Value {
    data.get(key)
        .and_then(time)
        .map_or(Value::Null, |at| json!(at.to_string()))
}

fn config(data: &Map<String, Value>) -> Read1<Value> {
    let state = match data.get("state") {
        None => "on",
        Some(state) => state
            .as_str()
            .filter(|s| matches!(*s, "on" | "off"))
            .ok_or(Bad::Unreadable)?,
    };
    let all = field(data, "repos", Value::as_array)?;
    let repos = all
        .iter()
        .take(MAX_LIST)
        .map(|repo| field(repo.as_object().ok_or(Bad::Unreadable)?, "name", name))
        .collect::<Read1<Vec<Value>>>()?;
    Ok(json!({"status": "ok", "state": state, "repos": repos, "repos_total": all.len()}))
}

/// `stopped` is null when the time lies ahead of the clock: then nobody knows, and it never reads as fresh. After two intervals
/// when `every` is known but never before [`STOPPED_AFTER_S`] (easy-brain's own rule), else after [`STOPPED_AFTER_S`]. `last` and `every` are optional here: an older easy-brain wrote none.
fn heartbeat(data: &Map<String, Value>, now_micros: i64) -> Read1<Value> {
    let at = field(data, "at", time)?;
    let age = now_micros.saturating_sub(at.as_microsecond());
    let every = data.get("every").and_then(Value::as_u64);
    let after = every.filter(|&e| e > 0).map_or(STOPPED_AFTER_S, |e| {
        i64::try_from(e.saturating_mul(2))
            .unwrap_or(i64::MAX / 1_000_000)
            .max(STOPPED_AFTER_S) // easy-brain: a turn can last longer than a 1- or 2-minute interval
    });
    let stopped = (age >= -AHEAD_S * 1_000_000).then_some(age > after.saturating_mul(1_000_000));
    Ok(json!({
        "status": "ok",
        "at": at.to_string(),
        "stopped": stopped,
        "running": field(data, "running", nullable(Value::as_u64))?,
        "waiting": field(data, "waiting", Value::as_u64)?,
        "last": data.get("last").and_then(Value::as_str).map(last_line),
        "every": every,
    }))
}

/// The loop's last line: at most [`MAX_LAST_CHARS`], or the mark when it looks like a secret.
fn last_line(text: &str) -> Value {
    if secret_block(text) {
        return json!({"hidden": true});
    }
    Value::from(
        visible(text)
            .chars()
            .take(MAX_LAST_CHARS)
            .collect::<String>(),
    )
}

fn checkpoint(data: &Map<String, Value>) -> Read1<Value> {
    let all = field(data, "windows", Value::as_array)?;
    let windows = all
        .iter()
        .take(MAX_LIST)
        .map(|window| {
            let window = window.as_object().ok_or(Bad::Unreadable)?;
            Ok(json!({
                "name": field(window, "name", name)?,
                "repo": field(window, "repo", name)?,
                "ticket": field(window, "ticket", nullable(name))?,
                "branch": field(window, "branch", nullable(name))?,
                "uncommitted": field(window, "uncommitted", nullable(Value::as_u64))?,
                "state": field(window, "state", word)?,
                "started": started(window)?,
            }))
        })
        .collect::<Read1<Vec<Value>>>()?;
    Ok(json!({
        "status": "ok",
        "at": field(data, "at", time)?.to_string(),
        "report": report(
            field(data, "report", Value::as_str)?,
            data.get("report_lines").map(|lines| strings(lines).ok_or(Bad::Unreadable)).transpose()?,
        ),
        "windows": windows,
        "windows_total": all.len(),
    }))
}

/// When the window was started, in Unix seconds. Optional: an easy-brain before its T035 wrote none.
fn started(window: &Map<String, Value>) -> Read1<Option<u64>> {
    match window.get("started") {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value.as_u64().map(Some).ok_or(Bad::Unreadable),
    }
}

fn strings(value: &Value) -> Option<Vec<&str>> {
    value.as_array()?.iter().map(Value::as_str).collect()
}

/// `{text, lines, cut, hidden}`; `lines` is null when the file has no `report_lines` (optional, easy-brain T033). The secret
/// check sees the whole of both; a match in either sends nothing of both. `cut` is true when either is cut.
fn report(raw: &str, lines: Option<Vec<&str>>) -> Value {
    // easy-brain writes a line break as the two characters `\n`: that `n` must not hide a key at a line's start
    let broken = raw.replace("\\n", "\n");
    if secret(raw) || broken.lines().any(secret) || lines.iter().flatten().any(|line| secret(line))
    {
        return json!({"text": null, "lines": null, "cut": false, "hidden": true});
    }
    let (text, mut whole) = clean_block(raw, MAX_REPORT_CHARS);
    let lines = lines.map(|lines| {
        let (lines, all) = cut_lines(&lines);
        whole &= all;
        lines
    });
    json!({"text": text, "lines": lines, "cut": !whole, "hidden": false})
}

/// The lines up to [`MAX_REPORT_CHARS`] in all, a line break counted as one, and whether that is all of them.
fn cut_lines(lines: &[&str]) -> (Vec<String>, bool) {
    let mut out = Vec::new();
    let mut left = MAX_REPORT_CHARS;
    for (i, raw) in lines.iter().enumerate() {
        if i > 0 {
            if left == 0 {
                return (out, false);
            }
            left -= 1;
        }
        let (line, whole) = clean_block(raw, left);
        left -= line.chars().count();
        out.push(line);
        if !whole {
            return (out, false);
        }
    }
    (out, true)
}

/// The newest [`MAX_RESTARTS`] good lines, newest first. A line that is not good is skipped, as is a last line with no
/// newline (still being written). A line of another version makes the file unsupported: the list would hide it.
fn restarts(dir: &File, me: Option<u32>) -> Read1<Value> {
    let (mut file, meta) = open_file(dir, "restarts.jsonl", me)?;
    // one byte more than the tail: it shows whether the tail starts at a line's start
    let from = meta.len().saturating_sub(TAIL_BYTES + 1);
    let mut bytes = Vec::new();
    file.seek(SeekFrom::Start(from))
        .and_then(|_| file.take(TAIL_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|_| Bad::Unreadable)?;
    let mut whole = match bytes.iter().rposition(|&b| b == b'\n') {
        Some(end) => &bytes[..end],
        None => &[][..],
    };
    if from > 0 {
        let first = whole.iter().position(|&b| b == b'\n');
        whole = first.map_or(&[][..], |i| &whole[i + 1..]);
    }
    let mut lines = Vec::new();
    for line in whole.rsplit(|&b| b == b'\n') {
        match versioned(line).and_then(|data| restart(&data)) {
            Ok(line) => lines.push(line),
            Err(Bad::Unsupported) => return Err(Bad::Unsupported),
            Err(_) => {}
        }
    }
    lines.truncate(MAX_RESTARTS);
    Ok(json!({"status": "ok", "lines": lines}))
}

fn restart(data: &Map<String, Value>) -> Read1<Value> {
    Ok(json!({
        "at": field(data, "at", time)?.to_string(),
        "window": field(data, "window", name)?,
        "how": field(data, "how", word)?,
    }))
}

fn open_requests(dir: &File, me: Option<u32>) -> Read1<File> {
    own_folder(sys::open_dir_at(dir, REQUESTS), me)
}

/// The `n` of an id `<letter><n>` in easy-brain's own form: no sign, no zero in front, from 1.
fn item_number(letter: char, id: &str) -> Option<u64> {
    let n: u64 = id.strip_prefix(letter)?.parse().ok()?;
    (n > 0 && id == format!("{letter}{n}")).then_some(n)
}

/// The `n` of each `<letter><n>.json`, the highest first; every other name is no item. Only the names are read.
fn item_numbers(folder: &File, letter: char) -> Read1<Vec<u64>> {
    let mut numbers = Vec::new();
    for entry in std::fs::read_dir(sys::handle_path(folder)).map_err(|_| Bad::Unreadable)? {
        let name = entry.map_err(|_| Bad::Unreadable)?.file_name();
        let id = name.to_str().and_then(|name| name.strip_suffix(".json"));
        numbers.extend(id.and_then(|id| item_number(letter, id)));
    }
    numbers.sort_unstable_by(|a, b| b.cmp(a));
    Ok(numbers)
}

fn request_file(n: u64) -> String {
    format!("R{n}.json")
}

/// The newest [`MAX_REQUESTS`], newest first, each with its own `status`; `total` counts all.
fn requests(dir: &File, me: Option<u32>) -> Read1<Value> {
    let folder = open_requests(dir, me)?;
    let numbers = item_numbers(&folder, 'R')?;
    let list: Vec<Value> = numbers
        .iter()
        .take(MAX_REQUESTS)
        .filter_map(|&n| {
            let id = format!("R{n}");
            let read = object(&folder, &request_file(n), me).and_then(|data| request(&data, &id));
            let mut item = match read {
                Err(Bad::Missing) => return None, // easy-brain removed it since the names were read
                read => read.unwrap_or_else(Bad::json),
            };
            item["id"] = json!(id);
            Some(item)
        })
        .collect();
    Ok(json!({"status": "ok", "list": list, "total": numbers.len()}))
}

fn request(data: &Map<String, Value>, id: &str) -> Read1<Value> {
    let state = |v: &Value| {
        v.as_str()
            .filter(|s| matches!(*s, "sent" | "taken" | "done"))
            .map(String::from)
    };
    field(data, "id", |v| (v == id).then_some(()))?;
    Ok(json!({
        "status": "ok",
        "at": field(data, "at", time)?.to_string(),
        "state": field(data, "state", state)?,
        "text": field(data, "text", request_text)?,
        "answer": field(data, "answer", nullable(request_text))?,
        "taken_at": later_time(data, "taken_at"),
        "done_at": later_time(data, "done_at"),
    }))
}

/// A request's text or answer with its line breaks and tabs, other hidden characters as visible escapes, or
/// `{"hidden": true}` when it looks like it holds a secret.
fn request_text(value: &Value) -> Option<Value> {
    let raw = value
        .as_str()
        .filter(|raw| !raw.is_empty() && raw.chars().count() <= MAX_REQUEST_CHARS)?;
    if secret_block(raw) {
        return Some(json!({"hidden": true}));
    }
    Some(clean_block(raw, usize::MAX).0.into())
}

/// `text` without its hidden characters and white space: easy-brain changes some of both when it saves a request.
pub fn request_key(text: &str) -> String {
    text.chars()
        .filter(|&c| !hidden(c) && !c.is_whitespace())
        .collect()
}

/// The highest number of a request there is, 0 for none. `Missing`: this easy-brain has no `requests/` yet.
pub fn last_request(home: Option<&Path>) -> Result<u64, Bad> {
    let folder = open_requests(&open_folder(home, me())?, me())?;
    Ok(item_numbers(&folder, 'R')?.first().copied().unwrap_or(0))
}

/// The id of a request with a higher number than `after` and this text, whatever its display hides. An error when nobody
/// knows: none was found, and one of them or the folder cannot be read.
pub fn find_request(home: Option<&Path>, after: u64, text: &str) -> Result<Option<String>, Bad> {
    let me = me();
    let folder = open_requests(&open_folder(home, me)?, me)?;
    let wanted = request_key(text);
    let mut unread = None;
    for n in item_numbers(&folder, 'R')?
        .into_iter()
        .take_while(|&n| n > after)
    {
        match object(&folder, &request_file(n), me)
            .and_then(|data| field(&data, "text", |v| v.as_str().map(request_key)))
        {
            Ok(found) if found == wanted => return Ok(Some(format!("R{n}"))),
            Ok(_) => {}
            Err(bad) => unread = Some(bad),
        }
    }
    unread.map_or(Ok(None), Err)
}

#[derive(Clone, Copy, PartialEq)]
enum Standing {
    Open,
    Answered,
    Closed,
}

/// One `questions/Q<n>.json`, its content checked against its hash. `window` is never looked at.
struct Question {
    /// Each as [`name`] gives it.
    repo: Value,
    ticket: Value,
    question: String,
    options: Vec<String>,
    recommended: Option<u64>,
    owner_only: bool,
    /// It is about a permission prompt: `prompt` is not null.
    permission: bool,
    command: Option<String>,
    hash: String,
    since: Timestamp,
    /// When it was answered (T187): a time as text, or null.
    answered_at: Value,
    standing: Standing,
    /// The number the owner chose, or the owner's own text.
    option: Option<u64>,
    answer: Option<String>,
}

/// The owner's answer: the number of an option, or a text.
pub enum Reply {
    Option(u64),
    Text(String),
}

/// Why a question takes no answer, or not this one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NoReply {
    Gone,
    Unread,
    Answered,
    Closed,
    Changed,
    ByHand,
    Hidden,
    NoOption,
    /// A Yes to a command that the page does not show whole and as it is.
    NoYes,
}

/// What a question's file says after an answer was sent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Saved {
    This,
    Nothing,
    Another,
    NotKnown,
}

/// easy-brain's name of a content: the 64-bit FNV-1a hash, in hex, of its fields as one JSON list.
fn content_hash(data: &Map<String, Value>) -> String {
    let content: Vec<&Value> = CONTENT.iter().filter_map(|key| data.get(*key)).collect();
    let list = json!(content).to_string();
    let hash = list.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

fn question(data: &Map<String, Value>, id: &str) -> Read1<Question> {
    fn filled(value: &Value) -> Option<&str> {
        value.as_str().filter(|text| !text.is_empty())
    }
    let text = |key| field(data, key, |v| filled(v).map(String::from));
    let text_or_null = |key| {
        field(data, key, |v| match v {
            Value::Null => Some(None),
            _ => filled(v).map(|text| Some(text.to_string())),
        })
    };
    let number_or_null = |key| {
        field(data, key, |v| match v {
            Value::Null => Some(None),
            _ => v.as_u64().map(Some),
        })
    };
    let standing = |v: &Value| match v.as_str()? {
        "open" => Some(Standing::Open),
        "answered" => Some(Standing::Answered),
        "closed" => Some(Standing::Closed),
        _ => None,
    };
    let found = Question {
        repo: field(data, "repo", |v| filled(v).and_then(|_| name(v)))?,
        ticket: field(
            data,
            "ticket",
            nullable(|v| filled(v).and_then(|_| name(v))),
        )?,
        question: text("question")?,
        options: field(data, "options", |v| {
            let all = v.as_array()?.iter();
            all.map(|option| filled(option).map(String::from)).collect()
        })?,
        recommended: number_or_null("recommended")?,
        owner_only: field(data, "owner_only", Value::as_bool)?,
        permission: text_or_null("prompt")?.is_some(),
        command: text_or_null("command")?,
        hash: text("hash")?,
        since: field(data, "since", time)?,
        answered_at: later_time(data, "answered_at"),
        standing: field(data, "state", standing)?,
        option: number_or_null("option")?,
        answer: text_or_null("answer")?,
    };
    let good = data.get("id").is_some_and(|v| v == id)
        && found.hash == content_hash(data)
        && found.question.chars().count() <= MAX_REQUEST_CHARS;
    if good {
        Ok(found)
    } else {
        Err(Bad::Unreadable)
    }
}

impl Question {
    /// Something of it looks like a secret, so only its place and its time are shown, and it takes no answer here (FR-149).
    fn hidden(&self) -> bool {
        self.repo.is_object()
            || self.ticket.is_object()
            || [&self.question]
                .into_iter()
                .chain(&self.options)
                .chain(&self.command)
                .any(|text| secret_block(text))
    }

    /// The command as the page shows it, and whether that is the whole of it, each character as it is. The shell splits words only
    /// at the space, the tab and the line break: any other white space (and the empty U+2800) looks like one and is not.
    fn shown_command(&self) -> Option<(String, bool)> {
        let raw = self.command.as_deref()?;
        let (shown, whole) = clean_block(raw, MAX_REQUEST_CHARS);
        let plain = raw
            .chars()
            .all(|c| matches!(c, ' ' | '\t' | '\n') || !(c.is_whitespace() || c == '\u{2800}'));
        let exact = whole && plain && shown == raw;
        Some((shown, exact))
    }

    fn says_yes(&self, n: u64) -> bool {
        self.option_text(n).is_some_and(|option| {
            let seen: String = option.chars().filter(|&c| !hidden(c)).collect();
            let first = seen
                .split(|c: char| !c.is_alphanumeric())
                .find(|word| !word.is_empty());
            first.is_some_and(|word| word.eq_ignore_ascii_case("yes"))
        })
    }

    fn option_text(&self, n: u64) -> Option<&str> {
        let at = usize::try_from(n).ok()?.checked_sub(1)?;
        self.options.get(at).map(String::as_str)
    }

    /// Why option `n` cannot be chosen on the page.
    fn no_option(&self, n: u64) -> Option<NoReply> {
        if self.option_text(n).is_none() {
            return Some(NoReply::NoOption);
        }
        let exact = self.shown_command().is_some_and(|(_, exact)| exact);
        (self.permission && !exact && self.says_yes(n)).then_some(NoReply::NoYes)
    }

    /// What the page gets. A `hidden` one gives no `hash`, so no answer can be sent to it.
    fn card(&self, id: &str) -> Value {
        let since = self.since.to_string();
        if self.hidden() {
            return json!({"id": id, "repo": self.repo, "ticket": self.ticket, "since": since, "hidden": true});
        }
        let clean = |text: &str| clean_block(text, usize::MAX).0;
        let offered = |n: &u64| self.no_option(*n).is_none();
        let options: Vec<Value> = (1..=self.options.len() as u64)
            .filter(offered)
            .filter_map(|n| Some(json!({"n": n, "text": clean(self.option_text(n)?)})))
            .collect();
        let (command, exact) = self.shown_command().unzip();
        let answer = match (self.option, &self.answer) {
            (Some(n), _) => self.option_text(n).map(|text| json!(clean(text))),
            (None, Some(text)) if secret_block(text) => Some(json!({"hidden": true})),
            (None, text) => text.as_deref().map(|text| json!(clean(text))),
        };
        json!({
            "id": id,
            "hash": self.hash,
            "repo": self.repo,
            "ticket": self.ticket,
            "since": since,
            "answered_at": self.answered_at,
            "state": if self.standing == Standing::Open { "open" } else { "answered" },
            "hidden": false,
            "owner_only": self.owner_only,
            "permission": self.permission,
            "question": clean(&self.question),
            "options": options,
            "recommended": self.recommended.filter(offered),
            "command": command,
            "exact": exact.unwrap_or(false),
            "answer": answer,
        })
    }

    fn holds(&self, reply: &Reply) -> bool {
        match reply {
            Reply::Option(n) => self.option == Some(*n),
            Reply::Text(text) => self
                .answer
                .as_ref()
                .is_some_and(|saved| request_key(saved) == request_key(text)),
        }
    }
}

fn read_question(folder: &File, n: u64, me: Option<u32>) -> Read1<Question> {
    let id = format!("Q{n}");
    question(&object(folder, &format!("{id}.json"), me)?, &id)
}

fn open_questions(dir: &File, me: Option<u32>) -> Read1<File> {
    own_folder(sys::open_dir_at(dir, QUESTIONS), me)
}

/// The questions that are not closed, the oldest first, at most [`MAX_QUESTIONS`] with the open ones before the answered; `open`
/// counts all open ones, `unread` the files that cannot be read. An open one can have any number, so every file is read:
/// easy-brain keeps at most 50 closed ones. An answered one whose text is hidden needs nothing more and is left out.
fn questions(dir: &File, me: Option<u32>) -> Read1<Value> {
    let folder = open_questions(dir, me)?;
    let (mut found, mut unread) = (Vec::new(), 0);
    for n in item_numbers(&folder, 'Q')? {
        match read_question(&folder, n, me) {
            Ok(q)
                if q.standing == Standing::Open
                    || (q.standing == Standing::Answered && !q.hidden()) =>
            {
                found.push((q.standing == Standing::Answered, q.since, n, q));
            }
            Ok(_) | Err(Bad::Missing) => {} // missing: easy-brain removed it since the names were read
            Err(_) => unread += 1,
        }
    }
    let open = found.iter().filter(|(answered, ..)| !answered).count();
    found.sort_by_key(|(answered, since, n, _)| (*answered, *since, *n));
    found.truncate(MAX_QUESTIONS);
    found.sort_by_key(|(_, since, n, _)| (*since, *n));
    let list: Vec<Value> = found
        .iter()
        .map(|(_, _, n, q)| q.card(&format!("Q{n}")))
        .collect();
    Ok(json!({"status": "ok", "list": list, "open": open, "unread": unread}))
}

/// The number of a question's id in easy-brain's own form.
pub fn question_number(id: &str) -> Option<u64> {
    item_number('Q', id)
}

fn question_now(home: Option<&Path>, n: u64) -> Read1<Question> {
    let me = me();
    read_question(&open_questions(&open_folder(home, me)?, me)?, n, me)
}

/// Whether question `n`, read anew, takes this answer of an owner who saw the content `hash`.
pub fn takes_reply(home: Option<&Path>, n: u64, hash: &str, reply: &Reply) -> Result<(), NoReply> {
    let question = question_now(home, n).map_err(|bad| match bad {
        Bad::Missing => NoReply::Gone,
        _ => NoReply::Unread,
    })?;
    let no = match (question.standing, reply) {
        (Standing::Closed, _) => Some(NoReply::Closed),
        (Standing::Answered, _) => Some(NoReply::Answered),
        _ if question.hash != hash => Some(NoReply::Changed),
        _ if question.hidden() => Some(NoReply::Hidden),
        _ if question.owner_only => Some(NoReply::ByHand),
        (_, Reply::Option(n)) => question.no_option(*n),
        (_, Reply::Text(_)) => None,
    };
    no.map_or(Ok(()), Err)
}

/// Whether question `n` now holds this answer. The brain can close it at once: the answer stays in the file.
pub fn saved_reply(home: Option<&Path>, n: u64, hash: &str, reply: &Reply) -> Saved {
    match question_now(home, n) {
        Err(_) => Saved::NotKnown,
        Ok(question) if question.hash != hash => Saved::Another,
        Ok(question) if question.standing == Standing::Open => Saved::Nothing,
        Ok(question) if question.holds(reply) => Saved::This,
        Ok(_) => Saved::Another,
    }
}

/// One window as easy-brain's commands name it, each part checked.
#[derive(Debug, PartialEq)]
pub struct Aim {
    pub repo: String,
    pub ticket: Option<String>,
    pub started: u64,
}

/// Why a window is not stopped or started from the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NoAim {
    Unread,
    Gone,
    Hidden,
    /// Not a registered repo, or not a name that easy-brain gives a window.
    BadName,
    Replaced,
    NotRunning,
    NotStopped,
    Paused,
}

/// The raw entry of window `wanted` in `checkpoint.json`, read anew.
fn window_now(home: Option<&Path>, wanted: &str) -> Read1<Option<Map<String, Value>>> {
    let me = me();
    let data = object(&open_folder(home, me)?, "checkpoint.json", me)?;
    let all = field(&data, "windows", Value::as_array)?;
    Ok(all
        .iter()
        .filter_map(Value::as_object)
        .find(|window| window.get("name").is_some_and(|name| name == wanted))
        .cloned())
}

/// easy-brain's own rule for a ticket's ID (`is_ticket_id` in its `src/core/worktree.rs`).
pub fn is_ticket(id: &str) -> bool {
    id.starts_with(|c: char| c.is_ascii_alphanumeric())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

/// Whether the window that the owner saw as `wanted`, started at `started`, can be started (`run`) or stopped now, and how
/// easy-brain's commands name it. Everything comes from a fresh read of its files: the page only says which window it means.
pub fn takes_aim(home: Option<&Path>, wanted: &str, started: u64, run: bool) -> Result<Aim, NoAim> {
    let window = window_now(home, wanted)
        .map_err(|_| NoAim::Unread)?
        .ok_or(NoAim::Gone)?;
    let text = |key| field(&window, key, Value::as_str).map_err(|_| NoAim::Unread);
    let (repo, state) = (text("repo")?, text("state")?);
    let ticket = match window.get("ticket") {
        Some(Value::Null) => None,
        _ => Some(text("ticket")?),
    };
    if [Some(wanted), Some(repo), ticket]
        .into_iter()
        .flatten()
        .any(secret)
    {
        return Err(NoAim::Hidden);
    }
    let me = me();
    let config = open_folder(home, me)
        .and_then(|dir| object(&dir, "config.json", me))
        .map_err(|_| NoAim::Unread)?;
    let repos = field(&config, "repos", Value::as_array).map_err(|_| NoAim::Unread)?;
    let name = ticket.map_or(repo.to_string(), |id| format!("{repo}/{id}"));
    if repo.is_empty()
        || repo.starts_with('-')
        || !ticket.is_none_or(is_ticket)
        || name != wanted
        || !repos.iter().any(|known| known["name"] == repo)
    {
        return Err(NoAim::BadName);
    }
    if self::started(&window) != Ok(Some(started)) {
        return Err(NoAim::Replaced);
    }
    match (run, state) {
        (false, "running") | (true, "stopped") => {}
        (false, _) => return Err(NoAim::NotRunning),
        (true, _) => return Err(NoAim::NotStopped),
    }
    if run && self::config(&config).map_err(|_| NoAim::Unread)?["state"] != "on" {
        return Err(NoAim::Paused);
    }
    Ok(Aim {
        repo: repo.into(),
        ticket: ticket.map(String::from),
        started,
    })
}

/// The state that `checkpoint.json` now gives window `wanted`; None when it has no such window.
pub fn window_state(home: Option<&Path>, wanted: &str) -> Result<Option<String>, Bad> {
    window_now(home, wanted)?
        .map(|window| field(&window, "state", Value::as_str).map(String::from))
        .transpose()
}

/// The file name of the brain chat's program, as easy-brain finds it: that of `claude_path` in `config.json`, else `claude`.
/// None when it cannot be known. Only compared with the processes that run, never sent.
pub fn chat_program(home: Option<&Path>) -> Option<String> {
    let me = me();
    let config = match open_folder(home, me).and_then(|dir| object(&dir, "config.json", me)) {
        Ok(config) => config,
        Err(Bad::Missing) => return Some("claude".into()),
        Err(_) => return None,
    };
    match config.get("claude_path") {
        None | Some(Value::Null) => Some("claude".into()),
        Some(path) => {
            let path = Path::new(path.as_str()?);
            let file = path.is_absolute().then(|| path.file_name())??;
            file.to_str().map(String::from)
        }
    }
}

/// The names of the registered repos, as `config.json` holds them now (T184).
pub fn repo_names(home: Option<&Path>) -> Result<Vec<String>, Bad> {
    let me = me();
    let config = object(&open_folder(home, me)?, "config.json", me)?;
    let repos = field(&config, "repos", Value::as_array)?;
    Ok(repos
        .iter()
        .filter_map(|repo| repo["name"].as_str().map(String::from))
        .collect())
}

/// Whether `checkpoint.json` now has window `name` (T184).
pub fn has_window(home: Option<&Path>, name: &str) -> Result<bool, Bad> {
    window_now(home, name).map(|window| window.is_some())
}

/// A text of easy-brain on one line, or the mark when it looks like a secret.
fn checked(text: &str) -> Value {
    if secret_block(text) {
        json!({"hidden": true})
    } else {
        Value::from(
            visible(text)
                .chars()
                .take(MAX_NAME_CHARS)
                .collect::<String>(),
        )
    }
}

/// What easy-brain `next` printed (`show_next` in its `src/surfaces/cli.rs`) as `{status, ready, held, lost, errors, unread,
/// cut}`. A row whose repo is not in `repos` (a fresh read of `config.json`) or whose id is no ticket id, or a line that is no
/// row of its section, is dropped and counted in `unread`. Each name, title, why and error line is [`checked`]. `cut`: the
/// output was longer than what was kept, or a list longer than [`MAX_LIST`].
pub fn next_rows(out: &str, err: &str, cut: bool, repos: &[String]) -> Value {
    let (mut ready, mut held, mut lost, mut errors) = (vec![], vec![], vec![], vec![]);
    let (mut unread, mut more) = (0, false);
    let mut section = "";
    for line in out.lines() {
        if line.trim().is_empty() || (section == "ready:" && line == "(nothing)") {
            continue;
        }
        if line.starts_with("lost: unknown") {
            errors.push(checked(line));
            continue;
        }
        if !line.starts_with(' ') && line.ends_with(':') {
            section = line;
            continue;
        }
        let parts: Vec<&str> = line
            .splitn(if section == "ready:" { 4 } else { 3 }, "  ")
            .collect();
        let known = |repo: &str, id: &str| repos.iter().any(|r| r == repo) && is_ticket(id);
        let row = match (section, parts.as_slice()) {
            ("ready:", [p, repo, id, title]) if known(repo, id) => p.strip_prefix('P').map(|p| {
                (&mut ready, json!({"priority": p.parse::<u64>().ok(), "repo": checked(repo), "id": checked(id), "title": checked(title)}))
            }),
            ("held:", [repo, id, rest]) if known(repo, id) => rest.rsplit_once(" -- ").map(|(title, why)| {
                (&mut held, json!({"repo": checked(repo), "id": checked(id), "title": checked(title), "why": checked(why)}))
            }),
            ("lost:", [repo, id, rest]) if known(repo, id) => {
                let title = rest.split_once(" -- In Progress with no running window").map(|(title, _)| title);
                title.map(|title| (&mut lost, json!({"repo": checked(repo), "id": checked(id), "title": checked(title)})))
            }
            ("ready:" | "held:" | "lost:", _) => None,
            _ => continue, // `boards (last updated):` and any later section: not shown
        };
        match row {
            Some((list, row)) if list.len() < MAX_LIST => list.push(row),
            Some(_) => more = true,
            None => unread += 1,
        }
    }
    for line in err.lines().filter(|line| !line.trim().is_empty()) {
        if errors.len() < MAX_LIST {
            errors.push(checked(line));
        } else {
            more = true;
        }
    }
    json!({"status": "ok", "ready": ready, "held": held, "lost": lost, "errors": errors, "unread": unread, "cut": cut || more})
}

/// The lines an action printed, standard output and error together, as the page shows them: at most [`MAX_SAID_LINES`] lines
/// and [`MAX_SAID_CHARS`] characters, hidden characters as visible escapes, and `{lines: null, hidden: true}` when any line
/// looks like a secret (FR-147's rule). `more`: the program printed more than was kept.
pub fn said_lines(bytes: &[u8], more: bool) -> Value {
    let text = String::from_utf8_lossy(bytes);
    if secret_block(&text) || text.lines().any(secret) {
        return json!({"lines": null, "cut": false, "hidden": true});
    }
    let mut lines = Vec::new();
    let mut left = MAX_SAID_CHARS;
    let mut cut = more;
    for raw in text.lines() {
        if lines.len() == MAX_SAID_LINES || left == 0 {
            cut = true;
            break;
        }
        let (line, whole) = clean_block(raw, left);
        left -= line.chars().count();
        lines.push(line);
        if !whole {
            cut = true;
            break;
        }
    }
    json!({"lines": lines, "cut": cut, "hidden": false})
}

/// Which list of `GET /api/brain/records` (T185, FR-161): `easy-brain memory list`, `decision list` or `learned list`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Records {
    Memory,
    Decisions,
    Learned,
}

/// easy-brain's rule for the name of a memory note (`note` in its `src/core/memory.rs`).
pub fn is_note(name: &str) -> bool {
    !name.starts_with('.')
        && !name.contains(['/', '\\', '\0'])
        && name.len() > ".md".len()
        && name.ends_with(".md")
        && name != "MEMORY.md"
}

/// The id of a learned entry: `L` and its number (`propose` in easy-brain's `src/core/learned.rs`).
pub fn is_learned_id(id: &str) -> bool {
    id.strip_prefix('L')
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// A decision's time as easy-brain prints it: RFC 3339 in UTC to the second (`stamp` in its `src/core/checkpoint.rs`).
fn is_stamp(at: &str) -> bool {
    at.len() == 20 && at.ends_with('Z') && crate::metrics::parse_iso(at).is_some()
}

/// One memory row of `memory list` (`list` in easy-brain's `src/core/memory.rs`): `<name>  <type|->  > <description>`.
fn memory_row(line: &str) -> Option<Value> {
    let (head, about) = line.split_once("  > ")?;
    let (name, kind) = head.split_once("  ")?;
    is_note(name).then(|| {
        let kind = (kind != "-").then(|| checked(kind));
        json!({"name": checked(name), "type": kind, "description": checked(about)})
    })
}

/// One row of `decision list` (`list` in easy-brain's `src/core/decisions.rs`):
/// `<id>  <at>  <repo>[/<ticket>]  <kind>[  for <Q|R id>]  > <first line of what was chosen>`; its repo apart.
fn decision_row(line: &str) -> Option<(String, Value)> {
    let (head, chosen) = line.split_once("  > ")?;
    let parts: Vec<&str> = head.split("  ").collect();
    let (id, at, place, kind, asked) = match parts.as_slice() {
        [id, at, place, kind] => (*id, *at, *place, *kind, None),
        [id, at, place, kind, asked] => {
            (*id, *at, *place, *kind, Some(asked.strip_prefix("for ")?))
        }
        _ => return None,
    };
    let number = id.strip_prefix('D')?;
    if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) || !is_stamp(at) {
        return None;
    }
    let (repo, ticket) = match place.split_once('/') {
        Some((repo, ticket)) => (repo, Some(ticket)),
        None => (place, None),
    };
    if repo.is_empty() {
        return None;
    }
    Some((
        repo.to_string(),
        json!({"id": id, "at": at, "ticket": ticket.map(checked), "kind": checked(kind), "asked": asked.map(checked), "chosen": checked(chosen)}),
    ))
}

/// One row of `learned list` (`line` in easy-brain's `src/core/learned.rs`):
/// `<id>  <state>[, not used: rule `<rule>`]  <kind>  sources <ids>  > <text>`.
fn learned_row(line: &str) -> Option<Value> {
    let (head, text) = line.split_once("  > ")?;
    let [id, state, kind, sources] = head.split("  ").collect::<Vec<_>>()[..] else {
        return None;
    };
    let (state, unused) = match state.split_once(", not used: rule `") {
        Some((state, rule)) => (state, Some(rule.strip_suffix('`')?)),
        None => (state, None),
    };
    let sources = sources.strip_prefix("sources")?.trim();
    (is_learned_id(id) && ["proposed", "accepted", "rejected"].contains(&state)).then(|| {
        json!({"id": id, "state": state, "unused": unused.map(checked), "kind": checked(kind), "sources": checked(sources), "text": checked(text)})
    })
}

/// What a list of easy-brain printed (T185, FR-161), each text [`checked`]: `{status: "no_command"}` when this easy-brain has
/// no such command; else `{status: "ok" | "failed", rows | groups, errors, unread, cut}`, with `learning: on | off | unknown`
/// for the learned list. A line that is no row of its list is counted in `unread`, never guessed. `failed`: its exit code
/// says so; a list it printed is still shown, as easy-brain prints the rows it could read and names the rest on its error output.
pub fn record_rows(of: Records, out: &str, err: &str, failed: bool, cut: bool) -> Value {
    if failed && err.contains("unrecognized subcommand") {
        return json!({"status": "no_command"});
    }
    let (mut rows, mut errors) = (Vec::<Value>::new(), Vec::<Value>::new());
    let mut groups: Vec<(String, Vec<Value>)> = vec![];
    let (mut unread, mut more, mut learning) = (0, false, "on");
    let mut count = 0;
    for line in out.lines().filter(|line| !line.trim().is_empty()) {
        let empty = ["no memory note", "no decision", "no learned entry"];
        if empty.contains(&line) || line.starts_with("no memory folder: ") {
            continue;
        }
        if of == Records::Learned && line == "learning: off" {
            learning = "off";
            continue;
        }
        if of == Records::Memory
            && line
                .split_once("  ")
                .is_some_and(|(_, rest)| rest.starts_with("unreadable: "))
        {
            errors.push(checked(line));
            continue;
        }
        let row = match of {
            Records::Memory => memory_row(line).map(|row| (None, row)),
            Records::Decisions => decision_row(line).map(|(repo, row)| (Some(repo), row)),
            Records::Learned => learned_row(line).map(|row| (None, row)),
        };
        match row {
            Some(_) if count == MAX_LIST => more = true,
            Some((None, row)) => {
                count += 1;
                rows.push(row);
            }
            Some((Some(repo), row)) => {
                count += 1;
                match groups.iter_mut().find(|(name, _)| *name == repo) {
                    Some((_, list)) => list.push(row),
                    None => groups.push((repo, vec![row])),
                }
            }
            None => unread += 1,
        }
    }
    for line in err.lines().filter(|line| !line.trim().is_empty()) {
        if errors.len() < MAX_LIST {
            errors.push(checked(line));
        } else {
            more = true;
        }
    }
    let status = if failed && out.trim().is_empty() {
        "failed"
    } else {
        "ok"
    };
    let mut answer =
        json!({"status": status, "errors": errors, "unread": unread, "cut": cut || more});
    match of {
        Records::Decisions => {
            let newest = |list: &[Value]| {
                list.iter()
                    .filter_map(|r| r["at"].as_str())
                    .max()
                    .map(String::from)
            };
            for (_, list) in &mut groups {
                list.sort_by(|a, b| b["at"].as_str().cmp(&a["at"].as_str()));
            }
            groups.sort_by_key(|(_, list)| std::cmp::Reverse(newest(list)));
            answer["groups"] = groups
                .into_iter()
                .map(|(repo, rows)| json!({"repo": checked(&repo), "rows": rows}))
                .collect();
        }
        Records::Learned => {
            answer["rows"] = rows.into();
            answer["learning"] = json!(if status == "failed" {
                "unknown"
            } else {
                learning
            });
        }
        Records::Memory => answer["rows"] = rows.into(),
    }
    answer
}

/// The loop intervals easy-brain takes, in minutes (`LOOP_CHOICES` in its `src/core/contract.rs`).
pub const LOOP_MINUTES: [u64; 6] = [1, 2, 5, 10, 15, 30];
const UNKNOWN: &str = "unknown";

/// One field of `GET /api/brain/settings` (T186, FR-161): the easy-brain command that prints it, and its key in the answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    Profile,
    Profiles,
    Notices,
    Loop,
    RemoteControl,
    Timer,
}

impl Setting {
    pub const ALL: [Setting; 6] = [
        Setting::Profile,
        Setting::Profiles,
        Setting::Notices,
        Setting::Loop,
        Setting::RemoteControl,
        Setting::Timer,
    ];

    /// The fixed arguments that print it.
    pub fn args(self) -> &'static [&'static str] {
        match self {
            Setting::Profile => &["profile"],
            Setting::Profiles => &["profile", "--list"],
            Setting::Notices => &["notify"],
            Setting::Loop => &["loop"],
            Setting::RemoteControl => &["remote-control"],
            Setting::Timer => &["timer"],
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Setting::Profile => "profile",
            Setting::Profiles => "profiles",
            Setting::Notices => "notices",
            Setting::Loop => "loop_minutes",
            Setting::RemoteControl => "remote_control",
            Setting::Timer => "timer",
        }
    }
}

/// A Claude Code profile as `profile --list` names it: a folder name with no `/`, space or control character, which easy-brain
/// takes as `~/.<name>` (`profile_folder` in its `src/surfaces/cli.rs`).
pub fn is_profile(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && !name.contains('/')
        && !name.chars().any(|c| c.is_control() || c.is_whitespace())
}

/// `on` or `off` after `prefix` on the first line, else unknown.
fn on_off(first: &str, prefix: &str) -> Value {
    match first.strip_prefix(prefix) {
        Some(word @ ("on" | "off")) => json!(word),
        _ => json!(UNKNOWN),
    }
}

/// The rows of `profile --list` (`lines` in easy-brain's `src/core/accounts.rs`): `<name>  <path>[  (runs the brain)]`. A line
/// that is no row is left out; no account is an empty list.
fn profile_rows(out: &str) -> Value {
    let rows: Vec<Value> = out
        .lines()
        .filter_map(|line| {
            let (name, rest) = line.split_once("  ")?;
            let (path, brain) = match rest.strip_suffix("  (runs the brain)") {
                Some(path) => (path, true),
                None => (rest, false),
            };
            is_profile(name)
                .then(|| json!({"name": checked(name), "path": checked(path), "brain": brain}))
        })
        .take(MAX_LIST)
        .collect();
    rows.into()
}

/// What the command of `of` printed as its field (T186, FR-161), each text [`checked`]: `"unknown"` when it failed or printed
/// no line of its known shape; the timer is `{state: on | off | unavailable | unknown, every}`, `unavailable` for an easy-brain
/// with no `timer` command.
pub fn setting(of: Setting, out: &str, err: &str, failed: bool) -> Value {
    let first = out.lines().next().unwrap_or_default();
    if of == Setting::Timer {
        let timer = |state: &str, every: Option<u64>| json!({"state": state, "every": every});
        if failed {
            let none = err.contains("unrecognized subcommand");
            return timer(if none { "unavailable" } else { UNKNOWN }, None);
        }
        let every = first
            .strip_prefix("timer: installed, every ")
            .and_then(|rest| rest.split_once(" min"))
            .and_then(|(n, _)| n.parse().ok());
        return match every {
            Some(n) => timer("on", Some(n)),
            None if first == "timer: not installed" || first.starts_with("timer: not enabled") => {
                timer("off", None)
            }
            None => timer(UNKNOWN, None),
        };
    }
    if failed {
        return json!(UNKNOWN);
    }
    match of {
        Setting::Profile => first
            .strip_prefix("profile: ")
            .map_or(json!(UNKNOWN), checked),
        Setting::Profiles => profile_rows(out),
        Setting::Notices => on_off(first, "notices: "),
        Setting::RemoteControl => on_off(first, "remote control: "),
        _ => first
            .strip_prefix("loop: every ")
            .and_then(|rest| rest.strip_suffix(" minutes"))
            .and_then(|n| n.parse::<u64>().ok())
            .filter(|n| LOOP_MINUTES.contains(n))
            .map_or(json!(UNKNOWN), Value::from),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::symlink;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A temp home folder with `.easy-brain/`; removed on drop.
    struct Home(PathBuf);

    impl Home {
        fn new() -> Home {
            static N: AtomicUsize = AtomicUsize::new(0);
            let n = N.fetch_add(1, Ordering::SeqCst);
            let dir = std::env::temp_dir().join(format!("ep-brain-{}-{n}", std::process::id()));
            fs::create_dir_all(dir.join(FOLDER)).unwrap();
            Home(dir)
        }

        /// All four files in the shapes of easy-brain's `docs/format.md`.
        fn good() -> Home {
            let home = Home::new();
            home.put("config.json", &config_file().to_string());
            home.put("loop.json", &loop_file("2026-11-30T05:00:00Z").to_string());
            home.put(
                "checkpoint.json",
                &checkpoint_file("r: started T1").to_string(),
            );
            home.put("restarts.jsonl", &(restart_line(1) + "\n"));
            home
        }

        fn file(&self, name: &str) -> PathBuf {
            self.0.join(FOLDER).join(name)
        }

        fn put(&self, name: &str, text: &str) {
            fs::write(self.file(name), text).unwrap();
        }

        fn read(&self) -> Value {
            read(Some(&self.0), at("2026-11-30T05:01:00Z"))
        }

        fn report(&self, text: &str) -> Value {
            self.put("checkpoint.json", &checkpoint_file(text).to_string());
            self.read()["checkpoint"]["report"].clone()
        }

        /// The checkpoint's answer when the file also has `report_lines` (easy-brain T033).
        fn lines(&self, text: &str, lines: Value) -> Value {
            let mut data = checkpoint_file(text);
            data["report_lines"] = lines;
            self.put("checkpoint.json", &data.to_string());
            self.read()["checkpoint"].clone()
        }
    }

    impl Home {
        fn request(&self, n: u64, data: Value) {
            fs::create_dir_all(self.file("requests")).unwrap();
            self.put(&format!("requests/R{n}.json"), &data.to_string());
        }
    }

    impl Drop for Home {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn at(time: &str) -> i64 {
        time.parse::<Timestamp>().unwrap().as_microsecond()
    }

    fn config_file() -> Value {
        json!({"v": 1, "model": null, "restart_cap_per_hour": 2, "claude_path": "/home/me/PATHMARK/claude",
               "repos": [{"name": "easy-kit", "path": "/home/me/PATHMARK/easy-kit", "restart_tag": "none"}]})
    }

    fn loop_file(at: &str) -> Value {
        json!({"v": 1, "at": at, "running": 2, "waiting": 1, "last": "r: started T1", "stop_notified": false})
    }

    fn window(name: &str) -> Value {
        json!({"name": name, "repo": "r", "ticket": "T1", "session_id": "SESSIONMARK", "cwd": "/home/me/CWDMARK",
               "branch": "b/one", "head": "HEADMARK", "uncommitted": 2, "state": "running"})
    }

    fn checkpoint_file(report: &str) -> Value {
        json!({"v": 1, "at": "2026-11-30T04:00:00Z", "report": report, "windows": [window("r/T1")]})
    }

    fn restart_line(minute: usize) -> String {
        json!({"v": 1, "at": format!("2026-11-30T04:{minute:02}:00Z"), "window": "r/T1", "how": "resume"}).to_string()
    }

    fn request_data(n: u64) -> Value {
        json!({"v": 1, "id": format!("R{n}"), "at": format!("2026-11-30T04:{n:02}:00Z"), "text": format!("text {n}\n\tmore"),
               "state": "done", "taken_at": "2026-11-30T04:50:00Z", "taken_by": {"pid": "PIDMARK", "started": "STARTMARK"},
               "done_at": "2026-11-30T04:51:00Z", "answer": format!("answer {n}")})
    }

    fn statuses(answer: &Value) -> Vec<&str> {
        ["config", "loop", "checkpoint", "restarts"]
            .iter()
            .map(|part| answer[part]["status"].as_str().unwrap())
            .collect()
    }

    #[test]
    fn the_four_files_give_the_shown_fields_and_nothing_else() {
        let home = Home::good();
        home.request(1, request_data(1));
        let answer = home.read();
        assert_eq!(
            answer,
            json!({
                "folder": "ok",
                "config": {"status": "ok", "state": "on", "repos": ["easy-kit"], "repos_total": 1},
                "loop": {"status": "ok", "at": "2026-11-30T05:00:00Z", "stopped": false, "running": 2, "waiting": 1,
                    "last": "r: started T1", "every": null},
                "checkpoint": {"status": "ok", "at": "2026-11-30T04:00:00Z",
                    "report": {"text": "r: started T1", "lines": null, "cut": false, "hidden": false},
                    "windows": [{"name": "r/T1", "repo": "r", "ticket": "T1", "branch": "b/one", "uncommitted": 2, "state": "running", "started": null}],
                    "windows_total": 1},
                "restarts": {"status": "ok", "lines": [{"at": "2026-11-30T04:01:00Z", "window": "r/T1", "how": "resume"}]},
                "requests": {"status": "ok", "total": 1, "list": [{"id": "R1", "status": "ok", "at": "2026-11-30T04:01:00Z",
                    "state": "done", "text": "text 1\n\tmore", "answer": "answer 1",
                    "taken_at": "2026-11-30T04:50:00Z", "done_at": "2026-11-30T04:51:00Z"}]},
                "questions": {"status": "missing"},
            })
        );
        assert!(!answer.to_string().contains("MARK"));
    }

    #[test]
    fn a_missing_folder_or_home_is_missing_and_a_missing_file_is_alone() {
        let home = Home::good();
        fs::remove_file(home.file("loop.json")).unwrap();
        assert_eq!(statuses(&home.read()), ["ok", "missing", "ok", "ok"]);
        fs::remove_dir_all(home.0.join(FOLDER)).unwrap();
        for answer in [home.read(), read(None, 0)] {
            assert_eq!(answer["folder"], "missing");
            assert_eq!(statuses(&answer), ["missing"; 4]);
        }
    }

    #[test]
    fn another_version_is_unsupported_for_that_file_only() {
        let home = Home::good();
        for v in [json!(2), json!("1"), json!(null)] {
            let mut data = checkpoint_file("r");
            data["v"] = v;
            home.put("checkpoint.json", &data.to_string());
            assert_eq!(statuses(&home.read()), ["ok", "ok", "unsupported", "ok"]);
        }
        home.put(
            "restarts.jsonl",
            &format!("{}\n{{\"v\": 2}}\n", restart_line(1)),
        );
        assert_eq!(home.read()["restarts"], json!({"status": "unsupported"}));
    }

    #[test]
    fn a_missing_or_wrong_field_is_unreadable_for_that_file_only() {
        let home = Home::good();
        for (key, value) in [
            ("at", Some(json!("yesterday"))),
            ("at", Some(json!(5))),
            ("waiting", Some(json!(-1))),
            ("waiting", None),
            ("running", Some(json!("2"))),
            ("v", None),
        ] {
            let mut data = loop_file("2026-11-30T05:00:00Z");
            match value {
                Some(value) => data[key] = value,
                None => drop(data.as_object_mut().unwrap().remove(key)),
            }
            home.put("loop.json", &data.to_string());
            assert_eq!(
                statuses(&home.read()),
                ["ok", "unreadable", "ok", "ok"],
                "{data}"
            );
        }
        for text in ["", "[1]", "{\"v\": 1", "\u{feff}{}"] {
            home.put("loop.json", text);
            assert_eq!(home.read()["loop"]["status"], "unreadable", "{text}");
        }
        for state in [json!("paused"), json!(null), json!(true)] {
            let mut data = config_file();
            data["state"] = state;
            home.put("config.json", &data.to_string());
            assert_eq!(home.read()["config"]["status"], "unreadable");
        }
    }

    #[test]
    fn a_symlink_a_folder_a_big_file_and_a_foreign_owner_are_unreadable() {
        // FR-142's numbers: the sizes below are made from the constants
        assert_eq!((MAX_BYTES, TAIL_BYTES), (1_048_576, 65_536));
        let home = Home::good();
        fs::rename(home.file("loop.json"), home.file("real.json")).unwrap();
        symlink(home.file("real.json"), home.file("loop.json")).unwrap();
        fs::remove_file(home.file("restarts.jsonl")).unwrap();
        fs::create_dir(home.file("restarts.jsonl")).unwrap();
        let pad = |len: usize| {
            let text = config_file().to_string();
            text.clone() + &" ".repeat(len - text.len())
        };
        home.put("config.json", &pad(MAX_BYTES as usize));
        assert_eq!(
            statuses(&home.read()),
            ["ok", "unreadable", "ok", "unreadable"]
        );
        home.put("config.json", &pad(MAX_BYTES as usize + 1));
        assert_eq!(home.read()["config"]["status"], "unreadable");

        let home = Home::good();
        let me = fs::metadata(&home.0).unwrap().uid();
        for other in [Some(me + 1), None] {
            let answer = read_as(Some(&home.0), 0, other);
            assert_eq!(answer["folder"], "unreadable");
            assert_eq!(statuses(&answer), ["unreadable"; 4]);
            let dir = open_folder(Some(&home.0), Some(me)).ok().unwrap();
            assert!(open_file(&dir, "loop.json", other).is_err());
        }

        let linked = Home::new();
        fs::remove_dir(linked.0.join(FOLDER)).unwrap();
        symlink(home.0.join(FOLDER), linked.0.join(FOLDER)).unwrap();
        assert_eq!(linked.read()["folder"], "unreadable");
        assert_eq!(statuses(&linked.read()), ["unreadable"; 4]);
    }

    #[test]
    fn the_switch_is_on_when_missing_and_else_as_written() {
        let home = Home::good();
        for state in ["on", "off"] {
            let mut data = config_file();
            data["state"] = json!(state);
            home.put("config.json", &data.to_string());
            assert_eq!(home.read()["config"]["state"], state);
        }
    }

    #[test]
    fn the_loop_is_stopped_after_600_seconds_and_unknown_when_its_time_is_ahead() {
        let home = Home::good();
        let now = at("2026-11-30T05:00:00Z");
        for (time, stopped) in [
            ("2026-11-30T04:50:00Z", json!(false)),
            ("2026-11-30T04:49:59Z", json!(true)),
            ("2026-11-30T11:50:00+07:00", json!(false)),
            ("2026-11-30T05:01:00Z", json!(false)),
            ("2026-11-30T05:01:01Z", json!(null)),
            ("9999-12-30T00:00:00Z", json!(null)),
        ] {
            home.put("loop.json", &loop_file(time).to_string());
            assert_eq!(
                read(Some(&home.0), now)["loop"]["stopped"],
                stopped,
                "{time}"
            );
        }
        let mut data = loop_file("2026-11-30T05:00:00Z");
        data["running"] = json!(null);
        home.put("loop.json", &data.to_string());
        assert_eq!(home.read()["loop"]["running"], json!(null));
    }

    #[test]
    fn a_report_is_cut_at_4000_characters_and_hidden_characters_are_shown() {
        let home = Home::good();
        assert_eq!(
            home.report(&"é ".repeat(2000)),
            json!({"text": "é ".repeat(2000), "lines": null, "cut": false, "hidden": false})
        );
        assert_eq!(
            home.report(&"é ".repeat(2001)),
            json!({"text": "é ".repeat(2000), "lines": null, "cut": true, "hidden": false})
        );
        assert_eq!(
            home.report("a\u{202e}b\u{1b}")["text"],
            "a\\u{202e}b\\u{1b}"
        );
    }

    #[test]
    fn a_secret_anywhere_in_the_report_hides_all_of_it_and_nothing_else() {
        let home = Home::good();
        let hidden = json!({"text": null, "lines": null, "cut": false, "hidden": true});
        assert_eq!(home.report("key sk-abc123"), hidden);
        assert_eq!(home.report(r"r: the key is\nsk-abc123"), hidden);
        assert_eq!(
            home.report(&format!("{}sk-abc123", "x ".repeat(2500))),
            hidden
        );
        assert_eq!(home.report("key s\u{200b}k-abc123"), hidden);
        let answer = home.read();
        assert_eq!(statuses(&answer), ["ok"; 4]);
        assert_eq!(answer["checkpoint"]["windows"][0]["name"], "r/T1");
    }

    #[test]
    fn report_lines_are_sent_one_by_one_as_written() {
        let home = Home::good();
        let lines = json!(["r: x; y", r"q: failed: C:\new", "a\u{202e}b"]);
        assert_eq!(
            home.lines("r: x", lines)["report"],
            json!({"text": "r: x", "lines": ["r: x; y", r"q: failed: C:\new", "a\\u{202e}b"], "cut": false, "hidden": false})
        );
        assert_eq!(home.lines("", json!([]))["report"]["lines"], json!([]));
    }

    #[test]
    fn report_lines_share_one_cut_of_4000_characters() {
        let home = Home::good();
        let half = "é ".repeat(1000);
        // a line break counts as one character
        let fits = json!([half, "-".repeat(1999)]);
        let report = home.lines("r", fits.clone())["report"].clone();
        assert_eq!((&report["lines"], &report["cut"]), (&fits, &json!(false)));
        let report = home.lines("r", json!([half, "-".repeat(2000), "y"]))["report"].clone();
        assert_eq!((&report["lines"], &report["cut"]), (&fits, &json!(true)));
        // the lines fit and the text does not: still cut
        let report = home.lines(&"x ".repeat(2001), json!(["r"]))["report"].clone();
        assert_eq!(
            (&report["lines"], &report["cut"]),
            (&json!(["r"]), &json!(true))
        );
        let many = home.lines("r", json!(vec![""; 10_000]))["report"].clone();
        assert!(many["lines"].as_array().unwrap().len() <= MAX_REPORT_CHARS + 1);
        assert_eq!(many["cut"], true);
    }

    #[test]
    fn a_secret_only_in_report_lines_hides_the_text_and_the_lines() {
        let home = Home::good();
        let hidden = json!({"text": null, "lines": null, "cut": false, "hidden": true});
        for lines in [
            json!(["r: key sk-abc123"]),
            json!(["r: the key is", "s\u{200b}k-abc123"]),
            json!(["x ".repeat(2500), "key sk-abc123"]),
        ] {
            let answer = home.lines("r: fine", lines);
            assert_eq!(answer["report"], hidden);
            assert_eq!(answer["windows"][0]["name"], "r/T1");
        }
        // and a secret only in the text, past the cut
        let text = format!("{}sk-abc123", "x ".repeat(2500));
        assert_eq!(home.lines(&text, json!(["r: fine"]))["report"], hidden);
    }

    #[test]
    fn report_lines_that_are_no_list_of_strings_make_only_the_checkpoint_unreadable() {
        let home = Home::good();
        for lines in [json!("r: x"), json!(["r: x", 1]), json!({}), json!(null)] {
            assert_eq!(
                home.lines("r", lines.clone()),
                json!({"status": "unreadable"}),
                "{lines}"
            );
            assert_eq!(statuses(&home.read()), ["ok", "ok", "unreadable", "ok"]);
        }
    }

    #[test]
    fn windows_and_repos_stop_at_100_and_say_how_many_there_are() {
        let home = Home::good();
        let mut data = checkpoint_file("r");
        data["windows"] = (0..101).map(|i| window(&format!("r/{i}"))).collect();
        home.put("checkpoint.json", &data.to_string());
        let mut data = config_file();
        data["repos"] = (0..101).map(|i| json!({"name": format!("r{i}")})).collect();
        home.put("config.json", &data.to_string());
        let answer = home.read();
        for (part, list) in [("checkpoint", "windows"), ("config", "repos")] {
            assert_eq!(answer[part][list].as_array().unwrap().len(), 100);
            assert_eq!(answer[part][format!("{list}_total")], 101);
        }
    }

    #[test]
    fn a_window_may_have_nulls_and_its_names_are_one_visible_line() {
        let home = Home::good();
        let mut data = checkpoint_file("r");
        let w = &mut data["windows"][0];
        (w["ticket"], w["branch"], w["uncommitted"]) = (json!(null), json!(null), json!(null));
        w["state"] = json!("lost");
        w["name"] = json!("r\n\u{202e}x");
        home.put("checkpoint.json", &data.to_string());
        assert_eq!(
            home.read()["checkpoint"]["windows"][0],
            json!({"name": "r\\u{a}\\u{202e}x", "repo": "r", "ticket": null, "branch": null, "uncommitted": null, "state": "lost", "started": null})
        );
        data["windows"][0].as_object_mut().unwrap().remove("branch");
        home.put("checkpoint.json", &data.to_string());
        assert_eq!(home.read()["checkpoint"]["status"], "unreadable");
    }

    #[test]
    fn a_name_that_looks_like_a_secret_is_hidden_alone_in_every_place() {
        let home = Home::good();
        let mut checkpoint = checkpoint_file("r: started T1");
        checkpoint["windows"] = json!([window("r/T1"), window("r/T2")]);
        let mut config = config_file();
        config["repos"] = json!([{"name": "easy-kit"}, {"name": "easy-brain"}]);
        let files = [
            ("checkpoint.json", checkpoint),
            ("config.json", config),
            ("restarts.jsonl", restart_line(1).parse().unwrap()),
        ];
        let put = |file: &str, data: &Value| home.put(file, &format!("{data}\n"));
        files.iter().for_each(|(file, data)| put(file, data));
        let before = home.read();
        for (file, there, shown) in [
            (0, "/windows/0/name", "/checkpoint/windows/0/name"),
            (0, "/windows/0/repo", "/checkpoint/windows/0/repo"),
            (0, "/windows/0/ticket", "/checkpoint/windows/0/ticket"),
            (0, "/windows/0/branch", "/checkpoint/windows/0/branch"),
            (1, "/repos/0/name", "/config/repos/0"),
            (2, "/window", "/restarts/lines/0/window"),
        ] {
            let (file, good) = &files[file];
            let mut data = good.clone();
            *data.pointer_mut(there).unwrap() = json!("r/sk-abc123");
            put(file, &data);
            let mut want = before.clone();
            *want.pointer_mut(shown).unwrap() = json!({"hidden": true});
            assert_eq!(home.read(), want, "{there}");
            put(file, good);
        }
    }

    #[test]
    fn the_whole_name_is_checked_and_a_normal_name_is_shown() {
        let home = Home::good();
        let branch = |name: &str| {
            let mut data = checkpoint_file("r");
            data["windows"][0]["branch"] = json!(name);
            home.put("checkpoint.json", &data.to_string());
            home.read()["checkpoint"]["windows"][0]["branch"].clone()
        };
        for secret in [
            "fix/ghp_abc123",
            "s\u{200b}k-abc123",
            "x\nsk-abc123",
            &format!("{}sk-abc123", "é-".repeat(150)),
            &format!("{}s\u{200b}k-abc123", "é-".repeat(150)),
        ] {
            assert_eq!(branch(secret), json!({"hidden": true}), "{secret}");
        }
        for name in [
            "fix/t400-gate-score-any-column",
            "personal-agentic-claude/T400",
            "backup-875a4fb0",
            "task-12",
        ] {
            assert_eq!(branch(name), name);
        }
        assert_eq!(branch(&"é-".repeat(151)), "é-".repeat(150));
    }

    #[test]
    fn restarts_are_the_newest_10_good_whole_lines() {
        let home = Home::good();
        let mut lines: Vec<String> = (0..12).map(restart_line).collect();
        lines.insert(11, "{\"v\": 1, \"at\": \"2026".into());
        lines.insert(5, "{\"v\": 1}".into());
        home.put(
            "restarts.jsonl",
            &format!("{}\n{}", lines.join("\n"), restart_line(59)),
        );
        let answer = home.read();
        let shown: Vec<&str> = answer["restarts"]["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| &l["at"].as_str().unwrap()[14..16])
            .collect();
        assert_eq!(
            shown,
            ["11", "10", "09", "08", "07", "06", "05", "04", "03", "02"]
        );
        for text in ["", "\n", "half a line"] {
            home.put("restarts.jsonl", text);
            assert_eq!(
                home.read()["restarts"],
                json!({"status": "ok", "lines": []})
            );
        }
    }

    #[test]
    fn only_the_last_64_kib_of_the_restarts_are_read() {
        let home = Home::good();
        let last = restart_line(2) + "\n";
        // the line before the tail is of another version: reading it would make the file unsupported
        let pad = |n: usize| format!("{{\"v\": 2}}\n{}\n{last}", "x".repeat(n));
        home.put("restarts.jsonl", &pad(TAIL_BYTES as usize));
        assert_eq!(
            home.read()["restarts"]["lines"].as_array().unwrap().len(),
            1
        );
        // a file over the 1 MiB cap of the others still answers
        home.put("restarts.jsonl", &pad(MAX_BYTES as usize));
        assert_eq!(
            home.read()["restarts"]["lines"].as_array().unwrap().len(),
            1
        );
        // a tail that starts exactly at a line's start keeps that line
        let line = restart_line(3) + "\n";
        let fill = TAIL_BYTES as usize - line.len() - last.len() - 1;
        home.put(
            "restarts.jsonl",
            &format!("{{\"v\": 2}}\n{line}{}\n{last}", "x".repeat(fill)),
        );
        assert_eq!(
            home.read()["restarts"]["lines"].as_array().unwrap().len(),
            2
        );
    }

    // ---- T148: the requests (FR-148) ----

    #[test]
    fn the_newest_20_requests_are_read_and_a_bad_one_is_alone() {
        let home = Home::good();
        for n in 1..=25 {
            home.request(n, request_data(n));
        }
        home.put("requests/R25.json", "{\"v\": 1");
        fs::rename(home.file("requests/R24.json"), home.file("real.json")).unwrap();
        symlink(home.file("real.json"), home.file("requests/R24.json")).unwrap();
        let mut newer = request_data(23);
        newer["v"] = json!(2);
        home.request(23, newer);
        // no request: easy-brain never gives such a name
        for name in [
            "R2x.json",
            "R026.json",
            "R+27.json",
            "R0.json",
            "R28.json.tmp",
            "r29.json",
            "R.json",
            "R99999999999999999999.json",
        ] {
            home.put(&format!("requests/{name}"), &request_data(1).to_string());
        }
        let answer = home.read()["requests"].clone();
        assert_eq!(
            (&answer["status"], &answer["total"]),
            (&json!("ok"), &json!(25))
        );
        let list = answer["list"].as_array().unwrap();
        let ids: Vec<String> = (6..=25).rev().map(|n| format!("R{n}")).collect();
        assert_eq!(
            list.iter()
                .map(|r| r["id"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ids
        );
        assert_eq!(list[0], json!({"id": "R25", "status": "unreadable"}));
        assert_eq!(list[1], json!({"id": "R24", "status": "unreadable"}));
        assert_eq!(list[2], json!({"id": "R23", "status": "unsupported"}));
        for (i, item) in list.iter().enumerate().skip(3) {
            assert_eq!(
                (&item["status"], &item["text"]),
                (&json!("ok"), &json!(format!("text {}\n\tmore", 25 - i)))
            );
        }
        assert!(!answer.to_string().contains("MARK"));
    }

    #[test]
    fn a_request_with_a_wrong_field_is_unreadable_and_one_that_waits_has_no_answer() {
        let home = Home::good();
        for (key, value) in [
            ("id", json!("R2")),
            ("at", json!("now")),
            ("state", json!("new")),
            ("text", json!("")),
            ("text", json!(1)),
            ("text", json!("é".repeat(8_001))),
            ("answer", json!("")),
            ("answer", json!(false)),
        ] {
            let mut data = request_data(1);
            data[key] = value;
            home.request(1, data);
            assert_eq!(
                home.read()["requests"]["list"],
                json!([{"id": "R1", "status": "unreadable"}]),
                "{key}"
            );
        }
        let mut data = request_data(1);
        data.as_object_mut().unwrap().remove("answer");
        home.request(1, data.clone());
        assert_eq!(home.read()["requests"]["list"][0]["status"], "unreadable");
        for state in ["sent", "taken"] {
            (data["state"], data["answer"]) = (json!(state), json!(null));
            data["text"] = json!("é".repeat(8_000));
            home.request(1, data.clone());
            assert_eq!(
                home.read()["requests"]["list"][0],
                json!({"id": "R1", "status": "ok", "at": "2026-11-30T04:01:00Z", "state": state, "text": "é".repeat(8_000), "answer": null,
                       "taken_at": "2026-11-30T04:50:00Z", "done_at": "2026-11-30T04:51:00Z"})
            );
        }
        assert_eq!(statuses(&home.read()), ["ok"; 4]);
    }

    #[test]
    fn a_secret_in_a_text_or_an_answer_hides_only_that_one() {
        let home = Home::good();
        let hidden = json!({"hidden": true});
        for secret in [
            "use sk-abc123".to_string(),
            "the key is\ns\u{200b}k-abc123".into(),
            "the key:\ts\u{200b}k-abc123".into(),
            format!("{}sk-abc123", "x ".repeat(3_900)),
        ] {
            for (key, other) in [("text", "answer"), ("answer", "text")] {
                let mut data = request_data(1);
                data[key] = json!(secret);
                home.request(1, data);
                let item = home.read()["requests"]["list"][0].clone();
                assert_eq!(item[key], hidden, "{secret}");
                assert!(item[other].is_string());
                assert_eq!(
                    (&item["id"], &item["at"], &item["state"]),
                    (&json!("R1"), &json!("2026-11-30T04:01:00Z"), &json!("done"))
                );
            }
        }
        let mut data = request_data(1);
        data["text"] = json!("a\u{202e}b\u{1b}");
        home.request(1, data);
        assert_eq!(
            home.read()["requests"]["list"][0]["text"],
            "a\\u{202e}b\\u{1b}"
        );
    }

    #[test]
    fn no_requests_folder_is_missing_and_one_that_is_not_real_is_unreadable() {
        let home = Home::good();
        let part = || home.read()["requests"].clone();
        assert_eq!(part(), json!({"status": "missing"}));
        fs::create_dir(home.file("elsewhere")).unwrap();
        symlink(home.file("elsewhere"), home.file("requests")).unwrap();
        assert_eq!(part(), json!({"status": "unreadable"}));
        fs::remove_file(home.file("requests")).unwrap();
        home.put("requests", "a file");
        assert_eq!(part(), json!({"status": "unreadable"}));
        fs::remove_file(home.file("requests")).unwrap();
        fs::create_dir(home.file("requests")).unwrap();
        assert_eq!(part(), json!({"status": "ok", "list": [], "total": 0}));
        assert_eq!(statuses(&home.read()), ["ok"; 4]);
        assert_eq!(read(None, 0)["requests"], json!({"status": "missing"}));
    }

    // ---- T149: the questions (FR-149) ----

    /// The name easy-brain gives a content: 64-bit FNV-1a of its eight fields as one JSON list.
    fn named(mut data: Value) -> Value {
        let content: Vec<&Value> = [
            "repo",
            "ticket",
            "question",
            "options",
            "recommended",
            "owner_only",
            "prompt",
            "command",
        ]
        .iter()
        .map(|key| &data[*key])
        .collect();
        let hash = json!(content)
            .to_string()
            .bytes()
            .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
            });
        data["hash"] = json!(format!("{hash:016x}"));
        data
    }

    /// The example of easy-brain's `docs/format.md`, open.
    fn question_data(n: u64) -> Value {
        json!({"v": 1, "id": format!("Q{n}"), "repo": "easy-kit", "ticket": "T400", "window": "easy-kit/T400",
               "question": "Build the simpler rule, or drop T400?", "options": ["Build the simpler rule", "Drop T400"],
               "recommended": 1, "owner_only": false, "prompt": null, "command": null, "hash": "221d663b33be9e86",
               "since": format!("2026-12-03T05:{n:02}:00Z"), "state": "open", "option": null, "answer": null,
               "answered_at": null, "closed_at": null})
    }

    fn with(n: u64, changes: &[(&str, Value)]) -> Value {
        let mut data = question_data(n);
        for (key, value) in changes {
            data[*key] = value.clone();
        }
        named(data)
    }

    fn permission(command: Value) -> Value {
        with(
            1,
            &[
                (
                    "question",
                    json!("easy-kit/T400 asks to run this command. Run it?"),
                ),
                (
                    "options",
                    json!([
                        "Yes, run it this once",
                        "No, do not run it",
                        "I look at the window myself"
                    ]),
                ),
                ("recommended", json!(null)),
                ("prompt", json!("PROMPTMARK")),
                ("command", command),
            ],
        )
    }

    impl Home {
        fn question(&self, n: u64, data: &Value) {
            fs::create_dir_all(self.file("questions")).unwrap();
            self.put(&format!("questions/Q{n}.json"), &data.to_string());
        }

        fn questions(&self) -> Value {
            self.read()["questions"].clone()
        }

        /// The one card after `data` was written as Q1.
        fn card(&self, data: &Value) -> Value {
            self.question(1, data);
            let questions = self.questions();
            assert_eq!(questions["unread"], 0, "{data}");
            questions["list"][0].clone()
        }
    }

    fn ids(questions: &Value) -> Vec<&str> {
        questions["list"]
            .as_array()
            .unwrap()
            .iter()
            .map(|q| q["id"].as_str().unwrap())
            .collect()
    }

    fn numbers_of(card: &Value) -> Vec<u64> {
        card["options"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| o["n"].as_u64().unwrap())
            .collect()
    }

    #[test]
    fn a_question_gives_the_shown_fields_and_nothing_else() {
        let home = Home::good();
        let mut data = with(1, &[("prompt", json!("PROMPTMARK"))]);
        data["window"] = json!("WINDOWMARK");
        assert_eq!(
            home.card(&data),
            json!({"id": "Q1", "hash": data["hash"], "repo": "easy-kit", "ticket": "T400", "since": "2026-12-03T05:01:00Z",
                   "answered_at": null, "state": "open", "hidden": false, "owner_only": false, "permission": true,
                   "question": "Build the simpler rule, or drop T400?",
                   "options": [{"n": 1, "text": "Build the simpler rule"}, {"n": 2, "text": "Drop T400"}],
                   "recommended": 1, "command": null, "exact": false, "answer": null})
        );
        assert!(!home.read().to_string().contains("MARK"));
        // the hash of easy-brain's own example is the one this reader works out
        let card = home.card(&question_data(1));
        assert_eq!(
            (&card["hash"], &card["permission"]),
            (&json!("221d663b33be9e86"), &json!(false))
        );
    }

    #[test]
    fn open_questions_come_the_oldest_first_and_closed_ones_never() {
        let home = Home::good();
        home.question(2, &with(2, &[("since", json!("2026-12-03T06:00:00Z"))]));
        home.question(10, &with(10, &[("since", json!("2026-12-03T05:30:00Z"))]));
        home.question(
            7,
            &with(7, &[("since", json!("2026-12-03T11:00:00+07:00"))]),
        );
        home.question(
            8,
            &with(
                8,
                &[
                    ("state", json!("answered")),
                    ("option", json!(2)),
                    ("answered_at", json!("2026-12-03T07:00:00Z")),
                ],
            ),
        );
        home.question(
            9,
            &with(
                9,
                &[
                    ("state", json!("closed")),
                    ("closed_at", json!("2026-12-03T07:00:00Z")),
                ],
            ),
        );
        let questions = home.questions();
        assert_eq!(ids(&questions), ["Q7", "Q8", "Q10", "Q2"]);
        assert_eq!(
            (
                &questions["status"],
                &questions["open"],
                &questions["unread"]
            ),
            (&json!("ok"), &json!(3), &json!(0))
        );
        assert_eq!(
            (
                &questions["list"][1]["state"],
                &questions["list"][1]["answer"]
            ),
            (&json!("answered"), &json!("Drop T400"))
        );
    }

    #[test]
    fn an_answer_in_the_owners_words_is_shown_unless_it_looks_like_a_secret() {
        let home = Home::good();
        for (answer, shown) in [
            ("neither:\n\twait", json!("neither:\n\twait")),
            ("use sk-abc123", json!({"hidden": true})),
        ] {
            let data = with(
                1,
                &[
                    ("state", json!("answered")),
                    ("answer", json!(answer)),
                    ("answered_at", json!("2026-12-03T07:00:00Z")),
                ],
            );
            assert_eq!(home.card(&data)["answer"], shown);
        }
    }

    #[test]
    fn at_most_50_questions_are_sent_open_ones_first_and_the_open_ones_are_counted() {
        let home = Home::good();
        let at = |n: u64| json!(format!("2026-12-03T{:02}:{:02}:00Z", 5 + n / 60, n % 60));
        for n in 1..=3 {
            let done = [
                ("since", at(n)),
                ("state", json!("answered")),
                ("option", json!(1)),
                ("answered_at", at(70)),
            ];
            home.question(n, &with(n, &done));
        }
        for n in 4..=51 {
            home.question(n, &with(n, &[("since", at(n))]));
        }
        let questions = home.questions();
        assert_eq!(
            (ids(&questions).len(), &questions["open"]),
            (50, &json!(48))
        );
        assert_eq!(ids(&questions)[..4], ["Q1", "Q2", "Q4", "Q5"]);
        for n in 52..=60 {
            home.question(n, &with(n, &[("since", at(n))]));
        }
        let questions = home.questions();
        assert_eq!(questions["open"], 57);
        let want: Vec<String> = (4..=53).map(|n| format!("Q{n}")).collect();
        assert_eq!(ids(&questions), want);
    }

    #[test]
    fn a_bad_question_file_is_counted_and_hides_no_other() {
        let home = Home::good();
        home.question(1, &question_data(1));
        for (key, value) in [
            ("v", json!(2)),
            ("id", json!("Q3")),
            ("repo", json!("")),
            ("ticket", json!("")),
            ("question", json!("")),
            ("question", json!("é ".repeat(4_001))),
            ("options", json!(["a", ""])),
            ("options", json!("a")),
            ("recommended", json!("1")),
            ("owner_only", json!(null)),
            ("prompt", json!("")),
            ("command", json!(1)),
            ("since", json!("now")),
            ("state", json!("new")),
            ("option", json!("1")),
            ("answer", json!("")),
        ] {
            home.question(2, &with(2, &[(key, value)]));
            let questions = home.questions();
            assert_eq!(
                (ids(&questions), &questions["unread"]),
                (vec!["Q1"], &json!(1)),
                "{key}"
            );
        }
        // a content that is not the one its hash names
        let mut data = question_data(2);
        data["question"] = json!("Delete T400?");
        home.question(2, &data);
        assert_eq!(home.questions()["unread"], 1);
        home.put("questions/Q2.json", "{");
        fs::write(home.file("real.json"), question_data(3).to_string()).unwrap();
        symlink(home.file("real.json"), home.file("questions/Q3.json")).unwrap();
        for name in ["Q04.json", "Q0.json", "R5.json", "q6.json", "Q7.json.tmp"] {
            home.put(&format!("questions/{name}"), "{");
        }
        let questions = home.questions();
        assert_eq!(
            (ids(&questions), &questions["unread"], &questions["open"]),
            (vec!["Q1"], &json!(2), &json!(1))
        );
        assert_eq!(statuses(&home.read()), ["ok"; 4]);
    }

    #[test]
    fn a_secret_in_any_text_of_a_question_hides_all_but_its_place_and_time() {
        let home = Home::good();
        let key = "use sk-abc123";
        for (name, value) in [
            ("question", json!(key)),
            ("question", json!("the key is\ns\u{200b}k-abc123")),
            ("options", json!(["fine", key])),
            ("command", json!(format!("echo {}", "ab12".repeat(10)))),
        ] {
            let mut data = permission(json!("ls"));
            data[name] = value;
            let data = named(data);
            assert_eq!(
                home.card(&data),
                json!({"id": "Q1", "repo": "easy-kit", "ticket": "T400", "since": "2026-12-03T05:01:00Z", "hidden": true}),
                "{name}"
            );
            assert_eq!(home.questions()["open"], 1);
        }
        for (name, other) in [("repo", "ticket"), ("ticket", "repo")] {
            let card = home.card(&with(1, &[(name, json!("sk-abc123"))]));
            assert_eq!(
                (&card["hidden"], &card[name], card[other].is_string()),
                (&json!(true), &json!({"hidden": true}), true)
            );
            assert_eq!(card.as_object().unwrap().len(), 5);
        }
        // one that is answered needs nothing more from the owner
        let mut data = with(1, &[("question", json!(key))]);
        (data["state"], data["option"]) = (json!("answered"), json!(1));
        home.question(1, &data);
        assert_eq!(
            home.questions(),
            json!({"status": "ok", "list": [], "open": 0, "unread": 0})
        );
    }

    #[test]
    fn a_yes_is_offered_only_for_a_command_that_is_shown_whole_and_as_it_is() {
        let home = Home::good();
        let long = "ls -a; ".repeat(1_142) + "ls -al";
        assert_eq!(long.chars().count(), 8_000);
        for command in ["cargo test\n\tb  c", &long] {
            let card = home.card(&permission(json!(command)));
            assert_eq!(
                (&card["command"], &card["exact"]),
                (&json!(command), &json!(true))
            );
            assert_eq!(numbers_of(&card), [1, 2, 3]);
        }
        for (command, shown) in [
            (json!(null), json!(null)),
            (json!("ls \u{202e}x"), json!("ls \\u{202e}x")),
            (json!("ls\r"), json!("ls\\u{d}")),
            (json!("ls\u{a0}x"), json!("ls\u{a0}x")),
            (json!("ls\u{2800}x"), json!("ls\u{2800}x")),
            (json!(format!("{long}!")), json!(long)),
        ] {
            let card = home.card(&permission(command));
            assert_eq!((&card["command"], &card["exact"]), (&shown, &json!(false)));
            assert_eq!(numbers_of(&card), [2, 3]);
        }
        for yes in [
            "yes",
            "Yes!",
            " YES, run it",
            "Y\u{200b}es, run it",
            "(Yes)",
        ] {
            let mut data = permission(json!(null));
            data["options"][1] = json!(yes);
            data["recommended"] = json!(2);
            let card = home.card(&named(data));
            assert_eq!(numbers_of(&card), [3], "{yes}");
            assert_eq!(card["recommended"], json!(null));
        }
        // only a permission question is about a command
        let card = home.card(&with(1, &[("options", json!(["Yes, merge it", "No"]))]));
        assert_eq!(numbers_of(&card), [1, 2]);
    }

    #[test]
    fn a_recommended_number_that_names_no_option_marks_none() {
        let home = Home::good();
        for (recommended, shown) in [
            (json!(2), json!(2)),
            (json!(null), json!(null)),
            (json!(0), json!(null)),
            (json!(3), json!(null)),
        ] {
            let card = home.card(&with(1, &[("recommended", recommended)]));
            assert_eq!(card["recommended"], shown);
        }
        let card = home.card(&with(
            1,
            &[
                ("options", json!([])),
                ("recommended", json!(null)),
                ("ticket", json!(null)),
            ],
        ));
        assert_eq!(
            (&card["options"], &card["ticket"]),
            (&json!([]), &json!(null))
        );
    }

    #[test]
    fn no_questions_folder_is_missing_and_one_that_is_not_real_is_unreadable() {
        let home = Home::good();
        assert_eq!(home.questions(), json!({"status": "missing"}));
        fs::create_dir(home.file("elsewhere")).unwrap();
        symlink(home.file("elsewhere"), home.file("questions")).unwrap();
        assert_eq!(home.questions(), json!({"status": "unreadable"}));
        fs::remove_file(home.file("questions")).unwrap();
        fs::create_dir(home.file("questions")).unwrap();
        assert_eq!(
            home.questions(),
            json!({"status": "ok", "list": [], "open": 0, "unread": 0})
        );
        assert_eq!(read(None, 0)["questions"], json!({"status": "missing"}));
    }

    // ---- T150: start and stop (FR-150) ----

    /// A home with the repos `r` and `-r`, and these windows.
    fn with_windows(windows: &[Value]) -> Home {
        let home = Home::good();
        let mut config = config_file();
        config["repos"] = json!([{"name": "r"}, {"name": "-r"}, {"name": "sk-abc123"}]);
        home.put("config.json", &config.to_string());
        let mut data = checkpoint_file("r");
        data["windows"] = json!(windows);
        home.put("checkpoint.json", &data.to_string());
        home
    }

    /// `r/T1`, running since 1764800000, with these changes.
    fn started_window(changes: Value) -> Value {
        let mut window = window("r/T1");
        window["started"] = json!(1_764_800_000);
        let changes = changes.as_object().unwrap().clone();
        window.as_object_mut().unwrap().extend(changes);
        window
    }

    fn aim(home: &Home, name: &str, started: u64, run: bool) -> Result<Aim, NoAim> {
        takes_aim(Some(&home.0), name, started, run)
    }

    #[test]
    fn a_window_has_its_start_time_and_an_old_file_or_null_has_none() {
        for (started, want) in [
            (json!(1_764_800_000), json!(1_764_800_000)),
            (json!(null), json!(null)),
        ] {
            let home = with_windows(&[started_window(json!({"started": started}))]);
            assert_eq!(home.read()["checkpoint"]["windows"][0]["started"], want);
        }
        let home = with_windows(&[started_window(json!({"started": "now"}))]);
        assert_eq!(home.read()["checkpoint"], json!({"status": "unreadable"}));
    }

    #[test]
    fn a_window_of_the_file_is_stopped_while_it_runs_and_started_while_it_is_stopped() {
        let found = |ticket: Option<&str>| {
            Ok(Aim {
                repo: "r".into(),
                ticket: ticket.map(String::from),
                started: 1_764_800_000,
            })
        };
        let repo = json!({"name": "r", "ticket": null});
        for (state, run) in [("running", false), ("stopped", true)] {
            let mut alone = started_window(repo.clone());
            alone["state"] = json!(state);
            let home = with_windows(&[started_window(json!({"state": state})), alone]);
            assert_eq!(aim(&home, "r/T1", 1_764_800_000, run), found(Some("T1")));
            assert_eq!(aim(&home, "r", 1_764_800_000, run), found(None));
            let wrong = if run {
                NoAim::NotRunning
            } else {
                NoAim::NotStopped
            };
            assert_eq!(aim(&home, "r", 1_764_800_000, !run), Err(wrong));
        }
    }

    #[test]
    fn a_window_that_is_not_the_one_the_owner_saw_is_refused() {
        let now = 1_764_800_000;
        for (changes, name, started, run, want) in [
            (json!({}), "r/T2", now, false, NoAim::Gone),
            (json!({}), "", now, false, NoAim::Gone),
            (json!({}), "r/T1", now - 1, false, NoAim::Replaced),
            (
                json!({"state": "stopped"}),
                "r/T1",
                now - 1,
                true,
                NoAim::Replaced,
            ),
            (json!({"started": null}), "r/T1", 0, false, NoAim::Replaced),
            (
                json!({"state": "lost"}),
                "r/T1",
                now,
                false,
                NoAim::NotRunning,
            ),
            (
                json!({"state": "ended"}),
                "r/T1",
                now,
                false,
                NoAim::NotRunning,
            ),
            (
                json!({"state": "lost"}),
                "r/T1",
                now,
                true,
                NoAim::NotStopped,
            ),
            (
                json!({"state": "ended"}),
                "r/T1",
                now,
                true,
                NoAim::NotStopped,
            ),
            (
                json!({"name": "-r/T1", "repo": "-r"}),
                "-r/T1",
                now,
                false,
                NoAim::BadName,
            ),
            (
                json!({"name": "x/T1", "repo": "x"}),
                "x/T1",
                now,
                false,
                NoAim::BadName,
            ),
            (
                json!({"name": "r/-T1", "ticket": "-T1"}),
                "r/-T1",
                now,
                false,
                NoAim::BadName,
            ),
            (
                json!({"name": "r/T 1", "ticket": "T 1"}),
                "r/T 1",
                now,
                false,
                NoAim::BadName,
            ),
            (
                json!({"name": "r/", "ticket": ""}),
                "r/",
                now,
                false,
                NoAim::BadName,
            ),
            (json!({"ticket": "T9"}), "r/T1", now, false, NoAim::BadName),
            (
                json!({"name": "sk-abc123", "repo": "sk-abc123", "ticket": null}),
                "sk-abc123",
                now,
                false,
                NoAim::Hidden,
            ),
            (
                json!({"name": "r/sk-abc123", "ticket": "sk-abc123"}),
                "r/sk-abc123",
                now,
                false,
                NoAim::Hidden,
            ),
        ] {
            let home = with_windows(&[started_window(changes.clone())]);
            assert_eq!(
                aim(&home, name, started, run),
                Err(want),
                "{changes} {name}"
            );
        }
        let home = with_windows(&[started_window(json!({}))]);
        home.put("checkpoint.json", "{");
        assert_eq!(aim(&home, "r/T1", now, false), Err(NoAim::Unread));
    }

    #[test]
    fn a_paused_brain_starts_no_window_and_still_stops_one() {
        for (state, run, want) in [
            ("stopped", true, Err(NoAim::Paused)),
            ("running", false, Ok(())),
        ] {
            let home = with_windows(&[started_window(json!({"state": state}))]);
            let config = json!({"v": 1, "state": "off", "repos": [{"name": "r"}]});
            home.put("config.json", &config.to_string());
            assert_eq!(aim(&home, "r/T1", 1_764_800_000, run).map(|_| ()), want);
            home.put("config.json", "{");
            assert_eq!(aim(&home, "r/T1", 1_764_800_000, run), Err(NoAim::Unread));
        }
    }

    #[test]
    fn the_state_of_a_window_is_read_back_by_its_name() {
        let home = with_windows(&[started_window(json!({"state": "stopped"}))]);
        assert_eq!(
            window_state(Some(&home.0), "r/T1"),
            Ok(Some("stopped".into()))
        );
        assert_eq!(window_state(Some(&home.0), "r/T2"), Ok(None));
        home.put("checkpoint.json", "{");
        assert_eq!(window_state(Some(&home.0), "r/T1"), Err(Bad::Unreadable));
    }

    #[test]
    fn the_chat_program_is_the_file_name_of_claude_path_else_claude() {
        let home = Home::good();
        for (path, want) in [
            (json!("/opt/x/claude-next"), Some("claude-next")),
            (json!(null), Some("claude")),
            (json!("/"), None),
            (json!("claude"), None),
            (json!(5), None),
        ] {
            let mut data = config_file();
            data["claude_path"] = path;
            home.put("config.json", &data.to_string());
            assert_eq!(chat_program(Some(&home.0)).as_deref(), want, "{data}");
        }
        home.put("config.json", "{");
        assert_eq!(chat_program(Some(&home.0)), None);
        fs::remove_file(home.file("config.json")).unwrap();
        assert_eq!(chat_program(Some(&home.0)).as_deref(), Some("claude"));
    }

    // ---- T184: the loop's last line and interval, `easy-brain next`, an action's printed lines (FR-161, DDR-0014) ----

    #[test]
    fn the_loop_gives_its_last_line_capped_and_checked_and_its_interval() {
        let home = Home::good();
        let mut data = loop_file("2026-11-30T05:00:00Z");
        data["every"] = json!(120);
        data["last"] = json!(format!("{}\u{202e}", "word ".repeat(50)));
        home.put("loop.json", &data.to_string());
        let part = home.read()["loop"].clone();
        assert_eq!(part["every"], 120);
        let last = part["last"].as_str().unwrap();
        assert_eq!(last.chars().count(), 200, "{last}");
        data["last"] =
            json!("r: waiting for the owner: sk-ant-api03-abcdefghijklmnopqrstuvwxyz0123456789");
        home.put("loop.json", &data.to_string());
        let part = home.read()["loop"].clone();
        assert_eq!(part["last"], json!({"hidden": true}));
        assert!(!part.to_string().contains("sk-ant"), "{part}");
        // an older easy-brain: no `every`, no `last`, or of another type: null, and the rest stands
        for (key, value) in [
            ("every", Value::Null),
            ("last", Value::Null),
            ("every", json!("5")),
            ("last", json!(5)),
        ] {
            let mut data = loop_file("2026-11-30T05:00:00Z");
            data[key] = value;
            home.put("loop.json", &data.to_string());
            let part = home.read()["loop"].clone();
            assert_eq!(part["status"], "ok", "{key}");
            assert_eq!(part[key], Value::Null, "{key}");
        }
    }

    #[test]
    fn the_loop_is_stopped_after_two_intervals_but_never_before_600_s_as_easy_brain_reads_it() {
        let home = Home::good();
        let now = at("2026-11-30T05:00:00Z");
        for (every, time, stopped) in [
            // easy-brain `docs/format.md`: twice `every`, but never less than 600 s
            (60, "2026-11-30T04:57:59Z", false),
            (60, "2026-11-30T04:50:00Z", false),
            (60, "2026-11-30T04:49:59Z", true),
            (900, "2026-11-30T04:30:00Z", false),
            (900, "2026-11-30T04:29:59Z", true),
            (0, "2026-11-30T04:50:00Z", false),
            (0, "2026-11-30T04:49:59Z", true),
        ] {
            let mut data = loop_file(time);
            data["every"] = json!(every);
            home.put("loop.json", &data.to_string());
            assert_eq!(
                read(Some(&home.0), now)["loop"]["stopped"],
                stopped,
                "{every} {time}"
            );
        }
    }

    const NEXT: &str = "ready:
P1  r  T12  Brain records: memory
P?  r  T13  Unknown priority  with two spaces
P2  gone  T14  Not registered
P3  r  ../x  Bad id
P0  r  T15  key sk-ant-api03-abcdefghijklmnopqrstuvwxyz0123456789

held:
r  T20  Sync -- notes -- waits: T19 is In Progress
r  T21  Hidden why -- waits: sk-ant-api03-abcdefghijklmnopqrstuvwxyz0123456789

lost:
r  T30  Live panel -- In Progress with no running window: `easy-brain recover` reopens it when an outage lost it; an ended window is read and replaced as Step 2 says

boards (last updated):
r  2026-12-19
";

    fn names() -> Vec<String> {
        vec!["r".into(), "-x".into()]
    }

    #[test]
    fn next_gives_typed_rows_drops_and_counts_what_is_not_registered_and_marks_secrets() {
        let rows = next_rows(NEXT, "other: board cannot be read\n", false, &names());
        let hidden = json!({"hidden": true});
        assert_eq!(rows["status"], "ok");
        assert_eq!(
            rows["ready"],
            json!([
                {"priority": 1, "repo": "r", "id": "T12", "title": "Brain records: memory"},
                {"priority": null, "repo": "r", "id": "T13", "title": "Unknown priority  with two spaces"},
                {"priority": 0, "repo": "r", "id": "T15", "title": hidden},
            ])
        );
        assert_eq!(
            rows["held"],
            json!([
                {"repo": "r", "id": "T20", "title": "Sync -- notes", "why": "waits: T19 is In Progress"},
                {"repo": "r", "id": "T21", "title": "Hidden why", "why": hidden},
            ])
        );
        assert_eq!(
            rows["lost"],
            json!([{"repo": "r", "id": "T30", "title": "Live panel"}])
        );
        assert_eq!(rows["errors"], json!(["other: board cannot be read"]));
        assert_eq!(rows["unread"], 2, "gone/T14 and ../x");
        assert_eq!(rows["cut"], false);
        assert!(!rows.to_string().contains("sk-ant"), "{rows}");
    }

    #[test]
    fn next_with_nothing_ready_an_unknown_lost_list_and_secret_errors() {
        let out = "ready:\n(nothing)\n\nlost: unknown (tmux could not be asked)\n";
        let err = "r: sk-ant-api03-abcdefghijklmnopqrstuvwxyz0123456789\n\n";
        let rows = next_rows(out, err, true, &names());
        assert_eq!(rows["ready"], json!([]));
        assert_eq!(rows["held"], json!([]));
        assert_eq!(rows["lost"], json!([]));
        assert_eq!(
            rows["errors"],
            json!(["lost: unknown (tmux could not be asked)", {"hidden": true}])
        );
        assert_eq!(rows["unread"], 0);
        assert_eq!(rows["cut"], true);
        // a line that is no row of its section is counted, never shown
        let rows = next_rows("ready:\nnot a row\nP1  r\n", "", false, &names());
        assert_eq!(rows["ready"], json!([]));
        assert_eq!(rows["unread"], 2);
    }

    #[test]
    fn printed_lines_are_capped_cleaned_and_hidden_whole_on_a_secret() {
        let said = said_lines(b"one\r\ntwo \x1b[31mred\n", false);
        assert_eq!(
            said,
            json!({"lines": ["one", "two \\u{1b}[31mred"], "cut": false, "hidden": false})
        );
        let many: String = (0..50).map(|i| format!("line {i}\n")).collect();
        let said = said_lines(many.as_bytes(), false);
        assert_eq!(said["lines"].as_array().unwrap().len(), 40);
        assert_eq!(said["cut"], true);
        assert_eq!(said_lines(b"x", true)["cut"], true, "more than was kept");
        let said = said_lines(
            b"ok\nkey: sk-ant-api03-abcdefghijklmnopqrstuvwxyz0123456789\n",
            false,
        );
        assert_eq!(said, json!({"lines": null, "cut": false, "hidden": true}));
        assert_eq!(said_lines(b"", false)["lines"], json!([]));
    }

    #[test]
    fn registered_names_and_windows_are_read_anew() {
        let home = Home::good();
        assert_eq!(repo_names(Some(&home.0)), Ok(vec!["easy-kit".to_string()]));
        assert_eq!(has_window(Some(&home.0), "r/T1"), Ok(true));
        assert_eq!(has_window(Some(&home.0), "r/T2"), Ok(false));
        home.put("config.json", "{");
        assert_eq!(repo_names(Some(&home.0)), Err(Bad::Unreadable));
        fs::remove_file(home.file("checkpoint.json")).unwrap();
        assert_eq!(has_window(Some(&home.0), "r/T1"), Err(Bad::Missing));
        assert!(
            is_ticket("T1")
                && is_ticket("HUN-9_a")
                && !is_ticket("-x")
                && !is_ticket("../x")
                && !is_ticket("")
        );
    }

    const SECRET: &str = "sk-ant-api03-abcdefghijklmnopqrstuvwxyz0123456789";

    #[test]
    fn memory_list_gives_name_type_and_description_and_counts_what_is_no_note() {
        let out = format!(
            "a.md  feedback  > Prefer small tickets\nb.md  -  > \nc.md  unreadable: Permission denied\nkey.md  project  > {SECRET}\n../x.md  project  > bad\nnot a row\n"
        );
        let rows = record_rows(Records::Memory, &out, "", false, false);
        assert_eq!(rows["status"], "ok");
        assert_eq!(
            rows["rows"],
            json!([
                {"name": "a.md", "type": "feedback", "description": "Prefer small tickets"},
                {"name": "b.md", "type": null, "description": ""},
                {"name": "key.md", "type": "project", "description": {"hidden": true}},
            ])
        );
        assert_eq!(
            rows["errors"],
            json!(["c.md  unreadable: Permission denied"])
        );
        assert_eq!(rows["unread"], 2, "../x.md and `not a row`");
        assert!(!rows.to_string().contains("sk-ant"), "{rows}");
        for empty in [
            "no memory note\n",
            "no memory folder: /h/.claude/projects/x/memory\n",
        ] {
            let rows = record_rows(Records::Memory, empty, "", false, false);
            assert_eq!(
                (rows["rows"].clone(), rows["unread"].clone()),
                (json!([]), json!(0)),
                "{empty}"
            );
        }
    }

    #[test]
    fn decision_list_is_grouped_by_repo_newest_first() {
        let out = "D1  2026-12-01T10:00:00Z  kit  scope  for Q3  > Keep the API\n\
                   D2  2026-12-03T09:00:00Z  web/T9  design  > Use the card\n\
                   D3  2026-12-02T08:00:00Z  kit/T4  order  > Do T4 first\n\
                   D4  yesterday  kit  scope  > bad time\n";
        let rows = record_rows(
            Records::Decisions,
            out,
            "D9.json: not valid JSON\n",
            false,
            false,
        );
        assert_eq!(
            rows["groups"],
            json!([
                {"repo": "web", "rows": [
                    {"id": "D2", "at": "2026-12-03T09:00:00Z", "ticket": "T9", "kind": "design", "asked": null, "chosen": "Use the card"},
                ]},
                {"repo": "kit", "rows": [
                    {"id": "D3", "at": "2026-12-02T08:00:00Z", "ticket": "T4", "kind": "order", "asked": null, "chosen": "Do T4 first"},
                    {"id": "D1", "at": "2026-12-01T10:00:00Z", "ticket": null, "kind": "scope", "asked": "Q3", "chosen": "Keep the API"},
                ]},
            ])
        );
        assert_eq!(rows["errors"], json!(["D9.json: not valid JSON"]));
        assert_eq!(rows["unread"], 1, "D4 has no time");
        let rows = record_rows(Records::Decisions, "no decision\n", "", false, false);
        assert_eq!(rows["groups"], json!([]));
    }

    #[test]
    fn learned_list_gives_state_and_the_learning_switch() {
        let out = format!(
            "learning: off\nL1  proposed  rule  sources Q1,R2  > Ask before a refactor\nL2  accepted, not used: rule `x`  rule  sources R3  > Run the tests\nL3  rejected  habit  sources   > {SECRET}\nL4  maybe  rule  sources R1  > bad state\n"
        );
        let rows = record_rows(Records::Learned, &out, "", false, false);
        assert_eq!(rows["learning"], "off");
        assert_eq!(
            rows["rows"],
            json!([
                {"id": "L1", "state": "proposed", "unused": null, "kind": "rule", "sources": "Q1,R2", "text": "Ask before a refactor"},
                {"id": "L2", "state": "accepted", "unused": "x", "kind": "rule", "sources": "R3", "text": "Run the tests"},
                {"id": "L3", "state": "rejected", "unused": null, "kind": "habit", "sources": "", "text": {"hidden": true}},
            ])
        );
        assert_eq!(rows["unread"], 1);
        let rows = record_rows(Records::Learned, "no learned entry\n", "", false, false);
        assert_eq!(
            (rows["learning"].clone(), rows["rows"].clone()),
            (json!("on"), json!([]))
        );
    }

    #[test]
    fn an_easy_brain_with_no_such_command_or_a_failed_list_says_so() {
        let err = "error: unrecognized subcommand 'learned'\n\nUsage: easy-brain <COMMAND>\n";
        let rows = record_rows(Records::Learned, "", err, true, false);
        assert_eq!(rows, json!({"status": "no_command"}));
        let rows = record_rows(
            Records::Memory,
            "",
            "memory: cannot read config.json\n",
            true,
            false,
        );
        assert_eq!(rows["status"], "failed");
        assert_eq!(rows["errors"], json!(["memory: cannot read config.json"]));
        let rows = record_rows(Records::Learned, "", "x\n", true, false);
        assert_eq!(rows["learning"], "unknown");
    }

    #[test]
    fn note_names_and_learned_ids_follow_easy_brain() {
        assert!(is_note("a.md") && is_note("x y.md"));
        assert!(
            !is_note(".md")
                && !is_note(".a.md")
                && !is_note("a/b.md")
                && !is_note("MEMORY.md")
                && !is_note("a.txt")
        );
        assert!(
            is_note("-a.md"),
            "easy-brain's rule: the name goes after `--`"
        );
        assert!(is_learned_id("L1") && is_learned_id("L204"));
        assert!(
            !is_learned_id("L")
                && !is_learned_id("l1")
                && !is_learned_id("L1x")
                && !is_learned_id("-L1")
        );
    }

    // ---- T186: settings ----

    #[test]
    fn each_setting_is_read_from_what_easy_brain_prints() {
        let at = |of, out: &str| setting(of, out, "", false);
        assert_eq!(
            at(
                Setting::Profile,
                "profile: /home/u/.claude-b (config.json)\n"
            ),
            "/home/u/.claude-b (config.json)"
        );
        assert_eq!(
            at(
                Setting::Profile,
                "profile: /x/sk-ant-api03-abcdefghijklmnopqrstuvwxyz0123456789\n"
            ),
            json!({"hidden": true})
        );
        assert_eq!(
            at(
                Setting::Profiles,
                "claude  /home/u/.claude\nclaude-b  /home/u/.claude b  (runs the brain)\nodd line\na/b  /x\n"
            ),
            json!([
                {"name": "claude", "path": "/home/u/.claude", "brain": false},
                {"name": "claude-b", "path": "/home/u/.claude b", "brain": true},
            ])
        );
        let none = "no Claude Code account with a login in /home/u; log in with `claude`\n";
        assert_eq!(at(Setting::Profiles, none), json!([]));
        assert_eq!(at(Setting::Notices, "notices: off\n"), "off");
        assert_eq!(
            at(
                Setting::RemoteControl,
                "remote control: on\nthe brain chat (pid 7) runs with remote control off\n"
            ),
            "on"
        );
        assert_eq!(at(Setting::Loop, "loop: every 15 minutes\n"), 15);
        assert_eq!(at(Setting::Loop, "loop: every 7 minutes\n"), "unknown");
        assert_eq!(
            at(
                Setting::Timer,
                "timer: installed, every 5 min (/home/u/.config/systemd/user/easy-brain-tick.timer)\n"
            ),
            json!({"state": "on", "every": 5})
        );
        assert_eq!(
            at(Setting::Timer, "timer: installed, every 2 min\n"),
            json!({"state": "on", "every": 2})
        );
        assert_eq!(
            at(Setting::Timer, "timer: not installed\n"),
            json!({"state": "off", "every": null})
        );
        assert_eq!(
            at(
                Setting::Timer,
                "timer: not enabled; run easy-brain timer install\n"
            ),
            json!({"state": "off", "every": null})
        );
    }

    #[test]
    fn a_failed_or_unknown_print_is_unknown_and_no_timer_command_is_unavailable() {
        for of in Setting::ALL {
            let value = setting(of, "notices: on\n", "boom\n", true);
            let want = if of == Setting::Timer {
                json!({"state": "unknown", "every": null})
            } else {
                json!("unknown")
            };
            assert_eq!(value, want, "{of:?}");
        }
        for (of, out) in [
            (Setting::Profile, "who: x\n"),
            (Setting::Notices, "notices: maybe\n"),
            (Setting::RemoteControl, ""),
            (Setting::Loop, "loop: soon\n"),
        ] {
            assert_eq!(setting(of, out, "", false), "unknown", "{of:?}");
        }
        assert_eq!(
            setting(Setting::Timer, "timer: odd\n", "", false),
            json!({"state": "unknown", "every": null})
        );
        let err = "error: unrecognized subcommand 'timer'\n\nUsage: easy-brain <COMMAND>\n";
        assert_eq!(
            setting(Setting::Timer, "", err, true),
            json!({"state": "unavailable", "every": null})
        );
        let keys: Vec<&str> = Setting::ALL.iter().map(|of| of.key()).collect();
        assert_eq!(
            keys,
            [
                "profile",
                "profiles",
                "notices",
                "loop_minutes",
                "remote_control",
                "timer"
            ]
        );
    }

    #[test]
    fn profile_names_are_folder_names() {
        assert!(is_profile("claude") && is_profile("claude-hung2") && is_profile("-x"));
        assert!(
            !is_profile("")
                && !is_profile("a/b")
                && !is_profile("a b")
                && !is_profile("a\nb")
                && !is_profile(&"c".repeat(256))
        );
    }

    // ---- T187: the times of the chat's timeline ----

    #[test]
    fn a_request_and_a_question_give_the_times_easy_brain_wrote_and_null_for_none_or_a_bad_one() {
        let read = |data: &Value| request(data.as_object().unwrap(), "R1").unwrap();
        let done = read(&request_data(1));
        assert_eq!(
            (&done["taken_at"], &done["done_at"]),
            (
                &json!("2026-11-30T04:50:00Z"),
                &json!("2026-11-30T04:51:00Z")
            )
        );
        let mut sent = request_data(1);
        sent["state"] = json!("sent");
        sent["answer"] = Value::Null;
        sent["taken_at"] = Value::Null;
        sent["done_at"] = Value::Null;
        let sent = read(&sent);
        assert_eq!(
            (&sent["taken_at"], &sent["done_at"]),
            (&Value::Null, &Value::Null)
        );
        let mut odd = request_data(1);
        odd["taken_at"] = json!("yesterday");
        odd.as_object_mut().unwrap().remove("done_at"); // an older easy-brain: no such field
        let odd = read(&odd);
        assert_eq!(
            odd["status"], "ok",
            "a bad or missing time never makes the request unreadable"
        );
        assert_eq!(
            (&odd["taken_at"], &odd["done_at"]),
            (&Value::Null, &Value::Null)
        );

        let home = Home::good();
        let open = home.card(&question_data(1));
        assert_eq!(open["answered_at"], Value::Null);
        let answered = with(
            1,
            &[
                ("state", json!("answered")),
                ("option", json!(1)),
                ("answered_at", json!("2026-12-03T05:09:00Z")),
            ],
        );
        assert_eq!(home.card(&answered)["answered_at"], "2026-12-03T05:09:00Z");
    }
}
