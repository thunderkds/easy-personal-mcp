//! T167 (FR-120): the names the app already knows, offered by the flow editor's pick-or-type fields beside the values of
//! the flows: `GET /api/kit/flow-names`. Read-only: the store is read through a read-only connection, the live tail's
//! buffered events are given by the caller, and nothing is written.

use crate::secret::looks_secret;
use crate::workflow::{self, SIGNAL_KINDS};
use rusqlite::Connection;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap};

/// The most names one kind sends.
pub const MAX_NAMES: usize = 200;

/// The body of `GET /api/kit/flow-names`: `{stages, skills, agents, tools, commands}`. `store`: `None` when there is no
/// store yet; `live`: the live tail's buffered events (`LiveTail::events_since(0)`).
pub fn flow_names(store: Option<&Connection>, live: &[Value]) -> rusqlite::Result<Value> {
    let mut found: BTreeMap<&str, HashMap<String, u64>> =
        SIGNAL_KINDS.iter().map(|&k| (k, HashMap::new())).collect();
    let mut add = |kind: &str, name: &str, uses: u64| {
        // the live tail's placeholders (`sub-agent`, `main session`) are no sub-agent type a step can match
        if kind == "agents" && !workflow::is_type(name) {
            return;
        }
        if let Some(seen) = found.get_mut(kind) {
            let n = seen.entry(name.to_owned()).or_insert(0);
            *n = n.saturating_add(uses);
        }
    };
    // the kit's built-in flows: always kept
    for flow in workflow::json()["flows"].as_array().into_iter().flatten() {
        for step in flow["steps"].as_array().into_iter().flatten() {
            for kind in SIGNAL_KINDS {
                for name in step["signals"][kind].as_array().into_iter().flatten() {
                    if let Some(name) = name.as_str() {
                        add(kind, name, u64::MAX);
                    }
                }
            }
        }
    }
    // the live tail: a call's tool, a Skill call's skill, an Agent or Task call's type, a Bash call's first word, a
    // stream's type
    for event in live {
        if event["kind"] == "tool_use"
            && let Some(tool) = event["tool"].as_str()
        {
            add("tools", tool, 1);
        }
        if let Some(label) = event["label"].as_str() {
            let kind = match event["tool"].as_str() {
                Some("Skill") => Some("skills"),
                Some("Agent" | "Task") => Some("agents"),
                Some("Bash") => Some("commands"),
                _ => None,
            };
            if let Some(kind) = kind {
                add(kind, label, 1);
            }
        }
        if let Some(agent) = event["agent"].as_str() {
            add("agents", agent, 1);
        }
    }
    // the store: the tool names of each event, the first words of Bash commands (`tool_signals` kind `bash`)
    if let Some(conn) = store {
        let mut rows = conn.prepare(
            "SELECT tool_names, COUNT(*) FROM events WHERE tool_names IS NOT NULL GROUP BY tool_names",
        )?;
        for row in rows.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))? {
            let (tools, uses) = row?;
            for tool in tools.split(',') {
                add("tools", tool, uses.unsigned_abs());
            }
        }
        let mut rows = conn.prepare(
            "SELECT value, COUNT(*) FROM tool_signals WHERE kind = 'bash' GROUP BY value",
        )?;
        for row in rows.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))? {
            let (word, uses) = row?;
            add("commands", &word, uses.unsigned_abs());
        }
    }
    let body: Map<String, Value> = found
        .into_iter()
        .map(|(kind, seen)| (kind.to_owned(), json!(kept(seen))))
        .collect();
    Ok(Value::Object(body))
}

/// The names a flow may hold and that look like no secret: the [`MAX_NAMES`] most used (ties by name), sorted.
fn kept(seen: HashMap<String, u64>) -> Vec<String> {
    let mut names: Vec<(String, u64)> = seen
        .into_iter()
        .filter(|(name, _)| workflow::label_ok(name) && !looks_secret(name))
        .collect();
    names.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    names.truncate(MAX_NAMES);
    let mut names: Vec<String> = names.into_iter().map(|(name, _)| name).collect();
    names.sort();
    names
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::writer::SCHEMA_V11;
    use serde_json::json;

    fn store() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(SCHEMA_V11).unwrap();
        conn
    }

    fn event(conn: &Connection, at: i64, tools: &str) {
        conn.execute(
            "INSERT INTO events (machine_id, source, source_path, inode, byte_offset, abstained, tool_names) \
             VALUES ('m', 'claude_code', 'f.jsonl', 1, ?1, 0, ?2)",
            rusqlite::params![at, tools],
        )
        .unwrap();
    }

    fn signal(conn: &Connection, at: i64, kind: &str, value: &str) {
        conn.execute(
            "INSERT INTO tool_signals (machine_id, source_path, inode, byte_offset, kind, value) \
             VALUES ('m', 'f.jsonl', 1, ?1, ?2, ?3)",
            rusqlite::params![at, kind, value],
        )
        .unwrap();
    }

    fn call(tool: &str, label: Value, agent: Value) -> Value {
        json!({"kind": "tool_use", "tool": tool, "label": label, "agent": agent})
    }

    fn names(body: &Value, kind: &str) -> Vec<String> {
        body[kind]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_owned())
            .collect()
    }

    const SECRET: &str = "sk-abcdefghijklmnop";

    #[test]
    fn the_five_kinds_and_nothing_else() {
        let body = flow_names(None, &[]).unwrap();
        assert_eq!(
            body.as_object().unwrap().keys().collect::<Vec<_>>(),
            ["agents", "commands", "skills", "stages", "tools"]
        );
    }

    #[test]
    fn no_store_and_no_live_is_the_kits_built_in_names_only() {
        let body = flow_names(None, &[]).unwrap();
        assert!(names(&body, "stages").contains(&"0.5".to_owned()));
        assert!(names(&body, "skills").contains(&"brainstorming".to_owned()));
        assert!(names(&body, "commands").contains(&"cargo".to_owned()));
        // an empty store adds nothing
        assert_eq!(flow_names(Some(&store()), &[]).unwrap(), body);
    }

    #[test]
    fn seen_skills_agents_tools_and_commands_sorted_once_each_without_bad_or_secret_ones() {
        let conn = store();
        event(&conn, 1, "Read,Edit,mcp__easy-memory__memory_search");
        event(&conn, 2, "Edit,Bash,my tool");
        event(&conn, 3, &format!("Read,{SECRET}"));
        signal(&conn, 1, "bash", "zz-cmd");
        signal(&conn, 2, "bash", "aa-cmd");
        signal(&conn, 3, "domain", "example.com");
        signal(&conn, 4, "bash", SECRET);
        let live = [
            call("Skill", json!("zz-skill"), Value::Null),
            call("Skill", json!("aa-skill"), Value::Null),
            call("Skill", json!("mm-skill"), Value::Null),
            call("Skill", json!(SECRET), Value::Null),
            call("Agent", json!("zz-agent"), Value::Null),
            call("Task", json!("zz-agent"), json!("aa-agent")),
            call("Bash", json!("live-cmd"), Value::Null),
            call(
                "mcp__x__y",
                json!({"server": "x", "tool": "y"}),
                Value::Null,
            ),
            json!({"kind": "tool_result", "tool": null, "label": null, "agent": null}),
        ];
        let body = flow_names(Some(&conn), &live).unwrap();
        let builtin = flow_names(None, &[]).unwrap();
        let added = |kind: &str| -> Vec<String> {
            let kit = names(&builtin, kind);
            names(&body, kind)
                .into_iter()
                .filter(|n| !kit.contains(n))
                .collect()
        };
        assert_eq!(added("skills"), ["aa-skill", "mm-skill", "zz-skill"]);
        assert_eq!(added("agents"), ["aa-agent", "zz-agent"]);
        assert_eq!(
            added("tools"),
            [
                "Agent",
                "Bash",
                "Skill",
                "Task",
                "mcp__easy-memory__memory_search",
                "mcp__x__y"
            ]
        );
        assert_eq!(added("commands"), ["aa-cmd", "live-cmd", "zz-cmd"]);
        for kind in ["stages", "skills", "agents", "tools", "commands"] {
            let got = names(&body, kind);
            let mut sorted = got.clone();
            sorted.sort();
            sorted.dedup();
            assert_eq!(got, sorted, "{kind}: sorted, once each");
            assert!(!got.iter().any(|n| n.contains(' ')), "{kind}");
            assert!(!got.iter().any(|n| n == SECRET), "{kind}");
            assert!(!got.iter().any(|n| n == "example.com"), "{kind}");
        }
        assert!(names(&body, "tools").contains(&"Edit".to_owned()));
    }

    #[test]
    fn the_live_tails_placeholder_agent_names_are_no_sub_agent_type() {
        let live = [
            call("Read", Value::Null, json!("sub-agent")),
            call("Read", Value::Null, json!("main session")),
            call("Agent", json!("sub-agent"), Value::Null),
        ];
        let agents = names(&flow_names(None, &live).unwrap(), "agents");
        assert_eq!(agents, names(&flow_names(None, &[]).unwrap(), "agents"));
    }

    #[test]
    fn a_name_the_flow_check_refuses_is_left_out() {
        let conn = store();
        let long = "a".repeat(65);
        event(
            &conn,
            1,
            &format!("{long},-dash,ok.name,mcp__srv__{}", "t".repeat(60)),
        );
        let added: Vec<String> = names(&flow_names(Some(&conn), &[]).unwrap(), "tools")
            .into_iter()
            .filter(|n| !names(&flow_names(None, &[]).unwrap(), "tools").contains(n))
            .collect();
        assert_eq!(added, ["ok.name"]);
    }

    #[test]
    fn at_most_200_per_kind_the_most_used_kept() {
        let conn = store();
        for n in 0..250 {
            event(&conn, n, &format!("t{n:03}"));
        }
        // t249 is used three times: it is kept although it sorts last
        event(&conn, 1000, "t249");
        event(&conn, 1001, "t249");
        let tools = names(&flow_names(Some(&conn), &[]).unwrap(), "tools");
        assert_eq!(tools.len(), MAX_NAMES);
        assert!(tools.contains(&"t249".to_owned()));
        // the kit's own names are always kept
        for name in names(&flow_names(None, &[]).unwrap(), "tools") {
            assert!(tools.contains(&name), "{name}");
        }
    }
}
