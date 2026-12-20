//! The CLI commands that Python's `easy-personal` has and `easy-personal-rs` had not (T058): `ping`, `usage`, `outliers`,
//! `kit-findings`, `machine` (T072), `workspace list|add|edit|delete` and `account list|confirm|ignore|add|use` (`surfaces/cli.py`:
//! `_workspace`, `_account` and `main`). `dashboard` is `serve` under its Python name (`main.rs`).
//!
//! No store logic is written here. Every command calls what the API routes and the MCP tools already run: the core's
//! scoped usage, outliers and kit findings, and the store-only writes of T048 (`workspaces::add`, `patch`, `delete`,
//! `accounts::confirm`, ...). This module reads the arguments, prints what Python prints (the same JSON text,
//! `json.dumps(indent=2, sort_keys=True)`), asks the confirmation question, and maps a refusal to an exit code.
//!
//! What differs from Python, by design (all listed in `rust/README.md`): a store that is missing or newer than this build
//! is refused with the API's fixed text and nothing is created or migrated (Python creates and migrates); the confirmation question is asked with no
//! write lock held, and the plan is worked out a second time when the answer is yes; a changed plan is refused.
//! Every write opens the store only for the call (`workspaces::write_session`), takes the same busy wait as the routes, and
//! the account commands detect new agent folders only under `EASY_PERSONAL_AGENT_ROOT`, else `HOME`. No message names a
//! path or a row; an error text is the core's own fixed text (Python's), which names none of the caller's input (NFR-002).

use crate::agent_run::Runner;
use crate::claude_cli::SystemClaude;
use crate::{api, mcp, writes};
use clap::{Args, Subcommand};
use easy_personal_core::accounts;
use easy_personal_core::clock::now_micros;
use easy_personal_core::kit::kit_summary;
use easy_personal_core::kitperf::kit_findings_local;
use easy_personal_core::machine::{Collector, Sample};
use easy_personal_core::metrics::{MetricsError, usage_breakdown_scoped, usage_summary_scoped};
use easy_personal_core::plan::improvement_plan_scoped;
use easy_personal_core::rules::{RulesError, ScopedRulesError, evaluate_scoped, shipped_rules};
use easy_personal_core::scope::Scope;
use easy_personal_core::sessions::session_outliers_scoped;
use easy_personal_core::store::{self, StoreError};
use easy_personal_core::workspaces::{self, Outcome, WriteFail, py_strip};
use rusqlite::Connection;
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::io::{BufRead, Read, Write};
use std::process::ExitCode;

/// What the owner asked for is not done: the exit code, and the one stderr line (none when the command printed its own).
pub(crate) struct Stop {
    code: u8,
    line: Option<String>,
}

impl Stop {
    /// The exit code and the stderr line (tests).
    #[cfg(test)]
    pub(crate) fn parts(&self) -> (u8, Option<&str>) {
        (self.code, self.line.as_deref())
    }

    /// A refused request (Python's exit 2).
    pub(crate) fn refused(text: impl Into<String>) -> Stop {
        Stop {
            code: 2,
            line: Some(text.into()),
        }
    }

    pub(crate) fn failed(code: i32, text: impl Into<String>) -> Stop {
        Stop {
            code: u8::try_from(code).unwrap_or(1),
            line: Some(text.into()),
        }
    }

    /// The command printed its own answer; only the exit code is left.
    pub(crate) fn silent(code: u8) -> Stop {
        Stop { code, line: None }
    }
}

pub(crate) type Run = Result<(), Stop>;

pub(crate) fn finish(run: Run) -> ExitCode {
    match run {
        Ok(()) => ExitCode::SUCCESS,
        Err(Stop { code, line }) => {
            if let Some(line) = line {
                eprintln!("easy-personal-rs: {line}");
            }
            ExitCode::from(code)
        }
    }
}

/// Writes to stdout at once (the question comes before the answer is read). A closed stdout ends the command.
pub(crate) fn put(text: &str) -> Run {
    let mut out = std::io::stdout().lock();
    out.write_all(text.as_bytes())
        .and_then(|()| out.flush())
        .map_err(|_| Stop::failed(1, "cannot write the result to stdout"))
}

pub(crate) fn put_lines(lines: &[String]) -> Run {
    lines.iter().try_for_each(|line| put(&format!("{line}\n")))
}

fn put_json(value: &Value) -> Run {
    put(&format!("{}\n", py_json(value)))
}

// ---- the store ----

/// What the API says for a store problem (`api::store_failure`); exit 2 for a newer store, 1 for the rest.
pub(crate) fn store_stop(error: StoreError) -> Stop {
    let code = error.exit_code();
    Stop::failed(code, api::store_failure(error).1)
}

fn metrics_stop(error: MetricsError) -> Stop {
    match error {
        MetricsError::Invalid(text) => Stop::refused(text),
        MetricsError::Store(error) => store_stop(error),
        MetricsError::Prices(_) => Stop::failed(1, api::INTERNAL),
    }
}

/// An unknown workspace or account is a refusal (exit 2, the core's fixed text); a rule file that does not parse or a stored
/// time that cannot be read is an internal error, as in the routes.
fn rules_stop(error: ScopedRulesError) -> Stop {
    match error {
        ScopedRulesError::UnknownScope(text) => Stop::refused(text),
        ScopedRulesError::Rules(RulesError::Store(error)) => store_stop(error),
        ScopedRulesError::Rules(_) => Stop::failed(1, api::INTERNAL),
    }
}

pub(crate) fn write_stop(failure: WriteFail) -> Stop {
    let code = match &failure {
        WriteFail::Refused { .. } => 2,
        WriteFail::Store(error) => error.exit_code(),
        WriteFail::Write(error) => error.exit_code(),
    };
    Stop::failed(code, writes::refusal_parts(failure).1)
}

/// The store, read-only, for one command. A store that is missing, not a file or newer is refused; nothing is created.
pub(crate) fn open_read() -> Result<Connection, Stop> {
    let path = store::store_path().map_err(store_stop)?;
    store::open_checked(&path).map_err(store_stop)
}

/// The store for writing, for one command (`workspaces::write_session`: never creates a store, needs schema v11, waits 5 s
/// for a busy writer). `detect` runs Python's `accounts.detect` first, over the agent root only.
pub(crate) fn write<T>(
    detect: bool,
    work: impl FnOnce(&Connection) -> Result<T, WriteFail>,
) -> Result<T, Stop> {
    let path = store::store_path().map_err(store_stop)?;
    let root = api::agent_root();
    workspaces::write_session(&path, detect.then_some(root.as_path()), work).map_err(write_stop)
}

/// An absent filter is none. An empty one is a name no workspace and no account has: Python passes `""` on, and its
/// scope check refuses it (`unknown workspace`), where the core reads `""` as no filter.
fn filter(value: &Option<String>) -> Option<&str> {
    value
        .as_deref()
        .map(|v| if v.is_empty() { "\u{0}" } else { v })
}

fn scope<'a>(workspace: &'a Option<String>, account: &'a Option<String>) -> Scope<'a> {
    Scope {
        workspace: filter(workspace),
        account: filter(account),
    }
}

// ---- the arguments ----

/// `positive_int` of Python's CLI: `int(text)` (surrounding space, a sign, digits with single underscores between them)
/// that is at least 1. A number past 64 bits stays valid (the core caps a limit at 10). Digits of other scripts are refused.
fn positive_int(text: &str) -> Result<i64, String> {
    let trimmed = py_strip(text);
    let digits = trimmed
        .strip_prefix('+')
        .or_else(|| trimmed.strip_prefix('-'))
        .unwrap_or(trimmed);
    let bytes = digits.as_bytes();
    let shaped = !bytes.is_empty()
        && bytes[0].is_ascii_digit()
        && bytes[bytes.len() - 1].is_ascii_digit()
        && bytes.iter().all(|b| b.is_ascii_digit() || *b == b'_')
        && !digits.contains("__");
    if !shaped {
        return Err("not a whole number".into());
    }
    if trimmed.starts_with('-') {
        return Err("must be at least 1".into());
    }
    let digits: String = digits.chars().filter(|c| *c != '_').collect();
    match digits.parse::<i64>() {
        Ok(0) => Err("must be at least 1".into()),
        Ok(n) => Ok(n),
        Err(_) if digits.trim_start_matches('0').is_empty() => Err("must be at least 1".into()),
        Err(_) => Ok(i64::MAX),
    }
}

#[derive(Args)]
pub struct UsageArgs {
    /// ISO date or datetime, inclusive
    #[arg(long, value_name = "SINCE")]
    since: Option<String>,
    /// ISO date or datetime, exclusive
    #[arg(long, value_name = "UNTIL")]
    until: Option<String>,
    /// Break tokens down by this dimension: day, model, project or tool
    #[arg(long, value_name = "BY")]
    by: Option<String>,
    /// Only events under this workspace's repo paths
    #[arg(long)]
    workspace: Option<String>,
    /// Only events of this agent account (id or label)
    #[arg(long)]
    account: Option<String>,
}

#[derive(Args)]
pub struct OutliersArgs {
    /// ISO date or datetime, inclusive
    #[arg(long, value_name = "SINCE")]
    since: Option<String>,
    /// ISO date or datetime, exclusive
    #[arg(long, value_name = "UNTIL")]
    until: Option<String>,
    /// Only events under this workspace's repo paths
    #[arg(long)]
    workspace: Option<String>,
    /// Only events of this agent account (id or label)
    #[arg(long)]
    account: Option<String>,
}

/// `warnings`, `plan` and `kit`: only the scope.
#[derive(Args)]
pub struct ScopeArgs {
    /// Only this workspace's repo paths
    #[arg(long)]
    workspace: Option<String>,
    /// Only this agent account (id or label)
    #[arg(long)]
    account: Option<String>,
}

#[derive(Args)]
pub struct KitFindingsArgs {
    /// Print the full result as JSON
    #[arg(long)]
    json: bool,
    /// At most this many findings (the core caps it at 10)
    #[arg(long, default_value = "3", value_parser = positive_int)]
    limit: i64,
    /// ISO date or datetime, inclusive
    #[arg(long, value_name = "SINCE")]
    since: Option<String>,
}

#[derive(Args)]
pub struct EffectivenessArgs {
    /// Print the full result as JSON
    #[arg(long)]
    json: bool,
    /// ISO date or datetime, inclusive
    #[arg(long, value_name = "SINCE")]
    since: Option<String>,
    /// ISO date or datetime, exclusive
    #[arg(long, value_name = "UNTIL")]
    until: Option<String>,
    /// Only events under this workspace's repo paths
    #[arg(long)]
    workspace: Option<String>,
    /// Only events of this agent account (id or label)
    #[arg(long)]
    account: Option<String>,
}

#[derive(Subcommand)]
pub enum WorkspaceAction {
    /// List workspaces with their repo paths
    List,
    /// Create a workspace (`create` is the same command)
    #[command(alias = "create")]
    Add(AddArgs),
    /// Change a workspace; a new name of one that holds connectors shows the alias plan first
    Edit(EditArgs),
    /// Delete a workspace; its connectors move to orphan
    Delete(DeleteArgs),
}

#[derive(Args)]
pub struct AddArgs {
    name: String,
    #[arg(long)]
    color: Option<String>,
    #[arg(long)]
    icon: Option<String>,
    #[arg(long)]
    description: Option<String>,
    #[arg(long)]
    email: Option<String>,
    /// Repo path (repeatable)
    #[arg(long)]
    repo: Vec<String>,
}

#[derive(Args)]
pub struct EditArgs {
    name: String,
    /// An empty value clears it
    #[arg(long)]
    color: Option<String>,
    /// An empty value clears it
    #[arg(long)]
    icon: Option<String>,
    /// An empty value clears it
    #[arg(long)]
    description: Option<String>,
    /// An empty value clears it
    #[arg(long)]
    email: Option<String>,
    /// New name; the workspace id stays
    #[arg(long)]
    rename: Option<String>,
    /// Skip the confirmation question
    #[arg(long)]
    yes: bool,
    /// Repeatable
    #[arg(long)]
    add_repo: Vec<String>,
    /// Repeatable
    #[arg(long)]
    remove_repo: Vec<String>,
}

#[derive(Args)]
pub struct DeleteArgs {
    name: String,
    /// Skip the confirmation question
    #[arg(long)]
    yes: bool,
}

#[derive(Subcommand)]
pub enum AccountAction {
    /// Detect new agent folders (under the agent root only), then list every account
    List {
        /// Grouping
        #[arg(long, default_value = "account", value_parser = ["account", "provider"])]
        by: String,
    },
    /// Name an account and mark it confirmed
    Confirm {
        /// Account id or folder
        account: String,
        /// 1 to 60 characters, e.g. 'Claude work'
        #[arg(long)]
        label: String,
    },
    /// Hide an account from re-detection
    Ignore {
        /// Account id or folder
        account: String,
    },
    /// Add an agent folder by path
    Add { path: String },
    /// Set the workspaces a Claude account picks (none clears them)
    Use {
        /// Account id or folder
        account: String,
        /// Workspace names
        workspaces: Vec<String>,
    },
}

// ---- ping, usage, outliers, kit-findings ----

/// `adoption` (T194, FR-165): sessions per week (weeks start Monday, UTC) and how many of them called an
/// easy-personal MCP tool, newest week first, so the owner can see whether the findings reach Claude. Opens the store
/// read-only and writes nothing.
pub fn adoption(weeks: u32, json: bool) -> ExitCode {
    let run = open_read().and_then(|conn| {
        adoption_weeks(&conn, now_micros() / 1_000_000, weeks)
            .map_err(|e| Stop::failed(1, format!("cannot read the store: {e}")))
    });
    finish(run.and_then(|weeks| {
        if json {
            put_json(&serde_json::json!({ "weeks": weeks.iter().map(AdoptionWeek::json).collect::<Vec<_>>() }))
        } else {
            put_lines(&weeks.iter().map(AdoptionWeek::line).collect::<Vec<_>>())
        }
    }))
}

/// The tool prefix of the easy-personal MCP server (not `mcp__easy-personal-app__`, the app session's own server).
const EASY_PERSONAL_TOOL: &str = "mcp__easy-personal__";

/// One week of [`adoption_weeks`].
#[derive(Debug, PartialEq)]
pub(crate) struct AdoptionWeek {
    /// The Monday, `YYYY-MM-DD`.
    pub week: String,
    pub sessions: usize,
    pub used: usize,
    /// Calls per easy-personal tool (the name after the prefix).
    pub tools: std::collections::BTreeMap<String, i64>,
}

impl AdoptionWeek {
    fn share(&self) -> f64 {
        if self.sessions == 0 {
            0.0
        } else {
            self.used as f64 * 100.0 / self.sessions as f64
        }
    }
    fn line(&self) -> String {
        format!(
            "{}  {} sessions  {} used easy-personal ({:.1} %)",
            self.week,
            self.sessions,
            self.used,
            self.share()
        )
    }
    fn json(&self) -> Value {
        serde_json::json!({ "week": self.week, "sessions": self.sessions, "used": self.used,
                            "share": (self.share() * 10.0).round() / 10.0, "tools": self.tools })
    }
}

/// The last `weeks` weeks up to `now` (seconds since the epoch), newest first; a week with no session is listed with 0.
pub(crate) fn adoption_weeks(
    conn: &Connection,
    now: i64,
    weeks: u32,
) -> rusqlite::Result<Vec<AdoptionWeek>> {
    use std::collections::{BTreeMap, HashMap};
    let monday = |back: u32| -> rusqlite::Result<String> {
        conn.query_row(
            "SELECT date(?1, 'unixepoch', 'weekday 0', '-6 days', ?2)",
            rusqlite::params![now, format!("-{} days", 7 * back)],
            |r| r.get(0),
        )
    };
    let mut out: Vec<AdoptionWeek> = Vec::new();
    for back in 0..weeks {
        out.push(AdoptionWeek {
            week: monday(back)?,
            sessions: 0,
            used: 0,
            tools: BTreeMap::new(),
        });
    }
    let first = monday(weeks - 1)?;
    let mut stmt = conn.prepare(
        "SELECT date(substr(ts_utc, 1, 19), 'weekday 0', '-6 days'), session_id, tool_names FROM events \
         WHERE ts_utc >= ?1 AND ts_utc < datetime(?2, 'unixepoch', '+1 day') AND session_id IS NOT NULL",
    )?;
    let mut seen: HashMap<String, (HashSet<String>, HashSet<String>)> = HashMap::new();
    let mut calls: HashMap<String, BTreeMap<String, i64>> = HashMap::new();
    let rows = stmt.query_map(rusqlite::params![first, now], |r| {
        Ok((
            r.get::<_, Option<String>>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, Option<String>>(2)?,
        ))
    })?;
    for row in rows {
        let (Some(week), session, tools) = row? else {
            continue;
        };
        let (all, used) = seen.entry(week.clone()).or_default();
        all.insert(session.clone());
        for tool in tools.as_deref().unwrap_or("").split(',') {
            if let Some(name) = tool.strip_prefix(EASY_PERSONAL_TOOL) {
                used.insert(session.clone());
                *calls
                    .entry(week.clone())
                    .or_default()
                    .entry(name.to_string())
                    .or_default() += 1;
            }
        }
    }
    for w in &mut out {
        if let Some((all, used)) = seen.get(&w.week) {
            w.sessions = all.len();
            w.used = used.len();
        }
        w.tools = calls.remove(&w.week).unwrap_or_default();
    }
    Ok(out)
}

pub fn ping() -> ExitCode {
    finish(put(&format!("{}\n", mcp::PING_TEXT)))
}

/// `machine` (T072, FR-095): one sample of this computer now. It reads `/proc` twice, 200 ms apart, so that CPU % has a
/// delta; the disk is the file system of the store's folder. No store is opened and nothing is written. Text has one line
/// per measure, "no data" where the OS gives none; `--json` prints the sample with the keys of `GET /api/machine`.
pub fn machine(json: bool) -> ExitCode {
    let folder = store::store_path()
        .ok()
        .and_then(|p| p.parent().map(std::path::Path::to_path_buf))
        .unwrap_or_default(); // an empty path is no folder: the disk is "no data"
    let mut collector = Collector::system(&folder);
    let now = || now_micros() / 1_000_000;
    collector.sample(now());
    std::thread::sleep(std::time::Duration::from_millis(200));
    let sample = collector.sample(now());
    finish(if json {
        put_json(&sample.json())
    } else {
        put_lines(&machine_lines(&sample))
    })
}

fn gib(bytes: u64) -> String {
    format!("{:.1} GiB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
}

/// "used of total", or "no data" when either is missing.
fn of_total(used: Option<u64>, total: Option<u64>) -> String {
    match used.zip(total) {
        Some((used, total)) => format!("{} of {}", gib(used), gib(total)),
        None => NO_DATA.into(),
    }
}

const NO_DATA: &str = "no data";

fn machine_lines(s: &Sample) -> Vec<String> {
    let or_no_data = |v: Option<String>| v.unwrap_or_else(|| NO_DATA.into());
    let battery = s.battery_pct.map(|pct| match s.charging {
        Some(true) => format!("{pct} % (charging)"),
        Some(false) => format!("{pct} % (not charging)"),
        None => format!("{pct} %"),
    });
    vec![
        format!(
            "CPU: {}",
            or_no_data(s.cpu_pct.map(|v| format!("{v:.1} %")))
        ),
        format!("RAM: {}", of_total(s.ram_used, s.ram_total)),
        format!("Disk: {}", of_total(s.disk_used, s.disk_total)),
        format!(
            "Load (1 min): {}",
            or_no_data(s.load1.map(|v| format!("{v:.2}")))
        ),
        format!("Battery: {}", or_no_data(battery)),
        format!(
            "Claude processes: {}",
            or_no_data(s.claude_procs.map(|v| v.to_string()))
        ),
    ]
}

pub fn usage(args: UsageArgs) -> ExitCode {
    finish((|| {
        let conn = open_read()?;
        let (since, until) = (args.since.as_deref(), args.until.as_deref());
        let scope = scope(&args.workspace, &args.account);
        let body = match args.by.as_deref() {
            Some(by) => usage_breakdown_scoped(&conn, by, since, until, scope),
            None => usage_summary_scoped(&conn, since, until, scope),
        }
        .map_err(metrics_stop)?;
        put_json(&body)
    })())
}

pub fn outliers(args: OutliersArgs) -> ExitCode {
    finish((|| {
        let conn = open_read()?;
        let scope = scope(&args.workspace, &args.account);
        let body =
            session_outliers_scoped(&conn, args.since.as_deref(), args.until.as_deref(), scope)
                .map_err(metrics_stop)?;
        put_json(&body)
    })())
}

/// `warnings`: the declared rules that fired, as the MCP tool answers (the clock is the machine's).
pub fn warnings(args: ScopeArgs) -> ExitCode {
    finish((|| {
        let conn = open_read()?;
        let rules = shipped_rules().map_err(|_| Stop::failed(1, api::INTERNAL))?;
        let scope = scope(&args.workspace, &args.account);
        put_json(&evaluate_scoped(&conn, now_micros(), &rules, scope).map_err(rules_stop)?)
    })())
}

/// `plan`: the improvement plan by priority (the MCP `improvement_plan`).
pub fn plan(args: ScopeArgs) -> ExitCode {
    finish((|| {
        let conn = open_read()?;
        let rules = shipped_rules().map_err(|_| Stop::failed(1, api::INTERNAL))?;
        let scope = scope(&args.workspace, &args.account);
        put_json(&improvement_plan_scoped(&conn, now_micros(), &rules, scope).map_err(rules_stop)?)
    })())
}

/// `kit`: what the Easy Kit did per project (the MCP `kit_summary`: gone projects are listed, as in Python's CLI).
pub fn kit(args: ScopeArgs) -> ExitCode {
    finish((|| {
        let conn = open_read()?;
        let scope = scope(&args.workspace, &args.account);
        put_json(&kit_summary(&conn, now_micros(), scope, false).map_err(metrics_stop)?)
    })())
}

pub fn kit_findings(args: KitFindingsArgs) -> ExitCode {
    finish((|| {
        let conn = open_read()?;
        let body = kit_findings_local(&conn, args.limit, args.since.as_deref(), now_micros())
            .map_err(metrics_stop)?;
        if args.json {
            put_json(&body)
        } else {
            put(&findings_text(&body))
        }
    })())
}

/// `effectiveness` (T075): the core's JSON with `--json`, else one table row per task, the unattributed line and the totals.
pub fn effectiveness(args: EffectivenessArgs) -> ExitCode {
    finish((|| {
        let conn = open_read()?;
        let scope = scope(&args.workspace, &args.account);
        let body = easy_personal_core::effectiveness::effectiveness(
            &conn,
            args.since.as_deref(),
            args.until.as_deref(),
            scope,
        )
        .map_err(metrics_stop)?;
        if args.json {
            put_json(&body)
        } else {
            put(&effectiveness_text(&body))
        }
    })())
}

fn effectiveness_text(body: &Value) -> String {
    let cell = |v: &Value| match v {
        Value::Null => "-".to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    let cost = |line: &Value| {
        let c = &line["api_equivalent_cost"];
        match (
            c["usd"].as_f64(),
            c["unknown_price"].as_bool() == Some(true),
        ) {
            (None, _) => "unknown price".to_string(),
            (Some(usd), true) => format!("${usd:.4} + unknown price"),
            (Some(usd), false) => format!("${usd:.4}"),
        }
    };
    let numbers = |line: &Value| {
        vec![
            cell(&line["tokens"]),
            cost(line),
            cell(&line["sessions"]),
            cell(&line["good_results"]),
            cell(&line["tokens_per_good_result"]),
        ]
    };
    let mut rows = vec![
        [
            "task",
            "project",
            "tokens",
            "cost",
            "sessions",
            "good",
            "tokens/good",
            "done",
            "tokens/task done",
        ]
        .map(String::from)
        .to_vec(),
    ];
    for task in body["tasks"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
    {
        let done = match task["done_utc"].as_str() {
            Some(utc) => utc.to_string(),
            None => cell(&task["done_state"]),
        };
        let mut row = vec![cell(&task["task_id"]), cell(&task["project"])];
        row.extend(numbers(task));
        row.extend([done, cell(&task["tokens_per_task_done"])]);
        rows.push(row);
    }
    let mut row = vec!["unattributed".to_string(), "-".to_string()];
    row.extend(numbers(&body["unattributed"]));
    row.extend(["-".to_string(), "-".to_string()]);
    rows.push(row);
    let totals = &body["totals"];
    let mut row = vec!["total".to_string(), "-".to_string()];
    row.extend(numbers(totals));
    row.extend([
        format!(
            "{} of {} done",
            cell(&totals["tasks_done"]),
            cell(&totals["tasks"])
        ),
        cell(&totals["tokens_per_task_done"]),
    ]);
    rows.push(row);
    let widths: Vec<usize> = (0..rows[0].len())
        .map(|i| rows.iter().map(|r| r[i].chars().count()).max().unwrap_or(0))
        .collect();
    let mut out = String::new();
    for row in &rows {
        let line: Vec<String> = row
            .iter()
            .zip(&widths)
            .map(|(c, w)| format!("{c:<w$}"))
            .collect();
        out += line.join("  ").trim_end();
        out += "\n";
    }
    match body["oldest_stored_day"].as_str() {
        Some(day) => {
            out += &format!(
                "Oldest stored day: {day} (older events may have been pruned with --retention-days)\n"
            )
        }
        None => out += "No usage stored yet.\n",
    }
    for note in body["notes"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
    {
        out += &format!("Note: {}\n", cell(note));
    }
    out
}

/// The text of `kit-findings` without `--json` (Python's `main`): each finding with its habit, then the others under a
/// heading, or why there is none.
fn findings_text(result: &Value) -> String {
    let list = |key| {
        result[key]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default()
    };
    let text = |finding: &Value, key| finding[key].as_str().unwrap_or_default().to_string();
    let (findings, other) = (list("findings"), list("other"));
    let mut out = String::new();
    for finding in findings {
        out += &format!("{} {}\n", text(finding, "text"), text(finding, "habit"));
    }
    if findings.is_empty() && !other.is_empty() {
        out += "No kit finding with a habit yet.\n";
    }
    if !other.is_empty() {
        out += "Other comparisons (no habit):\n";
        for finding in other {
            out += &format!("  {}\n", text(finding, "text"));
        }
    }
    if findings.is_empty() && other.is_empty() {
        let servers: Vec<String> = list("not_enough")
            .iter()
            .map(|n| format!("{} {} vs {}", text(n, "server"), n["with"], n["without"]))
            .collect();
        out += &format!("No kit finding yet: {}\n", servers.join(", "));
    }
    out
}

// ---- workspace ----

pub fn workspace(action: WorkspaceAction) -> ExitCode {
    finish(match action {
        WorkspaceAction::List => open_read().and_then(|conn| {
            let body = workspaces::list_all(&conn).map_err(metrics_stop)?;
            put_json(&body)
        }),
        WorkspaceAction::Add(args) => workspace_add(args),
        WorkspaceAction::Edit(args) => workspace_edit(args),
        WorkspaceAction::Delete(args) => workspace_delete(args),
    })
}

fn strings(values: &[String]) -> Value {
    Value::Array(values.iter().cloned().map(Value::String).collect())
}

fn workspace_add(args: AddArgs) -> Run {
    let mut body = Map::new();
    body.insert("name".into(), Value::String(args.name));
    for (field, text) in [
        ("color", args.color),
        ("icon", args.icon),
        ("description", args.description),
        ("email", args.email),
    ] {
        if let Some(text) = text {
            body.insert(field.into(), Value::String(text));
        }
    }
    let repos = workspaces::prepare_repos(Some(&strings(&args.repo)));
    let made = write(false, |conn| workspaces::add(conn, &body, repos))?;
    put_json(&made)
}

/// `workspaces.by_name`: the workspace as the list shows it, or `unknown workspace`.
fn by_name(conn: &Connection, name: &str) -> Result<Value, WriteFail> {
    workspaces::list_all(conn)?["workspaces"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|w| w["name"] == name)
        .cloned()
        .ok_or(WriteFail::Refused {
            status: 404,
            text: "unknown workspace".into(),
        })
}

fn workspace_edit(args: EditArgs) -> Run {
    let EditArgs {
        name,
        color,
        icon,
        description,
        email,
        rename,
        yes,
        add_repo,
        remove_repo,
    } = args;
    // Python's order: the text fields, then the new name, then the repos; an empty text clears the field
    let mut changes: Vec<(String, Value)> = Vec::new();
    for (field, text) in [
        ("color", color),
        ("icon", icon),
        ("description", description),
        ("email", email),
    ] {
        if let Some(text) = text {
            let value = if text.is_empty() {
                Value::Null
            } else {
                Value::String(text)
            };
            changes.push((field.into(), value));
        }
    }
    if let Some(new) = rename {
        changes.push(("name".into(), Value::String(new)));
    }
    let repos_change = !add_repo.is_empty() || !remove_repo.is_empty();
    let (add_repo, remove_repo) = (strings(&add_repo), strings(&remove_repo));
    let edited = change(yes, ABORTED, false, |conn, apply| {
        let current = by_name(conn, &name)?;
        let id = current["id"].as_i64().unwrap_or_default();
        let mut changes = changes.clone();
        let mut repos = None;
        if repos_change {
            let drop: HashSet<String> = remove_repo
                .as_array()
                .into_iter()
                .flatten()
                .map(workspaces::normalise_repo)
                .collect::<Result<_, _>>()?;
            let mut all: Vec<Value> = current["repos"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|r| r.as_str().is_none_or(|r| !drop.contains(r)))
                .cloned()
                .collect();
            all.extend(add_repo.as_array().cloned().unwrap_or_default());
            let all = Value::Array(all);
            repos = Some(workspaces::prepare_repos(Some(&all)));
            changes.push(("repos".into(), all));
        }
        let outcome = workspaces::patch(conn, id, changes, repos, apply, &SystemClaude::new())?;
        Ok((outcome, workspaces::get(conn, id)?))
    })?;
    put_json(&edited)
}

fn workspace_delete(args: DeleteArgs) -> Run {
    change(args.yes, ABORTED, false, |conn, apply| {
        let id = by_name(conn, &args.name)?["id"]
            .as_i64()
            .unwrap_or_default();
        Ok((
            workspaces::delete(conn, id, apply, &SystemClaude::new())?,
            Value::Null,
        ))
    })
    .map(drop)
}

/// Python's `_change` abort line.
pub(crate) const ABORTED: &str = "aborted; nothing was changed.";

/// Python's `_change` for the plan-first writes (T058's two workspace writes; T060's `connector remove`, `sync`, `move`,
/// `alias` and `adopt-legacy`). The plan is worked out first (`call(conn, false)`: nothing is stored). An answer that is
/// not a plan (a write that needs none, a refusal Python prints as a line) is printed and ends the command with its
/// status. Otherwise the plan is printed, the owner is asked (unless `--yes`), and only a yes applies it; no prints
/// `aborted` (Python's line for that command) and exits 1. The question is asked with no store handle open; the apply
/// works the plan out once more and refuses it if it is not the one that was shown (it is the only guard against a
/// change made meanwhile: a few microseconds are left between that check and the commit, as in the routes). `detect`
/// runs the account detection first in both sessions (`connector sync`). Returns what `call` gave for the workspace
/// after the change; a status that is not 0 is the exit code.
pub(crate) fn change(
    yes: bool,
    aborted: &str,
    detect: bool,
    call: impl Fn(&Connection, bool) -> Result<(Outcome, Value), WriteFail>,
) -> Result<Value, Stop> {
    let (shown, body) = write(detect, |conn| call(conn, false))?;
    if !shown.pending {
        report(&shown.lines, shown.status)?;
        return Ok(body);
    }
    put_lines(&shown.lines)?;
    if !yes && !ask()? {
        put(&format!("{aborted}\n"))?;
        return Err(Stop::silent(1));
    }
    let (done, body) = write(detect, |conn| {
        if call(conn, false)?.0.lines != shown.lines {
            return Err(WriteFail::Refused {
                status: 409,
                text: "the plan changed while the question was open; nothing was changed".into(),
            });
        }
        call(conn, true)
    })?;
    report(
        done.lines.get(shown.lines.len()..).unwrap_or_default(),
        done.status,
    )?;
    Ok(body)
}

/// Prints the lines of an answer and turns its status into the exit code. Python raises a `LaunchError` (no usable
/// keychain, no launcher, a bad connector name) where the routes add its text as the last line with status 1: that
/// line goes to stderr as Python's `easy-personal: <text>`, the lines before it to stdout.
pub(crate) fn report(lines: &[String], status: i64) -> Run {
    let launch = status == 1 && lines.last().is_some_and(|l| launch_error(l));
    let shown = if launch {
        &lines[..lines.len() - 1]
    } else {
        lines
    };
    put_lines(shown)?;
    match lines.last() {
        Some(text) if launch => Err(Stop::failed(1, text.clone())),
        _ if status != 0 => Err(Stop::silent(u8::try_from(status).unwrap_or(1))),
        _ => Ok(()),
    }
}

/// The fixed texts of Python's `LaunchError` that a connector write can raise.
fn launch_error(line: &str) -> bool {
    line == crate::keychain::NO_BACKEND
        || line == "invalid connector name"
        || line.starts_with("cannot find easy-personal-launch;")
}

/// One line of stdin, at most `cap` bytes of it, without its final `\n`. A `\r` before it stays, as Python's
/// `sys.stdin` keeps it on Linux (`newline="\n"`): `getpass`'s fallback stores it; `input().strip()` and the question
/// strip it. `None` at end of input, on a read error and for bytes that are not UTF-8 (Python's `EOFError`, or its crash).
pub(crate) fn read_line(cap: u64) -> Option<String> {
    let mut bytes = Vec::new();
    match std::io::stdin()
        .lock()
        .take(cap)
        .read_until(b'\n', &mut bytes)
    {
        Ok(read) if read > 0 => {}
        _ => return None,
    }
    let mut line = String::from_utf8(bytes).ok()?;
    if line.ends_with('\n') {
        line.pop();
    }
    Some(line)
}

/// Python's `_confirm_text`: yes or no on stdin. Closed stdin (end of file) or an unreadable line is no.
pub(crate) fn ask() -> Result<bool, Stop> {
    put("Apply these changes? [y/N] ")?;
    // one line, at most 4 KiB of it: a longer answer is not a yes
    match read_line(4096) {
        Some(line) => Ok(matches!(
            py_strip(&line).to_lowercase().as_str(),
            "y" | "yes"
        )),
        None => {
            put("\n")?;
            Ok(false)
        }
    }
}

// ---- account ----

pub fn account(action: AccountAction) -> ExitCode {
    finish(run_account(action))
}

fn run_account(action: AccountAction) -> Run {
    let root = api::agent_root();
    match action {
        AccountAction::List { by } => {
            let body = write(true, |conn| {
                Ok(accounts::grouped(conn, &by, now_micros(), &root)?)
            })?;
            put_json(&body)
        }
        AccountAction::Confirm { account, label } => {
            let body = write(true, |conn| {
                accounts::confirm(conn, &account, &Value::String(label), &root)
            })?;
            put_json(&body)
        }
        AccountAction::Ignore { account } => {
            let body = write(true, |conn| accounts::ignore(conn, &account, &root))?;
            // T099: when the ignored account is the agent run account, the setting turns off (the row's id, as the route uses it)
            if let (Some(id), Ok(runner)) = (body["id"].as_i64(), Runner::system()) {
                let _ = runner.forget(&id.to_string());
            }
            put_json(&body)
        }
        AccountAction::Add { path } => {
            let folder = accounts::prepare_add(&Value::String(path));
            let body = write(true, |conn| accounts::add(conn, folder, &root))?;
            put_json(&body)
        }
        AccountAction::Use {
            account,
            workspaces,
        } => {
            let names = strings(&workspaces);
            let body = write(true, |conn| {
                accounts::use_workspaces(conn, &account, &names, &root)
            })?;
            put_json(&body)?;
            eprintln!(
                "run `easy-personal connector sync` to apply it to the account's Claude config."
            );
            Ok(())
        }
    }
}

// ---- json.dumps(value, indent=2, sort_keys=True) ----

/// Python's `json.dumps(value, indent=2, sort_keys=True)`: two-space indent, keys in code-point order, `ensure_ascii`
/// escapes (a character past U+007F is `\uXXXX`, a pair above U+FFFF), floats as `repr` writes them.
pub(crate) fn py_json(value: &Value) -> String {
    let mut out = String::new();
    dump(value, 0, &mut out);
    out
}

fn dump(value: &Value, level: usize, out: &mut String) {
    let pad = |out: &mut String, level: usize| out.push_str(&"  ".repeat(level));
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => match (n.as_i64(), n.as_u64()) {
            (Some(i), _) => out.push_str(&i.to_string()),
            (_, Some(u)) => out.push_str(&u.to_string()),
            _ => out.push_str(&py_float(n.as_f64().unwrap_or(f64::NAN))),
        },
        Value::String(text) => quote(text, out),
        Value::Array(items) if items.is_empty() => out.push_str("[]"),
        Value::Array(items) => {
            out.push_str("[\n");
            for (at, item) in items.iter().enumerate() {
                if at > 0 {
                    out.push_str(",\n");
                }
                pad(out, level + 1);
                dump(item, level + 1, out);
            }
            out.push('\n');
            pad(out, level);
            out.push(']');
        }
        Value::Object(map) if map.is_empty() => out.push_str("{}"),
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            out.push_str("{\n");
            for (at, key) in keys.into_iter().enumerate() {
                if at > 0 {
                    out.push_str(",\n");
                }
                pad(out, level + 1);
                quote(key, out);
                out.push_str(": ");
                dump(&map[key.as_str()], level + 1, out);
            }
            out.push('\n');
            pad(out, level);
            out.push('}');
        }
    }
}

fn quote(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if c.is_ascii() && c >= ' ' => out.push(c),
            c => {
                let mut units = [0u16; 2];
                for unit in c.encode_utf16(&mut units) {
                    out.push_str(&format!("\\u{unit:04x}"));
                }
            }
        }
    }
    out.push('"');
}

/// Python's `repr(float)`: the shortest digits that read back the same, in fixed notation from 1e-4 up to (not including)
/// 1e16 and in exponent notation (`1e-05`, `1.5e+16`) outside it; a whole number keeps `.0`.
fn py_float(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x < 0.0 { "-Infinity" } else { "Infinity" }.into();
    }
    let sign = if x.is_sign_negative() { "-" } else { "" };
    if x == 0.0 {
        return format!("{sign}0.0");
    }
    let sci = format!("{:e}", x.abs());
    let (mantissa, exponent) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    if (-4..16).contains(&exponent) {
        if exponent >= 0 {
            let whole = exponent as usize + 1;
            let padded = format!("{digits:0<whole$}");
            let (int, frac) = padded.split_at(whole);
            format!("{sign}{int}.{}", if frac.is_empty() { "0" } else { frac })
        } else {
            format!("{sign}0.{}{digits}", "0".repeat((-exponent - 1) as usize))
        }
    } else {
        let mantissa = match digits.split_at(1) {
            (first, "") => first.to_string(),
            (first, rest) => format!("{first}.{rest}"),
        };
        let marker = if exponent < 0 { '-' } else { '+' };
        format!("{sign}{mantissa}e{marker}{:02}", exponent.abs())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// T194: a store with the three columns `adoption` reads.
    fn adoption_store(rows: &[(&str, &str, Option<&str>)]) -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE events (ts_utc TEXT, session_id TEXT, tool_names TEXT)")
            .unwrap();
        for (ts, s, tools) in rows {
            conn.execute(
                "INSERT INTO events VALUES (?1, ?2, ?3)",
                rusqlite::params![ts, s, tools],
            )
            .unwrap();
        }
        conn
    }

    /// 2026-12-20T13:00:00Z, a Sunday: this week starts Monday 2026-12-14.
    const SUNDAY: i64 = 1_797_771_600;

    /// T194 AC 1, 2: three sessions this week, one of them calling easy-personal twice; the app session's own server and
    /// a tool that only contains the name do not count; an empty week before it is listed with 0.
    #[test]
    fn adoption_counts_sessions_per_week() {
        let conn = adoption_store(&[
            (
                "2026-12-14T00:00:01.000000Z",
                "a",
                Some("Bash,mcp__easy-personal__warnings"),
            ),
            (
                "2026-12-15T10:00:00.000000Z",
                "a",
                Some("mcp__easy-personal__warnings"),
            ),
            (
                "2026-12-16T10:00:00.000000Z",
                "b",
                Some("mcp__easy-personal-app__permission_prompt"),
            ),
            (
                "2026-12-20T12:59:00.000000Z",
                "c",
                Some("Read,x_mcp__easy-personal__ping"),
            ),
            ("2026-12-20T12:59:30.000000Z", "c", None),
            (
                "2026-12-01T10:00:00.000000Z",
                "old",
                Some("mcp__easy-personal__plan"),
            ),
        ]);
        let weeks = adoption_weeks(&conn, SUNDAY, 2).unwrap();
        assert_eq!(weeks.len(), 2);
        assert_eq!(
            weeks[0].line(),
            "2026-12-14  3 sessions  1 used easy-personal (33.3 %)"
        );
        assert_eq!(
            weeks[1].line(),
            "2026-12-07  0 sessions  0 used easy-personal (0.0 %)"
        );
        assert_eq!(
            weeks[0].json(),
            json!({"week": "2026-12-14", "sessions": 3, "used": 1, "share": 33.3, "tools": {"warnings": 2}})
        );
        let four = adoption_weeks(&conn, SUNDAY, 4).unwrap();
        assert_eq!(four[2].week, "2026-11-30");
        assert_eq!(
            (four[2].sessions, four[2].used),
            (1, 1),
            "the week of 2026-12-01"
        );
    }

    /// T194: a row with no time or no session is skipped, not counted.
    #[test]
    fn adoption_skips_rows_without_time_or_session() {
        let conn = adoption_store(&[("2026-12-15T10:00:00Z", "a", None)]);
        conn.execute("INSERT INTO events VALUES (NULL, 'b', NULL)", [])
            .unwrap();
        conn.execute(
            "INSERT INTO events VALUES ('2026-12-15T10:00:00Z', NULL, NULL)",
            [],
        )
        .unwrap();
        assert_eq!(adoption_weeks(&conn, SUNDAY, 1).unwrap()[0].sessions, 1);
    }

    /// Expected texts are `json.dumps(value, indent=2, sort_keys=True)` of Python 3.13 for the same value.
    #[test]
    fn json_text_is_pythons() {
        let value = json!({"b": [], "a": {}, "c": [1, {"z": null, "y": true}], "d": "q\"\\\n\t\u{1}\u{7f}é☕\u{1f680}"});
        assert_eq!(
            py_json(&value),
            "{\n  \"a\": {},\n  \"b\": [],\n  \"c\": [\n    1,\n    {\n      \"y\": true,\n      \"z\": null\n    }\n  ],\n  \"d\": \"q\\\"\\\\\\n\\t\\u0001\u{7f}\\u00e9\\u2615\\ud83d\\ude80\"\n}"
        );
        assert_eq!(py_json(&json!([])), "[]");
        assert_eq!(py_json(&json!(5)), "5");
    }

    /// Expected texts are Python's `repr(float)`.
    #[test]
    fn floats_are_written_as_python_repr_does() {
        for (x, want) in [
            (0.0, "0.0"),
            (-0.0, "-0.0"),
            (1.0, "1.0"),
            (3.0, "3.0"),
            (0.5, "0.5"),
            (0.1, "0.1"),
            (1234.5, "1234.5"),
            (100.0, "100.0"),
            (0.0001, "0.0001"),
            (0.00012, "0.00012"),
            (0.00001, "1e-05"),
            (0.000012345, "1.2345e-05"),
            (1e15, "1000000000000000.0"),
            (123456789012345.0, "123456789012345.0"),
            (1e16, "1e+16"),
            (1.5e16, "1.5e+16"),
            (1.2345678901234568e17, "1.2345678901234568e+17"),
            (1e-7, "1e-07"),
            (1e100, "1e+100"),
            (-2.5, "-2.5"),
            (-0.00001, "-1e-05"),
            (0.30000000000000004, "0.30000000000000004"),
            (5e-324, "5e-324"),
        ] {
            assert_eq!(py_float(x), want, "{x:e}");
        }
        assert_eq!(
            py_json(&json!({"x": 2.0, "y": 7})),
            "{\n  \"x\": 2.0,\n  \"y\": 7\n}"
        );
    }

    #[test]
    fn a_limit_reads_like_pythons_int() {
        for (text, want) in [
            ("1", Some(1)),
            ("10", Some(10)),
            (" 4 ", Some(4)),
            ("+3", Some(3)),
            ("1_0", Some(10)),
            ("007", Some(7)),
            ("99999999999999999999", Some(i64::MAX)),
            ("0", None),
            ("00", None),
            ("-1", None),
            ("-0", None),
            ("", None),
            ("abc", None),
            ("1.5", None),
            ("_1", None),
            ("1_", None),
            ("1__0", None),
            ("+", None),
            ("1 2", None),
        ] {
            assert_eq!(positive_int(text).ok(), want, "{text:?}");
        }
    }

    fn finding(text: &str, habit: Value) -> Value {
        json!({"text": text, "habit": habit})
    }

    /// The four shapes of Python's text for `kit-findings` (`main`).
    #[test]
    fn the_findings_text_is_pythons_in_each_shape() {
        let both = json!({"findings": [finding("A.", json!("Do a."))], "other": [finding("B.", Value::Null)], "not_enough": []});
        assert_eq!(
            findings_text(&both),
            "A. Do a.\nOther comparisons (no habit):\n  B.\n"
        );
        let only_other = json!({"findings": [], "other": [finding("B.", Value::Null), finding("C.", Value::Null)], "not_enough": []});
        assert_eq!(
            findings_text(&only_other),
            "No kit finding with a habit yet.\nOther comparisons (no habit):\n  B.\n  C.\n"
        );
        let none = json!({"findings": [], "other": [], "not_enough": [
            {"server": "easy-ui", "with": 0, "without": 3}, {"server": "easy-memory", "with": 12, "without": 0}]});
        assert_eq!(
            findings_text(&none),
            "No kit finding yet: easy-ui 0 vs 3, easy-memory 12 vs 0\n"
        );
        let findings_only = json!({"findings": [finding("A.", json!("Do a.")), finding("B.", json!("Do b."))], "other": [], "not_enough": []});
        assert_eq!(findings_text(&findings_only), "A. Do a.\nB. Do b.\n");
    }

    #[test]
    fn the_machine_text_is_one_line_per_measure_and_no_data_where_null() {
        let sample = Sample {
            t: 1,
            cpu_pct: Some(12.34),
            ram_used: Some(3 * 1024 * 1024 * 1024),
            ram_total: Some(16 * 1024 * 1024 * 1024),
            disk_used: None,
            disk_total: None,
            load1: Some(0.5),
            battery_pct: Some(88),
            charging: Some(true),
            claude_procs: Some(0),
        };
        assert_eq!(
            machine_lines(&sample),
            [
                "CPU: 12.3 %",
                "RAM: 3.0 GiB of 16.0 GiB",
                "Disk: no data",
                "Load (1 min): 0.50",
                "Battery: 88 % (charging)",
                "Claude processes: 0",
            ]
        );
        let none = Sample {
            t: 1,
            cpu_pct: None,
            ram_used: None,
            ram_total: None,
            disk_used: None,
            disk_total: None,
            load1: None,
            battery_pct: None,
            charging: None,
            claude_procs: None,
        };
        assert!(
            machine_lines(&none)
                .iter()
                .all(|l| l.ends_with(": no data")),
            "{:?}",
            machine_lines(&none)
        );
        assert_eq!(machine_lines(&none).len(), 6);
    }

    /// Python passes an empty `--workspace` / `--account` on, and its scope check refuses it; the core would read it as no filter.
    #[test]
    fn an_empty_filter_is_a_name_nobody_has() {
        assert_eq!(filter(&None), None);
        assert_eq!(filter(&Some("acme".into())), Some("acme"));
        assert_eq!(filter(&Some(String::new())), Some("\u{0}"));
    }
}
