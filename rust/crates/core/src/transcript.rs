//! The transcript of one session (T115, FR-123, DDR-0007): a pure parser from the lines of Claude Code's own JSONL file to
//! the entries the Live panel shows. **The fifth exception of NFR-002**: this is the one place message text, tool input
//! and tool output are read, and they are held only while one answer is built. Nothing here stores, logs or caches
//! them; the caller (`transcript_route.rs`) opens the file anew for every request.
//!
//! Entries, in file order, each a JSON object with a `kind` (never `type`: the page reads `kind`, T129) and the byte `offset` of the line it came from:
//! - `user` `{text, cut, id}`: the owner's typed text, also one typed while Claude worked (a `queued_command` attachment); `id`
//!   is the id of its record, when it has one. A slash command is shown as typed, not as its tags;
//! - `auto` `{text, cut}`: a message a program wrote (T156, FR-155): a loop tick, a report, a message between agents, a summary, the
//!   feedback of another Stop hook;
//! - `note` `{text, cut, hook}`: a message whose writer is not certain. `hook`: it is *Stop hook feedback*;
//! - `reply` `{text, cut}`: *Stop hook feedback* (an `isMeta` record whose string starts with that label) that the app knows it sent
//!   ([`Sent`], T110). Who wrote a record is decided by [`writer`], by the record's markers, never by words in a text;
//! - `assistant` `{text, cut}`: one `text` block; `thinking` blocks are not shown;
//! - `tool` `{id, name, label, input, result, is_error, cut}`: a `tool_use` block, its `tool_result` (matched by id, even
//!   from a later record) filled in; `result` is `null` until it comes. A result whose call is outside the window
//!   (an `after` poll that starts after the call, or a *Load earlier* page that ends before the result) comes as a
//!   `tool` with the same `id`, `orphan: true`, `name`, `label` and `input` `null`: the page merges by `id`;
//! - `skipped` `{count}`: one entry for a run of other or unknown records (summary, system, attachment, a line that is not
//!   JSON, a sub-agent record of the main file, any other `isMeta` record). Never an error.
//!
//! Every text is cut at [`TEXT_MAX_CHARS`] characters (`cut: true`), while it is built (a 5 MB tool input is never
//! pretty-printed whole); hidden and control characters are visible escapes (`live::clean_block`, the FR-115 rule); nothing
//! is redacted. One page holds at most [`MAX_ENTRIES`] entries, and its JSON body at most [`MAX_BYTES`] bytes (each entry
//! weighs its serialized length plus [`ENTRY_OVERHEAD`]); a record is never split across pages.
//!
//! Reading: `After` reads forward from the offset. `Before` (and the first view) first scans the bytes once for the line
//! starts below the offset (no JSON), then parses lines newest-first until a cap is met, so the cost of the first view is
//! one byte scan plus the newest few hundred lines, not a parse of the whole file.

use crate::ingest::json::Value as Raw;
use crate::ingest::time::epoch_micros_naive_is_utc;
use crate::live::{self, Next, call_label, clean_block, next_line};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::Path;

pub const TEXT_MAX_CHARS: usize = 16_000;
pub const MAX_ENTRIES: usize = 500;
pub const MAX_BYTES: usize = 2 * 1024 * 1024;
/// What an entry weighs beyond its serialized length: the comma, a `cut` flag that turns `true`.
pub const ENTRY_OVERHEAD: usize = 8;
/// Room kept for the answer's own keys (`entries`, `next`, `start`, `complete`).
const ENVELOPE: usize = 1024;
const BUDGET: usize = MAX_BYTES - ENVELOPE;
/// A `skipped` entry: `{"count":N,"kind":"skipped","offset":N}` and its overhead.
const SKIP_WEIGHT: usize = 64;
const NAME_MAX_CHARS: usize = 100;
const REPLY_LABEL: &str = "Stop hook feedback:";

/// Which part of the file to answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Window {
    /// Records that start at or after the byte offset (the poll), oldest first, up to the caps.
    After(u64),
    /// The newest entries of the records that start before the byte offset (*Load earlier*; `u64::MAX` is the end of the
    /// file, the panel's first view).
    Before(u64),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Page {
    pub entries: Vec<Value>,
    /// The offset to poll from: the end of the last complete line the answer covers.
    pub next: u64,
    /// The `offset` of the first entry (what the page sends as `before` for *Load earlier*), `None` with no entry.
    pub start: Option<u64>,
    /// `false`: a cap cut the answer, more lies further in the asked direction (after `next`, or before the first entry).
    pub complete: bool,
}

/// Did this app send a *Stop hook feedback* text to the session whose file is read? (T156, FR-155.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sent {
    /// It sent exactly this text to this session.
    Yes,
    /// It has listened without a gap since before the record and did not send it.
    No,
    /// It cannot tell: the record is older than its listening, has no usable time, or a sent text was pushed out.
    Unknown,
}

/// Answers for a feedback text (without its label) and the time of its record (microseconds since the epoch).
pub type AskSent<'a> = &'a dyn Fn(&str, Option<i64>) -> Sent;

/// The answer for a file no running app can know about: a past session, a sub-agent's log.
pub fn nobody_knows(_text: &str, _at: Option<i64>) -> Sent {
    Sent::Unknown
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// A read failed, or a line is over [`live::MAX_LINE_BYTES`].
    Unreadable,
}

/// One change a record makes, with the weight of its entry.
enum Op {
    Skip,
    Entry(Value, usize),
}

fn entry(value: Value) -> Op {
    let weight = weight(&value);
    Op::Entry(value, weight)
}

fn weight(entry: &Value) -> usize {
    entry.to_string().len() + ENTRY_OVERHEAD
}

/// Collects at most [`TEXT_MAX_CHARS`] + 1 characters: enough to know whether a cut removes anything.
#[derive(Default)]
struct Cap {
    text: String,
    chars: usize,
}

impl Cap {
    fn full(&self) -> bool {
        self.chars > TEXT_MAX_CHARS
    }

    fn push_str(&mut self, raw: &str) {
        for c in raw.chars() {
            if self.full() {
                return;
            }
            self.text.push(c);
            self.chars += 1;
        }
    }

    /// The text made visible and cut, and whether the cut removed anything.
    fn shown(&self) -> (String, bool) {
        let (text, complete) = clean_block(&self.text, TEXT_MAX_CHARS);
        (text, !complete)
    }
}

fn shown(raw: &str) -> (String, bool) {
    let mut cap = Cap::default();
    cap.push_str(raw);
    cap.shown()
}

/// A writer that keeps its first `max` bytes and then fails, so a huge value is never serialized whole.
struct Limited {
    buf: Vec<u8>,
    max: usize,
}

impl Write for Limited {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let room = self.max - self.buf.len();
        if room == 0 {
            return Err(io::Error::other("full"));
        }
        let n = data.len().min(room);
        self.buf.extend_from_slice(&data[..n]);
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn text_entry(kind: &str, offset: u64, raw: &str) -> Option<Op> {
    if raw.trim().is_empty() {
        return None;
    }
    let (text, cut) = shown(raw);
    Some(entry(
        json!({"kind": kind, "offset": offset, "text": text, "cut": cut}),
    ))
}

/// The text of a `tool_result`'s `content`: a string, or the `text` blocks of a list (an image is `[image]`), cut as built.
fn result_cap(content: &Value) -> Cap {
    let mut cap = Cap::default();
    match content {
        Value::String(s) => cap.push_str(s),
        Value::Array(blocks) => {
            let mut first = true;
            for block in blocks {
                let part = match block["type"].as_str() {
                    Some("text") => block["text"].as_str(),
                    Some("image") => Some("[image]"),
                    _ => None,
                };
                if let Some(part) = part {
                    if !first {
                        cap.push_str("\n");
                    }
                    first = false;
                    cap.push_str(part);
                }
                if cap.full() {
                    break;
                }
            }
        }
        _ => {}
    }
    cap
}

/// The label the live tail gives a call (DDR-0004), read from the one input field it reads.
fn label_of(name: &str, input: &Value) -> Value {
    let field = match name {
        "Skill" => "skill",
        "Agent" | "Task" => "subagent_type",
        "Bash" => "command",
        _ => "",
    };
    let raw = match input[field].as_str() {
        Some(s) if !field.is_empty() => Raw::Object(vec![(
            field.as_bytes().to_vec(),
            Raw::Str(s.as_bytes().to_vec()),
        )]),
        _ => Raw::Object(Vec::new()),
    };
    call_label(name, &raw).map_or(Value::Null, |l| l.to_json())
}

/// FR-115's rendering of an input, cut as built: the raw `command` of `Bash`, else the pretty JSON of the whole input.
fn input_cap(name: &str, input: &Value) -> Cap {
    let mut cap = Cap::default();
    match (name, input["command"].as_str()) {
        ("Bash", Some(command)) => cap.push_str(command),
        _ => {
            let mut out = Limited {
                buf: Vec::new(),
                max: (TEXT_MAX_CHARS + 1) * 4, // a character is at most 4 bytes: the first N + 1 are whole
            };
            let _ = serde_json::to_writer_pretty(&mut out, input);
            cap.push_str(&String::from_utf8_lossy(&out.buf));
        }
    }
    cap
}

/// A text of the kind `user`, `auto`, `note` or `assistant`. A `user` entry has the id of its record when there is one: a text
/// queued while Claude worked may come again as a record of its own, and the page shows one id once.
fn said(kind: &str, offset: u64, raw: &str, id: &Value) -> Option<Op> {
    if kind == "note" {
        return note(offset, raw, false);
    }
    let said = text_entry(kind, offset, raw)?;
    let id = id
        .as_str()
        .filter(|id| (1..=64).contains(&id.len()))
        .filter(|id| id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
    match (said, id) {
        (Op::Entry(mut e, _), Some(id)) if kind == "user" => {
            e["id"] = json!(id);
            Some(entry(e))
        }
        (said, _) => Some(said),
    }
}

/// A text whose writer is not certain. `hook`: it is the feedback of a Stop hook.
fn note(offset: u64, raw: &str, hook: bool) -> Option<Op> {
    match text_entry("note", offset, raw)? {
        Op::Entry(mut e, _) => {
            e["hook"] = json!(hook);
            Some(entry(e))
        }
        skip => Some(skip),
    }
}

/// The texts of a message: a string, or the `text` blocks of a list.
fn texts(content: &Value) -> impl Iterator<Item = &str> {
    let blocks = content.as_array().map_or(&[][..], Vec::as_slice);
    content.as_str().into_iter().chain(
        blocks
            .iter()
            .filter(|b| b["type"] == "text")
            .filter_map(|b| b["text"].as_str()),
    )
}

/// The text of a message that is nothing but one text.
fn whole(content: &Value) -> Option<&str> {
    match content {
        Value::Array(blocks) if blocks.len() != 1 => None,
        _ => texts(content).next(),
    }
}

/// The attachment of a message that was queued while Claude worked.
fn queued(record: &Value) -> Option<&Value> {
    let attachment = &record["attachment"];
    (record["type"] == "attachment" && attachment["type"] == "queued_command").then_some(attachment)
}

/// `text` after the element `<tag>…</tag>` it starts with, and what is inside (no markup).
fn element<'a>(text: &'a str, tag: &str) -> Option<(&'a str, &'a str)> {
    let (inside, rest) = text
        .strip_prefix(&format!("<{tag}>"))?
        .split_once(&format!("</{tag}>"))?;
    (!inside.contains('<')).then(|| (inside, rest.trim_start()))
}

/// Is the whole text one `<tag>…</tag>`? What is inside.
fn only<'a>(text: &'a str, tag: &str) -> Option<&'a str> {
    let end = format!("</{tag}>");
    text.strip_prefix(&format!("<{tag}>"))?
        .strip_suffix(&end)
        .filter(|inside| !inside.contains(&end))
}

/// A slash command as it was typed, `/loop 10m …`, when the whole text is the tags Claude Code writes for one: the message and
/// the name, in either order, then the arguments, if any.
fn typed_command(text: &str) -> Option<String> {
    let text = text.trim();
    let (name, rest) = match element(text, "command-message") {
        Some((_, rest)) => element(rest, "command-name")?,
        None => {
            let (name, rest) = element(text, "command-name")?;
            (name, element(rest, "command-message")?.1)
        }
    };
    let args = match rest {
        "" => "",
        rest => only(rest, "command-args")?.trim(),
    };
    name.starts_with('/')
        .then(|| format!("{name} {args}").trim_end().to_string())
}

/// Who wrote a `user` record (T156, FR-155), by the record's own markers; the first case that fits wins. `origin` and
/// `promptSource` are not documented by Claude Code: one that is missing or new never gives `auto`.
enum Writer<'a> {
    /// The feedback of a Stop hook, without its label: what the app sent and what another hook said look the same.
    Hook(&'a str),
    /// The owner, as a slash command.
    Command(String),
    /// The kind of the record's texts.
    Kind(&'static str),
    /// Not a message of the conversation (system reminders, skill texts).
    Nobody,
}

fn writer<'a>(record: &Value, content: &'a Value) -> Writer<'a> {
    let meta = record["isMeta"] == true;
    let origin = record["origin"]["kind"].as_str();
    if meta && let Some(rest) = whole(content).and_then(|s| s.strip_prefix(REPLY_LABEL)) {
        return Writer::Hook(rest.strip_prefix('\n').unwrap_or(rest));
    }
    if record["isCompactSummary"] == true || origin == Some("task-notification") {
        return Writer::Kind("auto");
    }
    if meta {
        let program = origin == Some("peer") || record["promptSource"] == "system";
        return if program && texts(content).next().is_some() {
            Writer::Kind("auto")
        } else {
            Writer::Nobody
        };
    }
    if let Some(typed) = whole(content).and_then(typed_command) {
        return Writer::Command(typed);
    }
    let unmarked = record["origin"].is_null();
    let output = |text: &str| {
        let text = text.trim();
        only(text, "local-command-stdout").is_some() || only(text, "bash-stdout").is_some()
    };
    if unmarked && whole(content).is_some_and(output) {
        return Writer::Kind("note");
    }
    if unmarked || origin == Some("human") {
        return Writer::Kind("user");
    }
    Writer::Kind("note")
}

/// The changes one line makes. `offset` is where the line starts.
fn ops(offset: u64, line: &[u8], sidechain: bool, sent: AskSent) -> Vec<Op> {
    let Ok(record) = serde_json::from_slice::<Value>(line) else {
        return vec![Op::Skip];
    };
    let kind = record["type"].as_str();
    if record["isSidechain"] == true && !sidechain {
        return vec![Op::Skip];
    }
    if let Some(queued) = queued(&record) {
        let kind = match queued["origin"]["kind"].as_str() {
            Some("human") => "user",
            Some("task-notification" | "peer") => "auto",
            _ => "note",
        };
        let id = &queued["source_uuid"];
        return texts(&queued["prompt"])
            .filter_map(|text| said(kind, offset, text, id))
            .collect();
    }
    if !matches!(kind, Some("user" | "assistant")) {
        return vec![Op::Skip];
    }
    let content = &record["message"]["content"];
    let user = kind == Some("user");
    let mut text_kind = "assistant";
    if user {
        match writer(&record, content) {
            Writer::Hook(feedback) => {
                let at = record["timestamp"]
                    .as_str()
                    .and_then(|t| epoch_micros_naive_is_utc(t.as_bytes()));
                let said = match sent(feedback, at) {
                    Sent::Yes => text_entry("reply", offset, feedback),
                    Sent::No if feedback.trim().is_empty() => None,
                    Sent::No => texts(content)
                        .next()
                        .and_then(|whole| text_entry("auto", offset, whole)),
                    Sent::Unknown => note(offset, feedback, true),
                };
                return said.into_iter().collect();
            }
            Writer::Command(typed) => {
                return said("user", offset, &typed, &record["uuid"])
                    .into_iter()
                    .collect();
            }
            Writer::Nobody => return vec![Op::Skip],
            Writer::Kind(kind) => text_kind = kind,
        }
    }
    let one;
    let blocks = match content {
        Value::String(s) => {
            one = [json!({"type": "text", "text": s})];
            &one[..]
        }
        Value::Array(blocks) => blocks,
        _ => return vec![Op::Skip],
    };
    let mut out = Vec::new();
    for block in blocks {
        match block["type"].as_str() {
            Some("text") => {
                let text = block["text"].as_str().unwrap_or("");
                out.extend(said(text_kind, offset, text, &record["uuid"]));
            }
            Some("tool_use") if !user => {
                let name = block["name"].as_str().unwrap_or("");
                let input = &block["input"];
                let (shown_input, input_cut) = input_cap(name, input).shown();
                out.push(entry(json!({
                    "kind": "tool", "offset": offset,
                    "id": block["id"].as_str().unwrap_or(""),
                    "name": clean_block(name, NAME_MAX_CHARS).0,
                    "label": label_of(name, input),
                    "input": shown_input, "result": Value::Null, "is_error": false, "cut": input_cut,
                })));
            }
            Some("tool_result") if user => {
                let (text, cut) = result_cap(&block["content"]).shown();
                out.push(entry(json!({
                    "kind": "tool", "offset": offset,
                    "id": block["tool_use_id"].as_str().unwrap_or(""),
                    "name": Value::Null, "label": Value::Null, "input": Value::Null,
                    "result": text, "is_error": block["is_error"] == true, "cut": cut, "orphan": true,
                })));
            }
            _ => {} // thinking, images, anything new: not shown, not an error
        }
    }
    out
}

/// Keeps the ops of one record that fit the caps alone (a record is never split, but one that is over a cap by itself is
/// cut at its end).
fn fit_alone(ops: &mut Vec<Op>) {
    let (mut count, mut bytes) = (0, 0);
    ops.retain(|op| {
        count += 1;
        bytes += match op {
            Op::Skip => SKIP_WEIGHT,
            Op::Entry(_, w) => *w,
        };
        count <= MAX_ENTRIES && bytes <= BUDGET
    });
}

fn is_orphan(entry: &Value) -> bool {
    entry["orphan"] == true
}

fn is_call(entry: &Value) -> bool {
    entry["kind"] == "tool" && !is_orphan(entry)
}

/// Puts the result of the `orphan` entry into the `call`; returns the bytes the call grows by.
fn fill(call: &mut Value, orphan: &Value) -> usize {
    call["result"] = orphan["result"].clone();
    call["is_error"] = orphan["is_error"].clone();
    call["cut"] = Value::Bool(call["cut"] == true || orphan["cut"] == true);
    orphan["result"]
        .as_str()
        .map_or(0, |r| Value::String(r.to_string()).to_string().len())
        .saturating_sub(4)
}

fn skipped(offset: u64, count: u64) -> Value {
    json!({"kind": "skipped", "offset": offset, "count": count})
}

/// Forward reading: entries in file order, calls and results paired, runs of skipped records merged.
#[derive(Default)]
struct Forward {
    entries: Vec<Value>,
    /// The tool entries still waiting for a result: id -> position.
    open: HashMap<String, usize>,
    skipped: Option<(u64, u64)>,
    bytes: usize,
}

impl Forward {
    fn flush(&mut self) {
        if let Some((offset, count)) = self.skipped.take() {
            self.entries.push(skipped(offset, count));
            self.bytes += SKIP_WEIGHT;
        }
    }

    fn apply(&mut self, offset: u64, op: Op) {
        match op {
            Op::Skip => match &mut self.skipped {
                Some((_, count)) => *count += 1,
                None => self.skipped = Some((offset, 1)),
            },
            Op::Entry(mut entry, w) => {
                let id = entry["id"].as_str().filter(|id| !id.is_empty());
                if is_orphan(&entry)
                    && let Some(i) = id.and_then(|id| self.open.remove(id))
                {
                    self.bytes += fill(&mut self.entries[i], &entry);
                    return; // paired: no entry of its own, a run of skipped records goes on
                }
                self.flush();
                if let (true, Some(id)) = (is_call(&entry), id) {
                    self.open.insert(id.to_string(), self.entries.len());
                }
                self.bytes += w;
                self.entries.push(std::mem::take(&mut entry));
            }
        }
    }
}

/// `After`: reads forward from `start` until the end or a cap (the record that would pass a cap starts the next page).
fn read_after<R: BufRead + Seek>(
    reader: &mut R,
    start: u64,
    sidechain: bool,
    sent: AskSent,
) -> Result<Page, Error> {
    reader
        .seek(SeekFrom::Start(start))
        .map_err(|_| Error::Unreadable)?;
    let mut f = Forward::default();
    let (mut at, mut complete) = (start, true);
    loop {
        let line = match next_line(reader).map_err(|_| Error::Unreadable)? {
            Next::Line(line) => line,
            Next::Skipped(_) => return Err(Error::Unreadable),
            Next::End => break,
        };
        let mut todo = ops(at, &line, sidechain, sent);
        fit_alone(&mut todo);
        let pending = usize::from(f.skipped.is_some());
        let held = f.entries.len() + pending;
        let new_run = usize::from(pending == 0 && todo.iter().any(|op| matches!(op, Op::Skip)));
        let more = todo.iter().filter(|op| matches!(op, Op::Entry(..))).count();
        let added: usize = todo
            .iter()
            .map(|op| match op {
                Op::Skip => 0,
                Op::Entry(_, w) => *w,
            })
            .sum::<usize>()
            + new_run * SKIP_WEIGHT;
        let bytes = f.bytes + pending * SKIP_WEIGHT;
        if held > 0 && (held + more + new_run > MAX_ENTRIES || bytes + added > BUDGET) {
            complete = false;
            break; // this record starts the next page
        }
        for op in todo {
            f.apply(at, op);
        }
        at += line.len() as u64;
    }
    f.flush();
    let start = f.entries.first().and_then(|e| e["offset"].as_u64());
    Ok(Page {
        entries: f.entries,
        next: at,
        start,
        complete,
    })
}

/// The start offsets of the complete lines that start below `to` (a byte scan, no JSON), and the end of the last of them.
/// A complete line over the bound fails like [`next_line`] would.
fn line_starts<R: BufRead + Seek>(reader: &mut R, to: u64) -> Result<(Vec<u64>, u64), Error> {
    reader
        .seek(SeekFrom::Start(0))
        .map_err(|_| Error::Unreadable)?;
    let (mut starts, mut line_start, mut base) = (Vec::new(), 0u64, 0u64);
    if to == 0 {
        return Ok((starts, 0));
    }
    loop {
        let chunk = reader.fill_buf().map_err(|_| Error::Unreadable)?;
        if chunk.is_empty() {
            return Ok((starts, line_start));
        }
        let n = chunk.len();
        let mut from = 0;
        while let Some(i) = chunk[from..].iter().position(|&b| b == b'\n') {
            let next = base + (from + i) as u64 + 1;
            if next - line_start > live::MAX_LINE_BYTES as u64 + 1 {
                return Err(Error::Unreadable);
            }
            starts.push(line_start);
            line_start = next;
            from += i + 1;
            if line_start >= to {
                return Ok((starts, line_start));
            }
        }
        base += n as u64;
        reader.consume(n);
    }
}

/// Newest-first reading: items from the newest record back; a result seen before its call waits as an `orphan` entry and is
/// folded into the call when the call comes.
#[derive(Default)]
struct Reverse {
    /// Newest first; a record's own entries are in reverse too.
    items: Vec<Item>,
    live: usize,
    bytes: usize,
    /// Orphan results waiting for their call: id -> position in `items`.
    waiting: HashMap<String, usize>,
}

enum Item {
    Entry(Value),
    Skip(u64, u64),
    /// An orphan that found its call.
    Gone,
}

impl Reverse {
    fn last_is_skip(&self) -> bool {
        matches!(
            self.items.iter().rev().find(|i| !matches!(i, Item::Gone)),
            Some(Item::Skip(..))
        )
    }

    /// Would the record's ops pass a cap? (Always false for the first record.)
    fn full(&self, ops: &[Op]) -> bool {
        if self.items.is_empty() {
            return false;
        }
        let new_run =
            usize::from(ops.iter().any(|op| matches!(op, Op::Skip)) && !self.last_is_skip());
        let more = ops.iter().filter(|op| matches!(op, Op::Entry(..))).count();
        let added: usize = ops
            .iter()
            .map(|op| match op {
                Op::Skip => 0,
                Op::Entry(_, w) => *w,
            })
            .sum::<usize>()
            + new_run * SKIP_WEIGHT;
        self.live + more + new_run > MAX_ENTRIES || self.bytes + added > BUDGET
    }

    fn add(&mut self, offset: u64, ops: Vec<Op>) {
        for op in ops.into_iter().rev() {
            match op {
                Op::Skip => {
                    if self.last_is_skip() {
                        if let Some(Item::Skip(o, c)) = self
                            .items
                            .iter_mut()
                            .rev()
                            .find(|i| !matches!(i, Item::Gone))
                        {
                            (*o, *c) = (offset, *c + 1);
                        }
                    } else {
                        self.items.push(Item::Skip(offset, 1));
                        self.live += 1;
                        self.bytes += SKIP_WEIGHT;
                    }
                }
                Op::Entry(mut entry, mut w) => {
                    let id = entry["id"]
                        .as_str()
                        .filter(|id| !id.is_empty())
                        .map(str::to_string);
                    if is_call(&entry)
                        && let Some(at) = id.as_ref().and_then(|id| self.waiting.remove(id))
                        && let Item::Entry(orphan) =
                            std::mem::replace(&mut self.items[at], Item::Gone)
                    {
                        self.live -= 1;
                        self.bytes -= weight(&orphan);
                        w += fill(&mut entry, &orphan);
                    } else if let (true, Some(id)) = (is_orphan(&entry), id) {
                        self.waiting.insert(id, self.items.len());
                    }
                    self.items.push(Item::Entry(entry));
                    self.live += 1;
                    self.bytes += w;
                }
            }
        }
    }

    /// The entries in file order, adjacent runs of skipped records merged (a paired orphan between two runs is gone).
    fn finish(self) -> Vec<Value> {
        let mut out = Vec::with_capacity(self.live);
        let mut run: Option<(u64, u64)> = None;
        for item in self.items.into_iter().rev() {
            match item {
                Item::Gone => {}
                Item::Skip(o, c) => run = Some(run.map_or((o, c), |(o0, c0)| (o0, c0 + c))),
                Item::Entry(e) => {
                    if let Some((o, c)) = run.take() {
                        out.push(skipped(o, c));
                    }
                    out.push(e);
                }
            }
        }
        if let Some((o, c)) = run {
            out.push(skipped(o, c));
        }
        out
    }
}

/// `Before` and the first view: a byte scan for the line starts below `to`, then a newest-first parse until a cap.
fn read_before<R: BufRead + Seek>(
    reader: &mut R,
    to: u64,
    sidechain: bool,
    sent: AskSent,
) -> Result<Page, Error> {
    let (starts, next) = line_starts(reader, to)?;
    let mut rev = Reverse::default();
    let mut complete = true;
    for &at in starts.iter().rev() {
        reader
            .seek(SeekFrom::Start(at))
            .map_err(|_| Error::Unreadable)?;
        let Next::Line(line) = next_line(reader).map_err(|_| Error::Unreadable)? else {
            return Err(Error::Unreadable); // the file shrank or changed under the read
        };
        let mut todo = ops(at, &line, sidechain, sent);
        fit_alone(&mut todo);
        if rev.full(&todo) {
            complete = false;
            break; // this record and the older ones stay for *Load earlier*
        }
        rev.add(at, todo);
    }
    let entries = rev.finish();
    let start = entries.first().and_then(|e| e["offset"].as_u64());
    Ok(Page {
        entries,
        next,
        start,
        complete,
    })
}

/// Answers `window` from `reader`, a transcript positioned anywhere (it is rewound). A line over the bound or a failed read
/// is [`Error::Unreadable`]; a last line without its newline is not complete and is left for the next poll. An `After`
/// that starts inside a line reads that line's tail as one skipped record. `sidechain`: keep the `isSidechain` records (a
/// sub-agent's own file, FR-129); the main file passes `false` and still drops them. `sent`: who knows what the app sent
/// (FR-155).
pub fn parse<R: BufRead + Seek>(
    reader: &mut R,
    window: Window,
    sidechain: bool,
    sent: AskSent,
) -> Result<Page, Error> {
    let len = reader
        .seek(SeekFrom::End(0))
        .map_err(|_| Error::Unreadable)?;
    match window {
        Window::After(n) if n <= len => read_after(reader, n, sidechain, sent),
        // the file is not the one the page followed: its first view again
        Window::After(_) => read_before(reader, u64::MAX, sidechain, sent),
        Window::Before(to) => read_before(reader, to, sidechain, sent),
    }
}

/// Opens the file with the live tail's rules (no symlink at the end, no blocking, a regular file judged on the open
/// handle) and answers `window`. A file that is gone, unreadable, not regular or has an oversized line is
/// [`Error::Unreadable`]. The file is read anew by every call: nothing is kept between calls. `sidechain` and `sent` as in [`parse`].
pub fn read(path: &Path, window: Window, sidechain: bool, sent: AskSent) -> Result<Page, Error> {
    let (file, _) = live::open_regular(path).ok_or(Error::Unreadable)?;
    parse(&mut BufReader::new(file), window, sidechain, sent)
}

/// The ends of a transcript [`last_folder`] reads, each only when the one before it named no folder.
const FOLDER_PROBE_BYTES: [u64; 3] = [1024 * 1024, 4 * 1024 * 1024, 16 * 1024 * 1024];

/// FR-139: the newest working folder (`cwd`, absolute) a main-thread record of the transcript names, read from its end
/// (16 MB at most). `None` for a file that cannot be read or names none there: an older folder from further back is
/// never answered. Nothing else of a record is taken.
pub fn last_folder(path: &Path) -> Option<String> {
    let (mut file, meta) = live::open_regular(path)?;
    for span in FOLDER_PROBE_BYTES {
        let start = meta.len().saturating_sub(span);
        file.seek(SeekFrom::Start(start)).ok()?;
        let mut data = Vec::new();
        Read::by_ref(&mut file)
            .take(span)
            .read_to_end(&mut data)
            .ok()?;
        let found = data.split(|&b| b == b'\n').rev().find_map(|line| {
            let record: Value = serde_json::from_slice(line).ok()?;
            if record["isSidechain"] == true {
                return None;
            }
            let folder = record["cwd"].as_str()?;
            folder.starts_with('/').then(|| folder.to_owned())
        });
        if found.is_some() || start == 0 {
            return found;
        }
    }
    None
}

/// FR-129: the most sub-agent streams one listing names, newest first.
pub const AGENTS_MAX: usize = 200;
/// A sub-agent's meta file is read only up to this size (the listing is the one place `*.meta.json` is read here).
const AGENT_META_MAX_BYTES: u64 = 64 * 1024;

/// FR-129: an agent id as the route and the listing accept it, `^[A-Za-z0-9]{1,64}$`.
pub fn valid_agent_id(id: &str) -> bool {
    (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// `^[A-Za-z0-9_]{1,128}$`: the id of the `Agent` call that started a stream (`toolUseId` of its meta).
fn valid_call_id(id: &[u8]) -> bool {
    (1..=128).contains(&id.len()) && id.iter().all(|&b| b.is_ascii_alphanumeric() || b == b'_')
}

/// What the meta file of one stream gives: `agentType` (FR-081 pattern, else "sub-agent"), `toolUseId`, `spawnDepth`,
/// `finished`. **No other field is taken** (`description` is never read, FR-082); a missing, oversized, hostile or
/// invalid meta gives the defaults.
pub(crate) fn agent_meta(stream: &Path) -> (String, Option<String>, Option<i64>, bool) {
    let none = (live::SUB_AGENT.to_owned(), None, None, false);
    let (Some(stem), Some(dir)) = (stream.file_stem(), stream.parent()) else {
        return none;
    };
    let mut name = stem.to_os_string();
    name.push(".meta.json");
    let Some((file, info)) = live::open_regular(&dir.join(name)) else {
        return none;
    };
    if info.len() > AGENT_META_MAX_BYTES {
        return none;
    }
    let mut raw = Vec::new();
    if file
        .take(AGENT_META_MAX_BYTES + 1)
        .read_to_end(&mut raw)
        .is_err()
        || raw.len() as u64 > AGENT_META_MAX_BYTES
    {
        return none;
    }
    let Some(data) = crate::ingest::json::loads(&raw).filter(Raw::is_dict) else {
        return none;
    };
    let call = data
        .get("toolUseId")
        .as_str()
        .filter(|s| valid_call_id(s))
        .map(|s| String::from_utf8_lossy(s).into_owned());
    let depth = match data.get("spawnDepth") {
        Raw::Int(n) => Some(*n),
        _ => None,
    };
    let kind = live::safe(data.get("agentType")).unwrap_or_else(|| live::SUB_AGENT.to_owned());
    (kind, call, depth, data.get("finished").is_true())
}

/// The listing of one session's `subagents` folder.
#[derive(Debug, PartialEq)]
pub struct Agents {
    /// The newest [`AGENTS_MAX`] streams, each `{id, type, parent_call, depth, finished, size, modified}`.
    pub agents: Vec<Value>,
    /// How many streams the folder holds.
    pub total: usize,
}

/// FR-129: the `agent-<id>.jsonl` regular files of `dir` (one level, a symlink or any other name is not listed), newest
/// first by modification time. A folder that is gone or unreadable lists nothing.
pub fn list_agents(dir: &Path) -> Agents {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Agents {
            agents: Vec::new(),
            total: 0,
        };
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(id) = name
            .to_str()
            .and_then(|n| n.strip_prefix("agent-")?.strip_suffix(".jsonl"))
            .filter(|id| valid_agent_id(id))
        else {
            continue;
        };
        let Ok(meta) = entry.metadata() else { continue };
        if meta.file_type().is_symlink() || !meta.is_file() {
            continue;
        }
        let modified = meta.modified().ok();
        found.push((modified, id.to_owned(), meta.len(), entry.path()));
    }
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let total = found.len();
    let agents = found
        .into_iter()
        .take(AGENTS_MAX)
        .map(|(modified, id, size, path)| {
            let (kind, call, depth, finished) = agent_meta(&path);
            json!({"id": id, "type": kind, "parent_call": call, "depth": depth, "finished": finished,
                   "size": size, "modified": modified.and_then(crate::kit::file_time).map(|t| t.1)})
        })
        .collect();
    Agents { agents, total }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn page(text: &str, window: Window) -> Page {
        parse(
            &mut Cursor::new(text.as_bytes().to_vec()),
            window,
            false,
            &nobody_knows,
        )
        .unwrap()
    }

    fn types(p: &Page) -> Vec<String> {
        p.entries
            .iter()
            .map(|e| e["kind"].as_str().unwrap().to_string())
            .collect()
    }

    fn user(text: &str) -> String {
        format!(
            "{}\n",
            json!({"type":"user","message":{"role":"user","content":text}})
        )
    }

    fn assistant_text(text: &str) -> String {
        format!(
            "{}\n",
            json!({"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":text}]}})
        )
    }

    fn call(id: &str, name: &str, input: Value) -> String {
        format!(
            "{}\n",
            json!({"type":"assistant","message":{"content":[{"type":"tool_use","id":id,"name":name,"input":input}]}})
        )
    }

    fn result(id: &str, content: Value, is_error: bool) -> String {
        format!(
            "{}\n",
            json!({"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":id,"content":content,"is_error":is_error}]}})
        )
    }

    #[test]
    fn a_result_is_matched_to_its_call_by_id_even_from_a_later_record() {
        let text = [
            call("a", "Read", json!({"file_path": "/x"})),
            call("b", "Bash", json!({"command": "cd /w && cargo test"})),
            assistant_text("between"),
            result("b", json!("ok"), false),
            result(
                "a",
                json!([{"type":"text","text":"one"},{"type":"image"}]),
                true,
            ),
        ]
        .concat();
        let p = page(&text, Window::Before(u64::MAX));
        assert_eq!(types(&p), ["tool", "tool", "assistant"]);
        let [a, b, _] = &p.entries[..] else { panic!() };
        assert_eq!(
            (
                a["name"].clone(),
                a["result"].clone(),
                a["is_error"].clone()
            ),
            (json!("Read"), json!("one\n[image]"), json!(true))
        );
        assert_eq!(
            (b["input"].clone(), b["label"].clone(), b["result"].clone()),
            (json!("cd /w && cargo test"), json!("cargo"), json!("ok"))
        );
        assert!(p.complete);
    }

    #[test]
    fn user_reply_assistant_thinking_and_the_other_records() {
        let text = [
            user("typed"),
            format!("{}\n", json!({"type":"user","message":{"content":[{"type":"text","text":"blocks"}]}})),
            format!("{}\n", json!({"type":"user","isMeta":true,"message":{"content":"Stop hook feedback:\nfrom the app"}})),
            format!("{}\n", json!({"type":"user","isMeta":true,"message":{"content":"other meta"}})),
            format!("{}\n", json!({"type":"assistant","message":{"content":[{"type":"thinking","thinking":"secret thoughts"},{"type":"text","text":"said"}]}})),
            "{\"type\":\"summary\"}\n".into(),
            "{\"type\":\"never-seen\",\"x\":1}\n".into(),
            "not json\n".into(),
            format!("{}\n", json!({"type":"assistant","isSidechain":true,"message":{"content":[{"type":"text","text":"sub"}]}})),
            assistant_text("last"),
        ]
        .concat();
        let p = page(&text, Window::Before(u64::MAX));
        assert_eq!(
            types(&p),
            [
                "user",
                "user",
                "note",
                "skipped",
                "assistant",
                "skipped",
                "assistant"
            ]
        );
        assert_eq!(p.entries[2]["text"], "from the app");
        assert_eq!(
            (p.entries[3]["count"].clone(), p.entries[5]["count"].clone()),
            (json!(1), json!(4))
        );
        assert!(!text_of(&p).contains("secret thoughts") && !text_of(&p).contains("sub"));
    }

    fn text_of(p: &Page) -> String {
        serde_json::to_string(&p.entries).unwrap()
    }

    #[test]
    fn a_text_is_cut_at_16000_characters_and_hidden_characters_are_escaped() {
        let p = page(&user(&"a".repeat(16_000)), Window::Before(u64::MAX));
        assert_eq!(p.entries[0]["cut"], false);
        let long = format!("{}\u{202e}\r", "é".repeat(16_001));
        let p = page(&user(&long), Window::Before(u64::MAX));
        assert_eq!(
            (
                p.entries[0]["cut"].clone(),
                p.entries[0]["text"].as_str().unwrap().chars().count()
            ),
            (json!(true), 16_000)
        );
        let p = page(&user("a\u{202e}b\u{7}\tc\nd"), Window::Before(u64::MAX));
        assert_eq!(p.entries[0]["text"], "a\\u{202e}b\\u{7}\tc\nd");
        let p = page(
            &call("x", "Edit", json!({"p": "\u{200b}"})),
            Window::Before(u64::MAX),
        );
        assert!(
            p.entries[0]["input"]
                .as_str()
                .unwrap()
                .contains("\\u{200b}")
        );
    }

    #[test]
    fn after_returns_the_records_from_the_offset_and_a_partial_last_line_waits() {
        let (one, two) = (user("one"), user("two"));
        let text = format!("{one}{two}{{\"type\":\"user\"");
        let p = page(&text, Window::After(0));
        assert_eq!(
            (types(&p), p.next, p.complete),
            (
                vec!["user".into(), "user".into()],
                (one.len() + two.len()) as u64,
                true
            )
        );
        let p = page(&text, Window::After(one.len() as u64));
        assert_eq!(
            (
                p.entries.len(),
                p.entries[0]["text"].clone(),
                p.entries[0]["offset"].clone()
            ),
            (1, json!("two"), json!(one.len()))
        );
        let p = page(&text, Window::After((one.len() + two.len()) as u64));
        assert_eq!(
            (p.entries.len(), p.next),
            (0, (one.len() + two.len()) as u64)
        );
        // an offset past the end is a file that is not the one followed: the first view again
        assert_eq!(page(&text, Window::After(9_999)).entries.len(), 2);
    }

    #[test]
    fn a_result_after_the_offset_of_its_call_comes_as_an_orphan_with_the_same_id() {
        let first = call("t1", "Read", json!({}));
        let text = format!("{first}{}", result("t1", json!("late"), false));
        let p = page(&text, Window::After(first.len() as u64));
        let e = &p.entries[0];
        assert_eq!(
            (
                e["id"].clone(),
                e["orphan"].clone(),
                e["name"].clone(),
                e["result"].clone()
            ),
            (json!("t1"), json!(true), Value::Null, json!("late"))
        );
    }

    #[test]
    fn a_page_holds_at_most_500_entries_and_before_pages_back_without_splitting_a_record() {
        let text: String = (0..1200).map(|i| user(&format!("m{i}"))).collect();
        let p = page(&text, Window::After(0));
        assert_eq!((p.entries.len(), p.complete), (500, false));
        let again = page(&text, Window::After(p.next));
        assert_eq!(again.entries[0]["text"], "m500");
        let tail = page(&text, Window::Before(u64::MAX));
        assert_eq!((tail.entries.len(), tail.complete), (500, false));
        assert_eq!(tail.entries[0]["text"], "m700");
        let earlier = page(
            &text,
            Window::Before(tail.entries[0]["offset"].as_u64().unwrap()),
        );
        assert_eq!(
            (
                earlier.entries.len(),
                earlier.entries[0]["text"].clone(),
                earlier.entries[499]["text"].clone()
            ),
            (500, json!("m200"), json!("m699"))
        );
        let first = page(
            &text,
            Window::Before(earlier.entries[0]["offset"].as_u64().unwrap()),
        );
        assert_eq!((first.entries.len(), first.complete), (200, true));
    }

    #[test]
    fn a_page_holds_at_most_2_mb_of_text() {
        let big = "x".repeat(15_000);
        let text: String = (0..300).map(|_| user(&big)).collect();
        let p = page(&text, Window::After(0));
        assert!(p.entries.len() < 300 && !p.complete);
        assert!(p.entries.iter().map(weight).sum::<usize>() <= MAX_BYTES);
        let tail = page(&text, Window::Before(u64::MAX));
        assert!(tail.entries.iter().map(weight).sum::<usize>() <= MAX_BYTES && !tail.complete);
        assert_eq!(tail.entries.last().unwrap()["offset"], p_last_offset(&text));
    }

    fn p_last_offset(text: &str) -> Value {
        json!(text.len() - user(&"x".repeat(15_000)).len())
    }

    #[test]
    fn a_line_over_the_bound_is_unreadable() {
        let mut huge = Cursor::new(vec![b'x'; live::MAX_LINE_BYTES + 10]);
        huge.get_mut().push(b'\n');
        assert_eq!(
            parse(&mut huge, Window::After(0), false, &nobody_knows),
            Err(Error::Unreadable)
        );
    }

    fn body(p: &Page) -> usize {
        json!({"entries": p.entries, "next": p.next, "start": p.start, "complete": p.complete})
            .to_string()
            .len()
    }

    #[test]
    fn a_skipped_run_counts_as_an_entry_so_after_never_passes_500() {
        // 499 records, 3 other records (one skipped entry), then 5 more: the run takes the 500th place
        let text: String = (0..499).map(|i| user(&format!("m{i}"))).collect::<String>()
            + "{\"type\":\"summary\"}\n{\"type\":\"x\"}\nnot json\n"
            + &(0..5).map(|i| user(&format!("t{i}"))).collect::<String>();
        let p = page(&text, Window::After(0));
        assert_eq!((p.entries.len(), p.complete), (500, false));
        assert_eq!(
            (
                types(&p).last().unwrap().as_str(),
                p.entries[499]["count"].clone()
            ),
            ("skipped", json!(3))
        );
        let rest = page(&text, Window::After(p.next));
        assert_eq!(
            (
                rest.entries.len(),
                rest.entries[0]["text"].clone(),
                rest.complete
            ),
            (5, json!("t0"), true)
        );
    }

    #[test]
    fn a_result_far_after_its_call_is_an_orphan_when_the_window_starts_after_the_call() {
        let text = [call("t0", "Read", json!({}))].concat()
            + &(0..598).map(|i| user(&format!("m{i}"))).collect::<String>()
            + &result("t0", json!("late"), false);
        let p = page(&text, Window::Before(u64::MAX));
        assert_eq!((p.entries.len(), p.complete), (500, false));
        let last = p.entries.last().unwrap();
        assert_eq!(
            (
                last["id"].clone(),
                last["orphan"].clone(),
                last["result"].clone()
            ),
            (json!("t0"), json!(true), json!("late"))
        );
        assert!(
            p.entries
                .iter()
                .all(|e| e["id"] != "t0" || e["orphan"] == true),
            "the call is outside the window"
        );
        // the earlier page holds the call, without the result: the page merges the two by id
        let earlier = page(&text, Window::Before(p.start.unwrap()));
        assert_eq!(earlier.entries[0]["id"], "t0");
        assert_eq!(earlier.entries[0]["result"], Value::Null);
        assert!(earlier.complete);
    }

    #[test]
    fn a_window_inside_a_line_gives_one_skipped_entry_not_an_error() {
        let p = page(&user("one"), Window::After(1));
        assert_eq!(types(&p), ["skipped"]);
        assert_eq!(p.entries[0]["count"], 1);
        let two = user("one") + &user("two");
        let p = page(&two, Window::After(1));
        assert_eq!(
            (types(&p), p.entries[1]["text"].clone()),
            (vec!["skipped".to_string(), "user".into()], json!("two"))
        );
    }

    #[test]
    fn start_is_the_offset_of_the_first_entry_or_null() {
        let (one, two) = (user("one"), user("two"));
        let text = format!("{one}{two}");
        let p = page(&text, Window::Before(u64::MAX));
        assert_eq!(p.start, Some(0));
        let p = page(&text, Window::After(one.len() as u64));
        assert_eq!(p.start, Some(one.len() as u64));
        let p = page(&text, Window::Before(0));
        assert_eq!(
            (p.entries.len(), p.start, p.complete, p.next),
            (0, None, true, 0)
        );
        assert_eq!(page("", Window::After(0)).start, None);
    }

    #[test]
    fn the_answer_body_stays_within_2_mb_in_both_directions() {
        // quotes double when serialized: the weight is the serialized length, not the text length
        let big = "\"".repeat(15_000);
        let text: String = (0..300).map(|_| user(&big)).collect();
        for window in [Window::After(0), Window::Before(u64::MAX)] {
            let p = page(&text, window);
            assert!(!p.complete && p.entries.len() > 10, "{window:?}");
            assert!(body(&p) <= MAX_BYTES, "{window:?}: {} bytes", body(&p));
        }
        // a record of many blocks alone is cut at its end, not split in the middle of a block and not over the cap
        let blocks: Vec<Value> = (0..200)
            .map(|_| json!({"type":"text","text":big}))
            .collect();
        let one = format!(
            "{}\n",
            json!({"type":"assistant","message":{"content":blocks}})
        );
        let p = page(&one, Window::Before(u64::MAX));
        assert!(body(&p) <= MAX_BYTES && !p.entries.is_empty());
    }

    #[test]
    fn a_huge_input_and_a_huge_result_are_cut_while_they_are_built() {
        let huge = "é".repeat(5_000_000);
        let text = call("a", "Write", json!({"content": huge}))
            + &call("b", "Bash", json!({"command": huge}))
            + &result(
                "a",
                json!([{"type":"text","text":huge},{"type":"text","text":huge}]),
                false,
            );
        let p = page(&text, Window::Before(u64::MAX));
        let (a, b) = (&p.entries[0], &p.entries[1]);
        for e in [a, b] {
            assert_eq!(e["cut"], true);
        }
        assert!(a["input"].as_str().unwrap().chars().count() <= TEXT_MAX_CHARS);
        assert_eq!(b["input"].as_str().unwrap().chars().count(), TEXT_MAX_CHARS);
        assert_eq!(
            a["result"].as_str().unwrap().chars().count(),
            TEXT_MAX_CHARS
        );
        assert!(body(&p) < 100_000);
        assert_eq!(page(&text, Window::After(0)), p);
    }

    #[test]
    fn the_first_view_of_a_long_file_equals_the_tail_of_a_forward_read() {
        let text: String = (0..3000)
            .map(|i| match i % 7 {
                0 => call(&format!("c{i}"), "Read", json!({"i": i})),
                1 => result(&format!("c{}", i - 1), json!(format!("r{i}")), false),
                2 => "{\"type\":\"system\"}\n".to_string(),
                3 => "{\"type\":\"system\"}\n".to_string(),
                _ => user(&format!("m{i}")),
            })
            .collect();
        let first = page(&text, Window::Before(u64::MAX));
        assert!(!first.complete && first.entries.len() <= MAX_ENTRIES);
        // the same records read forward from the first entry's record give the same entries
        let forward = page(&text, Window::After(first.start.unwrap()));
        assert_eq!(
            forward.entries[..first.entries.len().min(forward.entries.len())],
            first.entries[..first.entries.len().min(forward.entries.len())]
        );
    }

    // ---- T156 (FR-155): who wrote a record ----

    /// A `user` record with `extra` beside its message.
    fn rec(content: Value, extra: Value) -> String {
        let mut record = json!({"type": "user", "timestamp": "2026-12-04T10:00:00.000Z",
                                "message": {"role": "user", "content": content}});
        for (key, value) in extra.as_object().unwrap() {
            record[key] = value.clone();
        }
        format!("{record}\n")
    }

    fn queued(origin: Value, prompt: Value) -> String {
        let attachment = json!({"type": "queued_command", "prompt": prompt, "source_uuid": "u-1", "origin": origin});
        format!(
            "{}\n",
            json!({"type": "attachment", "uuid": "a-1", "attachment": attachment})
        )
    }

    /// The kinds and texts of a file, read from both directions.
    fn told(text: &str, sent: AskSent) -> Vec<(String, String)> {
        let read = |window| {
            parse(
                &mut Cursor::new(text.as_bytes().to_vec()),
                window,
                false,
                sent,
            )
            .unwrap()
        };
        let p = read(Window::Before(u64::MAX));
        assert_eq!(p, read(Window::After(0)));
        p.entries
            .iter()
            .map(|e| {
                (
                    e["kind"].as_str().unwrap().to_string(),
                    e["text"].as_str().unwrap_or("").to_string(),
                )
            })
            .collect()
    }

    fn one(line: &str) -> (String, String) {
        let mut all = told(line, &nobody_knows);
        assert_eq!(all.len(), 1, "{line}");
        all.remove(0)
    }

    const REPORT: &str = "<task-notification>\n<status>done</status>\n</task-notification>";

    #[test]
    fn each_row_of_the_table_gives_its_kind() {
        let o = |kind: &str| json!({"origin": {"kind": kind}});
        let meta = |mut extra: Value| {
            extra["isMeta"] = json!(true);
            extra
        };
        let rows: Vec<(&str, String, &str, &str)> = vec![
            ("summary", rec(json!("long"), json!({"isCompactSummary": true})), "auto", "long"),
            ("report", rec(json!(REPORT), o("task-notification")), "auto", REPORT),
            ("peer", rec(json!("hi"), meta(o("peer"))), "auto", "hi"),
            ("peer blocks", rec(json!([{"type":"text","text":"hi"}]), meta(o("peer"))), "auto", "hi"),
            ("loop tick", rec(json!("tick"), meta(json!({"promptSource": "system"}))), "auto", "tick"),
            ("reminder", rec(json!("r"), meta(json!({}))), "skipped", ""),
            ("skill text", rec(json!([{"type":"text","text":"s"}]), meta(json!({"promptSource": "typed"}))), "skipped", ""),
            ("peer without text", rec(json!([{"type":"image"}]), meta(o("peer"))), "skipped", ""),
            ("queued human", queued(json!({"kind": "human"}), json!("typed")), "user", "typed"),
            ("queued human blocks", queued(json!({"kind": "human"}), json!([{"type":"text","text":"typed"},{"type":"image"}])), "user", "typed"),
            ("queued report", queued(json!({"kind": "task-notification"}), json!(REPORT)), "auto", REPORT),
            ("queued peer", queued(json!({"kind": "peer"}), json!("p")), "auto", "p"),
            ("queued new", queued(json!({"kind": "unclassified"}), json!("q")), "note", "q"),
            ("queued without origin", queued(Value::Null, json!("q")), "note", "q"),
            ("other attachment", "{\"type\":\"attachment\",\"attachment\":{\"type\":\"hook_success\",\"prompt\":\"x\"}}\n".into(), "skipped", ""),
            ("stdout", rec(json!("<local-command-stdout>ok</local-command-stdout>"), json!({})), "note", "<local-command-stdout>ok</local-command-stdout>"),
            ("bash stdout", rec(json!("<bash-stdout>ok</bash-stdout>"), json!({})), "note", "<bash-stdout>ok</bash-stdout>"),
            ("human", rec(json!("typed"), o("human")), "user", "typed"),
            ("older claude", rec(json!("typed"), json!({})), "user", "typed"),
            ("null origin", rec(json!("typed"), json!({"origin": null})), "user", "typed"),
            ("new origin", rec(json!("x"), o("something-new")), "note", "x"),
            ("origin without a kind", rec(json!("x"), json!({"origin": {}})), "note", "x"),
        ];
        for (name, line, kind, text) in rows {
            assert_eq!(one(&line), (kind.to_string(), text.to_string()), "{name}");
        }
    }

    #[test]
    fn a_missing_or_unknown_marker_is_never_folded_whatever_the_text_says() {
        assert_eq!(
            one(&rec(json!(REPORT), json!({"origin": {"kind": "human"}}))).0,
            "user"
        );
        assert_eq!(one(&rec(json!(REPORT), json!({}))).0, "user");
        assert_eq!(
            one(&rec(
                json!(REPORT),
                json!({"origin": {"kind": "something-new"}})
            ))
            .0,
            "note"
        );
        // a text that only starts or ends like a command's output stays the owner's
        for text in [
            "<bash-stdout>a</bash-stdout> why?",
            "see <bash-stdout>a</bash-stdout>",
            "<bash-stdout>a</bash-stdout> and <bash-stdout>b</bash-stdout>",
            "<bash-stdout>a</local-command-stdout>",
        ] {
            assert_eq!(
                one(&rec(json!(text), json!({}))),
                ("user".into(), text.into())
            );
        }
    }

    #[test]
    fn a_slash_command_shows_as_typed_only_when_the_whole_text_is_its_tags() {
        let m = "<command-message>loop</command-message>";
        let n = "<command-name>/loop</command-name>";
        let a = "<command-args>10m look <b>at</b> it</command-args>";
        for text in [
            format!("{m}\n{n}\n{a}"),
            format!("{n}\n            {m}\n            {a}"),
        ] {
            assert_eq!(
                one(&rec(json!(text), json!({}))),
                ("user".into(), "/loop 10m look <b>at</b> it".into())
            );
            assert_eq!(
                one(&rec(
                    json!([{"type":"text","text":text}]),
                    json!({"origin": {"kind": "human"}})
                ))
                .1,
                "/loop 10m look <b>at</b> it"
            );
        }
        for text in [
            format!("{n}{m}<command-args></command-args>"),
            format!("{m}\n{n}"),
        ] {
            assert_eq!(one(&rec(json!(text), json!({}))).1, "/loop");
        }
        for text in [
            format!("{m}\n{n}\n{a} and more"),
            format!("why {m}\n{n}\n{a}"),
            format!("{n}\n{a}"),
            format!("{m}\n{a}\n{n}"),
            format!("{m}\nx\n{n}\n{a}"),
            n.to_string(),
        ] {
            assert_eq!(
                one(&rec(json!(text), json!({}))),
                ("user".into(), text.clone())
            );
        }
    }

    #[test]
    fn a_hook_feedback_is_a_reply_an_update_or_a_note_by_what_the_app_knows() {
        let line = rec(json!("Stop hook feedback:\ngo on"), json!({"isMeta": true}));
        let at = Some(1_796_378_400_000_000);
        let say = |sent: Sent| {
            told(&line, &move |text: &str, time: Option<i64>| {
                assert_eq!((text, time), ("go on", at));
                sent
            })
        };
        assert_eq!(say(Sent::Yes), [("reply".to_string(), "go on".to_string())]);
        assert_eq!(
            say(Sent::No),
            [("auto".to_string(), "Stop hook feedback:\ngo on".to_string())]
        );
        assert_eq!(
            say(Sent::Unknown),
            [("note".to_string(), "go on".to_string())]
        );
        // a hook's note says so; any other note does not
        let hook = |line: &str| page(line, Window::After(0)).entries[0]["hook"].clone();
        assert_eq!(hook(&line), true);
        assert_eq!(
            hook(&rec(json!("x"), json!({"origin": {"kind": "new"}}))),
            false
        );
        // a record without a time asks without one; without `isMeta` the words alone are what someone typed
        let bare = rec(
            json!("Stop hook feedback:\ngo on"),
            json!({"isMeta": true, "timestamp": null}),
        );
        told(&bare, &|_: &str, time: Option<i64>| {
            assert_eq!(time, None);
            Sent::Unknown
        });
        assert_eq!(
            one(&rec(json!("Stop hook feedback:\ngo on"), json!({}))).0,
            "user"
        );
    }

    #[test]
    fn an_update_is_cut_and_escaped_and_an_empty_one_is_no_entry() {
        let auto = json!({"origin": {"kind": "task-notification"}});
        let p = page(
            &rec(json!("a".repeat(20_000)), auto.clone()),
            Window::Before(u64::MAX),
        );
        assert_eq!(p.entries[0]["cut"], true);
        assert_eq!(
            p.entries[0]["text"].as_str().unwrap().chars().count(),
            TEXT_MAX_CHARS
        );
        assert_eq!(
            one(&rec(json!("a\u{202e}b <b>x</b>"), auto.clone())).1,
            "a\\u{202e}b <b>x</b>"
        );
        for empty in ["", " \n"] {
            assert!(told(&rec(json!(empty), auto.clone()), &nobody_knows).is_empty());
            assert!(
                told(
                    &queued(json!({"kind": "human"}), json!(empty)),
                    &nobody_knows
                )
                .is_empty()
            );
        }
    }

    #[test]
    fn a_users_entry_names_its_record_so_a_queued_text_is_not_shown_twice() {
        let text = queued(json!({"kind": "human"}), json!("typed"))
            + &rec(json!("typed"), json!({"uuid": "u-1"}))
            + &rec(json!("other"), json!({"uuid": "no id!"}))
            + &user("older");
        let p = page(&text, Window::After(0));
        let ids: Vec<Value> = p.entries.iter().map(|e| e["id"].clone()).collect();
        assert_eq!(ids, [json!("u-1"), json!("u-1"), Value::Null, Value::Null]);
        assert!(p.entries[3].get("id").is_none());
    }

    #[test]
    fn a_sub_agents_log_goes_by_the_same_rows() {
        let side = |content: &str, extra: Value| {
            let mut extra = extra;
            extra["isSidechain"] = json!(true);
            rec(json!(content), extra)
        };
        let text = side("the prompt", json!({}))
            + &side(REPORT, json!({"origin": {"kind": "task-notification"}}))
            + &side("p", json!({"isMeta": true, "origin": {"kind": "peer"}}));
        let mut file = Cursor::new(text.as_bytes().to_vec());
        let p = parse(&mut file, Window::After(0), true, &nobody_knows).unwrap();
        assert_eq!(types(&p), ["user", "auto", "auto"]);
        assert_eq!(types(&page(&text, Window::After(0))), ["skipped"]);
    }

    fn side(text: &str) -> String {
        format!(
            "{}\n",
            json!({"type":"assistant","isSidechain":true,"agentId":"a1","message":{"content":[{"type":"text","text":text}]}})
        )
    }

    #[test]
    fn the_sidechain_flag_keeps_a_sub_agents_records_and_the_main_file_still_drops_them() {
        let text = [user("p"), side("inside"), assistant_text("after")].concat();
        let kept = parse(
            &mut Cursor::new(text.as_bytes().to_vec()),
            Window::Before(u64::MAX),
            true,
            &nobody_knows,
        )
        .unwrap();
        assert_eq!(types(&kept), ["user", "assistant", "assistant"]);
        assert_eq!(kept.entries[1]["text"], "inside");
        let main = page(&text, Window::Before(u64::MAX));
        assert_eq!(types(&main), ["user", "skipped", "assistant"]);
        // the forward read keeps them the same way
        let forward = parse(
            &mut Cursor::new(text.as_bytes().to_vec()),
            Window::After(0),
            true,
            &nobody_knows,
        )
        .unwrap();
        assert_eq!(forward.entries, kept.entries);
    }

    #[test]
    fn an_agent_id_is_letters_and_digits_up_to_64() {
        for good in ["a1addd7ec56e8f010", "A", &"x".repeat(64)] {
            assert!(valid_agent_id(good), "{good}");
        }
        for bad in [
            "",
            "..",
            "a/b",
            "a.b",
            "a-b",
            "a b",
            "a\0",
            "é",
            &"x".repeat(65),
        ] {
            assert!(!valid_agent_id(bad), "{bad:?}");
        }
    }

    struct Dir(std::path::PathBuf);

    impl Dir {
        fn new() -> Dir {
            static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let dir = std::env::temp_dir().join(format!(
                "easy-personal-rs-t124-{}-{}",
                std::process::id(),
                N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
            ));
            std::fs::create_dir_all(&dir).unwrap();
            Dir(dir)
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn put(dir: &Dir, name: &str, text: &str) {
        std::fs::write(dir.0.join(name), text).unwrap();
    }

    #[test]
    fn the_listing_reads_four_meta_fields_and_never_the_description() {
        let dir = Dir::new();
        put(&dir, "agent-aaa1.jsonl", "{}\n");
        put(
            &dir,
            "agent-aaa1.meta.json",
            &json!({"agentType":"Explore","description":"SECRET-DESC","toolUseId":"toolu_01AbC","spawnDepth":2,
                    "finished":true,"model":"m","worktreePath":"/w"})
            .to_string(),
        );
        let listing = list_agents(&dir.0);
        assert_eq!(listing.total, 1);
        let a = &listing.agents[0];
        assert_eq!(
            (
                &a["id"],
                &a["type"],
                &a["parent_call"],
                &a["depth"],
                &a["finished"]
            ),
            (
                &json!("aaa1"),
                &json!("Explore"),
                &json!("toolu_01AbC"),
                &json!(2),
                &json!(true)
            )
        );
        assert_eq!(a["size"], 3);
        assert!(a["modified"].as_str().is_some_and(|m| m.ends_with('Z')));
        let mut keys: Vec<&String> = a.as_object().unwrap().keys().collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "depth",
                "finished",
                "id",
                "modified",
                "parent_call",
                "size",
                "type"
            ]
        );
        assert!(!json!(listing.agents).to_string().contains("SECRET-DESC"));
    }

    #[test]
    fn a_missing_oversized_or_invalid_meta_gives_the_defaults() {
        let dir = Dir::new();
        for id in ["none", "big", "bad", "arr", "odd"] {
            put(&dir, &format!("agent-{id}.jsonl"), "x\n");
        }
        put(
            &dir,
            "agent-big.meta.json",
            &format!(
                "{{\"agentType\":\"Plan\",\"pad\":\"{}\"}}",
                "x".repeat(70_000)
            ),
        );
        put(&dir, "agent-bad.meta.json", "not json");
        put(&dir, "agent-arr.meta.json", "[1]");
        put(
            &dir,
            "agent-odd.meta.json",
            &json!({"agentType":"has space","toolUseId":"bad id!","spawnDepth":"2","finished":"yes"}).to_string(),
        );
        let listing = list_agents(&dir.0);
        assert_eq!(listing.total, 5);
        for a in &listing.agents {
            assert_eq!(
                (&a["type"], &a["parent_call"], &a["depth"], &a["finished"]),
                (
                    &json!("sub-agent"),
                    &Value::Null,
                    &Value::Null,
                    &json!(false)
                ),
                "{a}"
            );
        }
    }

    #[test]
    fn the_listing_names_only_regular_agent_files_newest_first_at_most_200() {
        let dir = Dir::new();
        put(&dir, "agent-old.jsonl", "x\n");
        put(&dir, "agent-new.jsonl", "x\n");
        let old = std::fs::File::options()
            .write(true)
            .open(dir.0.join("agent-old.jsonl"))
            .unwrap();
        old.set_modified(std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000))
            .unwrap();
        put(&dir, "notes.txt", "x");
        put(&dir, "agent-x.txt", "x");
        put(&dir, "agent-.jsonl", "x");
        put(&dir, "agent-a-b.jsonl", "x");
        put(&dir, "agent-new.meta.json", "{}");
        std::os::unix::fs::symlink(
            dir.0.join("agent-new.jsonl"),
            dir.0.join("agent-link.jsonl"),
        )
        .unwrap();
        std::fs::create_dir(dir.0.join("agent-dir.jsonl")).unwrap();
        let ids: Vec<Value> = list_agents(&dir.0)
            .agents
            .iter()
            .map(|a| a["id"].clone())
            .collect();
        assert_eq!(ids, [json!("new"), json!("old")]);
        for i in 0..210 {
            put(&dir, &format!("agent-n{i:03}.jsonl"), "x\n");
        }
        let listing = list_agents(&dir.0);
        assert_eq!((listing.agents.len(), listing.total), (AGENTS_MAX, 212));
        // a folder that is not there lists nothing, never an error
        assert_eq!(
            list_agents(&dir.0.join("gone")),
            Agents {
                agents: Vec::new(),
                total: 0
            }
        );
    }
}
