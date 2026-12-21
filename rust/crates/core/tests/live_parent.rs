//! T195 (FR-166): a session a `claude` process of another session wrote says who started it (`parent_session` in the
//! snapshot), from Claude Code's `derived-from` record. Rust only, as `agents` is.
//!
//! Every folder is a temp one under `CARGO_TARGET_TMPDIR`, removed even when an assertion fails; no real home is read.

use easy_personal_core::live::{LiveTail, Root, WARM_MAX_BYTES, parent_in_head};
use easy_personal_core::prices::PriceTable;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::fs::{self, File};
use std::io::{Seek, SeekFrom, Write};
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

/// 2026-01-20T00:00:10Z.
const NOW: i64 = 1_768_867_210 * 1_000_000;

struct Temp(PathBuf);

impl Temp {
    fn new(tag: &str) -> Temp {
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "t195-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("projects/p")).unwrap();
        Temp(dir)
    }
    fn roots(&self) -> Vec<Root> {
        vec![Root {
            account: None,
            projects: self.0.join("projects"),
        }]
    }
    fn file(&self, id: &str) -> PathBuf {
        self.0.join(format!("projects/p/{id}.jsonl"))
    }
    fn append(&self, id: &str, text: &str) {
        File::options()
            .create(true)
            .append(true)
            .open(self.file(id))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn tail() -> LiveTail {
    LiveTail::new(PriceTable::shipped().unwrap())
}

fn says(id: &str) -> String {
    let r = json!({"type": "assistant", "sessionId": id, "cwd": "/work/demo", "isSidechain": false,
                   "timestamp": "2026-01-20T00:00:05Z",
                   "message": {"id": format!("m-{id}"), "model": "x", "content": [{"type": "text", "text": "ok"}]}});
    format!("{r}\n")
}

fn derived(id: &str, sessions: Value) -> String {
    let r = json!({"type": "derived-from", "v": 1, "sessionId": id, "sessions": sessions});
    format!("{r}\n")
}

fn by(parent: &str, started: &str) -> Value {
    json!({"type": "claude_code_session", "id": parent, "via": "subprocess", "started": started})
}

fn parent(live: &LiveTail, id: &str) -> Value {
    let snap = live.snapshot(NOW);
    let all = snap["sessions"].as_array().unwrap();
    let s = all.iter().find(|s| s["session_id"] == id).expect("listed");
    s.get("parent_session").cloned().unwrap_or(Value::Null)
}

/// A store whose cursor is at the end of `id`'s file.
fn at_end(tmp: &Temp, id: &str) -> Connection {
    let store = Connection::open_in_memory().unwrap();
    store
        .execute_batch(
            "CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT);
             INSERT INTO meta VALUES ('machine_id', 'machine-1');
             CREATE TABLE source_files (machine_id TEXT, source TEXT, path TEXT, inode INTEGER, byte_offset INTEGER,
                                        PRIMARY KEY (machine_id, source, path));
             CREATE TABLE agent_accounts (id INTEGER PRIMARY KEY, provider TEXT, status TEXT, folder TEXT,
                                          config_dir_env TEXT, label TEXT);",
        )
        .unwrap();
    let meta = fs::metadata(tmp.file(id)).unwrap();
    store
        .execute(
            "INSERT INTO source_files VALUES ('machine-1', 'claude_code', ?1, ?2, ?3)",
            rusqlite::params![
                tmp.file(id).to_str().unwrap(),
                meta.ino() as i64,
                meta.len() as i64
            ],
        )
        .unwrap();
    store
}

#[test]
fn a_child_process_session_names_the_session_that_started_it() {
    let tmp = Temp::new("live");
    let mut live = tail();
    live.poll_once(&tmp.roots(), NOW, None);
    tmp.append("mum", &says("mum"));
    live.poll_once(&tmp.roots(), NOW, None);
    let before = live.state_version();
    tmp.append(
        "kid",
        &(derived("kid", json!([by("mum", "kid")])) + &says("kid")),
    );
    live.poll_once(&tmp.roots(), NOW, None);
    assert_eq!(parent(&live, "kid"), "mum");
    assert_eq!(parent(&live, "mum"), Value::Null);
    let first = live.state_version();
    assert!(first > before, "the page gets a snapshot with the parent");

    // read in an earlier poll than the first record of the session
    tmp.append("late", &derived("late", json!([by("mum", "late")])));
    live.poll_once(&tmp.roots(), NOW, None);
    tmp.append("late", &says("late"));
    live.poll_once(&tmp.roots(), NOW, None);
    assert_eq!(parent(&live, "late"), "mum");

    // the record of a session already listed; written again it moves nothing
    let v = live.state_version();
    tmp.append("mum", &derived("mum", json!([by("gran", "mum")])));
    live.poll_once(&tmp.roots(), NOW, None);
    assert_eq!(parent(&live, "mum"), "gran");
    assert_eq!(live.state_version(), v + 1);
    tmp.append("mum", &derived("mum", json!([by("gran", "mum")])));
    live.poll_once(&tmp.roots(), NOW, None);
    assert_eq!(live.state_version(), v + 1);
}

#[test]
fn only_a_subprocess_entry_about_the_session_itself_is_a_parent() {
    let none = [
        json!([{"type": "claude_code_session", "id": "s", "via": "compact"}]),
        json!([{"type": "claude_code_session", "id": "old", "via": "clear"}]),
        json!([{"type": "claude_code_session", "id": "x", "via": "compact", "started": "s"}]),
        json!([{"type": "claude_code_session", "id": "x", "via": "clear", "started": "s"}]),
        json!([{"type": "unknown", "id": null, "via": "subprocess", "started": "s"}]),
        json!([{"type": "unknown", "id": "x", "via": "subprocess", "started": "s"}]),
        json!([by("x", "other")]),
        json!([by("s", "s")]),
        json!([by("../x", "s")]),
        json!([by("x\n", "s")]),
        json!([]),
        json!("text"),
        json!({"id": "x"}),
        json!([1, null, "x"]),
    ];
    for sessions in none {
        let tmp = Temp::new("none");
        tmp.append("s", &(derived("s", sessions.clone()) + &says("s")));
        let mut live = tail();
        live.poll_once(&tmp.roots(), NOW, None);
        assert_eq!(parent(&live, "s"), Value::Null, "{sessions}");
        assert_eq!(parent_in_head(&tmp.file("s"), "s"), None, "{sessions}");
    }
    let tmp = Temp::new("last");
    let own = json!({"type": "claude_code_session", "id": "s", "via": "compact"});
    tmp.append(
        "s",
        &(derived("s", json!([by("one", "s"), by("two", "s"), own])) + &says("s")),
    );
    let mut live = tail();
    live.poll_once(&tmp.roots(), NOW, None);
    assert_eq!(parent(&live, "s"), "two");
}

#[test]
fn a_restart_keeps_the_parent_also_when_the_replay_starts_after_the_head() {
    let tmp = Temp::new("warm");
    tmp.append(
        "kid",
        &(derived("kid", json!([by("mum", "kid")])) + &says("kid")),
    );
    let mut live = tail();
    live.poll_once(&tmp.roots(), NOW, Some(&at_end(&tmp, "kid")));
    assert_eq!(parent(&live, "kid"), "mum");

    // a sparse hole pushes the head out of the replay window
    let mut f = File::options().write(true).open(tmp.file("kid")).unwrap();
    f.seek(SeekFrom::Start(WARM_MAX_BYTES + 4096)).unwrap();
    f.write_all(format!("\n{}", says("kid")).as_bytes())
        .unwrap();
    drop(f);
    let mut live = tail();
    live.poll_once(&tmp.roots(), NOW, Some(&at_end(&tmp, "kid")));
    assert_eq!(parent(&live, "kid"), "mum");
}

#[test]
fn the_head_of_a_file_gives_the_parent_of_that_session_only() {
    let tmp = Temp::new("head");
    let kid = derived("kid", json!([by("mum", "kid")]));
    tmp.append("kid", &format!("{{\"type\":\"session-owner\"}}\n{kid}"));
    assert_eq!(
        parent_in_head(&tmp.file("kid"), "kid").as_deref(),
        Some("mum")
    );
    assert_eq!(parent_in_head(&tmp.file("kid"), "other"), None);
    assert_eq!(parent_in_head(&tmp.file("missing"), "kid"), None);
    let link = tmp.file("link");
    std::os::unix::fs::symlink(tmp.file("kid"), &link).unwrap();
    assert_eq!(parent_in_head(&link, "kid"), None);
    // far down the file it is not looked for
    tmp.append(
        "deep",
        &(says("deep").repeat(40) + &derived("deep", json!([by("mum", "deep")]))),
    );
    assert_eq!(parent_in_head(&tmp.file("deep"), "deep"), None);
}

fn row(live: &LiveTail, id: &str) -> Value {
    let snap = live.snapshot(NOW);
    let all = snap["sessions"].as_array().unwrap().clone();
    all.into_iter()
        .find(|s| s["session_id"] == id)
        .expect("listed")
}

fn turn(id: &str, entrypoint: &str, stop: Value, sec: u8) -> String {
    let r = json!({"type": "assistant", "sessionId": id, "cwd": "/work/demo", "isSidechain": false,
                   "entrypoint": entrypoint, "timestamp": format!("2026-01-20T00:00:{sec:02}Z"),
                   "message": {"id": format!("m-{id}-{sec}"), "model": "x", "stop_reason": stop,
                               "content": [{"type": "text", "text": "ok"}]}});
    format!("{r}\n")
}

/// T196 (FR-167): a session the owner typed in is a main session, also when it was opened from inside another one.
#[test]
fn a_typed_session_has_no_parent() {
    let tmp = Temp::new("typed");
    let mut live = tail();
    live.poll_once(&tmp.roots(), NOW, None);
    for (id, entrypoint) in [("typed", "cli"), ("auto", "sdk-cli")] {
        let text = derived(id, json!([by("mum", id)])) + &turn(id, entrypoint, Value::Null, 5);
        tmp.append(id, &text);
    }
    live.poll_once(&tmp.roots(), NOW, None);
    assert_eq!(parent(&live, "typed"), Value::Null);
    assert_eq!(row(&live, "typed").get("finished"), None);
    assert_eq!(parent(&live, "auto"), "mum");
}

/// T196 (FR-167): a sub-process that ended its turn is done, and the page is sent a snapshot that says so.
#[test]
fn a_child_says_whether_it_finished() {
    let tmp = Temp::new("finished");
    let mut live = tail();
    live.poll_once(&tmp.roots(), NOW, None);
    let head = derived("kid", json!([by("mum", "kid")]));
    tmp.append(
        "kid",
        &(head + &turn("kid", "sdk-cli", json!("tool_use"), 3)),
    );
    live.poll_once(&tmp.roots(), NOW, None);
    assert_eq!(row(&live, "kid")["finished"], false);
    let mut version = live.state_version();
    let user = json!({"type": "user", "sessionId": "kid", "entrypoint": "sdk-cli", "isSidechain": false,
                      "timestamp": "2026-01-20T00:00:06Z", "message": {"role": "user", "content": "go on"}});
    for (text, finished) in [
        (turn("kid", "sdk-cli", json!("end_turn"), 5), true),
        (format!("{user}\n"), false),
        (turn("kid", "sdk-cli", json!("end_turn"), 7), true),
    ] {
        tmp.append("kid", &text);
        live.poll_once(&tmp.roots(), NOW, None);
        assert_eq!(row(&live, "kid")["finished"], finished, "{text}");
        assert!(live.state_version() > version, "{text}");
        version = live.state_version();
    }
}
