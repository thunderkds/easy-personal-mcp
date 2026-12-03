//! What the Brain page shows of easy-brain (T143, FR-142, FR-143, DDR-0012): four files of `~/.easy-brain/` in format `v` 1
//! (easy-brain `docs/format.md`), read anew for each call. **The eighth exception of NFR-002**: the answer is the only place
//! the report, window, branch and repo names go, and a name that looks like a secret is only a mark there (T147, FR-147).
//! Nothing is written, no program runs, and no other file there is opened.
//!
//! The folder and each file are opened without following a symlink and judged on the open handle (a real folder, a regular
//! file, owned by this user), so a file replaced during the read is read whole, old or new. Each file answers on its own:
//! `ok`, `missing`, `unsupported` (`v` is another version) or `unreadable` (the open rules, the size cap, not JSON, or a
//! field the format requires is missing or of another type). A field the page does not show is never looked at, so session
//! ids, folders, commits and `loop.json` `last` cannot reach the answer.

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
/// easy-brain's own rule: two turns of `/loop 5m`.
const STOPPED_AFTER_S: i64 = 600;
/// The file can be written just after the caller took `now`; a time further ahead than this is a wrong clock.
const AHEAD_S: i64 = 60;

/// Why a file gives no data.
#[derive(Clone, Copy, PartialEq)]
enum Bad {
    Missing,
    Unsupported,
    Unreadable,
}

impl Bad {
    fn json(self) -> Value {
        json!({"status": match self {
            Bad::Missing => "missing",
            Bad::Unsupported => "unsupported",
            Bad::Unreadable => "unreadable",
        }})
    }
}

type Read1<T> = Result<T, Bad>;

/// `{folder, config, loop, checkpoint, restarts}` of `<home>/.easy-brain/`, each with its `status`. `now`: microseconds since
/// the epoch. `home` is `None` when no home folder is known.
pub fn read(home: Option<&Path>, now_micros: i64) -> Value {
    // the owner of `/proc/self` is this process's user
    let me = std::fs::metadata("/proc/self").ok().map(|m| m.uid());
    read_as(home, now_micros, me)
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
    let dir = sys::open_root(home)
        .and_then(|home| sys::open_dir_at(&home, FOLDER))
        .map_err(|e| open_error(&e))?;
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

/// `stopped` is null when the time lies ahead of the clock: then nobody knows, and it never reads as fresh.
fn heartbeat(data: &Map<String, Value>, now_micros: i64) -> Read1<Value> {
    let at = field(data, "at", time)?;
    let age = now_micros.saturating_sub(at.as_microsecond());
    let stopped = (age >= -AHEAD_S * 1_000_000).then_some(age > STOPPED_AFTER_S * 1_000_000);
    Ok(json!({
        "status": "ok",
        "at": at.to_string(),
        "stopped": stopped,
        "running": field(data, "running", nullable(Value::as_u64))?,
        "waiting": field(data, "waiting", Value::as_u64)?,
    }))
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
        json!({"v": 1, "at": at, "running": 2, "waiting": 1, "last": "LASTMARK", "stop_notified": false})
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

    fn statuses(answer: &Value) -> Vec<&str> {
        ["config", "loop", "checkpoint", "restarts"]
            .iter()
            .map(|part| answer[part]["status"].as_str().unwrap())
            .collect()
    }

    #[test]
    fn the_four_files_give_the_shown_fields_and_nothing_else() {
        let answer = Home::good().read();
        assert_eq!(
            answer,
            json!({
                "folder": "ok",
                "config": {"status": "ok", "state": "on", "repos": ["easy-kit"], "repos_total": 1},
                "loop": {"status": "ok", "at": "2026-11-30T05:00:00Z", "stopped": false, "running": 2, "waiting": 1},
                "checkpoint": {"status": "ok", "at": "2026-11-30T04:00:00Z",
                    "report": {"text": "r: started T1", "lines": null, "cut": false, "hidden": false},
                    "windows": [{"name": "r/T1", "repo": "r", "ticket": "T1", "branch": "b/one", "uncommitted": 2, "state": "running"}],
                    "windows_total": 1},
                "restarts": {"status": "ok", "lines": [{"at": "2026-11-30T04:01:00Z", "window": "r/T1", "how": "resume"}]},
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
            json!({"name": "r\\u{a}\\u{202e}x", "repo": "r", "ticket": null, "branch": null, "uncommitted": null, "state": "lost"})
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
}
