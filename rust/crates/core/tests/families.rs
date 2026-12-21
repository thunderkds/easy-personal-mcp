//! T196 (FR-167): what is inside each main session, read from the names and the heads of the transcripts.
//!
//! Every folder is a temp one under `CARGO_TARGET_TMPDIR`, removed even when an assertion fails; no real home is read.

use easy_personal_core::families::{Counts, Families, Index};
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

struct Temp(PathBuf);

impl Temp {
    fn new(tag: &str) -> Temp {
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "t196-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("projects/p")).unwrap();
        Temp(dir)
    }
    fn root(&self) -> PathBuf {
        self.0.join("projects")
    }
    fn file(&self, id: &str) -> PathBuf {
        self.root().join(format!("p/{id}.jsonl"))
    }
    /// A transcript: started by `parent` (when given), with this entrypoint and first prompt.
    fn session(&self, id: &str, parent: Option<&str>, entrypoint: &str, prompt: Value) {
        fs::write(
            self.file(id),
            head(id, parent) + &user(id, entrypoint, prompt),
        )
        .unwrap();
    }
    fn agent(&self, id: &str, agent: &str) {
        let dir = self.root().join(format!("p/{id}/subagents"));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(format!("agent-{agent}.jsonl")), "{}\n").unwrap();
    }
    fn scan(&self) -> Families {
        Index::default().scan(&[self.root()])
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn head(id: &str, parent: Option<&str>) -> String {
    let start = format!(
        "{}\n",
        json!({"type": "mode", "mode": "normal", "sessionId": id})
    );
    match parent {
        None => start,
        Some(parent) => {
            let from = json!({"type": "derived-from", "v": 1, "sessionId": id, "sessions": [
                {"type": "claude_code_session", "id": parent, "via": "subprocess", "started": id}]});
            format!("{start}{from}\n")
        }
    }
}

fn user(id: &str, entrypoint: &str, prompt: Value) -> String {
    let r = json!({"type": "user", "sessionId": id, "cwd": "/work/wt-T007", "entrypoint": entrypoint,
                   "timestamp": "2026-01-20T00:00:05Z", "message": {"role": "user", "content": prompt}});
    format!("{r}\n")
}

fn verify() -> Value {
    json!(
        "<command-message>verify</command-message>\n<command-name>/verify</command-name>\n<command-args>T007 secret words</command-args>"
    )
}

fn counts(agents: usize, processes: usize) -> Counts {
    Counts {
        agents,
        processes,
        ..Counts::default()
    }
}

fn ids<'a>(f: &'a Families, id: &str) -> Vec<&'a str> {
    let mut all = f.inside(id);
    all.sort_unstable();
    all
}

#[test]
fn a_main_session_holds_what_it_started_down_to_the_last_one() {
    let tmp = Temp::new("tree");
    tmp.session("mum", None, "cli", json!("hello"));
    tmp.session("kid", Some("mum"), "sdk-cli", verify());
    tmp.session("grandkid", Some("kid"), "sdk-cli", json!("do it"));
    tmp.session("other", None, "cli", json!("hello"));
    tmp.agent("mum", "a1");
    tmp.agent("mum", "a2");
    tmp.agent("kid", "b1");
    let f = tmp.scan();
    assert_eq!(ids(&f, "mum"), ["grandkid", "kid"]);
    assert_eq!(
        f.counts("mum"),
        counts(3, 2),
        "every sub-agent in the tree, every sub-process"
    );
    assert_eq!(f.counts("kid"), counts(1, 1));
    assert_eq!(f.counts("other"), counts(0, 0));
    assert_eq!(f.counts("unknown"), counts(0, 0));
    assert_eq!(f.ancestors("grandkid"), ["kid", "mum"]);
    let kid = f.node("kid").unwrap();
    assert_eq!(
        (
            kid.parent.as_deref(),
            kid.project.as_deref(),
            kid.command.as_deref(),
            kid.agents
        ),
        (Some("mum"), Some("wt-T007"), Some("/verify"), 1)
    );
    assert_eq!(kid.first.as_deref(), Some("2026-01-20T00:00:05.000000Z"));
    assert!(kid.last.is_some());
    assert_eq!(
        f.node("grandkid").unwrap().command,
        None,
        "a prompt is never taken"
    );
}

#[test]
fn a_session_the_owner_typed_in_is_a_main_session() {
    let tmp = Temp::new("typed");
    tmp.session("mum", None, "cli", json!("hello"));
    tmp.session("typed", Some("mum"), "cli", json!("hello"));
    tmp.session("kid", Some("typed"), "sdk-ts", json!("x"));
    let f = tmp.scan();
    assert_eq!(f.node("typed").unwrap().parent, None);
    assert_eq!(f.counts("mum"), counts(0, 0));
    assert_eq!(ids(&f, "typed"), ["kid"]);
}

#[test]
fn a_loop_hides_nothing() {
    let tmp = Temp::new("loop");
    tmp.session("a", Some("b"), "sdk-cli", json!("x"));
    tmp.session("b", Some("a"), "sdk-cli", json!("x"));
    tmp.session("tail", Some("a"), "sdk-cli", json!("x"));
    let f = tmp.scan();
    for id in ["a", "b"] {
        assert!(f.ancestors(id).is_empty(), "{id} keeps its own row");
    }
    assert_eq!(f.ancestors("tail"), ["a"]);
}

#[test]
fn a_command_that_is_not_a_plain_name_is_not_shown() {
    let tmp = Temp::new("command");
    for (n, (text, want)) in [
        (
            json!("<command-name>/verify</command-name>"),
            Some("/verify"),
        ),
        (
            json!([{"type": "text", "text": "<command-name>/a:b-c</command-name>"}]),
            Some("/a:b-c"),
        ),
        (json!("<command-name>/do this now</command-name>"), None),
        (json!("<command-name>rm</command-name>"), None),
        (json!("see <command-name>/verify</command-name>"), None),
        (
            json!(format!("<command-name>/{}</command-name>", "x".repeat(90))),
            None,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let id = format!("s{n}");
        tmp.session(&id, None, "sdk-cli", text.clone());
        assert_eq!(
            tmp.scan().node(&id).unwrap().command.as_deref(),
            want,
            "{text}"
        );
    }
}

#[test]
fn a_file_without_its_first_prompt_is_read_again_and_a_known_one_is_not() {
    let tmp = Temp::new("again");
    let mut index = Index::default();
    fs::write(tmp.file("kid"), head("kid", Some("mum"))).unwrap();
    // no entrypoint yet: who started it is known, so it is inside
    assert_eq!(index.scan(&[tmp.root()]).ancestors("kid"), ["mum"]);
    tmp.session("kid", Some("mum"), "cli", json!("x"));
    assert!(
        index.scan(&[tmp.root()]).ancestors("kid").is_empty(),
        "typed after all"
    );
    // complete now: the head is kept, the same file is not read again
    let inode = |p: &Path| std::os::unix::fs::MetadataExt::ino(&fs::metadata(p).unwrap());
    let before = inode(&tmp.file("kid"));
    tmp.session("kid", Some("mum"), "sdk-cli", json!("x"));
    assert_eq!(inode(&tmp.file("kid")), before);
    assert!(index.scan(&[tmp.root()]).ancestors("kid").is_empty());
    // another file of the same name is
    fs::remove_file(tmp.file("kid")).unwrap();
    fs::write(tmp.file("pad"), "").unwrap(); // takes the freed inode
    tmp.session("kid", Some("mum"), "sdk-cli", json!("x"));
    assert_eq!(index.scan(&[tmp.root()]).ancestors("kid"), ["mum"]);
    // a file that is gone leaves the answer
    fs::remove_file(tmp.file("kid")).unwrap();
    assert!(index.scan(&[tmp.root()]).node("kid").is_none());
}

#[test]
fn a_symlink_and_a_file_in_another_place_are_not_read() {
    let tmp = Temp::new("links");
    let away = tmp.0.join("away");
    fs::create_dir_all(away.join("subagents")).unwrap();
    let text = head("link", Some("mum")) + &user("link", "sdk-cli", json!("x"));
    fs::write(away.join("link.jsonl"), &text).unwrap();
    fs::write(away.join("subagents/agent-x.jsonl"), "{}\n").unwrap();
    tmp.session("mum", None, "cli", json!("x"));
    std::os::unix::fs::symlink(away.join("link.jsonl"), tmp.file("link")).unwrap();
    std::os::unix::fs::symlink(&away, tmp.root().join("q")).unwrap();
    std::os::unix::fs::symlink(&away, tmp.root().join("p/mum")).unwrap();
    fs::write(tmp.root().join("top.jsonl"), &text).unwrap();
    fs::write(tmp.root().join("p/bad name.jsonl"), &text).unwrap();
    let f = tmp.scan();
    assert_eq!(f.counts("mum"), counts(0, 0));
    for id in ["link", "top", "bad name"] {
        assert!(f.node(id).is_none(), "{id}");
    }
}

#[test]
fn equal_trees_are_equal_whatever_the_files_grew_to() {
    let tmp = Temp::new("equal");
    tmp.session("mum", None, "cli", json!("x"));
    tmp.session("kid", Some("mum"), "sdk-cli", json!("x"));
    let mut index = Index::default();
    let first = index.scan(&[tmp.root()]);
    let more = fs::read_to_string(tmp.file("kid")).unwrap() + &user("kid", "sdk-cli", json!("y"));
    fs::write(tmp.file("kid"), more).unwrap();
    assert!(first.same_tree(&index.scan(&[tmp.root()])));
    tmp.agent("kid", "a1");
    assert!(!first.same_tree(&index.scan(&[tmp.root()])));
}

#[test]
fn a_sub_agent_runs_until_it_says_finished_or_was_quiet_too_long() {
    let tmp = Temp::new("running");
    tmp.session("mum", None, "cli", json!("x"));
    let dir = tmp.root().join("p/mum/subagents");
    let meta = |agent: &str, meta: Value| {
        tmp.agent("mum", agent);
        fs::write(
            dir.join(format!("agent-{agent}.meta.json")),
            meta.to_string(),
        )
        .unwrap();
    };
    let call = json!({"agentType": "reviewer", "toolUseId": "toolu_1"});
    meta("runs", call.clone());
    meta(
        "done",
        json!({"agentType": "reviewer", "toolUseId": "toolu_2", "finished": true}),
    );
    meta("dead", call);
    tmp.agent("mum", "nometa");
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3 * 3600);
    fs::File::options()
        .write(true)
        .open(dir.join("agent-dead.jsonl"))
        .unwrap()
        .set_modified(old)
        .unwrap();
    let first = tmp.scan();
    let counts = first.counts("mum");
    assert_eq!((counts.agents, counts.agents_running), (4, 1));
    meta("runs", json!({"agentType": "reviewer", "finished": true}));
    let then = tmp.scan();
    assert_eq!(then.counts("mum").agents_running, 0);
    assert!(!first.same_tree(&then), "the page is told");
}
