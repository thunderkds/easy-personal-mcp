//! Repo add-ons (T175): the two MCP servers a workspace repo can turn on or off in its own `.mcp.json`, easy-ui and
//! easy-memory. Only these two; their entries are built here, never taken from a page.
//!
//! - easy-ui is a Docker container that answers MCP over HTTP (D3): its entry is the fixed `{"type": "http", "url": UI_URL}`.
//! - easy-memory is the program `easy-memory` (D4), found by the app: its entry is `{"type": "stdio", "command": <path>,
//!   "args": ["serve"]}`. With no program there is no entry, so it cannot be turned on.
//!
//! On and Off are `claude mcp add-json <name> <entry> --scope project` and `claude mcp remove <name> --scope project`, run by
//! the app with the repo as working folder (D1). This module only builds those argument lists and reads the state from the
//! text of the repo's `.mcp.json`; it reads and writes no file.

use serde_json::{Value, json};
use std::path::Path;

/// Where the easy-ui container answers (D3).
pub const UI_URL: &str = "http://localhost:8765/mcp";
/// The port of [`UI_URL`], checked on `127.0.0.1` to say whether the container runs.
pub const UI_PORT: u16 = 8765;
pub const UI: &str = "easy-ui";
pub const MEMORY: &str = "easy-memory";

/// One add-on: its `.mcp.json` name, what it adds, and the step that makes it usable when it is missing.
pub struct Addon {
    pub name: &'static str,
    pub about: &'static str,
    /// What the owner does by hand when it is not installed (easy-memory) or not running (easy-ui).
    pub missing_step: &'static str,
}

pub const ADDONS: [Addon; 2] = [
    Addon {
        name: UI,
        about: "Tests a web UI in a real browser and returns a report with screenshots.",
        missing_step: "Start the easy-ui container (see the easy-ui-mcp README); it answers on http://localhost:8765/mcp.",
    },
    Addon {
        name: MEMORY,
        about: "Lets a session search and read the notes easy-memory saved. Project scope adds only its tools: the hooks that save notes are not set here.",
        missing_step: "Install the easy-memory plugin, then link its bin/easy-memory into ~/.local/bin so this app finds it.",
    },
];

/// The add-on named `name`, if it is one of the two.
pub fn known(name: &str) -> Option<&'static Addon> {
    ADDONS.iter().find(|a| a.name == name)
}

/// The entry `name` gets in `.mcp.json`; `program` is the `easy-memory` the app found. None for an unknown name, and for
/// easy-memory with no program.
pub fn entry(name: &str, program: Option<&Path>) -> Option<Value> {
    match name {
        UI => Some(json!({"type": "http", "url": UI_URL})),
        MEMORY => Some(json!({"type": "stdio", "command": program?.to_str()?, "args": ["serve"]})),
        _ => None,
    }
}

/// `mcp add-json <name> <entry> --scope project`.
pub fn add_args(name: &str, entry: &Value) -> Vec<String> {
    [
        "mcp",
        "add-json",
        name,
        &entry.to_string(),
        "--scope",
        "project",
    ]
    .map(str::to_string)
    .to_vec()
}

/// `mcp remove <name> --scope project`.
pub fn remove_args(name: &str) -> Vec<String> {
    ["mcp", "remove", name, "--scope", "project"]
        .map(str::to_string)
        .to_vec()
}

/// What the repo's `.mcp.json` says about one add-on.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Found {
    /// No file, or no entry of that name.
    Off,
    /// The entry this app would write (its type, command, arguments and URL; other keys such as `env` are not compared).
    Same,
    /// An entry of that name that is not the one this app would write: set by hand.
    ByHand,
    /// The file is there but is not a JSON object with an object `mcpServers`.
    Unreadable,
}

impl Found {
    pub fn word(self) -> &'static str {
        match self {
            Found::Off => "off",
            Found::Same => "on",
            Found::ByHand => "on_by_hand",
            Found::Unreadable => "unreadable",
        }
    }
}

/// The state of `name` from the text of `.mcp.json` (`None`: there is no file); `want` is what [`entry`] gives.
pub fn found(text: Option<&str>, name: &str, want: Option<&Value>) -> Found {
    let Some(text) = text else {
        return Found::Off;
    };
    let Ok(Value::Object(file)) = serde_json::from_str::<Value>(text) else {
        return Found::Unreadable;
    };
    let servers = match file.get("mcpServers") {
        None => return Found::Off,
        Some(Value::Object(servers)) => servers,
        Some(_) => return Found::Unreadable,
    };
    match (servers.get(name), want) {
        (None, _) => Found::Off,
        (Some(have), Some(want)) if same(have, want) => Found::Same,
        (Some(_), _) => Found::ByHand,
    }
}

/// The keys that make two entries the same server; a missing `type` is `stdio`, as Claude Code reads it.
fn same(have: &Value, want: &Value) -> bool {
    let kind = |v: &Value| v.get("type").cloned().unwrap_or_else(|| json!("stdio"));
    kind(have) == kind(want)
        && ["command", "args", "url"]
            .iter()
            .all(|key| have.get(key) == want.get(key))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MEM: &str = "/home/x/.local/bin/easy-memory";

    #[test]
    fn only_the_two_add_ons_are_known() {
        assert_eq!(ADDONS.map(|a| a.name), ["easy-ui", "easy-memory"]);
        assert!(known("easy-ui").is_some() && known("easy-memory").is_some());
        for other in [
            "",
            "easy-verifier",
            "easy-personal",
            "EASY-UI",
            "easy-ui ",
            "../easy-ui",
        ] {
            assert!(known(other).is_none(), "{other:?}");
            assert_eq!(entry(other, Some(Path::new(MEM))), None, "{other:?}");
        }
    }

    #[test]
    fn easy_ui_is_the_fixed_http_entry_with_or_without_a_program() {
        let want = json!({"type": "http", "url": "http://localhost:8765/mcp"});
        assert_eq!(entry("easy-ui", None), Some(want.clone()));
        assert_eq!(entry("easy-ui", Some(Path::new(MEM))), Some(want));
    }

    #[test]
    fn easy_memory_runs_the_found_program_with_serve_and_has_no_entry_without_one() {
        assert_eq!(
            entry("easy-memory", Some(Path::new(MEM))),
            Some(json!({"type": "stdio", "command": MEM, "args": ["serve"]}))
        );
        assert_eq!(entry("easy-memory", None), None);
    }

    #[test]
    fn the_argument_lists_are_project_scope_and_the_entry_is_one_argument() {
        let e = entry("easy-memory", Some(Path::new("/a b/-x/easy-memory"))).unwrap();
        let args = add_args("easy-memory", &e);
        assert_eq!(args.len(), 6);
        assert_eq!(&args[..3], ["mcp", "add-json", "easy-memory"]);
        assert_eq!(serde_json::from_str::<Value>(&args[3]).unwrap(), e);
        assert_eq!(&args[4..], ["--scope", "project"]);
        assert_eq!(
            remove_args("easy-ui"),
            ["mcp", "remove", "easy-ui", "--scope", "project"]
        );
    }

    #[test]
    fn the_state_is_read_from_the_text_of_mcp_json() {
        let ui = entry("easy-ui", None).unwrap();
        let mem = entry("easy-memory", Some(Path::new(MEM))).unwrap();
        let file = |servers: Value| json!({ "mcpServers": servers }).to_string();
        // no file, no key, no entry
        assert_eq!(found(None, "easy-ui", Some(&ui)), Found::Off);
        assert_eq!(found(Some("{}"), "easy-ui", Some(&ui)), Found::Off);
        assert_eq!(
            found(Some(&file(json!({"other": {}}))), "easy-ui", Some(&ui)),
            Found::Off
        );
        // what the app writes, also with keys Claude Code may add
        assert_eq!(
            found(Some(&file(json!({"easy-ui": ui}))), "easy-ui", Some(&ui)),
            Found::Same
        );
        let with_env = json!({"type": "stdio", "command": MEM, "args": ["serve"], "env": {}});
        assert_eq!(
            found(
                Some(&file(json!({"easy-memory": with_env}))),
                "easy-memory",
                Some(&mem)
            ),
            Found::Same
        );
        let no_type = json!({"command": MEM, "args": ["serve"]});
        assert_eq!(
            found(
                Some(&file(json!({"easy-memory": no_type}))),
                "easy-memory",
                Some(&mem)
            ),
            Found::Same
        );
        // set by hand: another URL, another program, or a program the app cannot find now
        let elsewhere = json!({"type": "http", "url": "http://localhost:9999/mcp"});
        assert_eq!(
            found(
                Some(&file(json!({"easy-ui": elsewhere}))),
                "easy-ui",
                Some(&ui)
            ),
            Found::ByHand
        );
        let python = json!({"command": "/usr/bin/python3", "args": ["/x/easy_memory.py", "serve"]});
        assert_eq!(
            found(
                Some(&file(json!({"easy-memory": python}))),
                "easy-memory",
                Some(&mem)
            ),
            Found::ByHand
        );
        assert_eq!(
            found(
                Some(&file(json!({"easy-memory": mem}))),
                "easy-memory",
                None
            ),
            Found::ByHand
        );
        // not readable
        for bad in [
            "",
            "not json",
            "[]",
            "\"x\"",
            "{\"mcpServers\": []}",
            "{\"mcpServers\": 1}",
        ] {
            assert_eq!(
                found(Some(bad), "easy-ui", Some(&ui)),
                Found::Unreadable,
                "{bad:?}"
            );
        }
        assert_eq!(
            [Found::Off, Found::Same, Found::ByHand, Found::Unreadable].map(Found::word),
            ["off", "on", "on_by_hand", "unreadable"]
        );
    }
}
