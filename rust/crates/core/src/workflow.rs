//! T108 (FR-117): the two built-in flows, as one table. `live::stage_of` (FR-083) looks a skill up in `STAGE_SKILLS` and
//! `GET /api/kit/workflow` serves the flows built from the same table, so the live stage map and the page's never differ.
//! The built-ins are static: no file, store or network read. **easy-kit** is the kit's latest pipeline (`docs/claude-md/pipeline-stages.md`,
//! six steps; the agents are the base team at that step); **plain** is a session with no kit, placed by tool names,
//! sub-agent types and the first word of a Bash command.
//!
//! T109 (FR-119): the owner's own flows live in one owner-only file, `flows.json` in the app's data folder:
//! `{"flows": [...], "projects": {"<repo folder name>": "<flow id>"}}`. This module reads it (`own_flows`), checks it
//! (`validate`) and computes the three edits the write routes make (`put_flow`, `delete_flow`, `set_projects`); the
//! app does the file write. T139: the live service places agents on the built-ins ([`place`]) and on the one own
//! flow a session's repo is assigned to ([`OwnFlow::place_why`]); the app hands it the file's flows. No error text carries a piece of the file or the body: a place is named by its position,
//! and by an id only once that id has passed its own check (NFR-002).

use crate::live::{MAIN_SESSION, SUB_AGENT};
use serde_json::{Map, Value, json};
use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::path::Path;

/// The owner's file in the data folder.
pub const OWN_FILE: &str = "flows.json";
/// The file's size cap (FR-119): a bigger file is refused when read, and no write makes one.
pub const MAX_FILE: usize = 256 * 1024;
const MAX_FLOWS: usize = 20;
const MAX_STEPS: usize = 12;
const MAX_SIGNALS: usize = 40;
const MAX_AGENTS: usize = 8;
const MAX_GATES: usize = 12;
pub const SIGNAL_KINDS: [&str; 5] = ["stages", "skills", "agents", "tools", "commands"];

/// FR-083 (owner choice 2026-11-06): the fixed stage map, `(stage id, its skills)`. A skill not listed leaves a session's
/// stage unchanged. The ids are those of the live stream (`0.5` is Stage 0 · Define, `1.5` is Stage 1's agent team).
const STAGE_SKILLS: [(&str, &[&str]); 7] = [
    ("0.5", &["brainstorming", "ideate"]),
    ("1", &["git-guardrails-claude-code", "map-codebase"]),
    ("1.5", &["craft-agent"]),
    ("2", &["grill-with-docs", "to-issues"]),
    (
        "3",
        &[
            "tdd",
            "bugfix",
            "diagnose",
            "craft-spawn-prompt",
            "migration-safety",
        ],
    ),
    (
        "4",
        &[
            "code-review",
            "security-review",
            "blast-radius",
            "html-report",
        ],
    ),
    ("5", &["verify", "ship", "delivery-report"]),
];

/// What puts a session or one of its agents on a step. `skills` are not stored here: they are the `STAGE_SKILLS` of the step's `stages`.
struct Signals {
    stages: &'static [&'static str],
    agents: &'static [&'static str],
    tools: &'static [&'static str],
    commands: &'static [&'static str],
}

const NONE: Signals = Signals {
    stages: &[],
    agents: &[],
    tools: &[],
    commands: &[],
};

struct Step {
    id: &'static str,
    name: &'static str,
    parts: &'static [&'static str],
    agents: &'static [&'static str],
    signals: Signals,
}

/// A check between two steps; `before` is `None` for the last one (nothing comes after the merge).
struct Gate {
    after: &'static str,
    before: Option<&'static str>,
    text: &'static str,
}

struct Flow {
    id: &'static str,
    name: &'static str,
    steps: &'static [Step],
    gates: &'static [Gate],
}

const EASY_KIT: Flow = Flow {
    id: "easy-kit",
    name: "Easy kit",
    steps: &[
        Step {
            id: "0",
            name: "Stage 0 · Define",
            parts: &["Requirements", "Grilling", "Direction"],
            agents: &["Supervisor"],
            signals: Signals {
                stages: &["0.5"],
                ..NONE
            },
        },
        Step {
            id: "1",
            name: "Stage 1 · Set up",
            parts: &["Environment", "Agent team"],
            agents: &["Supervisor", "common-infrastructure"],
            signals: Signals {
                stages: &["1", "1.5"],
                agents: &["common-infrastructure"],
                ..NONE
            },
        },
        Step {
            id: "2",
            name: "Stage 2 · Plan",
            parts: &[],
            agents: &["Supervisor"],
            signals: Signals {
                stages: &["2"],
                ..NONE
            },
        },
        Step {
            id: "3",
            name: "Stage 3 · Execute",
            parts: &[],
            agents: &[
                "common-infrastructure",
                "backend-developer",
                "frontend-developer",
            ],
            signals: Signals {
                stages: &["3"],
                agents: &[
                    "common-infrastructure",
                    "backend-developer",
                    "frontend-developer",
                ],
                ..NONE
            },
        },
        Step {
            id: "4",
            name: "Stage 4 · Review",
            parts: &[],
            agents: &["Supervisor", "qa-expert"],
            signals: Signals {
                stages: &["4"],
                agents: &["qa-expert"],
                ..NONE
            },
        },
        Step {
            id: "5",
            name: "Stage 5 · Integrate",
            parts: &[],
            agents: &["qa-expert", "Supervisor"],
            signals: Signals {
                stages: &["5"],
                agents: &["qa-expert"],
                ..NONE
            },
        },
    ],
    gates: &[
        Gate {
            after: "2",
            before: Some("3"),
            text: "No TASK_GUIDE, no Stage 3",
        },
        Gate {
            after: "3",
            before: Some("4"),
            text: "Ready for Review starts the reviews",
        },
        Gate {
            after: "4",
            before: Some("5"),
            text: "Reviews before verify",
        },
        Gate {
            after: "5",
            before: None,
            text: "Verify passes before merge",
        },
    ],
};

const PLAIN: Flow = Flow {
    id: "plain",
    name: "Plain prompts (no kit)",
    steps: &[
        Step {
            id: "understand",
            name: "Understand",
            parts: &[],
            agents: &["Explore"],
            signals: Signals {
                agents: &["Explore"],
                tools: &["Read", "Grep", "Glob", "WebSearch", "WebFetch"],
                ..NONE
            },
        },
        Step {
            id: "plan",
            name: "Plan",
            parts: &[],
            agents: &["Plan"],
            signals: Signals {
                agents: &["Plan"],
                tools: &["EnterPlanMode", "ExitPlanMode", "TodoWrite"],
                ..NONE
            },
        },
        Step {
            id: "change",
            name: "Change",
            parts: &[],
            agents: &[],
            signals: Signals {
                tools: &["Edit", "Write", "MultiEdit", "NotebookEdit"],
                ..NONE
            },
        },
        Step {
            id: "check",
            name: "Check",
            parts: &[],
            agents: &[],
            signals: Signals {
                commands: &[
                    "cargo", "npm", "npx", "pnpm", "yarn", "pytest", "python", "python3", "go",
                    "make", "uv", "jest", "vitest",
                ],
                ..NONE
            },
        },
        Step {
            id: "ship",
            name: "Ship",
            parts: &[],
            agents: &[],
            signals: Signals {
                commands: &["git", "gh"],
                ..NONE
            },
        },
    ],
    gates: &[],
};

/// FR-083: the stage id of a skill; a skill not in the table is `None` (the session keeps its stage).
pub fn stage_of(skill: &str) -> Option<&'static str> {
    STAGE_SKILLS
        .iter()
        .find(|(_, skills)| skills.contains(&skill))
        .map(|(id, _)| *id)
}

/// A step's `signals.skills`: the skills of each of its FR-083 stages, in table order.
fn skills_of(stages: &[&str]) -> Vec<&'static str> {
    STAGE_SKILLS
        .iter()
        .filter(|(id, _)| stages.contains(id))
        .flat_map(|(_, skills)| skills.iter().copied())
        .collect()
}

/// The built-in flows, in the order `json()` lists them. A session's `agents` rows carry a step for each of them (T113).
const FLOWS: [&Flow; 2] = [&EASY_KIT, &PLAIN];

/// The ids of [`FLOWS`], in the same order.
pub fn flow_ids() -> [&'static str; 2] {
    FLOWS.map(|f| f.id)
}

/// FR-118: the flow a session with this stage is drawn on: easy-kit once its stage is known, else plain.
pub fn home_flow(stage: Option<&str>) -> &'static str {
    if stage.is_some() {
        EASY_KIT.id
    } else {
        PLAIN.id
    }
}

/// What the live stream says about one agent of a session (T113); the input of [`place`].
pub struct Seen<'a> {
    /// The agent's name: a sub-agent type, `sub-agent`, or `main session`.
    pub agent: &'a str,
    /// The stage of the agent's own newest mapped Skill call.
    pub stage: Option<&'static str>,
    /// Its newest call that matches a step of a non-kit flow: the tool name and the label (Bash first word, Skill name).
    pub call: Option<(&'a str, Option<&'a str>)>,
}

/// The page's `role()`: a role without its suffix and case, so `Backend-Implementer`, `backend-developer` and `backend`
/// are one role.
fn role(name: &str) -> String {
    const NOISE: [&str; 5] = ["agent", "developer", "implementer", "expert", "automation"];
    let lower = name.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit()))
        .filter(|w| !w.is_empty())
        .collect();
    let kept: Vec<&str> = words
        .iter()
        .copied()
        .filter(|w| !NOISE.contains(w))
        .collect();
    if kept.is_empty() { words } else { kept }.join("-")
}

/// Only a real sub-agent type can be a signal: not the two names the stream gives when it has none.
pub fn is_type(agent: &str) -> bool {
    agent != MAIN_SESSION && agent != SUB_AGENT
}

fn agent_signals(step: &Step, agent: &str) -> bool {
    is_type(agent) && step.signals.agents.iter().any(|a| role(a) == role(agent))
}

/// Does one call (or, with no tool, the agent alone) put an agent on this step? A tool name, a Bash first word, a
/// sub-agent type or a Skill label (FR-117); the page's `matches`.
fn matches(step: &Step, agent: &str, call: Option<(&str, Option<&str>)>) -> bool {
    let sig = &step.signals;
    agent_signals(step, agent)
        || call.is_some_and(|(tool, label)| {
            sig.tools.contains(&tool)
                || (tool == "Bash" && label.is_some_and(|l| sig.commands.contains(&l)))
                || (tool == "Skill" && label.is_some_and(|l| skills_of(sig.stages).contains(&l)))
        })
}

/// Is this call worth keeping as an agent's newest: does it match a step of any flow but easy-kit?
pub fn call_matters(agent: &str, tool: &str, label: Option<&str>) -> bool {
    FLOWS.iter().filter(|f| f.id != EASY_KIT.id).any(|f| {
        f.steps
            .iter()
            .any(|s| matches(s, agent, Some((tool, label))))
    })
}

/// The first step each non-kit flow gives one call of this agent: two calls with the same result are at the same node
/// (the live tail keeps the time of the first call of such a run).
pub fn call_steps(agent: &str, tool: &str, label: Option<&str>) -> Vec<Option<&'static str>> {
    FLOWS
        .iter()
        .filter(|f| f.id != EASY_KIT.id)
        .map(|f| {
            f.steps
                .iter()
                .find(|s| matches(s, agent, Some((tool, label))))
                .map(|s| s.id)
        })
        .collect()
}

/// The first step of a non-kit flow that this agent's newest call (or else its type) points at.
fn step_of(flow: &Flow, seen: &Seen) -> Option<&'static str> {
    flow.steps
        .iter()
        .find(|s| matches(s, seen.agent, seen.call))
        .map(|s| s.id)
}

/// The step of a stage on easy-kit: the step that holds it, else the stage id itself (the page draws it as an extra node).
pub(crate) fn kit_step(stage: &'static str) -> &'static str {
    EASY_KIT
        .steps
        .iter()
        .find(|s| s.signals.stages.contains(&stage))
        .map_or(stage, |s| s.id)
}

/// What put an agent on its step ([`place_why`]): the time of that cause is the earliest the agent can be said to have
/// reached the step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Why {
    /// easy-kit: the stage of its own Skill call.
    OwnStage,
    /// Its sub-agent type: only one step lists it (easy-kit), or the type alone matched a step (any other flow).
    Type,
    /// easy-kit: the session's stage.
    SessionStage,
    /// Another flow: the agent's own newest matching call.
    OwnCall,
    /// Another flow: the session's newest matching call.
    SessionCall,
}

/// T113 (FR-118): the step of one agent of a session on one built-in flow; `None` when it is not known yet.
/// - **easy-kit**: the agent's own stage; else its sub-agent type when exactly one step lists it; else the session's
///   stage. A type on several steps (`qa-expert` on 4 and 5) cannot tell them apart, so it sits on the step of the
///   session's stage, never on "the first listed".
/// - **any other built-in flow**: the step the agent's newest matching call points at, else the step of the session's
///   newest matching call (`newest`, the agent of the whole session whose call is newest), else `None`.
///
/// Reads `EASY_KIT`, `PLAIN` and `STAGE_SKILLS` only: the table the route serves.
pub fn place(
    flow_id: &str,
    me: &Seen,
    session_stage: Option<&'static str>,
    newest: Option<&Seen>,
) -> Option<&'static str> {
    place_why(flow_id, me, session_stage, newest).map(|(step, _)| step)
}

/// [`place`], and what decided it.
pub fn place_why(
    flow_id: &str,
    me: &Seen,
    session_stage: Option<&'static str>,
    newest: Option<&Seen>,
) -> Option<(&'static str, Why)> {
    if flow_id != EASY_KIT.id {
        let flow = FLOWS.iter().find(|f| f.id == flow_id)?;
        if let Some(step) = step_of(flow, me) {
            return Some((
                step,
                if me.call.is_some() {
                    Why::OwnCall
                } else {
                    Why::Type
                },
            ));
        }
        return newest
            .and_then(|n| step_of(flow, n))
            .map(|step| (step, Why::SessionCall));
    }
    if let Some(stage) = me.stage {
        return Some((kit_step(stage), Why::OwnStage));
    }
    let by_type: Vec<&Step> = EASY_KIT
        .steps
        .iter()
        .filter(|s| agent_signals(s, me.agent))
        .collect();
    // a type on several steps cannot tell them apart: the session's stage decides, as for a type no step lists
    if let [step] = by_type.as_slice() {
        return Some((step.id, Why::Type));
    }
    session_stage.map(|stage| (kit_step(stage), Why::SessionStage))
}

/// T139 (FR-118): one of the owner's flows (FR-119) as the live service places agents on it: its id and each step's id and
/// `signals`, nothing else (no name, part or gate text). Built from a flow [`own_flows`] already checked.
#[derive(Debug, Clone, PartialEq)]
pub struct OwnFlow {
    pub id: String,
    steps: Vec<OwnStep>,
}

#[derive(Debug, Clone, PartialEq)]
struct OwnStep {
    id: String,
    stages: Vec<String>,
    /// `signals.skills` and the FR-083 skills of `signals.stages`, as the built-ins match a Skill call.
    skills: Vec<String>,
    agents: Vec<String>,
    tools: Vec<String>,
    commands: Vec<String>,
}

impl OwnFlow {
    /// The flow of one entry of `flows.json`; `None` when it has no id.
    pub fn from_json(flow: &Value) -> Option<OwnFlow> {
        let texts = |v: &Value| -> Vec<String> {
            v.as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|s| s.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default()
        };
        let steps = flow["steps"]
            .as_array()
            .map(|steps| {
                steps
                    .iter()
                    .filter_map(|s| {
                        let sig = &s["signals"];
                        let stages = texts(&sig["stages"]);
                        let refs: Vec<&str> = stages.iter().map(String::as_str).collect();
                        let mut skills = texts(&sig["skills"]);
                        skills.extend(skills_of(&refs).into_iter().map(str::to_owned));
                        Some(OwnStep {
                            id: s["id"].as_str()?.to_owned(),
                            skills,
                            stages,
                            agents: texts(&sig["agents"]),
                            tools: texts(&sig["tools"]),
                            commands: texts(&sig["commands"]),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        Some(OwnFlow {
            id: flow["id"].as_str()?.to_owned(),
            steps,
        })
    }

    /// The first step one call matches by its tool name, a Bash first word or a Skill name (a plugin prefix may be cut);
    /// the agent's type plays no part, so the node of a call never changes with a late type.
    pub fn call_step(&self, tool: &str, label: Option<&str>) -> Option<&str> {
        let has = |list: &[String], s: &str| list.iter().any(|x| x == s);
        self.steps
            .iter()
            .find(|s| {
                has(&s.tools, tool)
                    || (tool == "Bash" && label.is_some_and(|l| has(&s.commands, l)))
                    || (tool == "Skill"
                        && label.is_some_and(|l| {
                            has(&s.skills, l) || has(&s.skills, l.rsplit(':').next().unwrap_or(l))
                        }))
            })
            .map(|s| s.id.as_str())
    }

    /// The first step whose `signals.stages` holds this FR-083 stage.
    pub fn stage_step(&self, stage: &str) -> Option<&str> {
        self.steps
            .iter()
            .find(|s| s.stages.iter().any(|x| x == stage))
            .map(|s| s.id.as_str())
    }

    /// FR-118 on an own flow, the built-ins' order: the agent's own stage, its own newest matching call, its sub-agent type
    /// when exactly one step lists it, the session's stage, the session's newest matching call; `None`: not known yet.
    /// `me.call` and `newest.call` are calls kept for this flow ([`OwnFlow::call_step`]).
    pub fn place_why(
        &self,
        me: &Seen,
        session_stage: Option<&str>,
        newest: Option<&Seen>,
    ) -> Option<(&str, Why)> {
        let call = |seen: &Seen| {
            seen.call
                .and_then(|(tool, label)| self.call_step(tool, label))
        };
        if let Some(step) = me.stage.and_then(|stage| self.stage_step(stage)) {
            return Some((step, Why::OwnStage));
        }
        if let Some(step) = call(me) {
            return Some((step, Why::OwnCall));
        }
        let by_type: Vec<&OwnStep> = self
            .steps
            .iter()
            .filter(|s| is_type(me.agent) && s.agents.iter().any(|a| role(a) == role(me.agent)))
            .collect();
        if let [step] = by_type.as_slice() {
            return Some((step.id.as_str(), Why::Type));
        }
        if let Some(step) = session_stage.and_then(|stage| self.stage_step(stage)) {
            return Some((step, Why::SessionStage));
        }
        newest.and_then(call).map(|step| (step, Why::SessionCall))
    }
}

fn flow_json(flow: &Flow) -> Value {
    json!({
        "id": flow.id,
        "name": flow.name,
        "steps": flow.steps.iter().map(|s| json!({
            "id": s.id, "name": s.name, "parts": s.parts, "agents": s.agents,
            "signals": {
                "stages": s.signals.stages,
                "skills": skills_of(s.signals.stages),
                "agents": s.signals.agents,
                "tools": s.signals.tools,
                "commands": s.signals.commands,
            },
        })).collect::<Vec<_>>(),
        "gates": flow.gates.iter().map(|g| json!({
            "after": g.after, "before": g.before, "text": g.text,
        })).collect::<Vec<_>>(),
    })
}

/// The owner's flows, the repo -> flow map, and the one line saying why the file was not used (`None`: it was).
pub type Own = (Vec<Value>, Map<String, Value>, Option<String>);

/// The body of `GET /api/kit/workflow` with no own flows.
pub fn json() -> Value {
    json_with((Vec::new(), Map::new(), None))
}

/// The body of `GET /api/kit/workflow`: the built-ins, then the owner's flows; `own_error` only when the file was refused.
pub fn json_with((flows, projects, error): Own) -> Value {
    let mut all = FLOWS.map(flow_json).to_vec();
    all.extend(flows);
    let mut body = json!({"flows": all, "projects": projects});
    if let Some(error) = error {
        body["own_error"] = Value::String(error);
    }
    body
}

/// FR-081's label pattern, `^[A-Za-z0-9][A-Za-z0-9:._-]{0,63}$`.
pub fn label_ok(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b.len() <= 64
        && b[0].is_ascii_alphanumeric()
        && b.iter()
            .all(|c| c.is_ascii_alphanumeric() || b":._-".contains(c))
}

/// A name or a part: the label pattern, with spaces and `·` allowed after the first character (FR-119), 64 characters at most.
fn text_ok(s: &str) -> bool {
    let mut chars = s.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && s.chars().count() <= 64
        && chars.all(|c| c.is_ascii_alphanumeric() || ":._- ·".contains(c))
}

/// A repo folder name in `projects`: any file name the stored repos can have, so no pattern, only no path and no control.
fn repo_ok(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 255
        && s != "."
        && s != ".."
        && !s.chars().any(|c| c == '/' || c.is_control())
}

/// A gate's text: what the owner typed, one line.
fn gate_text_ok(s: &str) -> bool {
    !s.is_empty() && s.chars().count() <= 120 && !s.chars().any(char::is_control)
}

/// The object behind `value`, with only the `allowed` keys; the error names `what`, never a key.
fn object<'a>(
    value: &'a Value,
    allowed: &[&str],
    what: &str,
) -> Result<&'a Map<String, Value>, String> {
    let map = value
        .as_object()
        .ok_or_else(|| format!("{what} must be an object"))?;
    if map.keys().any(|k| !allowed.contains(&k.as_str())) {
        return Err(format!("{what} has a key that is not allowed"));
    }
    Ok(map)
}

/// A list under `key` (a missing one is empty), at most `max` long.
fn list<'a>(
    map: &'a Map<String, Value>,
    key: &str,
    what: &str,
    max: usize,
) -> Result<&'a [Value], String> {
    match map.get(key) {
        None => Ok(&[]),
        Some(Value::Array(items)) if items.len() <= max => Ok(items),
        Some(Value::Array(_)) => Err(format!("{what}: {key} has more than {max} entries")),
        Some(_) => Err(format!("{what}: {key} must be a list")),
    }
}

/// A list of strings that all pass `ok`.
fn strings<'a>(
    map: &'a Map<String, Value>,
    key: &str,
    what: &str,
    max: usize,
    ok: fn(&str) -> bool,
) -> Result<Vec<&'a str>, String> {
    list(map, key, what, max)?
        .iter()
        .map(|v| {
            v.as_str()
                .filter(|s| ok(s))
                .ok_or_else(|| format!("{what}: {key} has an entry that is not valid"))
        })
        .collect()
}

/// A required string under `key` that passes `ok`.
fn string<'a>(
    map: &'a Map<String, Value>,
    key: &str,
    what: &str,
    ok: fn(&str) -> bool,
) -> Result<&'a str, String> {
    map.get(key)
        .and_then(Value::as_str)
        .filter(|s| ok(s))
        .ok_or_else(|| format!("{what}: {key} is missing or not valid"))
}

/// One flow (FR-119); `at` is its place in the file (1-based), used until its id has passed. Returns the id.
fn check_flow(flow: &Value, at: usize) -> Result<String, String> {
    let place = format!("flow {at}");
    let map = object(flow, &["id", "name", "steps", "gates"], &place)?;
    let id = string(map, "id", &place, label_ok)?;
    if flow_ids().contains(&id) {
        return Err(format!("flow {id}: the id is taken by a built-in flow"));
    }
    let place = format!("flow {id}");
    string(map, "name", &place, text_ok)?;
    let steps = list(map, "steps", &place, MAX_STEPS)?;
    if steps.is_empty() {
        return Err(format!("{place}: needs at least one step"));
    }
    let mut step_ids: Vec<&str> = Vec::new();
    for (n, step) in steps.iter().enumerate() {
        let place = format!("{place}: step {}", n + 1);
        let map = object(step, &["id", "name", "parts", "agents", "signals"], &place)?;
        let step_id = string(map, "id", &place, label_ok)?;
        if step_ids.contains(&step_id) {
            return Err(format!("{place}: the id is used twice"));
        }
        step_ids.push(step_id);
        string(map, "name", &place, text_ok)?;
        strings(map, "parts", &place, usize::MAX, text_ok)?;
        strings(map, "agents", &place, MAX_AGENTS, label_ok)?;
        let signals = match map.get("signals") {
            None => continue,
            Some(signals) => object(signals, &SIGNAL_KINDS, &format!("{place}: signals"))?,
        };
        let mut total = 0;
        for kind in SIGNAL_KINDS {
            total += strings(
                signals,
                kind,
                &format!("{place}: signals"),
                MAX_SIGNALS,
                label_ok,
            )?
            .len();
        }
        if total > MAX_SIGNALS {
            return Err(format!("{place}: more than {MAX_SIGNALS} signals"));
        }
    }
    for (n, gate) in list(map, "gates", &place, MAX_GATES)?.iter().enumerate() {
        let place = format!("{place}: gate {}", n + 1);
        let map = object(gate, &["after", "before", "text"], &place)?;
        let names_a_step = |key: &str| {
            map.get(key)
                .and_then(Value::as_str)
                .is_some_and(|s| step_ids.contains(&s))
        };
        if !names_a_step("after") {
            return Err(format!("{place}: after must name a step of this flow"));
        }
        if !matches!(map.get("before"), None | Some(Value::Null)) && !names_a_step("before") {
            return Err(format!(
                "{place}: before must be null or name a step of this flow"
            ));
        }
        string(map, "text", &place, gate_text_ok)?;
    }
    Ok(id.to_string())
}

/// FR-119: the whole file. Both keys are optional; a flow's lists (`parts`, `agents`, `signals`, `gates`) may be left out.
pub fn validate(file: &Value) -> Result<(), String> {
    let map = object(file, &["flows", "projects"], "the file")?;
    let mut ids: Vec<String> = Vec::new();
    for (n, flow) in list(map, "flows", "the file", MAX_FLOWS)?
        .iter()
        .enumerate()
    {
        let id = check_flow(flow, n + 1)?;
        if ids.contains(&id) {
            return Err(format!("flow {id}: the id is used twice"));
        }
        ids.push(id);
    }
    if let Some(projects) = map.get("projects") {
        let projects = projects.as_object().ok_or("projects must be an object")?;
        for (repo, flow) in projects {
            if !repo_ok(repo) {
                return Err("projects: a repo name is not valid".into());
            }
            let known = flow
                .as_str()
                .is_some_and(|f| flow_ids().contains(&f) || ids.iter().any(|i| i == f));
            if !known {
                return Err("projects: a repo must name an existing flow".into());
            }
        }
    }
    if normalize(file).to_string().len() > MAX_FILE {
        return Err(format!("the file would be over {} KiB", MAX_FILE / 1024));
    }
    Ok(())
}

/// A valid file in the full served shape: both keys, every list present, `before` null when left out.
fn normalize(file: &Value) -> Value {
    let list = |v: &Value, key: &str| v.get(key).cloned().unwrap_or_else(|| json!([]));
    let flows: Vec<Value> = file["flows"]
        .as_array()
        .map(|flows| {
            flows
                .iter()
                .map(|flow| {
                    let steps: Vec<Value> = flow["steps"].as_array().map_or_else(Vec::new, |steps| {
                        steps
                            .iter()
                            .map(|s| {
                                let signals = &s["signals"];
                                json!({
                                    "id": s["id"], "name": s["name"],
                                    "parts": list(s, "parts"), "agents": list(s, "agents"),
                                    "signals": {
                                        "stages": list(signals, "stages"), "skills": list(signals, "skills"),
                                        "agents": list(signals, "agents"), "tools": list(signals, "tools"),
                                        "commands": list(signals, "commands"),
                                    },
                                })
                            })
                            .collect()
                    });
                    let gates: Vec<Value> = flow["gates"].as_array().map_or_else(Vec::new, |gates| {
                        gates
                            .iter()
                            .map(|g| json!({"after": g["after"], "before": g["before"], "text": g["text"]}))
                            .collect()
                    });
                    json!({"id": flow["id"], "name": flow["name"], "steps": steps, "gates": gates})
                })
                .collect()
        })
        .unwrap_or_default();
    let projects = file.get("projects").cloned().unwrap_or_else(|| json!({}));
    json!({"flows": flows, "projects": projects})
}

/// Reads and checks `flows.json` in `dir`: `Ok(None)` when there is none, else the file in the full served shape. The error
/// is one line and never carries the file's text. A symlink, anything but a regular file, a file over [`MAX_FILE`], text that
/// is not JSON, or a file that fails [`validate`] is an error.
pub fn read_file(dir: &Path) -> Result<Option<Value>, String> {
    let path = dir.join(OWN_FILE);
    let meta = match fs::symlink_metadata(&path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("flows.json cannot be read".into()),
    };
    if !meta.is_file() {
        return Err("flows.json is not a regular file".into());
    }
    let too_big = || format!("flows.json is over {} KiB", MAX_FILE / 1024);
    if meta.len() > MAX_FILE as u64 {
        return Err(too_big());
    }
    let mut bytes = Vec::new();
    File::open(&path)
        .and_then(|f| f.take(MAX_FILE as u64 + 1).read_to_end(&mut bytes))
        .map_err(|_| "flows.json cannot be read".to_string())?;
    if bytes.len() > MAX_FILE {
        return Err(too_big());
    }
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&bytes);
    let file: Value =
        serde_json::from_slice(bytes).map_err(|_| "flows.json is not valid JSON".to_string())?;
    validate(&file).map_err(|e| format!("flows.json is not valid: {e}"))?;
    Ok(Some(normalize(&file)))
}

/// The owner's flows and repo map from `dir/flows.json`; with no file, none; with a refused file, none and the reason.
pub fn own_flows(dir: &Path) -> Own {
    match read_file(dir) {
        Ok(None) => (Vec::new(), Map::new(), None),
        Ok(Some(file)) => split(&file),
        Err(error) => (Vec::new(), Map::new(), Some(error)),
    }
}

/// A file in the served shape, taken apart.
pub fn split(file: &Value) -> Own {
    let flows = file["flows"].as_array().cloned().unwrap_or_default();
    let projects = file["projects"].as_object().cloned().unwrap_or_default();
    (flows, projects, None)
}

/// The file with no flow and no repo.
pub fn empty_file() -> Value {
    json!({"flows": [], "projects": {}})
}

/// `PUT /api/kit/flows/{id}`: `current` with `flow` created or replaced. `id` is the path's; the flow's own must equal it.
pub fn put_flow(current: &Value, id: &str, flow: &Value) -> Result<Value, String> {
    if flow.get("id").and_then(Value::as_str) != Some(id) {
        return Err("the id in the body must equal the id in the path".into());
    }
    let mut next = current.clone();
    let flows = next["flows"]
        .as_array_mut()
        .ok_or("the file has no flows")?;
    match flows.iter_mut().find(|f| f["id"] == id) {
        Some(slot) => *slot = flow.clone(),
        None => flows.push(flow.clone()),
    }
    validate(&next)?;
    Ok(normalize(&next))
}

/// `DELETE /api/kit/flows/{id}`: `current` without the flow and without the repos that used it; `None` when there is no
/// such own flow.
pub fn delete_flow(current: &Value, id: &str) -> Option<Value> {
    let mut next = current.clone();
    let flows = next["flows"].as_array_mut()?;
    let at = flows.iter().position(|f| f["id"] == id)?;
    flows.remove(at);
    if let Some(projects) = next["projects"].as_object_mut() {
        projects.retain(|_, flow| flow != id);
    }
    Some(next)
}

/// `PUT /api/kit/flow-projects`: `current` with its repo map replaced by `projects`.
pub fn set_projects(current: &Value, projects: &Value) -> Result<Value, String> {
    let mut next = current.clone();
    next["projects"] = projects.clone();
    validate(&next)?;
    Ok(normalize(&next))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FR-083 (`PRD.md`), as written there: the fixed stage map, in the table's own order.
    const FR_083: [(&str, &[&str]); 7] = [
        ("0.5", &["brainstorming", "ideate"]),
        ("1", &["git-guardrails-claude-code", "map-codebase"]),
        ("1.5", &["craft-agent"]),
        ("2", &["grill-with-docs", "to-issues"]),
        (
            "3",
            &[
                "tdd",
                "bugfix",
                "diagnose",
                "craft-spawn-prompt",
                "migration-safety",
            ],
        ),
        (
            "4",
            &[
                "code-review",
                "security-review",
                "blast-radius",
                "html-report",
            ],
        ),
        ("5", &["verify", "ship", "delivery-report"]),
    ];

    const NONE_YET: Seen<'static> = Seen {
        agent: "main session",
        stage: None,
        call: None,
    };

    fn agent(name: &str) -> Seen<'_> {
        Seen {
            agent: name,
            ..NONE_YET
        }
    }

    fn calling<'a>(name: &'a str, tool: &'a str, label: Option<&'a str>) -> Seen<'a> {
        Seen {
            agent: name,
            call: Some((tool, label)),
            ..NONE_YET
        }
    }

    /// T113 AC 3: easy-kit, in order: the agent's own stage; its type when exactly one step lists it; the session's stage
    /// (also for a type on several steps, which cannot tell the steps apart); none.
    #[test]
    fn place_on_easy_kit_goes_by_own_stage_then_type_then_session_stage() {
        let kit = |me: &Seen, session: Option<&'static str>| place("easy-kit", me, session, None);
        let own = Seen {
            stage: Some("1.5"),
            ..agent("backend-developer")
        };
        assert_eq!(
            kit(&own, Some("4")),
            Some("1"),
            "own stage beats type and session"
        );
        assert_eq!(kit(&agent("backend-developer"), Some("4")), Some("3"));
        assert_eq!(
            kit(&agent("backend-implementer"), None),
            Some("3"),
            "the page's role()"
        );
        // a type on several steps (steps 1 and 3; 4 and 5) goes to the session's stage step, never "the first listed"
        assert_eq!(kit(&agent("common-infrastructure"), Some("3")), Some("3"));
        assert_eq!(kit(&agent("common-infrastructure"), Some("1.5")), Some("1"));
        assert_eq!(
            kit(&agent("common-infrastructure"), Some("4")),
            Some("4"),
            "the session is on a step that does not list the type: still the session's"
        );
        assert_eq!(
            kit(&agent("common-infrastructure"), None),
            None,
            "no session stage"
        );
        assert_eq!(kit(&agent("qa-expert"), None), None);
        assert_eq!(kit(&agent("qa-expert"), Some("3")), Some("3"));
        assert_eq!(kit(&agent("qa-expert"), Some("5")), Some("5"));
        assert_eq!(kit(&agent("qa-expert"), Some("4")), Some("4"));
        assert_eq!(kit(&agent("qa-expert"), Some("2")), Some("2"));
        assert_eq!(
            kit(&agent("Explore"), Some("2")),
            Some("2"),
            "unknown type: the session's stage"
        );
        assert_eq!(kit(&agent("general-purpose"), Some("0.5")), Some("0"));
        assert_eq!(kit(&agent("sub-agent"), Some("1.5")), Some("1"));
        assert_eq!(kit(&NONE_YET, Some("5")), Some("5"));
        assert_eq!(kit(&agent("Explore"), None), None, "no stage, no signal");
        assert_eq!(kit(&NONE_YET, None), None);
    }

    /// T113: what decided a placement (its time is the earliest the agent can be said to be at the step), and what is
    /// "the same node" for two calls.
    #[test]
    fn place_why_names_the_cause_and_call_steps_the_node() {
        let me = Seen {
            stage: Some("3"),
            ..agent("main session")
        };
        assert_eq!(
            place_why("easy-kit", &me, Some("4"), None),
            Some(("3", Why::OwnStage))
        );
        assert_eq!(
            place_why("easy-kit", &agent("backend-developer"), Some("4"), None),
            Some(("3", Why::Type))
        );
        assert_eq!(
            place_why("easy-kit", &agent("qa-expert"), Some("5"), None),
            Some(("5", Why::SessionStage))
        );
        let edit = calling("main session", "Edit", None);
        assert_eq!(
            place_why("plain", &edit, None, None),
            Some(("change", Why::OwnCall))
        );
        assert_eq!(
            place_why("plain", &agent("Plan"), None, None),
            Some(("plan", Why::Type))
        );
        assert_eq!(
            place_why("plain", &agent("x"), None, Some(&edit)),
            Some(("change", Why::SessionCall))
        );
        let node = |tool, label| call_steps("main session", tool, label);
        assert_eq!(node("Edit", None), node("Write", None));
        assert_ne!(node("Edit", None), node("Read", None));
        assert_ne!(node("Bash", Some("cargo")), node("Bash", Some("git")));
    }

    /// T113 AC 3 / the page's extra node: a stage no step holds is its own id.
    #[test]
    fn a_stage_no_step_holds_is_its_own_id() {
        assert_eq!(kit_step("3"), "3");
        assert_eq!(kit_step("1.5"), "1");
        assert_eq!(kit_step("9"), "9");
    }

    /// T113 AC 4: plain, the page's rule: the agent's newest matching call (a tool, a Bash first word, a type), else the
    /// session's newest match, else none.
    #[test]
    fn place_on_plain_goes_by_the_newest_matching_call_then_the_session() {
        let plain = |me: &Seen, newest: Option<&Seen>| place("plain", me, Some("4"), newest);
        assert_eq!(
            plain(&calling("main session", "Read", None), None),
            Some("understand")
        );
        assert_eq!(
            plain(&calling("main session", "TodoWrite", None), None),
            Some("plan")
        );
        assert_eq!(
            plain(&calling("main session", "MultiEdit", None), None),
            Some("change")
        );
        assert_eq!(
            plain(&calling("main session", "Bash", Some("cargo")), None),
            Some("check")
        );
        assert_eq!(
            plain(&calling("main session", "Bash", Some("git")), None),
            Some("ship")
        );
        assert_eq!(
            plain(&calling("main session", "Bash", Some("ls")), None),
            None,
            "no step lists `ls`"
        );
        assert_eq!(
            plain(&calling("main session", "Skill", Some("tdd")), None),
            None,
            "skills are not plain signals"
        );
        // a type alone is a signal; a call matches by tool first, in step order (the page's `find`)
        assert_eq!(plain(&agent("Plan"), None), Some("plan"));
        assert_eq!(
            plain(&calling("Plan", "Read", None), None),
            Some("understand")
        );
        assert_eq!(
            plain(&calling("Plan", "Skill", Some("x")), None),
            Some("plan")
        );
        // no call of its own: the session's newest match
        let edit = calling("backend-developer", "Edit", None);
        assert_eq!(plain(&agent("reviewer"), Some(&edit)), Some("change"));
        assert_eq!(plain(&agent("reviewer"), None), None);
        assert_eq!(place("no-such-flow", &edit, None, None), None);
    }

    /// Only a call that points at a step is kept as an agent's newest (and a type is no signal while it is unknown).
    #[test]
    fn only_a_call_that_matches_a_non_kit_step_is_kept() {
        assert!(call_matters("main session", "Edit", None));
        assert!(call_matters("main session", "Bash", Some("git")));
        assert!(
            call_matters("Plan", "Skill", Some("x")),
            "the agent type alone"
        );
        assert!(!call_matters("main session", "Bash", Some("ls")));
        assert!(!call_matters("main session", "Bash", None));
        assert!(!call_matters("sub-agent", "Skill", Some("code-review")));
        assert!(!call_matters("main session", "mcp__x__y", None));
    }

    /// T113: the flows `agents` carries a step for are the route's, in its order; easy-kit once a stage is known.
    #[test]
    fn the_flow_ids_are_the_routes_and_a_known_stage_picks_easy_kit() {
        let body = json();
        let ids: Vec<&str> = body["flows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["id"].as_str().unwrap())
            .collect();
        assert_eq!(flow_ids().as_slice(), ids.as_slice());
        assert_eq!(home_flow(Some("3")), "easy-kit");
        assert_eq!(home_flow(None), "plain");
    }

    #[test]
    fn a_role_has_no_suffix_and_no_case() {
        assert_eq!(role("Backend-Implementer"), "backend");
        assert_eq!(role("backend-developer"), "backend");
        assert_eq!(role("QA-Automation"), "qa");
        assert_eq!(role("developer"), "developer", "all noise: keep the words");
        assert_eq!(role("common-infrastructure"), "common-infrastructure");
    }

    fn flow(body: &Value, id: &str) -> Value {
        body["flows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["id"] == id)
            .unwrap_or_else(|| panic!("no flow {id}"))
            .clone()
    }

    fn strings(v: &Value) -> Vec<&str> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|s| s.as_str().unwrap())
            .collect()
    }

    /// T108 AC 1: two flows in order, every flow and step has its keys, `signals` has all five arrays.
    #[test]
    fn the_route_answers_two_flows_each_with_the_whole_shape() {
        let body = json();
        assert_eq!(body["projects"], serde_json::json!({}));
        let flows = body["flows"].as_array().unwrap();
        let ids: Vec<_> = flows.iter().map(|f| f["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["easy-kit", "plain"]);
        assert_eq!(flows[0]["name"], "Easy kit");
        assert_eq!(flows[1]["name"], "Plain prompts (no kit)");
        for flow in flows {
            assert!(flow["gates"].is_array());
            for step in flow["steps"].as_array().unwrap() {
                for key in ["id", "name"] {
                    assert!(step[key].is_string(), "{step}");
                }
                for key in ["parts", "agents"] {
                    assert!(step[key].is_array(), "{step}");
                }
                for key in ["stages", "skills", "agents", "tools", "commands"] {
                    assert!(step["signals"][key].is_array(), "{key} in {step}");
                }
            }
        }
    }

    /// T108 AC 2: easy-kit is the kit's latest six steps with their parts, agents and gates.
    #[test]
    fn easy_kit_is_the_six_steps_of_the_latest_pipeline_with_the_gates() {
        let kit = flow(&json(), "easy-kit");
        let steps = kit["steps"].as_array().unwrap();
        let got: Vec<_> = steps
            .iter()
            .map(|s| (s["id"].as_str().unwrap(), s["name"].as_str().unwrap()))
            .collect();
        assert_eq!(
            got,
            [
                ("0", "Stage 0 · Define"),
                ("1", "Stage 1 · Set up"),
                ("2", "Stage 2 · Plan"),
                ("3", "Stage 3 · Execute"),
                ("4", "Stage 4 · Review"),
                ("5", "Stage 5 · Integrate"),
            ]
        );
        let parts: Vec<_> = steps.iter().map(|s| strings(&s["parts"])).collect();
        assert_eq!(parts[0], ["Requirements", "Grilling", "Direction"]);
        assert_eq!(parts[1], ["Environment", "Agent team"]);
        assert!(parts[2..].iter().all(|p| p.is_empty()));
        let agents: Vec<_> = steps.iter().map(|s| strings(&s["agents"])).collect();
        assert_eq!(agents[0], ["Supervisor"]);
        assert_eq!(agents[1], ["Supervisor", "common-infrastructure"]);
        assert_eq!(agents[2], ["Supervisor"]);
        assert_eq!(
            agents[3],
            [
                "common-infrastructure",
                "backend-developer",
                "frontend-developer"
            ]
        );
        assert_eq!(agents[4], ["Supervisor", "qa-expert"]);
        assert_eq!(agents[5], ["qa-expert", "Supervisor"]);
        // signals.agents: the sub-agent types only, never the Supervisor; tools and commands empty
        assert_eq!(
            strings(&steps[1]["signals"]["agents"]),
            ["common-infrastructure"]
        );
        assert!(steps[0]["signals"]["agents"].as_array().unwrap().is_empty());
        for step in steps {
            assert!(step["signals"]["tools"].as_array().unwrap().is_empty());
            assert!(step["signals"]["commands"].as_array().unwrap().is_empty());
        }
        let stages: Vec<_> = steps
            .iter()
            .map(|s| strings(&s["signals"]["stages"]))
            .collect();
        assert_eq!(
            stages,
            [
                vec!["0.5"],
                vec!["1", "1.5"],
                vec!["2"],
                vec!["3"],
                vec!["4"],
                vec!["5"]
            ]
        );
        let gates: Vec<_> = kit["gates"]
            .as_array()
            .unwrap()
            .iter()
            .map(|g| (g["after"].clone(), g["before"].clone(), g["text"].clone()))
            .collect();
        let want = [
            ("2", Some("3"), "No TASK_GUIDE, no Stage 3"),
            ("3", Some("4"), "Ready for Review starts the reviews"),
            ("4", Some("5"), "Reviews before verify"),
            ("5", None, "Verify passes before merge"),
        ];
        assert_eq!(gates.len(), want.len());
        for (got, (after, before, text)) in gates.iter().zip(want) {
            assert_eq!(got.0, after);
            assert_eq!(got.1, serde_json::json!(before));
            assert_eq!(got.2, text);
        }
    }

    /// T108 AC 2, both ways: `stage_of(skill) == Some(id)` exactly when the skill is in `signals.skills` of the step whose
    /// `signals.stages` holds `id`; and the union of the steps' stages is exactly the FR-083 ids.
    #[test]
    fn the_route_and_the_live_stage_map_are_the_same_table_both_ways() {
        let kit = flow(&json(), "easy-kit");
        let steps = kit["steps"].as_array().unwrap();
        let step_of = |id: &str| {
            steps
                .iter()
                .find(|s| strings(&s["signals"]["stages"]).contains(&id))
                .unwrap_or_else(|| panic!("no step holds stage {id}"))
        };
        let union: Vec<&str> = steps
            .iter()
            .flat_map(|s| strings(&s["signals"]["stages"]))
            .collect();
        assert_eq!(union, FR_083.map(|(id, _)| id));
        // route -> live
        let mut listed = 0;
        for step in steps {
            let stages = strings(&step["signals"]["stages"]);
            for skill in strings(&step["signals"]["skills"]) {
                listed += 1;
                let id = crate::live::stage_of(skill).unwrap_or_else(|| panic!("{skill} unmapped"));
                assert!(stages.contains(&id), "{skill} -> {id} not in {stages:?}");
            }
        }
        // live (FR-083, as written in the PRD) -> route
        let mut fr_083 = 0;
        for (id, skills) in FR_083 {
            for skill in skills {
                fr_083 += 1;
                assert_eq!(crate::live::stage_of(skill), Some(id), "{skill}");
                assert!(
                    strings(&step_of(id)["signals"]["skills"]).contains(skill),
                    "{skill} missing from the step of stage {id}"
                );
            }
        }
        assert_eq!(listed, fr_083, "a skill listed twice or not in FR-083");
        assert_eq!(crate::live::stage_of("not-a-kit-skill"), None);
    }

    /// T108 AC 3: plain is a session with no kit, five steps, the FR-117 signals, no gate.
    #[test]
    fn plain_is_five_steps_from_tools_agents_and_bash_first_words() {
        let plain = flow(&json(), "plain");
        let steps = plain["steps"].as_array().unwrap();
        let got: Vec<_> = steps
            .iter()
            .map(|s| (s["id"].as_str().unwrap(), s["name"].as_str().unwrap()))
            .collect();
        assert_eq!(
            got,
            [
                ("understand", "Understand"),
                ("plan", "Plan"),
                ("change", "Change"),
                ("check", "Check"),
                ("ship", "Ship")
            ]
        );
        let sig = |i: usize, k: &str| strings(&steps[i]["signals"][k]);
        assert_eq!(
            sig(0, "tools"),
            ["Read", "Grep", "Glob", "WebSearch", "WebFetch"]
        );
        assert_eq!(sig(0, "agents"), ["Explore"]);
        assert_eq!(strings(&steps[0]["agents"]), ["Explore"]);
        assert_eq!(
            sig(1, "tools"),
            ["EnterPlanMode", "ExitPlanMode", "TodoWrite"]
        );
        assert_eq!(sig(1, "agents"), ["Plan"]);
        assert_eq!(strings(&steps[1]["agents"]), ["Plan"]);
        assert_eq!(
            sig(2, "tools"),
            ["Edit", "Write", "MultiEdit", "NotebookEdit"]
        );
        assert_eq!(
            sig(3, "commands"),
            [
                "cargo", "npm", "npx", "pnpm", "yarn", "pytest", "python", "python3", "go", "make",
                "uv", "jest", "vitest"
            ]
        );
        assert_eq!(sig(4, "commands"), ["git", "gh"]);
        for i in [2, 3, 4] {
            assert!(steps[i]["agents"].as_array().unwrap().is_empty());
            assert!(sig(i, "agents").is_empty());
        }
        for step in steps {
            assert!(step["parts"].as_array().unwrap().is_empty());
            assert!(step["signals"]["stages"].as_array().unwrap().is_empty());
            assert!(step["signals"]["skills"].as_array().unwrap().is_empty());
        }
        assert!(plain["gates"].as_array().unwrap().is_empty());
    }

    /// T108 AC 3: every signal value passes the FR-081 label pattern, and no value sits in two steps of one flow
    /// (easy-kit's `agents` are the one exception by design: a sub-agent type works at more than one stage. A type on one
    /// step is placed there; a type on several easy-kit steps is placed on the session's stage step, T113).
    #[test]
    fn signal_values_match_the_label_pattern_and_belong_to_one_step() {
        let ok = |v: &str| {
            let b = v.as_bytes();
            !b.is_empty()
                && b.len() <= 64
                && b[0].is_ascii_alphanumeric()
                && b.iter()
                    .all(|c| c.is_ascii_alphanumeric() || b":._-".contains(c))
        };
        let body = json();
        for flow in body["flows"].as_array().unwrap() {
            let mut seen = std::collections::HashSet::new();
            for step in flow["steps"].as_array().unwrap() {
                for key in ["stages", "skills", "agents", "tools", "commands"] {
                    for value in strings(&step["signals"][key]) {
                        assert!(ok(value), "{value} fails the label pattern");
                        if flow["id"] == "easy-kit" && key == "agents" {
                            continue;
                        }
                        assert!(
                            seen.insert((key, value)),
                            "{key} {value} is in two steps of {}",
                            flow["id"]
                        );
                    }
                }
            }
        }
        // in plain, the five kinds share one namespace too: a tool is never also a command
        let mut all = std::collections::HashSet::new();
        for step in flow(&body, "plain")["steps"].as_array().unwrap() {
            for key in ["stages", "skills", "agents", "tools", "commands"] {
                for value in strings(&step["signals"][key]) {
                    assert!(all.insert(value.to_string()), "{value} twice in plain");
                }
            }
        }
    }

    // ---- T109 (FR-119): own flows ----

    fn own(id: &str) -> Value {
        json!({"id": id, "name": "Mine", "steps": [{"id": "a", "name": "A"}, {"id": "b", "name": "B"}],
               "gates": [{"after": "a", "text": "go"}]})
    }

    /// T109 AC 1 and 2: lists may be left out, and the served shape has them all (a gate's `before` is null).
    #[test]
    fn a_flow_with_its_lists_left_out_is_served_in_the_full_shape() {
        let file = json!({"flows": [own("mine")]});
        validate(&file).unwrap();
        let (flows, projects, error) = split(&normalize(&file));
        assert!(projects.is_empty() && error.is_none());
        let step = &flows[0]["steps"][0];
        assert_eq!(step["parts"], json!([]));
        assert_eq!(step["agents"], json!([]));
        for kind in ["stages", "skills", "agents", "tools", "commands"] {
            assert_eq!(step["signals"][kind], json!([]), "{kind}");
        }
        assert_eq!(
            flows[0]["gates"][0],
            json!({"after": "a", "before": null, "text": "go"})
        );
    }

    /// T109 AC 2: a name takes spaces and `·`, an id and a signal do not; no error echoes what it was given.
    #[test]
    fn names_take_spaces_and_a_dot_but_ids_and_signals_do_not_and_errors_name_no_input() {
        let mut flow = own("mine");
        flow["name"] = json!("Stage 1 · Set up");
        validate(&json!({"flows": [flow]})).unwrap();
        for (path, value) in [("/id", "my flow"), ("/steps/0/id", "a b"), ("/name", "·x")] {
            let mut flow = own("mine");
            *flow.pointer_mut(path).unwrap() = json!(value);
            let error = validate(&json!({"flows": [flow]})).unwrap_err();
            assert!(!error.contains(value) && !error.contains('\n'), "{error}");
        }
        let mut flow = own("mine");
        flow["SECRET"] = json!(1);
        assert!(
            !validate(&json!({"flows": [flow]}))
                .unwrap_err()
                .contains("SECRET")
        );
    }

    /// T109 AC 3: put creates then replaces in place; delete drops the flow and the repos using it.
    #[test]
    fn put_replaces_in_place_and_delete_takes_the_repos_with_it() {
        let file = put_flow(&empty_file(), "one", &own("one")).unwrap();
        let file = put_flow(&file, "two", &own("two")).unwrap();
        let mut renamed = own("one");
        renamed["name"] = json!("Renamed");
        let file = put_flow(&file, "one", &renamed).unwrap();
        assert_eq!(file["flows"][0]["name"], "Renamed");
        assert_eq!(file["flows"][1]["id"], "two");
        assert!(
            put_flow(&file, "other", &own("one")).is_err(),
            "id must equal the path's"
        );
        let file = set_projects(&file, &json!({"r1": "one", "r2": "two", "r3": "plain"})).unwrap();
        let file = delete_flow(&file, "one").unwrap();
        assert_eq!(file["projects"], json!({"r2": "two", "r3": "plain"}));
        assert!(delete_flow(&file, "one").is_none());
        assert!(delete_flow(&file, "plain").is_none());
        assert!(set_projects(&file, &json!({"r": "one"})).is_err());
    }
}
