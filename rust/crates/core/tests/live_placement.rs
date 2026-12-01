//! T113 (FR-118): the live tail decides the step of each (session, agent) and sends it as `agents` in the snapshot.
//! Rust-only: the Python tail has no such key (`live_parity.rs` strips it before it compares with the goldens).
//!
//! Every folder is a temp one under `CARGO_TARGET_TMPDIR`, removed even when an assertion fails; no real home is read.

use easy_personal_core::live::{LiveTail, Root};
use easy_personal_core::prices::PriceTable;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::fs::{self, File};
use std::io::Write;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

const SECOND: i64 = 1_000_000;
/// 2026-01-20T00:00:10Z.
const NOW: i64 = 1_768_867_200 * SECOND + 10 * SECOND;

struct Temp(PathBuf);

impl Temp {
    fn new(tag: &str) -> Temp {
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "t113-{tag}-{}-{}",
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
    /// Appends `text` to `projects/p/<file>` (folders made as needed).
    fn append(&self, file: &str, text: &str) {
        let path = self.0.join("projects/p").join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        File::options()
            .create(true)
            .append(true)
            .open(path)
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

/// A tail whose first scan is done over the empty tree: everything written after it is live.
fn primed(tmp: &Temp) -> LiveTail {
    let mut live = LiveTail::new(PriceTable::shipped().unwrap());
    live.poll_once(&tmp.roots(), NOW, None);
    live
}

/// One assistant record holding one tool call; second `s` of 2026-01-20T00:00:<sec>Z.
fn call(sidechain: bool, sec: u32, id: &str, name: &str, input: Value) -> String {
    let r = json!({"type": "assistant", "sessionId": "s", "cwd": "/work/demo", "isSidechain": sidechain,
                   "timestamp": format!("2026-01-20T00:00:{sec:02}Z"),
                   "message": {"id": format!("m-{id}"), "model": "x",
                               "content": [{"type": "tool_use", "id": id, "name": name, "input": input}]}});
    format!("{r}\n")
}

fn skill(sidechain: bool, sec: u32, id: &str, name: &str) -> String {
    call(sidechain, sec, id, "Skill", json!({"skill": name}))
}

/// One assistant record with text only (no call) at this time.
fn text_at(sidechain: bool, ts: &str, id: &str) -> String {
    let r = json!({"type": "assistant", "sessionId": "s", "cwd": "/work/demo", "isSidechain": sidechain,
                   "timestamp": ts,
                   "message": {"id": format!("m-{id}"), "model": "x", "content": [{"type": "text", "text": "ok"}]}});
    format!("{r}\n")
}

fn text(sidechain: bool, sec: u32, id: &str) -> String {
    text_at(sidechain, &format!("2026-01-20T00:00:{sec:02}Z"), id)
}

/// The sub-agent stream `s/subagents/agent-<n>.jsonl` and its meta file with this type.
fn sub(tmp: &Temp, n: &str, agent_type: &str) -> String {
    tmp.append(
        &format!("s/subagents/agent-{n}.meta.json"),
        &json!({"agentType": agent_type}).to_string(),
    );
    format!("s/subagents/agent-{n}.jsonl")
}

/// The rows of the snapshot without their `last_ts` (time passing moves no version).
fn rows(live: &LiveTail) -> Value {
    let mut rows = live.snapshot(NOW)["sessions"][0]["agents"].clone();
    for row in rows.as_array_mut().unwrap() {
        row.as_object_mut().unwrap().remove("last_ts");
    }
    rows
}

const MAIN: &str = "s.jsonl";
const SUB: &str = "s/subagents/agent-a1.jsonl";

/// The type of the sub-agent stream `SUB` (the meta file beside it, FR-082).
fn meta(tmp: &Temp, agent_type: &str) {
    tmp.append(
        "s/subagents/agent-a1.meta.json",
        &json!({"agentType": agent_type}).to_string(),
    );
}

/// `agents` of the one session of the snapshot, as `{agent: row}`.
fn agents(live: &LiveTail) -> Value {
    let snap = live.snapshot(NOW);
    let rows = snap["sessions"][0]["agents"].clone();
    let mut by = serde_json::Map::new();
    for row in rows
        .as_array()
        .unwrap_or_else(|| panic!("no agents in {snap}"))
    {
        by.insert(row["agent"].as_str().unwrap().to_owned(), row.clone());
    }
    Value::Object(by)
}

/// T113 AC 8: the main thread ran `code-review`, then a `backend-developer` sub-agent edited files: the main session is
/// on Stage 4 and the backend-developer on Stage 3 (before T113 both sat on the session's Stage 4).
#[test]
fn the_main_session_is_on_stage_4_and_its_backend_developer_on_stage_3() {
    let tmp = Temp::new("ac8");
    let mut live = primed(&tmp);
    meta(&tmp, "backend-developer");
    tmp.append(MAIN, &skill(false, 5, "c1", "code-review"));
    tmp.append(
        SUB,
        &call(
            true,
            7,
            "e1",
            "Edit",
            json!({"file_path": "/work/demo/a.rs"}),
        ),
    );
    live.poll_once(&tmp.roots(), NOW, None);
    let got = agents(&live);
    assert_eq!(got["main session"]["steps"]["easy-kit"], "4", "{got}");
    assert_eq!(got["backend-developer"]["steps"]["easy-kit"], "3", "{got}");
    assert_eq!(live.snapshot(NOW)["sessions"][0]["stage"], "4");
}

/// The step of one agent on one flow, or `Null` when it has no row.
fn step(got: &Value, agent: &str, flow: &str) -> Value {
    got[agent]["steps"][flow].clone()
}

fn poll(live: &mut LiveTail, tmp: &Temp) {
    live.poll_once(&tmp.roots(), NOW, None);
}

/// AC 1: one row per agent, the keys, a step for every flow of `workflow::json()`, the times of its records.
#[test]
fn each_agent_has_a_row_with_the_times_and_a_step_on_every_flow() {
    let tmp = Temp::new("shape");
    let mut live = primed(&tmp);
    meta(&tmp, "backend-developer");
    tmp.append(MAIN, &skill(false, 5, "c1", "code-review"));
    tmp.append(
        SUB,
        &(call(true, 7, "e1", "Edit", json!({})) + &call(true, 9, "e2", "Edit", json!({}))),
    );
    poll(&mut live, &tmp);
    let rows = live.snapshot(NOW)["sessions"][0]["agents"].clone();
    assert_eq!(
        rows,
        json!([
            {"agent": "main session", "first_ts": "2026-01-20T00:00:05.000000Z", "last_ts": "2026-01-20T00:00:05.000000Z",
             "steps": {"easy-kit": "4", "plain": "change"}}, // no call of its own: the session's newest match, the Edit
            {"agent": "backend-developer", "first_ts": "2026-01-20T00:00:07.000000Z", "last_ts": "2026-01-20T00:00:09.000000Z",
             "steps": {"easy-kit": "3", "plain": "change"}},
        ]),
        "{rows}"
    );
    let flows = easy_personal_core::workflow::json();
    let ids: Vec<&str> = flows["flows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["id"].as_str().unwrap())
        .collect();
    for row in rows.as_array().unwrap() {
        let keys: Vec<&str> = row["steps"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, ids, "a step for every flow, {row}");
    }
}

/// AC 2: a Skill call inside a sub-agent sets that agent's stage, not the other agents'; the session `stage` and
/// `stage_skill` are still the newest mapped Skill call of any stream.
#[test]
fn a_skill_call_inside_a_sub_agent_moves_only_that_agent() {
    let tmp = Temp::new("own-stage");
    let mut live = primed(&tmp);
    meta(&tmp, "Explore");
    tmp.append(MAIN, &skill(false, 5, "c1", "brainstorming"));
    tmp.append(SUB, &skill(true, 7, "c2", "tdd"));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "main session", "easy-kit"), "0");
    assert_eq!(step(&got, "Explore", "easy-kit"), "3", "its own stage");
    let session = &live.snapshot(NOW)["sessions"][0];
    assert_eq!(
        (&session["stage"], &session["stage_skill"]),
        (&json!("3"), &json!("tdd"))
    );
}

/// AC 3, the edge cases: a type on one step; a type on two steps (`qa-expert`) goes to the step of the session's stage
/// (never "the first listed"), none without a stage; a type no step lists (`Explore`, `general-purpose`) goes to the session's stage; no stage and no
/// signal gives no step.
#[test]
fn easy_kit_places_by_stage_then_type_then_session_stage() {
    let tmp = Temp::new("kit");
    let mut live = primed(&tmp);
    meta(&tmp, "qa-expert");
    tmp.append(SUB, &call(true, 6, "r1", "Read", json!({})));
    tmp.append(
        "s/subagents/agent-b2.jsonl",
        &call(true, 6, "r2", "Read", json!({})),
    );
    tmp.append(
        "s/subagents/agent-b2.meta.json",
        &json!({"agentType": "general-purpose"}).to_string(),
    );
    tmp.append(MAIN, &call(false, 6, "r3", "Read", json!({})));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(
        step(&got, "qa-expert", "easy-kit"),
        Value::Null,
        "two steps, no session stage"
    );
    // the session is in Stage 3: qa-expert is not put on Review
    tmp.append(MAIN, &skill(false, 7, "c0", "tdd"));
    poll(&mut live, &tmp);
    assert_eq!(step(&agents(&live), "qa-expert", "easy-kit"), "3");
    assert_eq!(
        step(&got, "general-purpose", "easy-kit"),
        Value::Null,
        "no stage, no signal"
    );
    assert_eq!(step(&got, "main session", "easy-kit"), Value::Null);
    // the session reaches Stage 5: qa-expert follows it, the unknown type and the main thread sit on it
    tmp.append(MAIN, &skill(false, 8, "c1", "verify"));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "qa-expert", "easy-kit"), "5");
    assert_eq!(step(&got, "general-purpose", "easy-kit"), "5");
    assert_eq!(step(&got, "main session", "easy-kit"), "5");
    // back on Stage 4 it is the other step of qa-expert's two
    tmp.append(MAIN, &skill(false, 9, "c2", "code-review"));
    poll(&mut live, &tmp);
    assert_eq!(step(&agents(&live), "qa-expert", "easy-kit"), "4");
}

/// AC 4: on plain an agent sits on the step its newest matching call points at (tool, Bash first word, Skill never
/// matches), else its type, else the session's step on that flow.
#[test]
fn plain_places_by_the_newest_matching_call_then_the_session() {
    let tmp = Temp::new("plain");
    let mut live = primed(&tmp);
    meta(&tmp, "backend-developer");
    tmp.append(
        MAIN,
        &(call(false, 5, "a", "Read", json!({}))
            + &call(
                false,
                6,
                "b",
                "Bash",
                json!({"command": "cd /x && cargo test"}),
            )
            + &call(false, 7, "c", "Bash", json!({"command": "ls -la"}))),
    );
    tmp.append(SUB, &call(true, 8, "d", "Edit", json!({})));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(
        step(&got, "main session", "plain"),
        "check",
        "`ls` matches nothing: the newest match is cargo"
    );
    assert_eq!(step(&got, "backend-developer", "plain"), "change");
    assert_eq!(live.snapshot(NOW)["sessions"][0]["stage"], Value::Null);
    // git is Ship; a sub-agent with no matching call sits on the session's newest match (its step on that flow)
    tmp.append(
        MAIN,
        &call(false, 9, "e", "Bash", json!({"command": "git status"})),
    );
    tmp.append(
        "s/subagents/agent-c3.jsonl",
        &call(true, 9, "f", "Skill", json!({"skill": "x"})),
    );
    tmp.append(
        "s/subagents/agent-c3.meta.json",
        &json!({"agentType": "reviewer"}).to_string(),
    );
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "main session", "plain"), "ship");
    assert_eq!(
        step(&got, "reviewer", "plain"),
        "ship",
        "the session's step on the flow"
    );
}

/// Edge: a sub-agent before its `agentType` is "sub-agent"; when the type arrives it is one row under its type.
#[test]
fn a_sub_agent_whose_type_arrives_later_leaves_no_duplicate_row() {
    let tmp = Temp::new("meta-late");
    let mut live = primed(&tmp);
    tmp.append(SUB, &call(true, 6, "r1", "Read", json!({})));
    poll(&mut live, &tmp);
    let names = |live: &LiveTail| -> Vec<String> {
        live.snapshot(NOW)["sessions"][0]["agents"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["agent"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(names(&live), ["sub-agent"]);
    let before = live.state_version();
    meta(&tmp, "backend-developer");
    tmp.append(SUB, &call(true, 7, "r2", "Read", json!({})));
    poll(&mut live, &tmp);
    assert_eq!(names(&live), ["backend-developer"]);
    assert_eq!(live.state_version(), before + 1, "the rename is one move");
    assert_eq!(
        step(&agents(&live), "backend-developer", "plain"),
        "understand"
    );
}

/// Edge: out-of-order times. An older Skill call does not take a stream's stage back (`ts >= stage_ts`, per stream), and
/// an older matching call does not replace a newer one.
#[test]
fn an_older_record_does_not_move_a_stream_back() {
    let tmp = Temp::new("order");
    let mut live = primed(&tmp);
    tmp.append(MAIN, &skill(false, 8, "c1", "code-review"));
    tmp.append(MAIN, &skill(false, 6, "c2", "tdd"));
    tmp.append(MAIN, &call(false, 9, "e1", "Edit", json!({})));
    tmp.append(MAIN, &call(false, 7, "e2", "Read", json!({})));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "main session", "easy-kit"), "4");
    assert_eq!(step(&got, "main session", "plain"), "change");
}

/// AC 5: a new agent, a step change and a new time at a step move `state_version` once; a call that changes nothing
/// moves nothing; a call that moves the session stage and the step together is still one move.
#[test]
fn a_change_of_placement_moves_the_version_once() {
    let tmp = Temp::new("version");
    let mut live = primed(&tmp);
    let v = |live: &LiveTail| live.state_version();
    // a row never changes without a version move: two same-type sub-agents, the older call's stream writes text last
    let (a1, b2) = (sub(&tmp, "a1", "Plan"), sub(&tmp, "b2", "Plan"));
    tmp.append(&a1, &call(true, 5, "p1", "Read", json!({})));
    tmp.append(&b2, &call(true, 6, "p2", "Edit", json!({})));
    poll(&mut live, &tmp);
    let (version, before) = (v(&live), rows(&live));
    assert_eq!(before[0]["steps"]["plain"], "plan", "{before}");
    tmp.append(&a1, &text(true, 9, "p3"));
    poll(&mut live, &tmp);
    if v(&live) == version {
        assert_eq!(rows(&live), before, "a row changed with no version move");
    }
    assert_eq!(
        live.snapshot(NOW)["sessions"][0]["agents"][0]["last_ts"],
        "2026-01-20T00:00:09.000000Z",
        "`last_ts` is the newest record of any stream of the agent"
    );
    // the sessions below start from a clean tail
    let tmp = Temp::new("version2");
    let mut live = primed(&tmp);
    tmp.append(MAIN, &call(false, 5, "a", "Read", json!({})));
    poll(&mut live, &tmp);
    assert_eq!(v(&live), 1, "a new agent");
    tmp.append(MAIN, &call(false, 6, "b", "Grep", json!({})));
    poll(&mut live, &tmp);
    assert_eq!(v(&live), 1, "same step, only `last_ts` moved");
    tmp.append(MAIN, &call(false, 7, "c", "Edit", json!({})));
    poll(&mut live, &tmp);
    assert_eq!(v(&live), 2, "understand -> change");
    meta(&tmp, "backend-developer");
    tmp.append(SUB, &call(true, 8, "d", "Edit", json!({})));
    poll(&mut live, &tmp);
    assert_eq!(v(&live), 3, "a second agent");
    // the session stage moves (and with it the home flow, and the steps of both agents on easy-kit)
    tmp.append(MAIN, &skill(false, 9, "e", "code-review"));
    poll(&mut live, &tmp);
    assert_eq!(
        v(&live),
        4,
        "one move for the stage and the placement together"
    );
    assert_eq!(live.snapshot(NOW)["state_version"], 4);
    let got = agents(&live);
    assert_eq!(step(&got, "main session", "easy-kit"), "4");
    assert_eq!(step(&got, "backend-developer", "easy-kit"), "3");
}

/// A store whose cursors are at the end of each file (the files of `tmp`), and a tail that replays them into state.
fn restarted(tmp: &Temp, files: &[&str]) -> LiveTail {
    restarted_with(tmp, files, |_| {})
}

/// [`restarted`], with `setup` done on the tail before its first step (T139: the feed hands the own flows first).
fn restarted_with(tmp: &Temp, files: &[&str], setup: impl FnOnce(&mut LiveTail)) -> LiveTail {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(
        "CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT);
         INSERT INTO meta VALUES ('machine_id', 'machine-1');
         CREATE TABLE source_files (machine_id TEXT, source TEXT, path TEXT, inode INTEGER, byte_offset INTEGER,
                                    PRIMARY KEY (machine_id, source, path));
         CREATE TABLE agent_accounts (id INTEGER PRIMARY KEY, provider TEXT, status TEXT, folder TEXT,
                                      config_dir_env TEXT, label TEXT);",
    )
    .unwrap();
    for file in files {
        let path = tmp.0.join("projects/p").join(file);
        let info = fs::metadata(&path).unwrap();
        conn.execute(
            "INSERT INTO source_files VALUES ('machine-1', 'claude_code', ?, ?, ?)",
            rusqlite::params![path.to_str().unwrap(), info.ino() as i64, info.len() as i64],
        )
        .unwrap();
    }
    let mut tail = LiveTail::new(PriceTable::shipped().unwrap());
    setup(&mut tail);
    tail.poll_once(&tmp.roots(), NOW, Some(&conn));
    assert_eq!(tail.last_id(), 0, "replayed into state only");
    tail
}

/// AC 5: a warm replay (a restart) and a tail that followed the same lines live, over several polls with the streams
/// interleaved, give the same `agents` (`first_ts` does not depend on which record came first), and no row has a
/// `first_ts` above its `last_ts`.
#[test]
fn a_warm_replay_gives_the_same_agents_as_following_live() {
    let tmp = Temp::new("warm");
    let mut live = primed(&tmp);
    let explore = sub(&tmp, "a1", "Explore");
    let dev = sub(&tmp, "b2", "backend-developer");
    // poll 1: the main thread reads; an Explore sub-agent reads later (no stage yet)
    tmp.append(MAIN, &call(false, 5, "a", "Read", json!({})));
    tmp.append(&explore, &call(true, 10, "c", "Read", json!({})));
    poll(&mut live, &tmp);
    // poll 2: the session reaches Stage 4 at 20; the developer starts at 22
    tmp.append(MAIN, &skill(false, 20, "b", "code-review"));
    tmp.append(&dev, &call(true, 22, "d", "Edit", json!({})));
    poll(&mut live, &tmp);
    // poll 3: Explore and main write again
    tmp.append(&explore, &call(true, 30, "e", "Grep", json!({})));
    tmp.append(
        MAIN,
        &call(false, 31, "f", "Bash", json!({"command": "git status"})),
    );
    poll(&mut live, &tmp);
    let followed = live.snapshot(NOW)["sessions"][0]["agents"].clone();
    assert_eq!(followed.as_array().unwrap().len(), 3, "{followed}");
    for row in followed.as_array().unwrap() {
        assert!(row["first_ts"].as_str() <= row["last_ts"].as_str(), "{row}");
    }
    let warm = restarted(&tmp, &[MAIN, &explore, &dev]);
    assert_eq!(warm.snapshot(NOW)["sessions"][0]["agents"], followed);

    // the H1 shape, stopped after poll 2's main Skill: Explore's last record (10) is older than the stage (20)
    let tmp = Temp::new("warm-h1");
    let mut live = primed(&tmp);
    let explore = sub(&tmp, "a1", "Explore");
    tmp.append(MAIN, &call(false, 5, "a", "Read", json!({})));
    tmp.append(&explore, &call(true, 10, "c", "Read", json!({})));
    poll(&mut live, &tmp);
    tmp.append(MAIN, &skill(false, 20, "b", "code-review"));
    poll(&mut live, &tmp);
    let followed = live.snapshot(NOW)["sessions"][0]["agents"].clone();
    let row = followed
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["agent"] == "Explore")
        .unwrap();
    assert_eq!(row["first_ts"], "2026-01-20T00:00:10.000000Z", "{followed}");
    assert_eq!(row["last_ts"], "2026-01-20T00:00:10.000000Z");
    let warm = restarted(&tmp, &[MAIN, &explore]);
    assert_eq!(warm.snapshot(NOW)["sessions"][0]["agents"], followed);
}

/// FORGET_AFTER_S (an hour without a record, no open call) removes the session with its agents: a record of the same
/// session later starts from nothing (no stale sub-agent row).
#[test]
fn an_idle_session_is_forgotten_with_its_agents() {
    let tmp = Temp::new("evict");
    let mut live = primed(&tmp);
    let dev = sub(&tmp, "a1", "backend-developer");
    tmp.append(MAIN, &text(false, 5, "t1"));
    tmp.append(&dev, &text(true, 6, "t2"));
    poll(&mut live, &tmp);
    assert_eq!(rows(&live).as_array().unwrap().len(), 2);
    let later = NOW + 3700 * SECOND;
    live.poll_once(&tmp.roots(), later, None);
    assert_eq!(live.snapshot(later)["sessions"], json!([]), "forgotten");
    tmp.append(MAIN, &text_at(false, "2026-01-20T01:01:45Z", "t3"));
    live.poll_once(&tmp.roots(), later, None);
    let snap = live.snapshot(later);
    let names: Vec<&str> = snap["sessions"][0]["agents"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["agent"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["main session"], "{snap}");
}

/// FR-082 (`META_WAIT_S`): a sub-agent whose meta file never gives a type is "sub-agent" after the 30 s wait, and stays
/// one row.
#[test]
fn a_sub_agent_whose_type_never_comes_stays_one_sub_agent_row() {
    let tmp = Temp::new("meta-never");
    let mut live = primed(&tmp);
    tmp.append(SUB, &call(true, 6, "r1", "Read", json!({})));
    poll(&mut live, &tmp);
    let later = NOW + 31 * SECOND;
    tmp.append(SUB, &call(true, 7, "r2", "Read", json!({})));
    live.poll_once(&tmp.roots(), later, None);
    let rows = live.snapshot(later)["sessions"][0]["agents"].clone();
    let names: Vec<&str> = rows
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["agent"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["sub-agent"], "{rows}");
    assert_eq!(rows[0]["steps"]["plain"], "understand");
}

/// Parallel agents of one type share a row (reviewer F1): on easy-kit the row sits on the newest *own* stage of any of them; a later
/// call of another stream that sets no stage does not move it to the session's step.
#[test]
fn a_parallel_agent_with_no_skill_call_does_not_take_the_row_off_its_own_stage() {
    let tmp = Temp::new("par-kit");
    let mut live = primed(&tmp);
    let a = sub(&tmp, "a1", "general-purpose");
    let b = sub(&tmp, "b2", "general-purpose");
    tmp.append(&a, &skill(true, 5, "a", "tdd"));
    poll(&mut live, &tmp);
    tmp.append(MAIN, &skill(false, 7, "m", "code-review"));
    poll(&mut live, &tmp);
    tmp.append(&b, &call(true, 9, "b", "mcp__x__y", json!({})));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "general-purpose", "easy-kit"), "3", "{got}");
}

/// The same on a flow with no stages (reviewer F1): the row sits on the newest *matching* call of any stream of the name.
#[test]
fn a_parallel_agent_with_no_matching_call_does_not_take_the_row_off_its_step() {
    let tmp = Temp::new("par-plain");
    let mut live = primed(&tmp);
    let a = sub(&tmp, "a1", "general-purpose");
    let b = sub(&tmp, "b2", "general-purpose");
    tmp.append(&a, &call(true, 5, "a", "Edit", json!({})));
    poll(&mut live, &tmp);
    tmp.append(
        MAIN,
        &call(false, 6, "m", "Bash", json!({"command": "git status"})),
    );
    poll(&mut live, &tmp);
    tmp.append(&b, &call(true, 8, "b", "mcp__x__y", json!({})));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "general-purpose", "plain"), "change", "{got}");
}

/// The time at a node does not restart while the agent stays on it (reviewer F2): the same skill again, another skill of the same
/// step, or a second stream of the same name reaching that step.
#[test]
fn the_first_time_at_a_step_stays_while_the_step_does() {
    let tmp = Temp::new("since");
    let mut live = primed(&tmp);
    let a = sub(&tmp, "a1", "general-purpose");
    let b = sub(&tmp, "b2", "general-purpose");
    tmp.append(MAIN, &skill(false, 5, "m1", "code-review"));
    tmp.append(&a, &skill(true, 5, "a1", "tdd"));
    poll(&mut live, &tmp);
    tmp.append(MAIN, &skill(false, 8, "m2", "security-review"));
    tmp.append(&a, &skill(true, 8, "a2", "tdd"));
    tmp.append(&b, &skill(true, 9, "b1", "tdd"));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "main session", "easy-kit"), "4", "{got}");
    assert_eq!(
        got["main session"]["first_ts"], "2026-01-20T00:00:05.000000Z",
        "{got}"
    );
    assert_eq!(step(&got, "general-purpose", "easy-kit"), "3", "{got}");
    assert_eq!(
        got["general-purpose"]["first_ts"], "2026-01-20T00:00:05.000000Z",
        "{got}"
    );
}

/// A finished stream of a name gives a later one neither its step nor its time (second review S3): `a` is over (no open call) when
/// `b` begins.
#[test]
fn a_finished_stream_gives_a_new_one_neither_step_nor_time() {
    let tmp = Temp::new("finished");
    let mut live = primed(&tmp);
    let a = sub(&tmp, "a1", "general-purpose");
    let b = sub(&tmp, "b2", "general-purpose");
    tmp.append(
        &a,
        &(skill(true, 5, "a", "code-review") + &text(true, 6, "a-end")),
    );
    poll(&mut live, &tmp);
    tmp.append(MAIN, &skill(false, 10, "m", "tdd"));
    poll(&mut live, &tmp);
    tmp.append(&b, &call(true, 20, "b", "Read", json!({})));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "general-purpose", "easy-kit"), "3", "{got}");
    assert_eq!(
        got["general-purpose"]["first_ts"], "2026-01-20T00:00:20.000000Z",
        "{got}"
    );
}

/// A row that moves to a node starts its time there anew, also when one of its streams was at that node before (second review
/// S1), on easy-kit and on a flow with no stages; a warm replay says the same.
#[test]
fn a_row_that_comes_back_to_a_node_starts_its_time_again() {
    let tmp = Temp::new("back");
    let mut live = primed(&tmp);
    let a = sub(&tmp, "a1", "general-purpose");
    let b = sub(&tmp, "b2", "general-purpose");
    tmp.append(&a, &skill(true, 4, "a1", "code-review"));
    poll(&mut live, &tmp);
    tmp.append(&b, &skill(true, 20, "b1", "tdd"));
    poll(&mut live, &tmp);
    tmp.append(&a, &skill(true, 40, "a2", "security-review"));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "general-purpose", "easy-kit"), "4", "{got}");
    assert_eq!(
        got["general-purpose"]["first_ts"], "2026-01-20T00:00:40.000000Z",
        "{got}"
    );

    let tmp = Temp::new("back-plain");
    let mut live = primed(&tmp);
    let a = sub(&tmp, "a1", "helper");
    let b = sub(&tmp, "b2", "helper");
    tmp.append(&a, &call(true, 4, "a1", "Edit", json!({})));
    poll(&mut live, &tmp);
    tmp.append(
        &b,
        &call(true, 20, "b1", "Bash", json!({"command": "git status"})),
    );
    poll(&mut live, &tmp);
    tmp.append(&a, &call(true, 40, "a2", "Edit", json!({})));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "helper", "plain"), "change", "{got}");
    assert_eq!(
        got["helper"]["first_ts"], "2026-01-20T00:00:40.000000Z",
        "{got}"
    );
    let again = restarted(&tmp, &[a.as_str(), b.as_str()]);
    assert_eq!(rows(&again), rows(&live));
}

/// The time at a node starts once, at the first call there after another stream's node, and later calls leave it (third review
/// T1); it does not go back when that other stream stops counting (T2). A warm replay says the same.
#[test]
fn the_time_at_a_node_stays_through_later_calls_and_a_new_stream() {
    let tmp = Temp::new("stays");
    let mut live = primed(&tmp);
    let a = sub(&tmp, "a1", "helper");
    let b = sub(&tmp, "b2", "helper");
    let c = sub(&tmp, "c3", "helper");
    tmp.append(&a, &call(true, 1, "a1", "Edit", json!({})));
    poll(&mut live, &tmp);
    tmp.append(
        &b,
        &(call(true, 20, "b1", "Read", json!({})) + &text(true, 21, "b-end")),
    );
    poll(&mut live, &tmp);
    for (sec, id) in [(30, "a2"), (40, "a3")] {
        tmp.append(&a, &call(true, sec, id, "Edit", json!({})));
        poll(&mut live, &tmp);
        let got = agents(&live);
        assert_eq!(step(&got, "helper", "plain"), "change", "{got}");
        assert_eq!(
            got["helper"]["first_ts"], "2026-01-20T00:00:30.000000Z",
            "{got}"
        );
    }
    tmp.append(&c, &call(true, 45, "c1", "Edit", json!({})));
    tmp.append(&a, &call(true, 50, "a4", "Edit", json!({})));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(
        got["helper"]["first_ts"], "2026-01-20T00:00:30.000000Z",
        "{got}"
    );
    let again = restarted(&tmp, &[a.as_str(), b.as_str(), c.as_str()]);
    assert_eq!(rows(&again), rows(&live));
}

/// A stream with no open call and no record within 5 minutes of its name's newest one no longer places the row (third review
/// T3): the finished-looking `a` is on Stage 4, the row follows the session's Stage 3.
#[test]
fn a_stream_quiet_for_five_minutes_no_longer_places_the_row() {
    let tmp = Temp::new("quiet");
    let mut live = primed(&tmp);
    let a = sub(&tmp, "a1", "general-purpose");
    let b = sub(&tmp, "b2", "general-purpose");
    tmp.append(&b, &call(true, 5, "b1", "Read", json!({})));
    tmp.append(
        &a,
        &(skill(true, 6, "a1", "code-review") + &text(true, 7, "a-end")),
    );
    poll(&mut live, &tmp);
    tmp.append(MAIN, &skill(false, 8, "m", "tdd"));
    poll(&mut live, &tmp);
    assert_eq!(
        step(&agents(&live), "general-purpose", "easy-kit"),
        "4",
        "still current"
    );
    tmp.append(&b, &text_at(true, "2026-01-20T00:06:00Z", "b-late"));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "general-purpose", "easy-kit"), "3", "{got}");
}

/// The `first_ts` of one agent's row, and that a warm replay of the same files says the same rows.
fn since_and_replay(live: &LiveTail, tmp: &Temp, files: &[&str], agent: &str) -> Value {
    let again = restarted(tmp, files);
    assert_eq!(rows(&again), rows(live), "a warm replay differs");
    agents(live)[agent]["first_ts"].clone()
}

/// T138 (R1): a row that stood on a step by its type, the session's stage or the session's newest call keeps its start
/// when its own Skill call or matching call later puts it on the same step; live and after a restart.
#[test]
fn the_time_at_a_step_stays_when_the_agent_s_own_call_confirms_it() {
    let at = |sec: u32| json!(format!("2026-01-20T00:00:{sec:02}.000000Z"));
    // main `tdd`; a `backend-developer` (type on Stage 3) reads, edits, then calls `tdd` itself
    let tmp = Temp::new("r1-type");
    let mut live = primed(&tmp);
    let dev = sub(&tmp, "a1", "backend-developer");
    tmp.append(MAIN, &skill(false, 0, "m", "tdd"));
    tmp.append(&dev, &call(true, 1, "d1", "Read", json!({})));
    poll(&mut live, &tmp);
    tmp.append(&dev, &call(true, 30, "d2", "Edit", json!({})));
    poll(&mut live, &tmp);
    assert_eq!(agents(&live)["backend-developer"]["first_ts"], at(1));
    tmp.append(&dev, &skill(true, 50, "d3", "tdd"));
    poll(&mut live, &tmp);
    assert_eq!(step(&agents(&live), "backend-developer", "easy-kit"), "3");
    assert_eq!(
        since_and_replay(&live, &tmp, &[MAIN, &dev], "backend-developer"),
        at(1)
    );

    // main `code-review`; a `general-purpose` (no step of its own) reads twice, then calls `code-review`
    let tmp = Temp::new("r1-session-stage");
    let mut live = primed(&tmp);
    let gp = sub(&tmp, "a1", "general-purpose");
    tmp.append(MAIN, &skill(false, 1, "m", "code-review"));
    tmp.append(&gp, &call(true, 5, "g1", "Read", json!({})));
    poll(&mut live, &tmp);
    tmp.append(&gp, &call(true, 20, "g2", "Read", json!({})));
    poll(&mut live, &tmp);
    tmp.append(&gp, &skill(true, 40, "g3", "code-review"));
    poll(&mut live, &tmp);
    assert_eq!(step(&agents(&live), "general-purpose", "easy-kit"), "4");
    assert_eq!(
        since_and_replay(&live, &tmp, &[MAIN, &gp], "general-purpose"),
        at(5)
    );

    // the main session follows a sub-agent's `code-review`, then calls `security-review` (Stage 4 too) itself
    let tmp = Temp::new("r1-main");
    let mut live = primed(&tmp);
    let gp = sub(&tmp, "a1", "general-purpose");
    tmp.append(MAIN, &call(false, 1, "m1", "Read", json!({})));
    tmp.append(&gp, &skill(true, 5, "g1", "code-review"));
    poll(&mut live, &tmp);
    tmp.append(MAIN, &call(false, 20, "m2", "Read", json!({})));
    poll(&mut live, &tmp);
    tmp.append(MAIN, &skill(false, 40, "m3", "security-review"));
    poll(&mut live, &tmp);
    assert_eq!(step(&agents(&live), "main session", "easy-kit"), "4");
    assert_eq!(
        since_and_replay(&live, &tmp, &[MAIN, &gp], "main session"),
        at(5)
    );

    // plain: a `helper` with no matching call follows the main session's Edit, then edits itself
    let tmp = Temp::new("r1-plain");
    let mut live = primed(&tmp);
    let h = sub(&tmp, "a1", "helper");
    tmp.append(&h, &text(true, 1, "h1"));
    tmp.append(MAIN, &call(false, 5, "m1", "Edit", json!({})));
    poll(&mut live, &tmp);
    tmp.append(&h, &call(true, 20, "h2", "Edit", json!({})));
    poll(&mut live, &tmp);
    assert_eq!(step(&agents(&live), "helper", "plain"), "change");
    assert_eq!(since_and_replay(&live, &tmp, &[MAIN, &h], "helper"), at(5));
}

/// T138 (R3): the time of the two session fallbacks: since the session's stage reached the step (not its newest Skill call
/// there), and since the session's newest call of another agent reached the node.
#[test]
fn the_session_fallbacks_date_the_step_from_when_the_session_reached_it() {
    let at = |sec: u32| json!(format!("2026-01-20T00:00:{sec:02}.000000Z"));
    let tmp = Temp::new("r3-stage");
    let mut live = primed(&tmp);
    let gp = sub(&tmp, "a1", "general-purpose");
    tmp.append(&gp, &call(true, 2, "g1", "Read", json!({})));
    tmp.append(MAIN, &skill(false, 5, "m1", "code-review"));
    poll(&mut live, &tmp);
    tmp.append(MAIN, &skill(false, 20, "m2", "security-review"));
    tmp.append(&gp, &call(true, 21, "g2", "Read", json!({})));
    poll(&mut live, &tmp);
    assert_eq!(step(&agents(&live), "general-purpose", "easy-kit"), "4");
    assert_eq!(
        since_and_replay(&live, &tmp, &[MAIN, &gp], "general-purpose"),
        at(5)
    );

    let tmp = Temp::new("r3-call");
    let mut live = primed(&tmp);
    let h = sub(&tmp, "a1", "helper");
    tmp.append(&h, &text(true, 1, "h1"));
    tmp.append(MAIN, &call(false, 5, "m1", "Edit", json!({})));
    poll(&mut live, &tmp);
    tmp.append(MAIN, &call(false, 20, "m2", "Edit", json!({})));
    tmp.append(&h, &text(true, 21, "h2"));
    poll(&mut live, &tmp);
    assert_eq!(step(&agents(&live), "helper", "plain"), "change");
    assert_eq!(since_and_replay(&live, &tmp, &[MAIN, &h], "helper"), at(5));
}

/// T138 (R2): a sub-agent whose type arrives after its first call: a node computed under `sub-agent` does not split its stay
/// once the type is known, so the live tail and a warm replay give the same start.
#[test]
fn a_late_type_does_not_split_the_time_at_a_node() {
    let tmp = Temp::new("r2");
    let mut live = primed(&tmp);
    tmp.append(
        SUB,
        &call(true, 1, "z1", "Bash", json!({"command": "git log"})),
    );
    poll(&mut live, &tmp);
    meta(&tmp, "Explore");
    poll(&mut live, &tmp);
    tmp.append(SUB, &call(true, 20, "z2", "Read", json!({})));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert!(got.get("Explore").is_some(), "{got}");
    assert_eq!(
        since_and_replay(&live, &tmp, &[SUB], "Explore"),
        json!("2026-01-20T00:00:01.000000Z")
    );
}

/// T138 (review G1): a row that stood on another own node first starts its time at the new node anew, even when the
/// fallback placement (its type) would give the same node: no start before the row reached the step.
#[test]
fn an_own_cause_after_another_own_node_does_not_take_the_fallback_s_start() {
    let tmp = Temp::new("g1-kit");
    let mut live = primed(&tmp);
    let dev = sub(&tmp, "a1", "backend-developer");
    tmp.append(&dev, &call(true, 1, "d1", "Read", json!({})));
    tmp.append(&dev, &skill(true, 5, "d2", "code-review"));
    poll(&mut live, &tmp);
    tmp.append(&dev, &skill(true, 40, "d3", "tdd"));
    poll(&mut live, &tmp);
    assert_eq!(step(&agents(&live), "backend-developer", "easy-kit"), "3");
    assert_eq!(
        since_and_replay(&live, &tmp, &[&dev], "backend-developer"),
        json!("2026-01-20T00:00:40.000000Z")
    );

    let tmp = Temp::new("g1-plain");
    let mut live = primed(&tmp);
    let plan = sub(&tmp, "a1", "Plan");
    tmp.append(&plan, &call(true, 1, "p1", "Read", json!({})));
    poll(&mut live, &tmp);
    tmp.append(&plan, &call(true, 40, "p2", "Edit", json!({})));
    poll(&mut live, &tmp);
    assert_eq!(
        since_and_replay(&live, &tmp, &[&plan], "Plan"),
        json!("2026-01-20T00:00:40.000000Z")
    );
}

// -- T139: the owner's own flows (FR-119) ----------------------------------------------------------------------------

/// `flows.json`'s shape: repo `demo` (the sessions' `cwd`) on the own flow `mine`.
fn mine() -> (Vec<Value>, serde_json::Map<String, Value>) {
    let sig = |v: Value| {
        let mut all =
            json!({"stages": [], "skills": [], "agents": [], "tools": [], "commands": []});
        for (k, x) in v.as_object().unwrap() {
            all[k] = x.clone();
        }
        all
    };
    let flow = json!({"id": "mine", "name": "Mine", "gates": [], "steps": [
        {"id": "build", "name": "Build", "parts": [], "agents": [], "signals": sig(json!({"tools": ["Edit"]}))},
        {"id": "check", "name": "Check", "parts": [], "agents": [], "signals": sig(json!({"agents": ["qa-expert"], "skills": ["lint"]}))},
        {"id": "ship", "name": "Ship", "parts": [], "agents": [], "signals": sig(json!({"commands": ["git"], "stages": ["4"]}))},
    ]});
    let projects = json!({"demo": "mine"}).as_object().unwrap().clone();
    (vec![flow], projects)
}

fn own(live: &mut LiveTail) {
    let (flows, projects) = mine();
    live.set_own_flows(&flows, &projects);
}

/// T139 AC 1, AC 2: a session of a repo on an own flow gets a step of that flow from its calls, and its time counts from
/// the first call at that step of the repo's flow (not from its first record, which no step of the flow matches).
#[test]
fn an_agent_of_an_assigned_repo_is_placed_on_its_own_flow_and_dated_there() {
    let tmp = Temp::new("own-call");
    let mut live = primed(&tmp);
    own(&mut live);
    tmp.append(MAIN, &call(false, 5, "r", "Read", json!({})));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(
        step(&got, "main session", "mine"),
        Value::Null,
        "no step yet: {got}"
    );
    assert_eq!(
        step(&got, "main session", "plain"),
        "understand",
        "built-ins unchanged"
    );
    tmp.append(MAIN, &call(false, 6, "e", "Edit", json!({})));
    tmp.append(MAIN, &call(false, 7, "e2", "Edit", json!({})));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "main session", "mine"), "build", "{got}");
    assert_eq!(
        got["main session"]["first_ts"],
        "2026-01-20T00:00:06.000000Z"
    );
    tmp.append(
        MAIN,
        &call(false, 8, "g", "Bash", json!({"command": "git status"})),
    );
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "main session", "mine"), "ship", "{got}");
    assert_eq!(
        got["main session"]["first_ts"],
        "2026-01-20T00:00:08.000000Z"
    );
    assert_eq!(step(&got, "main session", "plain"), "ship");
    let keys: Vec<String> = got["main session"]["steps"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    assert_eq!(
        keys,
        ["easy-kit", "mine", "plain"],
        "the built-ins and the repo's flow (a map: sorted)"
    );
}

/// T139 AC 1: the FR-118 order on an own flow: own stage, own call, a type one step lists, the session's stage, the
/// session's newest call.
#[test]
fn an_own_flow_places_by_stage_then_call_then_type_then_the_session() {
    let tmp = Temp::new("own-order");
    let mut live = primed(&tmp);
    own(&mut live);
    meta(&tmp, "qa-expert");
    tmp.append(SUB, &text(true, 5, "q"));
    poll(&mut live, &tmp);
    assert_eq!(
        step(&agents(&live), "qa-expert", "mine"),
        "check",
        "its type"
    );
    tmp.append(SUB, &call(true, 6, "e", "Edit", json!({})));
    poll(&mut live, &tmp);
    assert_eq!(
        step(&agents(&live), "qa-expert", "mine"),
        "build",
        "its own call"
    );
    tmp.append(SUB, &skill(true, 7, "c", "code-review"));
    poll(&mut live, &tmp);
    assert_eq!(
        step(&agents(&live), "qa-expert", "mine"),
        "ship",
        "its own stage (4)"
    );
    // the main session: no own stage, call or type -> the session's stage
    tmp.append(MAIN, &text(false, 8, "m"));
    poll(&mut live, &tmp);
    assert_eq!(
        step(&agents(&live), "main session", "mine"),
        "ship",
        "the session's stage"
    );
    // a session with no stage: the session's newest matching call
    let tmp = Temp::new("own-newest");
    let mut live = primed(&tmp);
    own(&mut live);
    meta(&tmp, "backend-developer");
    tmp.append(SUB, &call(true, 5, "e", "Edit", json!({})));
    tmp.append(MAIN, &text(false, 6, "m"));
    poll(&mut live, &tmp);
    assert_eq!(
        step(&agents(&live), "main session", "mine"),
        "build",
        "the session's newest call"
    );
    tmp.append(MAIN, &skill(false, 7, "l", "plugin:lint"));
    poll(&mut live, &tmp);
    assert_eq!(
        step(&agents(&live), "main session", "mine"),
        "check",
        "a Skill name, plugin prefix cut"
    );
}

/// T139 AC 3, AC 6: a flow given while the session runs is used at once; deleting it (or a refused file, which hands
/// none) takes the session back to the built-ins; each change moves `state_version` once.
#[test]
fn a_change_of_the_own_flows_is_used_live_and_a_deleted_flow_falls_back() {
    let tmp = Temp::new("own-change");
    let mut live = primed(&tmp);
    tmp.append(MAIN, &call(false, 5, "e", "Edit", json!({})));
    poll(&mut live, &tmp);
    let built_in = rows(&live);
    assert_eq!(step(&agents(&live), "main session", "mine"), Value::Null);
    let v = live.state_version();
    own(&mut live);
    assert_eq!(live.state_version(), v + 1, "one move for the new flow");
    let got = agents(&live);
    assert_eq!(
        step(&got, "main session", "mine"),
        Value::Null,
        "the Edit came before the flow: {got}"
    );
    tmp.append(MAIN, &call(false, 7, "e2", "Edit", json!({})));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "main session", "mine"), "build", "{got}");
    assert_eq!(
        got["main session"]["first_ts"],
        "2026-01-20T00:00:07.000000Z"
    );
    own(&mut live);
    assert_eq!(
        live.state_version(),
        v + 2,
        "the same flows again move nothing"
    );
    // the repo re-assigned to nothing (the flow deleted): the built-in rows come back
    live.set_own_flows(&[], &serde_json::Map::new());
    assert_eq!(live.state_version(), v + 3);
    let back = rows(&live);
    assert_eq!(back[0]["steps"], built_in[0]["steps"], "{back}");
    assert_eq!(back[0]["first_ts"], built_in[0]["first_ts"], "{back}");
}

/// T139: a warm replay (the feed hands the flows before its first step) gives what following live gave.
#[test]
fn a_warm_replay_places_on_the_own_flow_as_following_live() {
    let tmp = Temp::new("own-warm");
    let mut live = primed(&tmp);
    own(&mut live);
    meta(&tmp, "qa-expert");
    tmp.append(MAIN, &call(false, 5, "r", "Read", json!({})));
    tmp.append(SUB, &call(true, 6, "e", "Edit", json!({})));
    poll(&mut live, &tmp);
    tmp.append(
        MAIN,
        &call(false, 8, "g", "Bash", json!({"command": "git log"})),
    );
    tmp.append(SUB, &call(true, 9, "e2", "Edit", json!({})));
    poll(&mut live, &tmp);
    let cold = restarted_with(&tmp, &[MAIN, SUB], own);
    assert_eq!(rows(&cold), rows(&live));
    assert_eq!(step(&agents(&cold), "main session", "mine"), "ship");
    assert_eq!(step(&agents(&cold), "qa-expert", "mine"), "build");
}

/// One own flow `pf` with these steps, repo `demo` on it.
fn pf(steps: Value) -> (Vec<Value>, serde_json::Map<String, Value>) {
    let flow = json!({"id": "pf", "name": "P", "gates": [], "steps": steps});
    (
        vec![flow],
        json!({"demo": "pf"}).as_object().unwrap().clone(),
    )
}

/// An own step signalled by these stages and tools.
fn own_step(id: &str, stages: Value, tools: Value) -> Value {
    json!({"id": id, "name": id, "parts": [], "agents": [],
           "signals": {"stages": stages, "skills": [], "agents": [], "tools": tools, "commands": []}})
}

/// T139 review F1: two stages that share one easy-kit step (`1`, `1.5`) but sit on two own steps: the time at the second
/// counts from the call that reached it, not from the first.
#[test]
fn two_stages_of_one_kit_step_on_two_own_steps_are_dated_apart() {
    let tmp = Temp::new("own-f1");
    let mut live = primed(&tmp);
    let (f, p) = pf(json!([
        own_step("a", json!(["1"]), json!([])),
        own_step("b", json!(["1.5"]), json!([]))
    ]));
    live.set_own_flows(&f, &p);
    tmp.append(MAIN, &skill(false, 5, "k1", "map-codebase"));
    tmp.append(MAIN, &skill(false, 8, "k2", "craft-agent"));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "main session", "pf"), "b");
    assert_eq!(
        got["main session"]["first_ts"], "2026-01-20T00:00:08.000000Z",
        "{got}"
    );
}

/// T139 review F2: one own step holding two stages of two easy-kit steps: moving between them is no move on the own flow.
#[test]
fn two_stages_on_one_own_step_keep_the_first_time() {
    let tmp = Temp::new("own-f2");
    let mut live = primed(&tmp);
    let (f, p) = pf(json!([
        own_step("x", json!(["2", "3"]), json!([])),
        own_step("y", json!(["4"]), json!([]))
    ]));
    live.set_own_flows(&f, &p);
    tmp.append(MAIN, &skill(false, 5, "k1", "to-issues"));
    tmp.append(MAIN, &skill(false, 8, "k2", "tdd"));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "main session", "pf"), "x");
    assert_eq!(
        got["main session"]["first_ts"], "2026-01-20T00:00:05.000000Z",
        "{got}"
    );
    // the session's stage, for an agent with none of its own, is dated on the own flow too
    meta(&tmp, "backend-developer");
    tmp.append(SUB, &text(true, 9, "t"));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "backend-developer", "pf"), "x");
    assert_eq!(
        got["backend-developer"]["first_ts"], "2026-01-20T00:00:09.000000Z",
        "its first record, after the session reached x"
    );
}

/// T139 review F3: an edit that splits a step never dates the row before a call of the new step; the start counts from
/// the newest kept call, as a restart with the new flow does.
#[test]
fn an_edit_that_splits_a_step_does_not_date_the_row_from_a_call_of_the_other_step() {
    let tmp = Temp::new("own-f3");
    let mut live = primed(&tmp);
    let (f, p) = pf(json!([own_step("a", json!([]), json!(["Read", "Edit"]))]));
    live.set_own_flows(&f, &p);
    tmp.append(MAIN, &call(false, 5, "r", "Read", json!({})));
    tmp.append(MAIN, &call(false, 7, "e", "Edit", json!({})));
    poll(&mut live, &tmp);
    assert_eq!(
        agents(&live)["main session"]["first_ts"],
        "2026-01-20T00:00:05.000000Z"
    );
    let (f, p) = pf(json!([
        own_step("a", json!([]), json!(["Read"])),
        own_step("b", json!([]), json!(["Edit"]))
    ]));
    live.set_own_flows(&f, &p);
    let got = agents(&live);
    assert_eq!(step(&got, "main session", "pf"), "b");
    assert_eq!(
        got["main session"]["first_ts"], "2026-01-20T00:00:07.000000Z",
        "{got}"
    );
    let warm = restarted_with(&tmp, &[MAIN], |t| t.set_own_flows(&f, &p));
    assert_eq!(
        rows(&warm),
        rows(&live),
        "live and a restart with the new flow agree"
    );
}

/// T139 review F4: a record that moves a one-stream session into an assigned repo (no call) moves `state_version`.
#[test]
fn a_record_that_brings_the_session_onto_an_own_flow_moves_the_version() {
    let tmp = Temp::new("own-f4");
    let mut live = primed(&tmp);
    own(&mut live);
    tmp.append(
        MAIN,
        &call(false, 5, "e", "Edit", json!({})).replace("/work/demo", "/work/other"),
    );
    poll(&mut live, &tmp);
    assert_eq!(step(&agents(&live), "main session", "mine"), Value::Null);
    let v = live.state_version();
    tmp.append(MAIN, &text(false, 6, "t"));
    poll(&mut live, &tmp);
    assert_eq!(live.snapshot(NOW)["sessions"][0]["project"], "demo");
    assert!(live.state_version() > v, "the rows changed with the flow");
    assert_eq!(
        rows(&live)[0]["steps"]["mine"],
        Value::Null,
        "no own call yet"
    );
}

/// One own step signalled by tools and a sub-agent type.
fn own_typed(id: &str, tools: Value, agents: Value) -> Value {
    json!({"id": id, "name": id, "parts": [], "agents": [],
           "signals": {"stages": [], "skills": [], "agents": agents, "tools": tools, "commands": []}})
}

/// T139 second review R1: an edit while the kept call's stay holds one call does not date the row from before that call
/// (the T138 fallback must not take the first record); live and a restart with the new flow agree.
#[test]
fn an_edit_with_one_kept_call_does_not_date_the_row_from_its_first_record() {
    let tmp = Temp::new("own-r1");
    let mut live = primed(&tmp);
    let (f, p) = pf(json!([own_typed(
        "a",
        json!(["Edit"]),
        json!(["backend-developer"])
    )]));
    live.set_own_flows(&f, &p);
    meta(&tmp, "backend-developer");
    tmp.append(SUB, &text(true, 3, "t"));
    tmp.append(SUB, &call(true, 5, "r", "Read", json!({})));
    tmp.append(SUB, &call(true, 7, "e", "Edit", json!({})));
    poll(&mut live, &tmp);
    let (f, p) = pf(json!([
        own_typed("r", json!(["Read"]), json!([])),
        own_typed("a", json!(["Edit"]), json!(["backend-developer"]))
    ]));
    live.set_own_flows(&f, &p);
    let got = agents(&live);
    assert_eq!(step(&got, "backend-developer", "pf"), "a");
    assert_eq!(
        got["backend-developer"]["first_ts"], "2026-01-20T00:00:07.000000Z",
        "{got}"
    );
    let warm = restarted_with(&tmp, &[SUB], |t| t.set_own_flows(&f, &p));
    assert_eq!(
        rows(&warm),
        rows(&live),
        "live and a restart with the new flow agree"
    );
}

/// T139 second review R2: an agent placed by the session's stage is dated on the own flow's steps (stages 1 and 1.5 share
/// one easy-kit step but sit on two own steps).
#[test]
fn the_session_stage_is_dated_on_the_own_flow_s_steps() {
    let tmp = Temp::new("own-r2");
    let mut live = primed(&tmp);
    let (f, p) = pf(json!([
        own_step("a", json!(["1"]), json!([])),
        own_step("b", json!(["1.5"]), json!([]))
    ]));
    live.set_own_flows(&f, &p);
    meta(&tmp, "backend-developer");
    tmp.append(SUB, &text(true, 4, "t"));
    tmp.append(MAIN, &skill(false, 5, "k1", "map-codebase"));
    tmp.append(MAIN, &skill(false, 8, "k2", "craft-agent"));
    tmp.append(SUB, &text(true, 9, "t2"));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "backend-developer", "pf"), "b");
    assert_eq!(
        got["backend-developer"]["first_ts"], "2026-01-20T00:00:08.000000Z",
        "{got}"
    );
}

/// T139 second review R3: an agent's own stage confirming the own step it already stood on by the session's stage keeps
/// that earlier start, though its own calls moved between two easy-kit steps (2 then 3, one own step).
#[test]
fn an_own_stage_on_the_own_step_the_session_put_it_on_keeps_the_start() {
    let tmp = Temp::new("own-r3");
    let mut live = primed(&tmp);
    let (f, p) = pf(json!([
        own_step("a", json!(["2", "3"]), json!([])),
        own_step("b", json!(["4"]), json!([]))
    ]));
    live.set_own_flows(&f, &p);
    meta(&tmp, "backend-developer");
    tmp.append(SUB, &text(true, 2, "t"));
    tmp.append(MAIN, &skill(false, 5, "k1", "tdd"));
    tmp.append(SUB, &skill(true, 6, "k2", "to-issues"));
    tmp.append(SUB, &skill(true, 9, "k3", "tdd"));
    poll(&mut live, &tmp);
    let got = agents(&live);
    assert_eq!(step(&got, "backend-developer", "pf"), "a");
    assert_eq!(
        got["backend-developer"]["first_ts"], "2026-01-20T00:00:05.000000Z",
        "on `a` since the session reached it: {got}"
    );
}
