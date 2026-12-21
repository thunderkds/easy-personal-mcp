//! The live tail engine (FR-043, T049): `src/easy_personal/core/live.py` without its thread and without its store
//! writes. Given each account's `projects/` tree, [`LiveTail::poll_once`] reads only complete new lines, turns each into
//! metadata events in a bounded buffer and keeps per-session state (totals, kit stage, open calls, failing, waiting,
//! needs attention) exactly as Python does. Time is an input (`now`, microseconds since the Unix epoch, UTC): nothing
//! here reads the clock, so the oracle (`rust/parity/gen_live.py`) can freeze it.
//!
//! **Publish-only** (the owner's Path 1, `BRAINSTORMING_LOG_RUSTLIVE.md`): Python stores a line from the store cursor on
//! under the ingest lock; this engine never writes the store and never takes `ingest.lock` (the scheduled `ingest` stays
//! the only writer). The store is read, read-only, for the cursor of each file and the account labels. Every line is
//! published from the tail's own offset, which is Python's FR-071 path (a line below the cursor is published only).
//!
//! Read-only on every source (NFR-003); an event holds names, ids, numbers and timestamps only (FR-002). Of a tool
//! call's input only `skill`, `subagent_type` and a Bash command's first word are read ([`call_label`], DDR-0004); of a
//! sub-agent meta file only `agentType` (FR-082). Labels, sub-agent types and the stage live in memory, never stored.
//! Rust only (T094): of an `AskUserQuestion` input the `questions[].question` strings ([`call_questions`], FR-106,
//! DDR-0005), held on the open call and given out only by [`LiveTail::waiting_questions`], never by the snapshot; of
//! an `assistant` record whether `message.stop_reason` is `end_turn`, for the *your turn* state (FR-105).
//! Rust only (T113, FR-118): each snapshot session carries `agents`, the step of every agent of the session on every
//! built-in flow, decided by [`crate::workflow::place`] from per-stream state (own stage, newest matching call); the
//! page only draws it. A change of any step, of the first time at a step or a new agent moves `state_version` once.
//! T139: and the step on the one own flow (FR-119) its repo is assigned to, from the flows the app hands
//! [`LiveTail::set_own_flows`] (this module reads no file); the time at a step is counted on that flow.
//! Rust only (T195, FR-166): a session a `claude` process of another session wrote carries `parent_session`, the id of the
//! session that started it, from Claude Code's `derived-from` record ([`parent_of`]).
//!
//! Hostile files (wave-3 rules): every transcript and meta file is opened `O_NOFOLLOW | O_NONBLOCK`, judged on the open
//! handle (a regular file with the scanned inode), and read through a bound. ⚠ decided for you, where Python differs:
//! - a symlinked `*.jsonl` is not followed (Python's `entry.is_file()` follows it), and a file whose open fails for any
//!   reason is skipped for this step (Python's poll stops at a non-`FileNotFoundError` error);
//! - a line longer than [`MAX_LINE_BYTES`] is skipped once its newline arrives (no event; Python parses it), and while
//!   it has no newline the file waits, never holding more than the bound in memory;
//! - [`MAX_BATCH_LINES`] is the publish batch, as in Python, which reads every new line of a file in one poll.
//! - a `user` record with `isMeta: true` (T111, FR-121: Claude Code writes a Stop hook's reply as one, `Stop hook feedback:`) is
//!   skipped like a line the item step does not read: no item, no change of the session (Python builds an item from it).

use crate::board::is_space;
use crate::ingest::claude_code::parse_record;
use crate::ingest::folders::{SOURCE, resolve_project};
use crate::ingest::json::{self, Value};
use crate::ingest::label::label;
use crate::ingest::secret::is_secret;
use crate::jobs::command_name;
use crate::metrics::{format_stored, parse_iso};
use crate::prices::PriceTable;
use crate::sessions::valid_session_id;
use crate::store;
use crate::workflow::OwnFlow;
use crate::writer::Event;
use rusqlite::{Connection, OptionalExtension};
use serde_json::{Value as Json, json};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Component, Path, PathBuf};

pub const BUFFER_SIZE: usize = 2000;
/// FR-044: a session is active when it wrote a record in the last 5 minutes.
pub const ACTIVE_WINDOW_S: i64 = 300;
/// An idle session's running totals are dropped after an hour (bounded memory).
pub const FORGET_AFTER_S: i64 = 3600;
/// FR-086: the warm start replays at most this many trailing bytes of one file.
pub const WARM_MAX_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_BATCH_LINES: usize = 500;
/// An open call older than a day is dropped (the session ended without a result).
pub const OPEN_CALL_MAX_S: i64 = 24 * 3600;
/// Python's `rules.LIVE_DEFAULTS` (the `config.yaml` overrides are not ported: cut list).
pub const FAILING_STREAK: i64 = 3;
pub const OPEN_CALL_MINUTES: i64 = 10;
pub const COMMAND_READ_CHARS: usize = 4096;
pub const META_MAX_BYTES: u64 = 4096;
pub const META_WAIT_S: i64 = 30;
pub const SUB_AGENT: &str = "sub-agent";
/// T113: the agent name of a session's main thread (the Workflow page's `agentName`).
pub(crate) const MAIN_SESSION: &str = "main session";
pub const DEFAULT_LABEL: &str = "Claude default";
/// ⚠ decided for you: the bound on one transcript line held in memory (Python has none).
pub const MAX_LINE_BYTES: usize = 32 * 1024 * 1024;
const WAITING_TOOLS: [&str; 2] = ["AskUserQuestion", "ExitPlanMode"];
/// FR-105: the fourth attention state, Rust only.
const YOUR_TURN: &str = "your_turn";
/// FR-106: the most questions kept of one call, and the most characters kept of one question.
pub const MAX_QUESTIONS: usize = 4;
pub const QUESTION_MAX_CHARS: usize = 300;
/// The JSON levels a live line keeps: the ingest's five (`record.message.content[i].input`) and two more, down to
/// `input.questions[i]`; `options` and anything deeper are not kept (FR-106).
const LIVE_KEEP_DEPTH: usize = 7;
const SECOND: i64 = 1_000_000;
/// T195: how many lines of a transcript [`parent_in_head`] reads (Claude Code writes the record in the first 6).
const PARENT_HEAD_LINES: usize = 16;
/// FR-112: a session with a record newer than this many seconds is still open somewhere (T105).
pub const RESUME_QUIET_S: i64 = 120;

// `os.O_NOFOLLOW | os.O_NONBLOCK`: the one per-arch table of the crate (`report_files::sys`); a target it does not list
// fails to compile here instead of opening with a wrong flag.
use crate::report_files::sys::{O_NOFOLLOW, O_NONBLOCK};

/// FR-083: the kit stage of a skill (owner choice 2026-11-06); a skill not listed leaves the stage unchanged. The map is
/// the one table of `workflow.rs`, which `GET /api/kit/workflow` serves too (T108).
pub(crate) fn stage_of(skill: &str) -> Option<&'static str> {
    crate::workflow::stage_of(skill)
}

// ---- labels (FR-081) ------------------------------------------------------------------------------------------------

/// `_safe(value)` on the WTF-8 bytes of a Python `str`: `^[A-Za-z0-9][A-Za-z0-9:._-]{0,63}$` (a `fullmatch`, so no
/// trailing-newline quirk) and not secret-looking (`reports._SECRET`).
pub(crate) fn safe_bytes(s: &[u8]) -> Option<String> {
    let ok = matches!(s.first(), Some(b) if b.is_ascii_alphanumeric())
        && s.len() <= 64
        && s.iter()
            .all(|&b| b.is_ascii_alphanumeric() || b":._-".contains(&b));
    (ok && !is_secret(s)).then(|| String::from_utf8_lossy(s).into_owned())
}

/// `_safe(value)`: the string when it is a safe label, else `None` (also for a non-string).
pub fn safe(value: &Value) -> Option<String> {
    safe_bytes(value.as_str()?)
}

/// `_CD_PREFIX.match` on code points: `\s*cd\s+(?:"[^"]*"|'[^']*'|[^\s;&|]+)\s*(?:&&|;)\s*`, the end of the match.
fn cd_prefix(c: &[u32]) -> Option<usize> {
    let sp = |i: usize| {
        c.get(i)
            .and_then(|&x| char::from_u32(x))
            .is_some_and(is_space)
    };
    let is = |i: usize, ch: char| c.get(i) == Some(&(ch as u32));
    let spaces = |mut i: usize| {
        while sp(i) {
            i += 1;
        }
        i
    };
    let tail = |j: usize| {
        let j = spaces(j);
        let j = if is(j, '&') && is(j + 1, '&') {
            j + 2
        } else if is(j, ';') {
            j + 1
        } else {
            return None;
        };
        Some(spaces(j))
    };
    let i = spaces(0);
    if !(is(i, 'c') && is(i + 1, 'd')) {
        return None;
    }
    let i = spaces(i + 2);
    if !sp(i - 1) {
        return None; // `\s+`: at least one space after `cd`
    }
    for q in ['"', '\''] {
        if is(i, q)
            && let Some(k) = c[i + 1..].iter().position(|&x| x == q as u32)
            && let Some(end) = tail(i + 1 + k + 1)
        {
            return Some(end);
        }
    }
    let mut j = i;
    while c
        .get(j)
        .is_some_and(|&x| !(sp(j) || [';' as u32, '&' as u32, '|' as u32].contains(&x)))
    {
        j += 1;
    }
    if j == i { None } else { tail(j) }
}

/// `_bash_label(command)`: the first word of a Bash command after any leading `cd <dir> &&` / `cd <dir>;`.
pub fn bash_label(command: &Value) -> Option<String> {
    let s = command.as_str()?;
    let points: Vec<u32> = json::code_points(s).take(COMMAND_READ_CHARS).collect();
    let mut rest: &[u32] = &points;
    while let Some(end) = cd_prefix(rest) {
        rest = &rest[end..];
    }
    let text: String = rest
        .iter()
        .map(|&x| char::from_u32(x).unwrap_or('\u{FFFD}'))
        .collect();
    safe_bytes(command_name(&text)?.as_bytes())
}

/// A call label: a name, or an MCP tool's `{server, tool}`.
#[derive(Debug, Clone, PartialEq)]
pub enum Label {
    Name(String),
    Mcp { server: String, tool: String },
}

impl Label {
    pub fn to_json(&self) -> Json {
        match self {
            Label::Name(n) => json!(n),
            Label::Mcp { server, tool } => json!({"server": server, "tool": tool}),
        }
    }
}

/// `_call_label(name, tool_input)`: reads `skill` (Skill), `subagent_type` (Agent, Task) or the first word of
/// `command` (Bash); an MCP tool is split from its name and its input is not read. The only place an input is read.
pub fn call_label(name: &str, input: &Value) -> Option<Label> {
    if let Some(rest) = name.strip_prefix("mcp__") {
        let (server, tool) = rest.split_once("__").unwrap_or((rest, ""));
        let (server, tool) = (safe_bytes(server.as_bytes())?, safe_bytes(tool.as_bytes())?);
        return Some(Label::Mcp { server, tool });
    }
    let field = match name {
        "Skill" => "skill",
        "Agent" | "Task" => "subagent_type",
        "Bash" => "command",
        _ => return None,
    };
    if !input.is_dict() {
        return None;
    }
    let value = input.get(field);
    if name == "Bash" {
        bash_label(value).map(Label::Name)
    } else {
        safe(value).map(Label::Name)
    }
}

// ---- question text (FR-106, DDR-0005) -------------------------------------------------------------------------------

/// FR-092's control and hidden characters: C0, U+007F, C1, the line and paragraph separators, zero-width and bidi marks;
/// and (T094 fix round) the other default-ignorable and invisible format characters, so none can split a secret past
/// the second check and be joined again by a browser: soft hyphen, combining grapheme joiner, Arabic letter mark,
/// Hangul fillers, Khmer inherent vowels, Mongolian selectors, U+2060-U+206F, variation selectors, U+FFF0-U+FFFB,
/// shorthand format controls, musical format controls, tags and supplementary variation selectors.
pub fn hidden(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{2028}' | '\u{2029}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}'
                       | '\u{2066}'..='\u{2069}' | '\u{FEFF}')
        || matches!(c, '\u{00AD}' | '\u{034F}' | '\u{061C}' | '\u{115F}'..='\u{1160}' | '\u{17B4}'..='\u{17B5}'
                       | '\u{180B}'..='\u{180F}' | '\u{2060}'..='\u{206F}' | '\u{3164}' | '\u{FE00}'..='\u{FE0F}'
                       | '\u{FFA0}' | '\u{FFF0}'..='\u{FFFB}' | '\u{1BCA0}'..='\u{1BCA3}'
                       | '\u{1D173}'..='\u{1D17A}' | '\u{E0000}'..='\u{E0FFF}')
}

/// One `question` value: a string, its hidden characters (and lone surrogates) removed, cut to
/// [`QUESTION_MAX_CHARS`] characters; `None` when empty or only white space, or when the core's secret check matches the raw or the cleaned
/// text (a secret past the cut, or one split by a zero-width mark, drops the question too).
fn clean_question(value: &Value) -> Option<String> {
    let raw = value.as_str()?;
    if is_secret(raw) {
        return None;
    }
    let text: String = json::code_points(raw)
        .filter_map(char::from_u32)
        .filter(|&c| !hidden(c))
        .collect();
    if text.trim().is_empty() || is_secret(text.as_bytes()) {
        return None;
    }
    Some(text.chars().take(QUESTION_MAX_CHARS).collect())
}

/// What the answer card shows in place of a question the core's secret check matches (T106, FR-114, FR-106).
pub const HIDDEN_TEXT: &str = "[hidden: looks like a secret]";

/// T106 (FR-114, FR-115): a one-line text of the answer card (a header, an option label or description, a permission
/// summary): line breaks and tabs become one space, the other hidden characters are removed, then cut to `max` characters.
pub fn clean_line(raw: &str, max: usize) -> String {
    raw.chars()
        .map(|c| {
            if matches!(c, '\n' | '\r' | '\t') {
                ' '
            } else {
                c
            }
        })
        .filter(|&c| !hidden(c))
        .take(max)
        .collect()
}

/// [`clean_line`] of a question (FR-106 cleaning): a question the secret check matches, raw or cleaned, is
/// [`HIDDEN_TEXT`] (the answer still goes out by the position of the question and the raw text the hook sent).
pub fn clean_ask(raw: &str, max: usize) -> String {
    let text = clean_line(raw, usize::MAX);
    if is_secret(raw.as_bytes()) || is_secret(text.as_bytes()) {
        return HIDDEN_TEXT.into();
    }
    text.chars().take(max).collect()
}

/// T106 (FR-114): the owner's own typed answer (the "Other" text, a deny message): hidden characters removed except
/// line breaks and tabs, cut to `max` characters, trimmed. No secret check: it is the owner's own text and goes to
/// the owner's own session.
pub fn clean_typed(raw: &str, max: usize) -> String {
    let text: String = raw
        .chars()
        .filter(|&c| matches!(c, '\n' | '\t') || !hidden(c))
        .take(max)
        .collect();
    text.trim().to_string()
}

/// T106 (FR-114, FR-115): a tool input the owner must read before allowing it: the permission card's text. Line breaks,
/// tabs and runs of spaces are kept; each hidden, control or bidi character (the FR-092 / FR-106 list, [`hidden`]) shows
/// as a visible escape such as `\u{202e}` (never dropped, so the owner sees what is there). Cut at `max` characters of
/// that output; the flag is `false` when the cut removed anything, so a caller can refuse an allow it cannot show whole.
/// No secret check: the owner must see what they allow.
pub fn clean_block(raw: &str, max: usize) -> (String, bool) {
    let mut out = String::new();
    let mut count = 0usize;
    for c in raw.chars() {
        let piece = if matches!(c, '\n' | '\t') || !hidden(c) {
            c.to_string()
        } else {
            format!("\\u{{{:x}}}", u32::from(c))
        };
        let width = piece.chars().count();
        if count + width > max {
            return (out, false); // an escape is never cut in half
        }
        count += width;
        out.push_str(&piece);
    }
    (out, true)
}

/// FR-106: the `questions[].question` strings of an `AskUserQuestion` call's input, at most [`MAX_QUESTIONS`]. The only
/// place that field is read; no other field of the input or of a question (`header`, `options`, `multiSelect`) is.
pub fn call_questions(name: &str, input: &Value) -> Option<Vec<String>> {
    if name != "AskUserQuestion" {
        return None;
    }
    let Value::Array(items) = input.get("questions") else {
        return None;
    };
    let kept: Vec<String> = items
        .iter()
        .filter_map(|q| clean_question(q.get("question")))
        .take(MAX_QUESTIONS)
        .collect();
    (!kept.is_empty()).then_some(kept)
}

/// Question text held on an open call. Its `Debug` gives the count only, so no `{:?}` line ever holds the text.
#[derive(Clone, PartialEq)]
struct Questions(Vec<String>);

impl fmt::Debug for Questions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Questions({})", self.0.len())
    }
}

// ---- items ----------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    ToolUse,
    ToolResult,
    Usage,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::ToolUse => "tool_use",
            Kind::ToolResult => "tool_result",
            Kind::Usage => "usage",
        }
    }
}

#[derive(Debug, Clone)]
struct ItemEvent {
    kind: Kind,
    tool: Option<String>,
    is_error: bool,
    block_id: Option<String>,
    label: Option<Label>,
    questions: Option<Questions>,
}

#[derive(Debug, Clone)]
struct Usage {
    message_id: String,
    model: Option<String>,
    counts: [i64; 4],
    api_error: bool,
}

/// `_item(record, parsed)`: the metadata of one decoded record (memory only; `block_id` never reaches the buffer).
#[derive(Debug, Clone)]
pub struct Item {
    session_id: String,
    project: Option<String>,
    /// The resolved project folder the name in `project` is cut from (T105: the resume and continue checks match on it).
    project_dir: Option<String>,
    ts: String,
    is_sidechain: bool,
    message_id: Option<String>,
    events: Vec<ItemEvent>,
    usage: Option<Usage>,
    /// FR-105: `Some` for an `assistant` or `user` record: whether it is an `assistant` record whose
    /// `message.stop_reason` is the string `end_turn` (only that bit is kept, never the word).
    turn: Option<bool>,
    entrypoint: Option<String>,
}

/// `Path(path).name or path`.
pub(crate) fn project_name(path: &str) -> String {
    let name = match Path::new(path).components().next_back() {
        Some(Component::Normal(s)) => s.to_string_lossy().into_owned(),
        Some(Component::ParentDir) => "..".to_owned(),
        _ => String::new(),
    };
    if name.is_empty() {
        path.to_owned()
    } else {
        name
    }
}

fn item(record: &Value, p: &Event, project_of: &mut dyn FnMut(&str) -> String) -> Option<Item> {
    if p.abstained {
        return None;
    }
    let (session_id, ts) = (p.session_id.clone()?, p.ts_utc.clone()?);
    let rtype = p.record_type.as_deref();
    let content = match rtype {
        Some("assistant" | "user") => record.get("message").get("content"),
        _ => &Value::Null,
    };
    let mut events = Vec::new();
    if let Value::Array(blocks) = content {
        for block in blocks.iter().filter(|b| b.is_dict()) {
            let btype = block.get("type").as_str();
            if btype == Some(b"tool_use") && rtype == Some("assistant") {
                if let Some(name) = label(block.get("name")) {
                    events.push(ItemEvent {
                        kind: Kind::ToolUse,
                        label: call_label(&name, block.get("input")),
                        questions: call_questions(&name, block.get("input")).map(Questions),
                        tool: Some(name),
                        is_error: false,
                        block_id: label(block.get("id")),
                    });
                }
            } else if btype == Some(b"tool_result") && rtype == Some("user") {
                events.push(ItemEvent {
                    kind: Kind::ToolResult,
                    tool: None,
                    is_error: block.get("is_error").is_true(),
                    block_id: label(block.get("tool_use_id")),
                    label: None,
                    questions: None,
                });
            }
        }
    }
    let usage = match (&p.message_id, p.input_tokens) {
        (Some(id), Some(input)) => Some(Usage {
            message_id: id.clone(),
            model: p.model.clone(),
            counts: [
                input,
                p.output_tokens.unwrap_or(0),
                p.cache_creation_input_tokens.unwrap_or(0),
                p.cache_read_input_tokens.unwrap_or(0),
            ],
            api_error: p.is_api_error == Some(true),
        }),
        _ => None,
    };
    let project_dir = p.project_path.as_deref().map(&mut *project_of);
    Some(Item {
        session_id,
        project: project_dir.as_deref().map(project_name),
        project_dir,
        ts,
        is_sidechain: p.is_sidechain == Some(true),
        message_id: p.message_id.clone(),
        events,
        usage,
        turn: match rtype {
            Some("assistant") => {
                Some(record.get("message").get("stop_reason").as_str() == Some(b"end_turn"))
            }
            Some("user") => Some(false),
            _ => None,
        },
        entrypoint: p.entrypoint.clone(),
    })
}

impl Item {
    /// Python's `_item` dict, for the parity table (`usage` is the tuple as a list).
    pub fn to_json(&self) -> Json {
        let events: Vec<Json> = self
            .events
            .iter()
            .map(|e| {
                let mut v = json!({"kind": e.kind.name(), "tool": e.tool, "is_error": e.is_error,
                                   "block_id": e.block_id});
                if e.kind == Kind::ToolUse {
                    v["label"] = e.label.as_ref().map_or(Json::Null, Label::to_json);
                }
                v
            })
            .collect();
        let usage = self.usage.as_ref().map(|u| {
            let [i, o, c, r] = u.counts;
            json!([u.message_id, u.model, i, o, c, r, u.api_error])
        });
        json!({"session_id": self.session_id, "project": self.project, "ts": self.ts,
               "is_sidechain": self.is_sidechain, "message_id": self.message_id,
               "events": events, "usage": usage})
    }
}

/// One line (with its newline) to its item: `json.loads`, a dict, `parse_record`, `_item`. `project_of` resolves a
/// `cwd` (the tail passes `discovery.resolve_project`, cached).
pub fn line_item(line: &[u8], project_of: &mut dyn FnMut(&str) -> String) -> Option<Item> {
    match parse_line(line, project_of)? {
        Parsed::Item(item) => Some(item),
        Parsed::Turn | Parsed::Parent { .. } => None,
    }
}

/// What one live line gives the tail. Nearly every value is an `Item`: boxing it would add an allocation per line.
#[allow(clippy::large_enum_variant)]
enum Parsed {
    Item(Item),
    /// FR-105: a main-thread `assistant` or `user` record the item step skips (it abstains, or has no `sessionId` or
    /// `timestamp`): it still ends the turn of its stream.
    Turn,
    /// T195: a `derived-from` record that names the session's parent.
    Parent {
        session_id: String,
        parent: String,
    },
}

/// T195 (FR-166): `(session, the session that started it)` of a `derived-from` record. Claude Code also writes the record
/// after a compact (`via: "compact"`, the session itself) and a `/clear` (`via: "clear"`, the one before): neither is a
/// parent. Only a `subprocess` entry about this very session counts, the last one when it was resumed from another.
pub(crate) fn parent_of(record: &Value) -> Option<(String, String)> {
    if record.get("type").as_str() != Some(b"derived-from") {
        return None;
    }
    let id = |v: &Value| label(v).filter(|id| valid_session_id(id));
    let session_id = id(record.get("sessionId"))?;
    let Value::Array(entries) = record.get("sessions") else {
        return None;
    };
    let parent = entries
        .iter()
        .rev()
        .filter(|e| {
            e.is_dict()
                && e.get("type").as_str() == Some(b"claude_code_session")
                && e.get("via").as_str() == Some(b"subprocess")
                && e.get("started").as_str() == Some(session_id.as_bytes())
        })
        .find_map(|e| id(e.get("id")).filter(|p| *p != session_id))?;
    Some((session_id, parent))
}

/// T195: the parent of `session_id` from the first [`PARENT_HEAD_LINES`] lines of its transcript. `None` when they name
/// none, or the file is missing, a symlink or not a regular file.
pub fn parent_in_head(path: &Path, session_id: &str) -> Option<String> {
    head_parent(path)
        .filter(|(id, _)| id == session_id)
        .map(|(_, parent)| parent)
}

fn head_parent(path: &Path) -> Option<(String, String)> {
    let mut reader = BufReader::new(open_regular(path)?.0);
    for _ in 0..PARENT_HEAD_LINES {
        match next_line(&mut reader).ok()? {
            Next::Line(line) => {
                if let Some(found) = json::loads(&line).as_ref().and_then(parent_of) {
                    return Some(found);
                }
            }
            Next::Skipped(_) => {}
            Next::End => return None,
        }
    }
    None
}

/// [`line_item`], keeping a skipped main-thread `assistant`/`user` record as [`Parsed::Turn`]. A line is parsed with
/// `json::loads` (5 levels, as the ingest); only a line that holds an `AskUserQuestion` call is parsed a second time
/// with [`LIVE_KEEP_DEPTH`] levels, to read its questions (FR-106). No other line holds deeper values in memory.
fn parse_line(line: &[u8], project_of: &mut dyn FnMut(&str) -> String) -> Option<Parsed> {
    let mut record = json::loads(line)?;
    if !record.is_dict() {
        return None;
    }
    if let Some((session_id, parent)) = parent_of(&record) {
        return Some(Parsed::Parent { session_id, parent });
    }
    if is_meta_user(&record) {
        return None; // T111 (FR-121): `Stop hook feedback:` and other meta records are not the owner's prompts
    }
    if asks(&record) {
        #[cfg(test)]
        tests::DEEP_PARSES.set(tests::DEEP_PARSES.get() + 1);
        record = json::loads_keeping(line, LIVE_KEEP_DEPTH)?;
    }
    if let Some(item) = item(&record, &parse_record(&record), project_of) {
        return Some(Parsed::Item(item));
    }
    let main_turn = matches!(record.get("type").as_str(), Some(b"assistant" | b"user"))
        && !record.get("isSidechain").is_true();
    main_turn.then_some(Parsed::Turn)
}

/// A `user` record Claude Code wrote itself (`isMeta: true`): a Stop hook's reply shows up as one (`Stop hook feedback:`,
/// T110). It is not something the owner typed, so the tail does not read it.
fn is_meta_user(record: &Value) -> bool {
    record.get("type").as_str() == Some(b"user") && record.get("isMeta").is_true()
}

/// An `assistant` record with a `tool_use` block named `AskUserQuestion` (the blocks [`item`] reads).
fn asks(record: &Value) -> bool {
    let Value::Array(blocks) = record.get("message").get("content") else {
        return false;
    };
    record.get("type").as_str() == Some(b"assistant")
        && blocks.iter().any(|b| {
            b.get("type").as_str() == Some(b"tool_use")
                && b.get("name").as_str() == Some(b"AskUserQuestion")
        })
}

// ---- hostile-safe reading -------------------------------------------------------------------------------------------

/// Opens a file without following a symlink and without blocking (a FIFO); `Some` only for a regular file.
pub(crate) fn open_regular(path: &Path) -> Option<(File, fs::Metadata)> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(O_NOFOLLOW | O_NONBLOCK)
        .open(path)
        .ok()?;
    let meta = file.metadata().ok()?;
    meta.is_file().then_some((file, meta))
}

pub(crate) enum Next {
    Line(Vec<u8>),
    /// A line over [`MAX_LINE_BYTES`], its newline seen: its length.
    Skipped(u64),
    End,
}

/// The next complete line, bounded: at most `MAX_LINE_BYTES + 1` bytes are held; a longer line is skipped to its
/// newline with a small buffer. A last line without `\n` is not complete: `End`, and nothing moves into it.
pub(crate) fn next_line<R: BufRead>(reader: &mut R) -> io::Result<Next> {
    let mut buf = Vec::new();
    reader
        .by_ref()
        .take(MAX_LINE_BYTES as u64 + 1)
        .read_until(b'\n', &mut buf)?;
    if buf.last() == Some(&b'\n') {
        return Ok(Next::Line(buf));
    }
    if buf.len() <= MAX_LINE_BYTES {
        return Ok(Next::End);
    }
    let mut skipped = buf.len() as u64;
    drop(buf);
    loop {
        let chunk = reader.fill_buf()?;
        if chunk.is_empty() {
            return Ok(Next::End);
        }
        if let Some(i) = chunk.iter().position(|&b| b == b'\n') {
            reader.consume(i + 1);
            return Ok(Next::Skipped(skipped + i as u64 + 1));
        }
        let n = chunk.len();
        skipped += n as u64;
        reader.consume(n);
    }
}

/// `_meta_agent_type(stream_path)`: `agentType` of `<stream>.meta.json`, read once through a no-follow, non-blocking
/// open judged on the handle, at most [`META_MAX_BYTES`]; only that one field is taken.
fn meta_agent_type(stream: &str) -> Option<String> {
    let meta = format!("{}.meta.json", stream.strip_suffix(".jsonl")?);
    let (file, info) = open_regular(Path::new(&meta))?;
    if info.len() > META_MAX_BYTES {
        return None;
    }
    let mut raw = Vec::new();
    file.take(META_MAX_BYTES + 1).read_to_end(&mut raw).ok()?;
    if raw.len() as u64 > META_MAX_BYTES {
        return None;
    }
    let data = json::loads(&raw)?;
    if !data.is_dict() {
        return None;
    }
    safe(data.get("agentType"))
}

/// `_jsonl_files(root)`: `(path, inode, size, mtime)` of every regular `*.jsonl` under `root` in Python's walk order
/// (a stack of folders, entries in directory order). A symlink is neither entered nor read.
fn jsonl_files(root: &Path) -> Vec<(String, u64, u64, f64)> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if kind.is_dir() {
                stack.push(path);
            } else if kind.is_file()
                && entry.file_name().as_encoded_bytes().ends_with(b".jsonl")
                && let (Ok(meta), Some(text)) = (entry.metadata(), path.to_str())
            {
                let mtime = meta.mtime() as f64 + meta.mtime_nsec() as f64 * 1e-9;
                out.push((text.to_owned(), meta.ino(), meta.len(), mtime));
            }
        }
    }
    out
}

/// `_cursor(state, inode, size)`: the store cursor of this file, 0 when unknown, replaced or shorter.
fn cursor(state: Option<&(i64, i64)>, inode: u64, size: u64) -> u64 {
    match state {
        Some(&(i, off)) if i == inode as i64 && off >= 0 && off as u64 <= size => off as u64,
        _ => 0,
    }
}

// ---- store (read-only) ----------------------------------------------------------------------------------------------

/// One account's transcript tree: `(account id, <folder>/projects)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Root {
    pub account: Option<i64>,
    pub projects: PathBuf,
}

/// `claude_code.account_roots(conn, override)`: every confirmed Claude account in id order; `projects_override`
/// replaces the default account's folder, and with no default account it is read untagged.
pub fn account_roots(
    conn: &Connection,
    projects_override: Option<&Path>,
) -> rusqlite::Result<Vec<Root>> {
    let mut stmt = conn.prepare(
        "SELECT id, folder, config_dir_env FROM agent_accounts \
         WHERE provider = 'claude' AND status = 'confirmed' ORDER BY id",
    )?;
    let rows: Vec<(i64, String, Option<String>)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<Result<_, _>>()?;
    let mut roots: Vec<Root> = rows
        .iter()
        .map(|(id, folder, env)| Root {
            account: Some(*id),
            projects: match projects_override {
                Some(o) if env.is_none() => o.to_path_buf(),
                _ => Path::new(folder).join("projects"),
            },
        })
        .collect();
    if let Some(o) = projects_override
        && !rows.iter().any(|(_, _, env)| env.is_none())
    {
        roots.push(Root {
            account: None,
            projects: o.to_path_buf(),
        });
    }
    Ok(roots)
}

/// `store.file_offsets(conn, SOURCE)` read-only: a store without a `machine_id` has no cursor on this machine.
fn file_offsets(conn: &Connection) -> rusqlite::Result<HashMap<String, (i64, i64)>> {
    let machine: Option<String> = conn
        .query_row("SELECT value FROM meta WHERE key = 'machine_id'", [], |r| {
            r.get(0)
        })
        .optional()?;
    let Some(machine) = machine else {
        return Ok(HashMap::new());
    };
    let mut stmt = conn.prepare(
        "SELECT path, inode, byte_offset FROM source_files WHERE machine_id = ? AND source = ?",
    )?;
    let rows = stmt.query_map(rusqlite::params![machine, SOURCE], |r| {
        Ok((r.get(0)?, (r.get(1)?, r.get(2)?)))
    })?;
    rows.collect()
}

/// `_refresh_roots`'s labels: every account's label (NULL for a detected or ignored row), and `None` -> the default
/// account's label, else [`DEFAULT_LABEL`] (Python's `labels.get(default_id) or DEFAULT_LABEL`).
type Labels = HashMap<Option<i64>, Option<String>>;

fn account_labels(conn: &Connection) -> rusqlite::Result<Labels> {
    let mut stmt = conn.prepare("SELECT id, label FROM agent_accounts")?;
    let mut labels: Labels = stmt
        .query_map([], |r| Ok((Some(r.get(0)?), r.get(1)?)))?
        .collect::<Result<_, _>>()?;
    let default: Option<i64> = conn
        .query_row(
            "SELECT id FROM agent_accounts WHERE provider = 'claude' AND config_dir_env IS NULL ORDER BY id",
            [],
            |r| r.get(0),
        )
        .optional()?;
    let label = default
        .and_then(|d| labels.get(&Some(d)).cloned().flatten())
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| DEFAULT_LABEL.to_owned());
    labels.insert(None, Some(label));
    Ok(labels)
}

// ---- state ----------------------------------------------------------------------------------------------------------

/// An insertion-ordered map (Python's `dict`): a re-set key keeps its place, iteration is in insertion order. A removed
/// key leaves a tombstone (`pop` is O(1)); the slots are compacted once tombstones outnumber the live keys.
#[derive(Debug)]
struct Ordered<V> {
    index: HashMap<String, usize>,
    items: Vec<Option<(String, V)>>,
}

impl<V> Default for Ordered<V> {
    fn default() -> Self {
        Ordered {
            index: HashMap::new(),
            items: Vec::new(),
        }
    }
}

impl<V> Ordered<V> {
    fn slot(&self, i: usize) -> &V {
        &self.items[i].as_ref().expect("indexed slot is live").1
    }
    fn get(&self, key: &str) -> Option<&V> {
        self.index.get(key).map(|&i| self.slot(i))
    }
    fn get_mut(&mut self, key: &str) -> Option<&mut V> {
        let i = *self.index.get(key)?;
        self.items[i].as_mut().map(|(_, v)| v)
    }
    fn entry(&mut self, key: &str, make: impl FnOnce() -> V) -> &mut V {
        if !self.index.contains_key(key) {
            self.items.push(Some((key.to_owned(), make())));
            self.index.insert(key.to_owned(), self.items.len() - 1);
        }
        self.get_mut(key).expect("just inserted")
    }
    fn set_value(&mut self, key: &str, value: V) {
        match self.get_mut(key) {
            Some(slot) => *slot = value,
            None => {
                self.items.push(Some((key.to_owned(), value)));
                self.index.insert(key.to_owned(), self.items.len() - 1);
            }
        }
    }
    fn retain(&mut self, mut keep: impl FnMut(&str, &mut V) -> bool) {
        self.items
            .retain_mut(|slot| slot.as_mut().is_some_and(|(k, v)| keep(k, v)));
        self.index = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, slot)| slot.as_ref().map(|(k, _)| (k.clone(), i)))
            .collect();
    }
    fn iter(&self) -> impl Iterator<Item = (&String, &V)> {
        self.items.iter().flatten().map(|(k, v)| (k, v))
    }
    fn values(&self) -> impl Iterator<Item = &V> {
        self.items.iter().flatten().map(|(_, v)| v)
    }
    fn values_mut(&mut self) -> impl Iterator<Item = &mut V> {
        self.items.iter_mut().flatten().map(|(_, v)| v)
    }
    fn len(&self) -> usize {
        self.index.len()
    }
    fn is_empty(&self) -> bool {
        self.index.is_empty()
    }
    fn pop(&mut self, key: &str) -> Option<V> {
        let i = self.index.remove(key)?;
        let (_, v) = self.items[i].take()?;
        if self.items.len() > 2 * self.index.len() + 16 {
            self.retain(|_, _| true); // compaction: amortised O(1) per pop
        }
        Some(v)
    }
}

#[derive(Debug, Clone)]
struct Call {
    tool: String,
    message_id: Option<String>,
    ts: String,
    /// FR-106: an `AskUserQuestion` call's question text, dropped with the call.
    questions: Option<Questions>,
}

#[derive(Debug, Default)]
struct Stream {
    is_sidechain: bool,
    sub_agent: bool,
    agent: Option<String>,
    meta_since: Option<i64>,
    open: Ordered<Call>,
    streak: i64,
    streak_tool: Option<String>,
    streak_since: String,
    /// FR-105: the time of the main thread's newest `assistant`/`user` record when that record ended the turn.
    turn_ended: Option<String>,
    /// T113: the stage of this stream's own newest mapped Skill call, and the time of that call (FR-083 per stream).
    stage: Option<&'static str>,
    /// T113: this stream's trailing stay on the easy-kit step of its stage (its Skill calls).
    stage_stay: Stay<&'static str>,
    /// T139: the same calls (time, stage), oldest first, so the stay on an own flow's steps is built for any flow.
    stage_log: Vec<(String, &'static str)>,
    /// T113: the oldest and the newest record time of this stream.
    first_ts: String,
    last_ts: String,
    /// T113: the newest call of this stream that matches a step of a non-kit flow, and its trailing stay at the node(s)
    /// such calls point at.
    call: Option<Newest>,
    call_stay: Stay<Vec<Option<&'static str>>>,
    /// T139: the same for the own flow of the session's repo: the newest call that matches one of its steps, and the
    /// trailing stay at that step. Kept apart, so a call only an own flow matches never moves a built-in placement.
    own_call: Option<Newest>,
    own_stay: Stay<String>,
}

#[derive(Debug, Clone)]
struct Newest {
    tool: String,
    label: Option<String>,
}

/// T113: the trailing stay of one stream at one node: the times of its calls there since it was last at another node, and
/// the time of its last call before them. Enough to say since when a row of several streams has been at a node.
#[derive(Debug)]
struct Stay<N> {
    node: Option<N>,
    /// Oldest first; empty while the stream has no node.
    at: Vec<String>,
    left: String,
}

impl<N> Default for Stay<N> {
    fn default() -> Self {
        Stay {
            node: None,
            at: Vec::new(),
            left: String::new(),
        }
    }
}

impl<N: PartialEq> Stay<N> {
    /// The time of the newest call, `""` before the first one.
    fn newest(&self) -> &str {
        self.at.last().map_or("", String::as_str)
    }

    /// Takes a call at `node`; false (and nothing changes) when it is older than the newest one.
    fn add(&mut self, node: N, ts: &str) -> bool {
        if ts < self.newest() {
            return false;
        }
        if self.node.as_ref() != Some(&node) {
            self.left = self.newest().to_owned();
            self.at.clear();
            self.node = Some(node);
        }
        self.at.push(ts.to_owned());
        true
    }
}

/// T113: since when a row whose streams are `of` has been at `node`: its first call there that is not older than the newest
/// call of any of them at another node. So later calls do not move it, and a row that comes back starts its time again.
fn at_node_since<'a, N: PartialEq + 'a>(
    of: impl Iterator<Item = &'a Stay<N>>,
    node: &N,
) -> Option<&'a str> {
    let of: Vec<&Stay<N>> = of.filter(|s| s.node.is_some()).collect();
    let here = |s: &Stay<N>| s.node.as_ref() == Some(node);
    let left = of
        .iter()
        .map(|s| if here(s) { s.left.as_str() } else { s.newest() })
        .max()
        .unwrap_or("");
    of.iter()
        .filter(|s| here(s))
        .filter_map(|s| s.at.get(s.at.partition_point(|t| t.as_str() < left)))
        .map(String::as_str)
        .min()
}

/// T138: a stream's stay has never been at a node other than `node` (no own node before it).
fn fresh<N: PartialEq>(stay: &Stay<N>, node: Option<&N>) -> bool {
    stay.left.is_empty() && (stay.node.is_none() || stay.node.as_ref() == node)
}

/// T113: one `agents` row of a snapshot session: all streams of one agent name, placed on every built-in flow (and, T139,
/// on the own flow of the session's repo).
#[derive(Debug, Clone)]
struct AgentRow {
    agent: String,
    first_ts: String,
    last_ts: String,
    steps: Vec<(&'static str, Option<&'static str>)>,
    /// T139: the own flow of the session's repo and the step on it.
    own: Option<(String, Option<String>)>,
    /// `first_ts` was cut down to `last_ts`: it moves when `last_ts` does.
    clamped: bool,
}

impl Stream {
    /// The page's agent name: the sub-agent type, `sub-agent` while the type is unknown, or `main session`.
    fn name(&self) -> &str {
        match (self.sub_agent, &self.agent) {
            (false, _) => MAIN_SESSION,
            (true, Some(agent)) => agent,
            (true, None) => SUB_AGENT,
        }
    }
}

type Figures = ([i64; 4], Option<f64>);

#[derive(Debug, Clone, PartialEq)]
struct Attention {
    state: &'static str,
    tool: Option<String>,
    count: i64,
    is_sidechain: bool,
    since: String,
    /// FR-106: a `waiting` state's question text (of its oldest open `AskUserQuestion` call). Never in
    /// [`attention_json`]; only [`LiveTail::waiting_questions`] gives it out. Compared with the rest, so a change of the
    /// text alone moves `state_version` and the stream sends a new snapshot.
    questions: Option<Questions>,
}

#[derive(Debug)]
struct Session {
    entrypoint: Option<String>,
    account: Option<String>,
    /// T112: the id of the account whose folder the transcript is in (the label above is not unique); never in a snapshot,
    /// only [`LiveTail::reply_accounts`] gives it out.
    account_id: Option<i64>,
    project: Option<String>,
    /// The resolved project folder (the name in `project` is cut from it); never leaves the process except by [`LiveTail::session_origin`].
    project_dir: Option<String>,
    last_ts: String,
    tool_calls: i64,
    messages: Ordered<Figures>,
    streams: Ordered<Stream>,
    attention: Vec<Attention>,
    stage: Option<&'static str>,
    stage_skill: Option<String>,
    stage_ts: String,
    /// T113: the `agents` rows as last counted into `state_version` (their `last_ts` blank: time passing moves nothing).
    placed: Vec<AgentRow>,
    /// T139: the own flow the streams' `own_call`s were kept for.
    own_flow: Option<OwnFlow>,
}

impl Session {
    fn has_open_call(&self) -> bool {
        self.streams.values().any(|s| !s.open.is_empty())
    }

    /// Does [`LiveTail::snapshot`] list it? `cutoff`: the stored form of [`ACTIVE_WINDOW_S`] ago.
    fn is_listed(&self, cutoff: &str) -> bool {
        self.last_ts.as_str() >= cutoff
            || self.has_open_call()
            || self.attention.iter().any(|a| a.state == YOUR_TURN)
    }

    /// FR-105: *typed work* only: an entrypoint is known and does not start with `sdk`.
    fn is_typed(&self) -> bool {
        self.entrypoint
            .as_deref()
            .is_some_and(|e| !e.starts_with("sdk"))
    }

    /// T196: the newest record of its main thread ended the turn, so a headless run is done.
    fn turn_ended(&self) -> bool {
        self.streams.values().any(|s| s.turn_ended.is_some())
    }
}

/// True when `ts` (the stored form, or a record's own) is within [`RESUME_QUIET_S`] of `now` (microseconds since the
/// epoch): the session it belongs to is not quiet (FR-112). A time in the future counts as recent.
pub fn is_recent(ts: &str, now: i64) -> bool {
    ts >= format_stored(now - RESUME_QUIET_S * SECOND).as_str()
}

/// One buffered event (`_append`'s dict).
#[derive(Debug, Clone)]
struct Buffered {
    id: i64,
    session_id: String,
    account: Option<String>,
    project: Option<String>,
    ts: String,
    kind: Kind,
    tool: Option<String>,
    is_error: bool,
    is_sidechain: bool,
    label: Option<Label>,
    agent: Option<String>,
    tokens: Option<[i64; 4]>,
    cost: Option<f64>,
}

impl Buffered {
    fn to_json(&self) -> Json {
        let t = |i: usize| self.tokens.map(|t| t[i]);
        json!({
            "id": self.id, "session_id": self.session_id, "account": self.account,
            "project": self.project.as_deref().unwrap_or("(unknown)"), "ts": self.ts,
            "kind": self.kind.name(), "tool": self.tool, "is_error": self.is_error,
            "is_sidechain": self.is_sidechain,
            "label": self.label.as_ref().map_or(Json::Null, Label::to_json), "agent": self.agent,
            "tokens_in": t(0), "tokens_out": t(1), "cache_creation": t(2), "cache_read": t(3),
            "cost_usd": self.cost,
        })
    }
}

/// The tail: per-file offsets, per-session state and the bounded buffer of recent events. No thread, no clock.
pub struct LiveTail {
    prices: PriceTable,
    state_version: i64,
    buffer: VecDeque<Buffered>,
    last_id: i64,
    sessions: Ordered<Session>,
    projects: HashMap<String, String>,
    /// T195: session id -> the session that started it. Kept apart from `sessions`: the record comes before the first one
    /// that creates the session.
    parents: HashMap<String, String>,
    offsets: HashMap<String, (u64, u64)>,
    primed: bool,
    replaying: bool,
    /// T112: the account id of the root being scanned (set by `scan`, read when a session is first seen).
    scan_account: Option<i64>,
    /// T113: how many of `state_version`'s moves were an agent placement alone (a test reads it to tell them from the
    /// moves Python also makes).
    placement_moves: i64,
    /// T139: the owner's flows and the repo (project name) -> flow id map, as the app last handed them.
    own: Vec<OwnFlow>,
    assigned: HashMap<String, String>,
}

/// Counts only: no path, session id or label reaches a `Debug` line.
impl fmt::Debug for LiveTail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LiveTail")
            .field("sessions", &self.sessions.len())
            .field("files", &self.offsets.len())
            .field("buffered", &self.buffer.len())
            .field("last_id", &self.last_id)
            .field("state_version", &self.state_version)
            .finish()
    }
}

impl LiveTail {
    pub fn new(prices: PriceTable) -> Self {
        LiveTail {
            prices,
            state_version: 0,
            buffer: VecDeque::with_capacity(BUFFER_SIZE),
            last_id: 0,
            sessions: Ordered::default(),
            projects: HashMap::new(),
            parents: HashMap::new(),
            offsets: HashMap::new(),
            primed: false,
            replaying: false,
            scan_account: None,
            placement_moves: 0,
            own: Vec::new(),
            assigned: HashMap::new(),
        }
    }

    /// T139 (FR-119): the owner's flows and the repo -> flow map, from `flows.json` as the app read it (none when the file
    /// is missing or refused). Each session is placed again on the flow of its repo; a session whose rows change moves
    /// `state_version` once. The kept own calls are put on the steps of the new flow, their times kept; a call that matches
    /// only the new flow's signals counts from the next such call.
    pub fn set_own_flows(&mut self, flows: &[Json], projects: &serde_json::Map<String, Json>) {
        let own: Vec<OwnFlow> = flows.iter().filter_map(OwnFlow::from_json).collect();
        let assigned: HashMap<String, String> = projects
            .iter()
            .filter_map(|(repo, id)| Some((repo.clone(), id.as_str()?.to_owned())))
            .collect();
        if own == self.own && assigned == self.assigned {
            return;
        }
        (self.own, self.assigned) = (own, assigned);
        let mut moved = 0;
        for session in self.sessions.values_mut() {
            let flow = flow_of(&self.own, &self.assigned, session.project.as_deref());
            if flow != session.own_flow.as_ref() {
                reown(session, flow);
            }
            let mut rows = agent_rows(session, flow);
            rows.iter_mut().for_each(|r| r.last_ts.clear());
            if !same_rows(&rows, &session.placed) {
                moved += 1;
            }
            session.placed = rows;
        }
        if !self.replaying {
            self.state_version += moved;
            self.placement_moves += moved;
        }
    }

    // -- buffer API ---------------------------------------------------------------------------------------------------

    /// Id of the newest event so far (0: none yet).
    pub fn last_id(&self) -> i64 {
        self.last_id
    }

    /// T113: the moves of [`LiveTail::state_version`] that only an agent's placement made (Rust only).
    #[doc(hidden)]
    pub fn placement_moves(&self) -> i64 {
        self.placement_moves
    }

    /// Counts changes of any session's attention states, kit stage or agent placement rows (T113), and each warm replay.
    pub fn state_version(&self) -> i64 {
        self.state_version
    }

    /// Buffered events with `id > last_id`, oldest first.
    pub fn events_since(&self, last_id: i64) -> Vec<Json> {
        self.buffer
            .iter()
            .filter(|e| e.id > last_id)
            .map(Buffered::to_json)
            .collect()
    }

    /// True when events after `last_id` were already dropped from the buffer (send a fresh snapshot).
    pub fn rolled_past(&self, last_id: i64) -> bool {
        self.buffer
            .front()
            .is_some_and(|e| last_id.saturating_add(1) < e.id)
    }

    /// The time of the newest record the tail has read of the session (the stored form, `None`: the tail does not know
    /// it, which is also the case for a session quiet for [`FORGET_AFTER_S`]). Fresher than the store, which ingest fills
    /// by its schedule; the resume check of T105 reads it beside the store's.
    pub fn last_record(&self, session_id: &str) -> Option<String> {
        self.sessions
            .get(session_id)
            .map(|s| s.last_ts.clone())
            .filter(|ts| !ts.is_empty())
    }

    /// The transcript file of the session's main thread and its project folder, as the tail read them (T105: a resume of
    /// a session the store has not ingested yet). `None`: the tail does not know the session or has no main-thread file.
    pub fn session_origin(&self, session_id: &str) -> Option<(String, Option<String>)> {
        let session = self.sessions.get(session_id)?;
        let (path, _) = session.streams.iter().find(|(_, s)| !s.sub_agent)?;
        Some((path.clone(), session.project_dir.clone()))
    }

    /// T145 (FR-145): `(session id, main-thread transcript file)` of each session [`LiveTail::snapshot`] lists at `now`, the
    /// one with the newest record first.
    pub fn listed_files(&self, now: i64) -> Vec<(String, String)> {
        let cutoff = format_stored(now - ACTIVE_WINDOW_S * SECOND);
        let mut listed: Vec<(&String, &Session)> = self
            .sessions
            .iter()
            .filter(|(_, s)| s.is_listed(&cutoff))
            .collect();
        listed.sort_by(|a, b| b.1.last_ts.cmp(&a.1.last_ts));
        listed
            .into_iter()
            .filter_map(|(id, _)| Some((id.clone(), self.session_origin(id)?.0)))
            .collect()
    }

    /// T111 (FR-121): is the session typed work (its entrypoint is known and does not start with `sdk`, FR-105)? `None`: the
    /// tail does not know the session or its entrypoint yet, which can change within a poll.
    pub fn session_typed(&self, session_id: &str) -> Option<bool> {
        let session = self.sessions.get(session_id)?;
        session.entrypoint.as_ref().map(|_| session.is_typed())
    }

    /// T112 (FR-122): session id -> the id of its account, for the typed sessions (`sdk` ones left out) whose account is
    /// known. The page's `reply_bridge` flag is decided from this; it is not part of [`LiveTail::snapshot`] (DDR-0005).
    pub fn reply_accounts(&self) -> HashMap<String, i64> {
        self.sessions
            .iter()
            .filter(|(_, s)| s.is_typed())
            .filter_map(|(id, s)| s.account_id.map(|a| (id.clone(), a)))
            .collect()
    }

    /// The newest record time over the sessions whose project folder is `project_dir` (T105: the continue check; the
    /// store lags the tail by one ingest).
    pub fn last_record_in(&self, project_dir: &str) -> Option<String> {
        self.sessions
            .values()
            .filter(|s| s.project_dir.as_deref() == Some(project_dir))
            .map(|s| s.last_ts.as_str())
            .filter(|ts| !ts.is_empty())
            .max()
            .map(str::to_owned)
    }

    /// Active sessions with running totals and the `last_id` they include. A session with an open call is listed
    /// even when it wrote nothing for 5 minutes (FR-044); so is a session in *your turn* (FR-105: until the one-hour
    /// rule drops it). Never holds question text (FR-106: see [`LiveTail::waiting_questions`]).
    pub fn snapshot(&self, now: i64) -> Json {
        let cutoff = format_stored(now - ACTIVE_WINDOW_S * SECOND);
        let mut sessions: Vec<(&String, Json)> = Vec::new();
        for (id, s) in self.sessions.iter() {
            if !s.is_listed(&cutoff) {
                continue;
            }
            let figures: Vec<&Figures> = s.messages.values().collect();
            let sum = |i: usize| figures.iter().fold(0i64, |a, f| a.saturating_add(f.0[i]));
            let cost = if figures.is_empty() {
                json!(0) // Python's `sum([])` is the int 0
            } else if figures.iter().any(|f| f.1.is_none()) {
                Json::Null
            } else {
                json!(figures.iter().fold(0.0, |a, f| a + f.1.unwrap_or(0.0)))
            };
            let attention: Vec<Json> = s.attention.iter().map(attention_json).collect();
            let mut row = json!({
                    "session_id": id, "account": s.account,
                    "project": s.project.as_deref().unwrap_or("(unknown)"), "last_ts": s.last_ts,
                    "tool_calls": s.tool_calls, "tokens_in": sum(0), "tokens_out": sum(1),
                    "cache_creation": sum(2), "cache_read": sum(3), "cost_usd": cost,
                    "attention": attention, "stage": s.stage, "stage_skill": s.stage_skill,
                    "agents": agent_rows(s, flow_of(&self.own, &self.assigned, s.project.as_deref())).iter().map(AgentRow::to_json).collect::<Vec<_>>(),
            });
            // absent without one: the rest is Python's snapshot; a session the owner typed in is nobody's child (T196)
            if let Some(parent) = self.parents.get(id).filter(|_| !s.is_typed()) {
                row["parent_session"] = json!(parent);
                row["finished"] = json!(s.turn_ended());
            }
            sessions.push((&s.last_ts, row));
        }
        sessions.sort_by(|a, b| b.0.cmp(a.0)); // stable: Python's `sort(reverse=True)` keeps ties in order
        json!({
            "active_window_s": ACTIVE_WINDOW_S,
            "last_id": self.last_id,
            "state_version": self.state_version,
            "open_call_minutes": OPEN_CALL_MINUTES,
            "sessions": sessions.into_iter().map(|(_, s)| s).collect::<Vec<_>>(),
        })
    }

    /// FR-106, DDR-0005: the question text the `GET /api/live` stream adds beside [`LiveTail::snapshot`], and only it
    /// (the tray and the alert engine read the snapshot alone). Session id -> `(place of the state in that session's
    /// `attention` list, its questions)`, for each `waiting` state that has question text; the places match a snapshot
    /// taken under the same borrow.
    pub fn waiting_questions(&self) -> HashMap<String, Vec<(usize, Vec<String>)>> {
        self.sessions
            .iter()
            .filter_map(|(id, s)| {
                let held: Vec<(usize, Vec<String>)> = s
                    .attention
                    .iter()
                    .enumerate()
                    .filter_map(|(i, a)| a.questions.as_ref().map(|q| (i, q.0.clone())))
                    .collect();
                (!held.is_empty()).then(|| (id.clone(), held))
            })
            .collect()
    }

    // -- polling ------------------------------------------------------------------------------------------------------

    /// One step over the store at `store_path`: opened read-only (`store::open_checked`) for this step and closed.
    /// A store that is missing, busy, newer or broken (or whose account rows cannot be read) skips the scan of this
    /// step: no offset is dropped, the first scan is not used up (warm start stays), only the time-based states move.
    pub fn poll_store(&mut self, store_path: &Path, projects_override: Option<&Path>, now: i64) {
        let Ok(conn) = store::open_checked(store_path) else {
            return self.evaluate(now);
        };
        match account_roots(&conn, projects_override) {
            Ok(roots) => self.poll_once(&roots, now, Some(&conn)),
            Err(_) => self.evaluate(now),
        }
    }

    /// One scan and read pass over every root (Python's `poll_once`), then the time-based states move. With a store
    /// whose cursors or labels cannot be read, the scan is skipped (as `poll_store` does for a store it cannot open).
    pub fn poll_once(&mut self, roots: &[Root], now: i64, store: Option<&Connection>) {
        // A replay runs only inside a step: a panic inside one (caught by the caller) must not keep the tail silent.
        self.replaying = false;
        // Each query runs once: a BUSY on a second read cannot turn into an empty map.
        let (known, labels) = match store {
            Some(c) => match (file_offsets(c), account_labels(c)) {
                (Ok(known), Ok(labels)) => (known, labels),
                _ => return self.evaluate(now),
            },
            None => (HashMap::new(), HashMap::new()),
        };
        self.scan(roots, now, &known, &labels);
        self.evaluate(now);
    }

    fn scan(
        &mut self,
        roots: &[Root],
        now: i64,
        known: &HashMap<String, (i64, i64)>,
        labels: &Labels,
    ) {
        let mut seen: HashSet<String> = HashSet::new();
        for root in roots {
            self.scan_account = root.account;
            let label = labels
                .get(&root.account)
                .cloned()
                .unwrap_or_else(|| Some(DEFAULT_LABEL.to_owned()));
            for (path, inode, size, mtime) in jsonl_files(&root.projects) {
                seen.insert(path.clone());
                let mut own = self.offsets.get(&path).copied();
                if own.is_none_or(|(i, off)| i != inode || size < off) {
                    let fresh = self.primed && own.is_none_or(|(i, _)| i != inode);
                    let warm = !self.primed && own.is_none();
                    let at = if fresh {
                        0
                    } else {
                        cursor(known.get(&path), inode, size)
                    };
                    own = Some((inode, at));
                    self.offsets.insert(path.clone(), (inode, at));
                    if warm
                        && at > 0
                        && now as f64 / 1e6 - mtime <= FORGET_AFTER_S as f64
                        && self
                            .warm(label.as_deref(), &path, inode, size, at, now)
                            .is_err()
                    {
                        continue;
                    }
                }
                let (_, at) = own.unwrap_or((inode, 0));
                if size <= at {
                    continue;
                }
                let _ = self.follow(label.as_deref(), &path, inode, now);
            }
        }
        self.offsets.retain(|path, _| seen.contains(path));
        self.primed = true;
    }

    /// One line to its item, parsed as soon as it is read: a batch holds items, never raw lines (bounded memory).
    fn parse_one(&mut self, line: &[u8]) -> Option<Parsed> {
        let projects = &mut self.projects;
        parse_line(line, &mut |cwd: &str| {
            projects
                .entry(cwd.to_owned())
                .or_insert_with(|| resolve_project(cwd, Path::new("")))
                .clone()
        })
    }

    /// FR-086: replay the complete lines below the store cursor into session state only (no event, no id).
    fn warm(
        &mut self,
        account: Option<&str>,
        path: &str,
        inode: u64,
        size: u64,
        cursor: u64,
        now: i64,
    ) -> io::Result<()> {
        let result = (|| {
            let (file, meta) = open_regular(Path::new(path)).ok_or(io::ErrorKind::NotFound)?;
            if meta.ino() != inode {
                return Err(io::ErrorKind::NotFound.into());
            }
            let mut reader = BufReader::new(file);
            let mut start = size.saturating_sub(WARM_MAX_BYTES);
            if start > 0 {
                if let Some((id, parent)) = head_parent(Path::new(path)) {
                    self.parents.insert(id, parent); // T195: the replay below does not reach the head
                }
                reader.seek(SeekFrom::Start(start - 1))?;
                start += match next_line(&mut reader)? {
                    Next::Line(l) => l.len() as u64,
                    Next::Skipped(n) => n,
                    Next::End => 1, // no complete line follows: nothing below the cursor is replayed
                } - 1;
            }
            reader.seek(SeekFrom::Start(start))?;
            let mut offset = start;
            self.replaying = true;
            #[cfg(test)]
            if tests::PANIC_IN_REPLAY.get() {
                panic!("injected panic inside the warm replay");
            }
            let mut done = false;
            while !done {
                let (mut rows, mut batch) = (0, Vec::new());
                while rows < MAX_BATCH_LINES {
                    if offset >= cursor {
                        done = true;
                        break;
                    }
                    match next_line(&mut reader)? {
                        Next::Line(l) => {
                            offset += l.len() as u64;
                            batch.extend(self.parse_one(&l));
                        }
                        Next::Skipped(n) => offset += n,
                        Next::End => {
                            done = true;
                            break;
                        }
                    }
                    rows += 1;
                }
                if rows == 0 {
                    break;
                }
                let items = batch;
                self.publish(account, path, items, now);
            }
            Ok(())
        })();
        self.replaying = false;
        self.state_version += 1;
        result
    }

    /// `_follow`, publish-only: every new complete line from the tail's own offset, in batches of
    /// [`MAX_BATCH_LINES`].
    fn follow(
        &mut self,
        account: Option<&str>,
        path: &str,
        inode: u64,
        now: i64,
    ) -> io::Result<()> {
        let Some((file, meta)) = open_regular(Path::new(path)) else {
            return Ok(()); // gone, a symlink or not a file now: skipped this step
        };
        if meta.ino() != inode {
            return Ok(());
        }
        let mut own = self.offsets.get(path).map_or(0, |o| o.1);
        let mut reader = BufReader::new(file);
        reader.seek(SeekFrom::Start(own))?;
        loop {
            let (mut rows, mut lines, mut next) = (0, Vec::new(), own);
            while rows < MAX_BATCH_LINES {
                match next_line(&mut reader)? {
                    Next::Line(l) => {
                        next += l.len() as u64;
                        lines.extend(self.parse_one(&l));
                    }
                    Next::Skipped(n) => next += n,
                    Next::End => break,
                }
                rows += 1;
            }
            if rows == 0 {
                return Ok(());
            }
            let items = lines;
            self.publish(account, path, items, now);
            own = next;
            self.offsets.insert(path.to_owned(), (inode, own));
            if rows < MAX_BATCH_LINES {
                return Ok(());
            }
        }
    }

    // -- state updates ------------------------------------------------------------------------------------------------

    /// T195: keep who started a session; a change of a session the page may show moves `state_version`.
    fn set_parent(&mut self, session_id: String, parent: String) {
        if self.parents.get(&session_id) == Some(&parent) {
            return;
        }
        if !self.replaying && self.sessions.get(&session_id).is_some() {
            self.state_version += 1;
        }
        self.parents.insert(session_id, parent);
    }

    fn publish(&mut self, account: Option<&str>, path: &str, items: Vec<Parsed>, now: i64) {
        let mut tried = false; // the stream's meta file was looked for in this step (one path per call)
        let sub_agent = Path::new(path)
            .components()
            .any(|c| c == Component::Normal("subagents".as_ref()));
        for parsed in items {
            let item = match parsed {
                Parsed::Item(item) => item,
                Parsed::Parent { session_id, parent } => {
                    self.set_parent(session_id, parent);
                    continue;
                }
                Parsed::Turn => {
                    // FR-105: any later main-thread record ends the turn, even one that builds no item.
                    if !sub_agent {
                        let runs_again = |id: &str, s: &Session| {
                            self.parents.contains_key(id)
                                && s.streams.get(path).is_some_and(|x| x.turn_ended.is_some())
                        };
                        if !self.replaying && self.sessions.iter().any(|(id, s)| runs_again(id, s))
                        {
                            self.state_version += 1; // T196: a sub-process that was done works again
                        }
                        for session in self.sessions.values_mut() {
                            if let Some(stream) = session.streams.get_mut(path) {
                                stream.turn_ended = None;
                            }
                        }
                    }
                    continue;
                }
            };
            let mut appended: Vec<Pending> = Vec::new();
            let account_id = self.scan_account;
            // T195: an event has no parent, so the page is sent a snapshot when a session with one appears.
            if !self.replaying
                && self.parents.contains_key(&item.session_id)
                && self.sessions.get(&item.session_id).is_none()
            {
                self.state_version += 1;
            }
            let session = self.sessions.entry(&item.session_id, || Session {
                entrypoint: None,
                account: account.map(str::to_owned),
                account_id,
                project: None,
                project_dir: None,
                last_ts: String::new(),
                tool_calls: 0,
                messages: Ordered::default(),
                streams: Ordered::default(),
                attention: Vec::new(),
                stage: None,
                stage_skill: None,
                stage_ts: String::new(),
                placed: Vec::new(),
                own_flow: None,
            });
            if item.ts > session.last_ts {
                session.last_ts = item.ts.clone();
            }
            if item.project.as_deref().is_some_and(|p| !p.is_empty()) {
                session.project = item.project.clone();
                session.project_dir = item.project_dir.clone();
            }
            if item.entrypoint.is_some() {
                session.entrypoint = item.entrypoint.clone();
            }
            let flow = flow_of(&self.own, &self.assigned, session.project.as_deref());
            let reowned = flow != session.own_flow.as_ref();
            if reowned {
                reown(session, flow);
            }
            let version_before = self.state_version;
            let stream = session.streams.entry(path, Stream::default);
            let (new_stream, typed_before) = (stream.first_ts.is_empty(), stream.agent.is_some());
            if new_stream || item.ts < stream.first_ts {
                stream.first_ts = item.ts.clone();
            }
            if item.ts > stream.last_ts {
                stream.last_ts = item.ts.clone();
            }
            stream.sub_agent = sub_agent;
            stream.is_sidechain = item.is_sidechain || sub_agent;
            if let Some(ended) = item.turn
                && !sub_agent
                && !item.is_sidechain
            {
                // T196: an event does not say that a sub-process is done, so the page is sent a snapshot
                self.state_version += i64::from(
                    !self.replaying
                        && stream.turn_ended.is_some() != ended
                        && self.parents.contains_key(&item.session_id),
                );
                stream.turn_ended = ended.then(|| item.ts.clone()); // FR-105: the main thread's newest record decides
            }
            let agent = agent_of(stream, path, &mut tried, now);
            let retyped = stream.agent.is_some() != typed_before;
            if let Some(mid) = &item.message_id {
                // A later assistant message: the results of earlier ones were read (or skipped by the ingest).
                stream
                    .open
                    .retain(|_, call| call.message_id.as_deref() == Some(mid));
            }
            for event in &item.events {
                if event.kind == Kind::ToolUse {
                    session.tool_calls += 1;
                    if event.tool.as_deref() == Some("Skill") {
                        if let Some(stream) = session.streams.get_mut(path) {
                            set_stream_stage(stream, event.label.as_ref(), &item.ts);
                        }
                        set_stage(
                            session,
                            event.label.as_ref(),
                            &item.ts,
                            &mut self.state_version,
                        );
                    }
                }
                let stream = session.streams.get_mut(path).expect("set above");
                if event.kind == Kind::ToolUse {
                    keep_call(stream, event, &item.ts);
                    if let Some(flow) = flow {
                        keep_own_call(stream, flow, event, &item.ts);
                    }
                }
                let tool = pair(stream, &item, event);
                appended.push((
                    event.kind,
                    tool,
                    event.is_error,
                    event.label.clone().filter(|_| event.kind == Kind::ToolUse),
                    None,
                ));
            }
            // The rows are a function of the streams' state; that state changes with a new stream, a new type, a tool call,
            // (a `first_ts` cut down to a `last_ts`) the time of a record, and, with two or more streams, any record: it
            // may make a stream current or not ([`current`]).
            if new_stream
                || retyped
                || reowned
                || session.streams.len() > 1
                || item.events.iter().any(|e| e.kind == Kind::ToolUse)
                || session.placed.iter().any(|r| r.clamped)
            {
                let mut rows = agent_rows(session, flow);
                rows.iter_mut().for_each(|r| r.last_ts.clear());
                // one move per record, whether or not its Skill call moved the stage too; a replay is counted once, by `warm`
                if !same_rows(&rows, &session.placed)
                    && self.state_version == version_before
                    && !self.replaying
                {
                    self.state_version += 1;
                    self.placement_moves += 1;
                }
                session.placed = rows;
            }
            if let Some(u) = &item.usage
                && let Some(figs) = count_usage(&self.prices, session, u)
            {
                appended.push((Kind::Usage, None, u.api_error, None, Some(figs)));
            }
            if self.replaying {
                continue; // warm start: state only, no id consumed (FR-086)
            }
            for (kind, tool, is_error, label, figs) in appended {
                self.last_id += 1;
                if self.buffer.len() == BUFFER_SIZE {
                    self.buffer.pop_front();
                }
                self.buffer.push_back(Buffered {
                    id: self.last_id,
                    session_id: item.session_id.clone(),
                    account: account.map(str::to_owned),
                    project: item.project.clone().filter(|p| !p.is_empty()),
                    ts: item.ts.clone(),
                    kind,
                    tool,
                    is_error,
                    is_sidechain: item.is_sidechain,
                    label,
                    agent: agent.clone(),
                    tokens: figs.map(|f| f.0),
                    cost: figs.and_then(|f| f.1),
                });
            }
        }
        if !self.replaying {
            self.evaluate(now);
        }
    }

    /// Drop expired calls and idle sessions, then work out each session's attention states.
    fn evaluate(&mut self, now: i64) {
        let before = |secs: i64| format_stored(now - secs * SECOND);
        let (call_horizon, forget) = (before(OPEN_CALL_MAX_S), before(FORGET_AFTER_S));
        let quiet = before(OPEN_CALL_MINUTES * 60);
        let mut moved = 0;
        self.sessions.retain(|_, session| {
            for stream in session.streams.values_mut() {
                stream.open.retain(|_, call| call.ts >= call_horizon);
            }
            if session.last_ts < forget && !session.has_open_call() {
                return false;
            }
            let states = attention(session, &quiet);
            if states != session.attention {
                session.attention = states;
                moved += 1;
            }
            true
        });
        self.state_version += moved;
    }
}

type Figs = Option<Figures>;
/// An event waiting for its id: kind, tool, `is_error`, label, token figures.
type Pending = (Kind, Option<String>, bool, Option<Label>, Figs);

/// FR-082: `None` on the main thread, else the stream's agent type (`SUB_AGENT` while it is not known). The meta file
/// is looked for at most once per stream per step, until it gives a type or `META_WAIT_S` passed since the first look.
fn agent_of(stream: &mut Stream, path: &str, tried: &mut bool, now: i64) -> Option<String> {
    if !stream.sub_agent {
        return None;
    }
    if stream.agent.is_none() && !*tried {
        *tried = true;
        let since = *stream.meta_since.get_or_insert(now);
        if let Some(agent) = meta_agent_type(path) {
            stream.agent = Some(agent);
            retype_call(stream);
        } else if now - since >= META_WAIT_S * SECOND {
            stream.agent = Some(SUB_AGENT.to_owned());
        }
    }
    Some(stream.agent.clone().unwrap_or_else(|| SUB_AGENT.to_owned()))
}

/// T138 (R2): once a stream's type is known, its kept call and its stay are what they would have been under that name, so
/// a node computed under `sub-agent` does not split the stay (a warm replay reads the type first). The stay's older calls
/// are taken to share the kept call's node: only their times are kept.
fn retype_call(stream: &mut Stream) {
    let Some(call) = &stream.call else {
        return;
    };
    let agent = stream.name();
    if crate::workflow::call_matters(agent, &call.tool, call.label.as_deref()) {
        stream.call_stay.node = Some(crate::workflow::call_steps(
            agent,
            &call.tool,
            call.label.as_deref(),
        ));
    } else {
        stream.call = None;
        stream.call_stay = Stay::default();
    }
}

/// The stage of a Skill call's label and the bare skill name (a plugin prefix cut), when the skill is in the FR-083 map.
fn skill_stage(skill: Option<&Label>) -> Option<(&'static str, &str)> {
    let Some(Label::Name(skill)) = skill else {
        return None;
    };
    let bare = skill.rsplit(':').next().unwrap_or(skill);
    stage_of(bare).map(|stage| (stage, bare))
}

/// FR-083: a mapped Skill call not older than the current one sets the stage; a change moves `state_version`.
fn set_stage(session: &mut Session, skill: Option<&Label>, ts: &str, version: &mut i64) {
    let Some((stage, bare)) = skill_stage(skill) else {
        return;
    };
    if ts >= session.stage_ts.as_str()
        && (Some(stage), Some(bare)) != (session.stage, session.stage_skill.as_deref())
    {
        session.stage = Some(stage);
        session.stage_skill = Some(bare.to_owned());
        session.stage_ts = ts.to_owned();
        *version += 1;
    }
}

/// T113: the same rule, for the stream the Skill call came from (no `state_version`: the placement rows decide that).
fn set_stream_stage(stream: &mut Stream, skill: Option<&Label>, ts: &str) {
    if let Some((stage, _)) = skill_stage(skill)
        && stream.stage_stay.add(crate::workflow::kit_step(stage), ts)
    {
        stream.stage = Some(stage);
        stream.stage_log.push((ts.to_owned(), stage));
    }
}

/// T113: keep a call as its stream's newest when it matches a step of a non-kit flow (and is not older than the kept one).
fn keep_call(stream: &mut Stream, event: &ItemEvent, ts: &str) {
    let Some(tool) = event.tool.as_deref() else {
        return;
    };
    let label = match &event.label {
        Some(Label::Name(name)) => Some(name.as_str()),
        _ => None,
    };
    let agent = stream.name();
    if !crate::workflow::call_matters(agent, tool, label) {
        return;
    }
    let node = crate::workflow::call_steps(agent, tool, label);
    if stream.call_stay.add(node, ts) {
        stream.call = Some(Newest {
            tool: tool.to_owned(),
            label: label.map(str::to_owned),
        });
    }
}

/// A kept call as [`crate::workflow::Seen`] holds it.
fn newest_of(call: Option<&Newest>) -> Option<(&str, Option<&str>)> {
    call.map(|c| (c.tool.as_str(), c.label.as_deref()))
}

/// T139: the own flow the repo of a session is assigned to, if it is one the app handed over.
fn flow_of<'a>(
    own: &'a [OwnFlow],
    assigned: &HashMap<String, String>,
    project: Option<&str>,
) -> Option<&'a OwnFlow> {
    let id = assigned.get(project?)?;
    own.iter().find(|f| &f.id == id)
}

/// T139: the label of a call as the flows match it (a name; an MCP label is not one).
fn name_label(event: &ItemEvent) -> Option<&str> {
    match &event.label {
        Some(Label::Name(name)) => Some(name.as_str()),
        _ => None,
    }
}

/// T139: [`keep_call`] for the own flow of the session's repo.
fn keep_own_call(stream: &mut Stream, flow: &OwnFlow, event: &ItemEvent, ts: &str) {
    let Some(tool) = event.tool.as_deref() else {
        return;
    };
    let label = name_label(event);
    let Some(step) = flow.call_step(tool, label) else {
        return;
    };
    if stream.own_stay.add(step.to_owned(), ts) {
        stream.own_call = Some(Newest {
            tool: tool.to_owned(),
            label: label.map(str::to_owned),
        });
    }
}

/// T139: the session's streams kept their own calls for another flow (or none, or an older version of it): each kept
/// call is put on the step the new flow gives it, and its stay keeps only that call's time (the older calls may sit on
/// another step of the new flow), so after an edit a row's time can start later than a restart would date it, never
/// earlier. A call the flow does not match is dropped. Stages need nothing: their stay is built from `stage_log`.
fn reown(session: &mut Session, flow: Option<&OwnFlow>) {
    session.own_flow = flow.cloned();
    for stream in session.streams.values_mut() {
        let step = flow
            .zip(stream.own_call.as_ref())
            .and_then(|(f, c)| f.call_step(&c.tool, c.label.as_deref()).map(str::to_owned));
        match step {
            Some(step) => {
                let stay = &mut stream.own_stay;
                if stay.at.len() > 1 {
                    let newest = stay.at.pop().expect("two or more");
                    stay.left = stay.at.pop().expect("one more");
                    stay.at = vec![newest];
                }
                // never fresh (T138's fallback start): what the stream did before this call is not known on the new flow
                if stay.left.is_empty()
                    && let Some(first) = stay.at.first()
                {
                    stay.left = first.clone();
                }
                stay.node = Some(step);
            }
            None => {
                stream.own_call = None;
                stream.own_stay = Stay::default();
            }
        }
    }
}

/// T139: a stream's stay on the steps of an own flow by its stage calls (`None`: a stage no step of the flow holds).
fn own_stage_stay(stream: &Stream, flow: &OwnFlow) -> Stay<Option<String>> {
    let mut stay = Stay::default();
    for (ts, stage) in &stream.stage_log {
        stay.add(flow.stage_step(stage).map(str::to_owned), ts);
    }
    stay
}

/// T113: one row for each agent name of the session, a function of the streams' state alone (so a warm replay and the
/// live tail agree, whatever order the records came in). Streams of one name (two parallel `backend-developer`s) are one
/// row. Only its *current* streams ([`current`]) decide it: the newest own stage and the newest matching call among them
/// place it, so a call that sets neither moves nothing and a finished stream gives a later one nothing. `last_ts` is the
/// newest record of any stream of the name.
/// `first_ts` is the time the agent can first be said to be at its step of the flow the page draws the session on
/// ([`crate::workflow::home_flow`]): the first record of its current streams, or when what put it there happened
/// ([`at_node_since`], over every stream of the name), whichever is later, and never above `last_ts`. Rows are ordered by
/// their first record, then name.
fn agent_rows(session: &Session, own: Option<&OwnFlow>) -> Vec<AgentRow> {
    use crate::workflow::{Seen, Why, flow_ids, home_flow, kit_step, place_why};
    let streams: Vec<(&str, &Stream)> = session
        .streams
        .iter()
        .map(|(k, s)| (k.as_str(), s))
        .collect();
    // the stream with the newest own stage, and the one with the newest matching call (the path breaks a tie, not the
    // order of arrival); T139: and the one with the newest call kept for the own flow
    let staged = |of: &[usize]| {
        of.iter()
            .copied()
            .filter(|&i| streams[i].1.stage.is_some())
            .max_by_key(|&i| (streams[i].1.stage_stay.newest(), streams[i].0))
    };
    let called = |of: &[usize]| {
        of.iter()
            .copied()
            .filter(|&i| streams[i].1.call.is_some())
            .max_by_key(|&i| (streams[i].1.call_stay.newest(), streams[i].0))
    };
    let own_called = |of: &[usize]| {
        of.iter()
            .copied()
            .filter(|&i| streams[i].1.own_call.is_some())
            .max_by_key(|&i| (streams[i].1.own_stay.newest(), streams[i].0))
    };
    // since when the streams of `of` have been on the easy-kit step of `stage`
    let stage_since = |of: &[usize], stage: &'static str| {
        at_node_since(
            of.iter().map(|&i| &streams[i].1.stage_stay),
            &kit_step(stage),
        )
    };
    // the same for the node(s) the newest call of stream `at` points at, on the built-ins or on the own flow
    let call_since = |of: &[usize], at: usize| {
        let node = streams[at].1.call_stay.node.as_ref()?;
        at_node_since(of.iter().map(|&i| &streams[i].1.call_stay), node)
    };
    // T139: the stage stays on the own flow's steps, one per stream, and since when `of` has been on a stage's own step
    let own_stays: Vec<Stay<Option<String>>> = own.map_or_else(Vec::new, |flow| {
        streams
            .iter()
            .map(|(_, s)| own_stage_stay(s, flow))
            .collect()
    });
    let own_stage_since = |of: &[usize], stage: &'static str| {
        let node = own?.stage_step(stage)?.to_owned();
        at_node_since(of.iter().map(|&i| &own_stays[i]), &Some(node))
    };
    let own_call_since = |of: &[usize], at: usize| {
        let node = streams[at].1.own_stay.node.as_ref()?;
        at_node_since(of.iter().map(|&i| &streams[i].1.own_stay), node)
    };
    let seen_of = |name, stage: Option<usize>, call: Option<usize>| Seen {
        agent: name,
        stage: stage.and_then(|i| streams[i].1.stage),
        call: newest_of(call.and_then(|i| streams[i].1.call.as_ref())),
    };
    let own_seen_of = |name, stage: Option<usize>, call: Option<usize>| Seen {
        agent: name,
        stage: stage.and_then(|i| streams[i].1.stage),
        call: newest_of(call.and_then(|i| streams[i].1.own_call.as_ref())),
    };
    // one group for each name: its streams and its newest last record; and the order key, its oldest first record
    let mut groups: Vec<(&str, Vec<usize>, &str, &str)> = Vec::new();
    for (i, (_, s)) in streams.iter().enumerate() {
        let name = s.name();
        match groups.iter_mut().find(|g| g.0 == name) {
            None => groups.push((name, vec![i], &s.first_ts, &s.last_ts)),
            Some(g) => {
                g.1.push(i);
                g.2 = g.2.min(&s.first_ts);
                g.3 = g.3.max(&s.last_ts);
            }
        }
    }
    groups.sort_by(|a, b| (a.2, a.0).cmp(&(b.2, b.0)));
    let now_on: Vec<Vec<usize>> = groups.iter().map(|g| current(&streams, &g.1)).collect();
    let all: Vec<usize> = (0..streams.len()).collect();
    // the session's newest matching call, of any stream (T139: and its newest call kept for the own flow)
    let newest_at = called(&all);
    let newest = newest_at.map(|i| seen_of(streams[i].1.name(), None, Some(i)));
    let own_newest_at = own_called(&all);
    let own_newest = own_newest_at.map(|i| own_seen_of(streams[i].1.name(), None, Some(i)));
    // T139: the flow the page draws the session on: the own flow of its repo, else a built-in
    let home = own.is_none().then(|| home_flow(session.stage));
    groups
        .into_iter()
        .zip(&now_on)
        .map(|((name, every, _, last), of)| {
            let (stage_at, call_at, own_at) = (staged(of), called(of), own_called(of));
            let me = seen_of(name, stage_at, call_at);
            // when what put the row on its step happened, on the built-ins or (`on_own`) on the own flow
            let since = |why, on_own: bool| match why {
                Why::OwnStage if on_own => {
                    me.stage.and_then(|stage| own_stage_since(&every, stage))
                }
                Why::OwnStage => me.stage.and_then(|stage| stage_since(&every, stage)),
                Why::Type => None,
                Why::SessionStage if on_own => session
                    .stage
                    .and_then(|stage| own_stage_since(&all, stage))
                    .or(Some(session.stage_ts.as_str())),
                Why::SessionStage => session
                    .stage
                    .and_then(|stage| stage_since(&all, stage))
                    .or(Some(session.stage_ts.as_str())),
                Why::OwnCall if on_own => own_at.and_then(|at| own_call_since(&every, at)),
                Why::OwnCall => call_at.and_then(|at| call_since(&every, at)),
                Why::SessionCall if on_own => own_newest_at.and_then(|at| own_call_since(&all, at)),
                Why::SessionCall => newest_at.and_then(|at| call_since(&all, at)),
            };
            // the start on the home flow, from the placement and the one the row would have with no stage or call of its own
            let start = |placed: Option<(&str, Why)>, bare: Option<(&str, Why)>, on_own: bool| {
                let mut cause = placed.and_then(|(_, why)| since(why, on_own));
                // T138 (R1): an own stage or call that confirms the step the row already stood on without it keeps that
                // earlier start, unless a stream of the name stood on another own node before
                if let Some((step, why @ (Why::OwnStage | Why::OwnCall))) = placed {
                    let only_here = if why == Why::OwnStage && on_own {
                        let node = me
                            .stage
                            .and_then(|stage| own?.stage_step(stage))
                            .map(str::to_owned);
                        every.iter().all(|&i| fresh(&own_stays[i], Some(&node)))
                    } else if why == Why::OwnStage {
                        let node = me.stage.map(kit_step);
                        every
                            .iter()
                            .all(|&i| fresh(&streams[i].1.stage_stay, node.as_ref()))
                    } else if on_own {
                        let node = own_at.and_then(|at| streams[at].1.own_stay.node.as_ref());
                        every.iter().all(|&i| fresh(&streams[i].1.own_stay, node))
                    } else {
                        let node = call_at.and_then(|at| streams[at].1.call_stay.node.as_ref());
                        every.iter().all(|&i| fresh(&streams[i].1.call_stay, node))
                    };
                    if let Some((low, low_why)) = bare
                        && only_here
                        && low == step
                    {
                        cause = cause.min(since(low_why, on_own)); // `None` (from the first record) is the earliest
                    }
                }
                cause
            };
            let first = of.iter().map(|&i| streams[i].1.first_ts.as_str()).min();
            let mut raw = first.unwrap_or(last);
            let mut steps = Vec::new();
            for flow in flow_ids() {
                let placed = place_why(flow, &me, session.stage, newest.as_ref());
                steps.push((flow, placed.map(|p| p.0)));
                if Some(flow) == home {
                    let bare = place_why(
                        flow,
                        &seen_of(name, None, None),
                        session.stage,
                        newest.as_ref(),
                    );
                    raw = raw.max(start(placed, bare, false).unwrap_or(""));
                }
            }
            let own = own.map(|flow| {
                let me = own_seen_of(name, stage_at, own_at);
                let placed = flow.place_why(&me, session.stage, own_newest.as_ref());
                let bare = own_seen_of(name, None, None);
                let bare = flow.place_why(&bare, session.stage, own_newest.as_ref());
                raw = raw.max(start(placed, bare, true).unwrap_or(""));
                (flow.id.clone(), placed.map(|p| p.0.to_owned()))
            });
            AgentRow {
                agent: name.to_owned(),
                first_ts: raw.min(last).to_owned(),
                last_ts: last.to_owned(),
                steps,
                own,
                clamped: raw > last,
            }
        })
        .collect()
}

/// T113: the streams of one agent name that still decide its row: those with an open call, and those whose newest record
/// is not older than the newest stream of the name and is within [`ACTIVE_WINDOW_S`] of the name's newest record (FR-118
/// *working*). Never empty: the stream with the newest record is always one of them.
fn current(streams: &[(&str, &Stream)], of: &[usize]) -> Vec<usize> {
    let begun = of.iter().map(|&i| streams[i].1.first_ts.as_str()).max();
    let last = of.iter().map(|&i| streams[i].1.last_ts.as_str()).max();
    let horizon = last
        .and_then(parse_iso)
        .map(|t| format_stored(t - ACTIVE_WINDOW_S * SECOND))
        .unwrap_or_default();
    of.iter()
        .copied()
        .filter(|&i| {
            let s = streams[i].1;
            let recent =
                Some(s.last_ts.as_str()) >= begun && s.last_ts.as_str() >= horizon.as_str();
            !s.open.is_empty() || recent
        })
        .collect()
}

/// What the page can see of two sets of rows, apart from `last_ts` (time passing moves nothing).
fn same_rows(a: &[AgentRow], b: &[AgentRow]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            (&x.agent, &x.first_ts, &x.steps, &x.own) == (&y.agent, &y.first_ts, &y.steps, &y.own)
        })
}

impl AgentRow {
    fn to_json(&self) -> Json {
        let mut steps: serde_json::Map<String, Json> = self
            .steps
            .iter()
            .map(|(flow, step)| ((*flow).to_owned(), json!(step)))
            .collect();
        if let Some((flow, step)) = &self.own {
            steps.insert(flow.clone(), json!(step));
        }
        json!({"agent": self.agent, "first_ts": self.first_ts, "last_ts": self.last_ts, "steps": steps})
    }
}

/// `_pair`: open a call or close it by block id; keep the failure streak. Returns the event's tool for the buffer.
fn pair(stream: &mut Stream, item: &Item, event: &ItemEvent) -> Option<String> {
    let Some(block_id) = &event.block_id else {
        return event.tool.clone();
    };
    if event.kind == Kind::ToolUse {
        let tool = event.tool.clone().unwrap_or_default();
        stream.open.set_value(
            block_id,
            Call {
                tool,
                message_id: item.message_id.clone(),
                ts: item.ts.clone(),
                questions: event.questions.clone(),
            },
        );
        return event.tool.clone();
    }
    let tool = stream.open.pop(block_id).map(|c| c.tool);
    if event.is_error {
        if stream.streak == 0 {
            stream.streak_since = item.ts.clone();
            stream.streak_tool = tool.clone();
        } else if stream.streak_tool != tool {
            stream.streak_tool = None; // mixed tools: the page must not name just the last one
        }
        stream.streak += 1;
    } else {
        stream.streak = 0;
    }
    tool
}

fn attention(session: &Session, quiet_cutoff: &str) -> Vec<Attention> {
    let (mut failing, mut waiting, mut others) = (Vec::new(), Vec::new(), Vec::new());
    let mut your_turn = Vec::new();
    for stream in session.streams.values() {
        if stream.streak >= FAILING_STREAK.max(1) {
            failing.push(Attention {
                state: "failing",
                tool: stream.streak_tool.clone(),
                count: stream.streak,
                is_sidechain: stream.is_sidechain,
                since: stream.streak_since.clone(),
                questions: None,
            });
        }
        if let Some(since) = &stream.turn_ended
            && !stream.sub_agent
            && stream.open.is_empty()
            && session.is_typed()
        {
            your_turn.push(Attention {
                state: YOUR_TURN,
                tool: None,
                count: 1,
                is_sidechain: false,
                since: since.clone(),
                questions: None,
            });
        }
        let mut calls: Vec<&Call> = stream.open.values().collect();
        calls.sort_by(|a, b| a.ts.cmp(&b.ts));
        let asking: Vec<&&Call> = calls
            .iter()
            .filter(|c| WAITING_TOOLS.contains(&c.tool.as_str()))
            .collect();
        if let Some(first) = asking.first() {
            waiting.push(Attention {
                state: "waiting",
                tool: Some(first.tool.clone()),
                count: asking.len() as i64,
                is_sidechain: stream.is_sidechain,
                since: first.ts.clone(),
                // The oldest open call that kept some text (a call whose questions were all dropped has none).
                questions: asking.iter().find_map(|c| c.questions.clone()),
            });
        }
        others.extend(
            calls
                .iter()
                .filter(|c| !WAITING_TOOLS.contains(&c.tool.as_str()))
                .map(|c| (*c, stream.is_sidechain)),
        );
    }
    failing.sort_by(|a, b| a.since.cmp(&b.since));
    waiting.sort_by(|a, b| a.since.cmp(&b.since));
    let mut states = failing;
    states.extend(waiting);
    states.extend(your_turn); // FR-105: after *waiting for you*, before *needs attention*
    if !others.is_empty() && session.last_ts.as_str() <= quiet_cutoff {
        let (oldest, is_sidechain) = others
            .iter()
            .fold(None::<&(&Call, bool)>, |best, c| match best {
                Some(b) if b.0.ts <= c.0.ts => Some(b),
                _ => Some(c),
            })
            .expect("not empty");
        states.push(Attention {
            state: "needs_attention",
            tool: Some(oldest.tool.clone()),
            count: others.len() as i64,
            is_sidechain: *is_sidechain,
            since: oldest.ts.clone(),
            questions: None,
        });
    }
    states
}

fn attention_json(a: &Attention) -> Json {
    json!({"state": a.state, "tool": a.tool, "count": a.count, "is_sidechain": a.is_sidechain,
           "since": a.since})
}

/// `_count_usage`: a message counts once (its largest figures); growth is an event carrying the difference.
fn count_usage(prices: &PriceTable, session: &mut Session, u: &Usage) -> Option<Figures> {
    let model = u.model.as_deref();
    let [i, o, c, r] = u.counts;
    let Some(&(before, before_cost)) = session.messages.get(&u.message_id) else {
        let cost = prices.cost(model, i, o, c, r);
        session.messages.set_value(&u.message_id, (u.counts, cost));
        return Some((u.counts, cost));
    };
    let largest: [i64; 4] = std::array::from_fn(|k| u.counts[k].max(before[k]));
    if largest == before {
        return None; // a repeat that grew nothing: no event
    }
    let [i, o, c, r] = largest;
    let cost = prices.cost(model, i, o, c, r);
    let delta: [i64; 4] = std::array::from_fn(|k| largest[k].saturating_sub(before[k]));
    let delta_cost = match (cost, before_cost) {
        (Some(a), Some(b)) => Some(a - b),
        _ => None,
    };
    session.messages.set_value(&u.message_id, (largest, cost));
    Some((delta, delta_cost))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::os::unix::fs::MetadataExt;

    thread_local! {
        /// T056 fix round: makes `warm` panic right after it set `replaying` (the caller catches it).
        pub(super) static PANIC_IN_REPLAY: Cell<bool> = const { Cell::new(false) };
        /// T094 fix round: counts the deeper parses of [`line_item`] (`loads_keeping(_, LIVE_KEEP_DEPTH)`).
        pub(super) static DEEP_PARSES: Cell<usize> = const { Cell::new(0) };
    }

    /// T094 fix round: a line without an `AskUserQuestion` call takes the old path (`json::loads`, 5 levels) and is
    /// never parsed deeper; its item equals the one built from `json::loads`. A line with such a call is parsed deeper
    /// once and gives its questions.
    #[test]
    fn only_a_line_with_an_ask_user_question_call_is_parsed_deeper() {
        let nested = "{\"type\":\"assistant\",\"sessionId\":\"s\",\"timestamp\":\"2026-01-20T00:00:00Z\",\"message\":{\"id\":\"m\",\"model\":\"x\",\"content\":[{\"type\":\"tool_use\",\"id\":\"b1\",\"name\":\"MultiEdit\",\"input\":{\"edits\":[{\"old_string\":\"a\",\"new_string\":\"b\"}]}},{\"type\":\"tool_use\",\"id\":\"b2\",\"name\":\"TodoWrite\",\"input\":{\"todos\":[{\"content\":\"x\",\"status\":\"pending\"}]}},{\"type\":\"text\",\"text\":\"AskUserQuestion\"}]}}\n";
        let identity = &mut |c: &str| c.to_owned();
        DEEP_PARSES.set(0);
        let got = line_item(nested.as_bytes(), identity).expect("an item");
        assert_eq!(
            DEEP_PARSES.get(),
            0,
            "no deeper parse without an AskUserQuestion call"
        );
        let record = json::loads(nested.as_bytes()).unwrap();
        let old = item(&record, &parse_record(&record), identity).unwrap();
        assert_eq!(format!("{got:?}"), format!("{old:?}"));
        let ask = nested
            .replace("\"MultiEdit\"", "\"AskUserQuestion\"")
            .replace(
                "{\"edits\":[{\"old_string\":\"a\",\"new_string\":\"b\"}]}",
                "{\"questions\":[{\"question\":\"kept?\"}]}",
            );
        let got = line_item(ask.as_bytes(), identity).expect("an item");
        assert_eq!(DEEP_PARSES.get(), 1);
        assert_eq!(
            got.events[0].questions,
            Some(Questions(vec!["kept?".to_owned()]))
        );
    }

    /// T106: a one-line answer-card text loses its hidden characters, turns line breaks into one space and is cut.
    #[test]
    fn clean_line_makes_one_capped_line_without_hidden_characters() {
        assert_eq!(clean_line("ls\nrm -rf x", 300), "ls rm -rf x");
        assert_eq!(clean_line("a\u{200b}b\u{202e}c\u{7f}d\te", 300), "abcd e");
        assert_eq!(clean_line(&"é".repeat(400), 300).chars().count(), 300);
        assert_eq!(clean_line("", 5), "");
    }

    /// T106: a question the secret check matches (raw, or once a zero-width mark is taken out) is hidden whole.
    #[test]
    fn clean_ask_hides_a_secret_shaped_question_and_cuts_the_rest() {
        assert_eq!(clean_ask("Which colour?", 300), "Which colour?");
        assert_eq!(
            clean_ask(&"q".repeat(31), 300),
            "q".repeat(31),
            "31 characters are no secret"
        );
        let secret = format!("use sk-{} here", "A1".repeat(20));
        assert_eq!(clean_ask(&secret, 300), HIDDEN_TEXT);
        let split = format!("use sk-{}\u{200b}{}", "A1".repeat(8), "B2".repeat(8));
        assert_eq!(
            clean_ask(&split, 300),
            HIDDEN_TEXT,
            "a hidden mark cannot split a secret"
        );
        assert_eq!(clean_ask(&"é".repeat(400), 300).chars().count(), 300);
    }

    /// T106: the owner's typed text keeps line breaks and tabs, loses the other hidden characters, is trimmed and cut.
    #[test]
    fn clean_typed_keeps_line_breaks_and_cuts_to_the_limit() {
        assert_eq!(
            clean_typed("  one\ntwo\u{200b}\tthree \u{7f}", 2000),
            "one\ntwo\tthree"
        );
        assert_eq!(clean_typed(&"z".repeat(3000), 2000).chars().count(), 2000);
        assert_eq!(clean_typed(" \u{200b} ", 2000), "");
        let key = format!("my key sk-{}", "A1".repeat(20));
        assert_eq!(
            clean_typed(&key, 2000),
            key,
            "the owner's own text is not secret-checked"
        );
    }

    /// T106: the permission card's text keeps line breaks, tabs and runs of spaces, shows each hidden character as an
    /// escape (none dropped) and says when the cap cut anything.
    #[test]
    fn clean_block_keeps_layout_escapes_hidden_characters_and_reports_a_cut() {
        assert_eq!(
            clean_block("a\n  b\tc", 100),
            ("a\n  b\tc".to_string(), true)
        );
        assert_eq!(
            clean_block("x\u{202e}y\u{200b}z\u{7f}\r", 100),
            ("x\\u{202e}y\\u{200b}z\\u{7f}\\u{d}".to_string(), true)
        );
        let spaced = format!("ls{}&& tail-here", " ".repeat(300));
        let (shown, complete) = clean_block(&spaced, 16_000);
        assert!(complete && shown == spaced, "a run of spaces is kept");
        assert_eq!(clean_block("abcdef", 6), ("abcdef".to_string(), true));
        assert_eq!(clean_block("abcdefg", 6), ("abcdef".to_string(), false));
        // an escape that does not fit whole is not shown in part
        assert_eq!(clean_block("ab\u{202e}", 5), ("ab".to_string(), false));
        assert_eq!(clean_block("", 5), (String::new(), true));
    }

    fn line(block: &str) -> String {
        format!(
            "{{\"type\":\"user\",\"sessionId\":\"s\",\"timestamp\":\"2026-01-20T00:00:00Z\",\"message\":{{\"content\":[{{\"type\":\"tool_result\",\"tool_use_id\":\"{block}\"}}]}}}}\n"
        )
    }

    /// A panic inside the warm replay (caught by the feed's thread) must not leave the tail replaying, which would
    /// keep every later event out of the buffer.
    #[test]
    fn a_panic_inside_the_warm_replay_does_not_silence_the_tail() {
        let dir = std::env::temp_dir().join(format!(
            "easy-personal-rs-t056-replay-{}",
            std::process::id()
        ));
        let file = dir.join("acct/projects/p/s.jsonl");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, line("b1") + &line("b2")).unwrap();
        let store = dir.join("store.sqlite");
        let conn = Connection::open(&store).unwrap();
        conn.execute_batch(
            "CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT);
             INSERT INTO meta VALUES ('machine_id', 'machine-1');
             CREATE TABLE source_files (machine_id TEXT, source TEXT, path TEXT, inode INTEGER, byte_offset INTEGER,
                                        PRIMARY KEY (machine_id, source, path));
             CREATE TABLE agent_accounts (id INTEGER PRIMARY KEY, provider TEXT, status TEXT, folder TEXT,
                                          config_dir_env TEXT, label TEXT);",
        )
        .unwrap();
        conn.execute(
            "INSERT INTO agent_accounts VALUES (1, 'claude', 'confirmed', ?, '/e', 'Work')",
            [dir.join("acct").to_str().unwrap()],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO source_files VALUES ('machine-1', 'claude_code', ?, ?, ?)",
            rusqlite::params![
                file.to_str().unwrap(),
                std::fs::metadata(&file).unwrap().ino() as i64,
                line("b1").len() as i64
            ],
        )
        .unwrap();
        drop(conn);
        let now = crate::clock::now_micros();
        let mut tail = LiveTail::new(PriceTable::shipped().unwrap());
        PANIC_IN_REPLAY.set(true);
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            tail.poll_store(&store, None, now)
        }));
        PANIC_IN_REPLAY.set(false);
        assert!(
            caught.is_err(),
            "the injected panic happened inside the replay"
        );
        tail.poll_store(&store, None, now + SECOND);
        let ids: Vec<i64> = tail
            .events_since(0)
            .iter()
            .filter_map(|e| e["id"].as_i64())
            .collect();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            !ids.is_empty(),
            "the line after the cursor is published after the caught panic"
        );
    }

    /// T112 (FR-122): the tail knows the account id of each typed session by the root it was read from (two roots may
    /// carry one label), leaves an `sdk` session out, and keeps the id out of `snapshot()` (DDR-0005).
    #[test]
    fn the_tail_gives_the_account_id_of_typed_sessions_and_keeps_it_out_of_the_snapshot() {
        let dir =
            std::env::temp_dir().join(format!("easy-personal-rs-t112-acct-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let stamp = format_stored(crate::clock::now_micros());
        let roots: Vec<Root> = [(1, "one", "cli"), (2, "two", "cli"), (3, "three", "sdk-cli")]
            .iter()
            .map(|(account, name, entrypoint)| {
                let file = dir.join(name).join("projects/p/s.jsonl");
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                let record = format!(
                    "{{\"type\":\"assistant\",\"sessionId\":\"s-{name}\",\"timestamp\":\"{stamp}\",\"entrypoint\":\"{entrypoint}\",\"message\":{{\"id\":\"m\",\"model\":\"x\",\"stop_reason\":\"end_turn\",\"content\":[{{\"type\":\"text\",\"text\":\"hi\"}}]}}}}\n"
                );
                std::fs::write(&file, record).unwrap();
                Root { account: Some(*account), projects: dir.join(name).join("projects") }
            })
            .collect();
        let mut tail = LiveTail::new(PriceTable::shipped().unwrap());
        let now = crate::clock::now_micros();
        tail.poll_once(&roots, now, None);
        tail.poll_once(&roots, now + SECOND, None);
        let found = tail.reply_accounts();
        let shown = tail.snapshot(now + SECOND).to_string();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(found.get("s-one"), Some(&1));
        assert_eq!(found.get("s-two"), Some(&2));
        assert!(
            !found.contains_key("s-three"),
            "an sdk session is left out: {found:?}"
        );
        assert!(
            shown.contains("s-one")
                && !shown.contains("reply_bridge")
                && !shown.contains("account_id")
        );
    }

    /// T105 (FR-112): a record 119 s old is recent, one 121 s old is quiet, a time in the future is recent.
    #[test]
    fn a_record_is_recent_for_two_minutes() {
        let now = 1_800_000_000 * SECOND;
        let at = |secs_ago: i64| format_stored(now - secs_ago * SECOND);
        assert!(is_recent(&at(0), now));
        assert!(is_recent(&at(119), now));
        assert!(!is_recent(&at(121), now));
        assert!(!is_recent(&at(3600), now));
        assert!(is_recent(&at(-30), now));
        assert!(!is_recent("", now));
        assert!(
            is_recent("2027-01-15T08:00:00.123Z", now),
            "a record's own millisecond form"
        );
    }
}
