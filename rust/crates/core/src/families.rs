//! T196 (FR-167): which sessions are inside which, for the tree of the Live and the Past list. Rust only.
//!
//! A main session holds its sub-agents (`<id>/subagents/agent-*.jsonl`, counted by name) and the sessions a `claude` process
//! of it wrote (their `derived-from` record, T195), down to the last one. A session the owner typed in (an entrypoint that
//! does not start with `sdk`) is a main session, whatever opened it.
//!
//! Only regular files at `<projects>/<folder>/<id>.jsonl` are opened, no symlink on the way, and only the first
//! [`HEAD_LINES`] lines of each. From a first prompt only the name of a slash command is taken; no other text is kept.

use crate::ingest::json::{self, Value};
use crate::live::{self, Next, next_line, open_regular, parent_of, project_name, safe_bytes};
use crate::metrics::{format_stored, parse_iso};
use crate::sessions::valid_session_id;
use crate::transcript::{agent_meta, valid_agent_id};
use std::collections::{HashMap, HashSet};
use std::fs::{self, DirEntry};
use std::io::BufReader;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// The lines of a transcript that are read for its head; the first prompt is one of the first 10 in practice.
const HEAD_LINES: usize = 64;

/// A sub-agent that did not say it finished and wrote nothing for this long is not counted as running (its session was cut off).
const AGENT_QUIET: Duration = Duration::from_secs(30 * 60);

/// What the head of one transcript says.
#[derive(Debug, Default, Clone, PartialEq)]
struct Head {
    parent: Option<String>,
    entrypoint: Option<String>,
    project: Option<String>,
    command: Option<String>,
    first: Option<String>,
}

/// One session.
#[derive(Debug, Default, Clone)]
pub struct Node {
    /// The session that started it by itself; `None` for a main session.
    pub parent: Option<String>,
    /// The name of its folder.
    pub project: Option<String>,
    /// The slash command it was started with, `/verify`.
    pub command: Option<String>,
    /// The time of its first record and the time its file was last written, as the store writes times.
    pub first: Option<String>,
    pub last: Option<String>,
    /// How many sub-agent streams it has of its own.
    pub agents: usize,
    /// How many of them run now.
    pub agents_running: usize,
}

/// What is in the whole tree of a session.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub agents: usize,
    pub agents_running: usize,
    pub processes: usize,
}

/// The sessions of one scan.
#[derive(Debug, Default)]
pub struct Families {
    nodes: HashMap<String, Node>,
    kids: HashMap<String, Vec<String>>,
}

impl Families {
    fn new(mut nodes: HashMap<String, Node>) -> Families {
        // a session that is above itself is a main session: a loop must hide nothing
        let looped: Vec<String> = nodes
            .keys()
            .filter(|id| {
                let mut seen = HashSet::new();
                let mut at = id.as_str();
                while let Some(up) = nodes.get(at).and_then(|n| n.parent.as_deref()) {
                    if up == id.as_str() {
                        return true;
                    }
                    if !seen.insert(up) {
                        return false; // a loop further up, not through this one
                    }
                    at = up;
                }
                false
            })
            .cloned()
            .collect();
        for id in looped {
            nodes.entry(id).and_modify(|n| n.parent = None);
        }
        let mut kids: HashMap<String, Vec<String>> = HashMap::new();
        for (id, node) in &nodes {
            if let Some(parent) = &node.parent {
                kids.entry(parent.clone()).or_default().push(id.clone());
            }
        }
        Families { nodes, kids }
    }

    pub fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.get(id)
    }

    /// The sessions above `id`, the nearest first. The last one can be a session whose file is gone.
    pub fn ancestors(&self, id: &str) -> Vec<&str> {
        let mut out = Vec::new();
        let mut at = id;
        while let Some(up) = self.nodes.get(at).and_then(|n| n.parent.as_deref()) {
            out.push(up);
            at = up;
        }
        out
    }

    /// Every session below `id`, in no order.
    pub fn inside(&self, id: &str) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        let below = |id: &str| self.kids.get(id).into_iter().flatten().map(String::as_str);
        let mut todo: Vec<&str> = below(id).collect();
        while let Some(kid) = todo.pop() {
            out.push(kid);
            todo.extend(below(kid));
        }
        out
    }

    pub fn counts(&self, id: &str) -> Counts {
        let inside = self.inside(id);
        let mut all = Counts {
            processes: inside.len(),
            ..Counts::default()
        };
        for node in inside
            .into_iter()
            .chain([id])
            .filter_map(|id| self.node(id))
        {
            all.agents += node.agents;
            all.agents_running += node.agents_running;
        }
        all
    }

    /// Do both hold the same sessions, parents and counts? A file that only grew changes nothing.
    pub fn same_tree(&self, other: &Families) -> bool {
        self.nodes.len() == other.nodes.len()
            && self.nodes.iter().all(|(id, n)| {
                other.nodes.get(id).is_some_and(|o| {
                    (&o.parent, o.agents, o.agents_running)
                        == (&n.parent, n.agents, n.agents_running)
                })
            })
    }
}

/// The heads read so far: a file is opened once, then again only while its head is not complete or when another file took its name.
#[derive(Debug, Default)]
pub struct Index {
    heads: HashMap<PathBuf, (u64, Head)>,
}

impl Index {
    /// The sessions under `roots` (real `projects` folders) now.
    pub fn scan(&mut self, roots: &[PathBuf]) -> Families {
        let mut heads = HashMap::new();
        let mut nodes: HashMap<String, (i64, Node)> = HashMap::new();
        for folder in roots.iter().flat_map(|root| entries(root)).filter(is_dir) {
            for file in entries(&folder.path()) {
                let name = file.file_name();
                let Some(id) = name
                    .to_str()
                    .and_then(|n| n.strip_suffix(".jsonl"))
                    .filter(|id| valid_session_id(id))
                else {
                    continue;
                };
                let Some(meta) = file.metadata().ok().filter(fs::Metadata::is_file) else {
                    continue; // `metadata` of an entry does not follow a symlink
                };
                let path = file.path();
                let known = self
                    .heads
                    .remove(&path)
                    .filter(|(inode, _)| *inode == meta.ino());
                let head = match known {
                    Some((_, head)) => {
                        heads.insert(path.clone(), (meta.ino(), head.clone()));
                        head
                    }
                    None => {
                        let (head, complete) = read_head(&path, id);
                        if complete {
                            heads.insert(path.clone(), (meta.ino(), head.clone()));
                        }
                        head
                    }
                };
                let micros = meta.mtime() * 1_000_000 + meta.mtime_nsec() / 1000;
                if nodes.get(id).is_some_and(|(seen, _)| *seen >= micros) {
                    continue; // the same session in two folders: the file written last counts
                }
                let automatic = head
                    .entrypoint
                    .as_deref()
                    .is_none_or(|e| e.starts_with("sdk"));
                let (agents, agents_running) = count_agents(&folder.path().join(id));
                nodes.insert(
                    id.to_owned(),
                    (
                        micros,
                        Node {
                            parent: head.parent.filter(|_| automatic),
                            project: head.project,
                            command: head.command,
                            first: head.first,
                            last: Some(format_stored(micros)),
                            agents,
                            agents_running,
                        },
                    ),
                );
            }
        }
        self.heads = heads;
        Families::new(nodes.into_iter().map(|(id, (_, n))| (id, n)).collect())
    }
}

fn entries(dir: &Path) -> impl Iterator<Item = DirEntry> + use<> {
    fs::read_dir(dir).into_iter().flatten().flatten()
}

/// A real folder, not a symlink to one.
fn is_dir(entry: &DirEntry) -> bool {
    entry.file_type().is_ok_and(|t| t.is_dir())
}

/// The `agent-<id>.jsonl` regular files of `<session>/subagents`, as `transcript::list_agents` lists them, and how many of
/// them run. Only the meta file of one that wrote in the last [`AGENT_QUIET`] is read.
fn count_agents(session: &Path) -> (usize, usize) {
    let real = |p: &Path| fs::symlink_metadata(p).is_ok_and(|m| m.is_dir());
    let dir = session.join("subagents");
    if !real(session) || !real(&dir) {
        return (0, 0);
    }
    let (mut all, mut running) = (0, 0);
    for entry in entries(&dir) {
        let named = entry
            .file_name()
            .to_str()
            .and_then(|n| n.strip_prefix("agent-")?.strip_suffix(".jsonl"))
            .is_some_and(valid_agent_id);
        let Some(meta) = entry.metadata().ok().filter(|m| named && m.is_file()) else {
            continue;
        };
        all += 1;
        let quiet = meta
            .modified()
            .ok()
            .and_then(|t| SystemTime::now().duration_since(t).ok())
            .is_some_and(|age| age > AGENT_QUIET);
        running += usize::from(!quiet && runs(&entry.path()));
    }
    (all, running)
}

/// Its meta file is there and does not say `finished` (the page's rule for *running*, `SubAgents.jsx`).
fn runs(stream: &Path) -> bool {
    let (kind, call, depth, finished) = agent_meta(stream);
    !finished && (call.is_some() || depth.is_some() || kind != live::SUB_AGENT)
}

/// The head of `id`'s transcript, and whether more lines could add to it: complete once the first prompt was read.
fn read_head(path: &Path, id: &str) -> (Head, bool) {
    let mut head = Head::default();
    let Some((file, _)) = open_regular(path) else {
        return (head, false);
    };
    let mut reader = BufReader::new(file);
    for _ in 0..HEAD_LINES {
        let line = match next_line(&mut reader) {
            Ok(Next::Line(line)) => line,
            Ok(Next::Skipped(_)) => continue,
            Ok(Next::End) | Err(_) => return (head, false),
        };
        let Some(record) = json::loads(&line).filter(Value::is_dict) else {
            continue;
        };
        if let Some((_, parent)) = parent_of(&record).filter(|(child, _)| child == id) {
            head.parent = Some(parent);
            continue;
        }
        let text = |key: &str| {
            let bytes = record.get(key).as_str()?;
            std::str::from_utf8(bytes).ok().filter(|s| !s.is_empty())
        };
        if head.project.is_none() {
            head.project = text("cwd").map(project_name);
        }
        if head.first.is_none() {
            head.first = text("timestamp").and_then(parse_iso).map(format_stored);
        }
        if head.entrypoint.is_none() {
            head.entrypoint = text("entrypoint").map(str::to_owned);
        }
        if head.entrypoint.is_some()
            && record.get("type").as_str() == Some(b"user")
            && !record.get("isMeta").is_true()
        {
            head.command = command(record.get("message").get("content"));
            return (head, true);
        }
    }
    (head, true)
}

/// `/name` of a prompt that is a slash command (its text starts with the tags Claude Code writes for one), when the name is
/// a plain label.
fn command(content: &Value) -> Option<String> {
    let text = match content {
        Value::Array(parts) => parts.first()?.get("text").as_str()?,
        other => other.as_str()?,
    };
    let text = String::from_utf8_lossy(text);
    let text = text.trim_start();
    if !text.starts_with("<command-") {
        return None;
    }
    let (_, rest) = text.split_once("<command-name>/")?;
    let (name, _) = rest.split_once("</command-name>")?;
    safe_bytes(name.as_bytes()).map(|name| format!("/{name}"))
}
