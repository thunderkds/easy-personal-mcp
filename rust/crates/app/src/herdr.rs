//! T192 (FR-164): the herdr sink. herdr (a terminal workspace manager for coding agents) is where the owner works, so
//! the alerts that ask the owner to act (`plan_limit`, `limit_pace`, `session_runaway`) also go there as a herdr
//! notification, and every herdr workspace carries the plan-limit use as two display-only tokens (`ep_5h`, `ep_7d`).
//! The pane of an agent whose folder is a runaway session's project carries `ep_burn`. herdr already shows when an
//! agent waits or is done, so those alerts are not sent again.
//!
//! Only the installed `herdr` CLI is run, with a fixed argv and no shell: `api snapshot`, `notification show`,
//! `workspace report-metadata` and `pane report-metadata`, each for at most [`WAIT`]. The free values are an alert's
//! text (already NFR-002 safe), numbers, and the workspace and pane ids herdr gave, which must be plain labels. Tokens
//! expire after [`TTL_MS`], so they vanish when this program stops. herdr's config is never read or written. Without
//! `herdr` on `PATH`, or with `EASY_PERSONAL_HERDR=off`, there is no sink. A failure costs one log line per kind.

use crate::alerts::{Alert, RUNAWAY_STEP};
use easy_personal_core::accounts::LimitPercents;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

/// How long one herdr call may take.
const WAIT: Duration = Duration::from_secs(2);
/// The source name herdr keeps the tokens under.
const SOURCE: &str = "easy-personal";
/// Tokens expire after this long (milliseconds) unless sent again.
const TTL_MS: &str = "300000";
/// The workspace and pane tokens are worked out at most this often (seconds).
const REFRESH_S: i64 = 60;
/// Unchanged tokens are sent again after this long (seconds), well inside [`TTL_MS`].
const RESEND_S: i64 = 120;
/// herdr's caps on a notification's title and body (characters).
const TITLE: &str = "Easy Personal";
const BODY_MAX: usize = 240;
/// The alert kinds sent as a herdr notification.
pub(crate) const KINDS: [&str; 3] = ["plan_limit", "limit_pace", "session_runaway"];

/// Runs the herdr CLI. `run` answers its standard output when it ran and exited 0, `None` otherwise.
pub(crate) trait Herdr: Send {
    fn run(&mut self, args: &[&str]) -> Option<String>;
}

/// The installed `herdr`, found on `PATH` once.
pub(crate) struct SystemHerdr {
    exe: PathBuf,
    warned: HashSet<&'static str>,
}

impl SystemHerdr {
    /// The `herdr` on `search` (a `PATH` value), unless `off` is `off`.
    pub(crate) fn find(search: Option<&OsStr>, off: Option<&OsStr>) -> Option<SystemHerdr> {
        if off.is_some_and(|v| v == "off") {
            return None;
        }
        crate::claude_cli::which(search, "herdr").map(|exe| SystemHerdr {
            exe,
            warned: HashSet::new(),
        })
    }

    fn warn(&mut self, what: &'static str) {
        if self.warned.insert(what) {
            eprintln!("easy-personal: herdr {what} failed; alerts still go to the desktop");
        }
    }
}

impl Herdr for SystemHerdr {
    fn run(&mut self, args: &[&str]) -> Option<String> {
        let what = match args.first().copied() {
            Some("api") => "snapshot",
            Some("notification") => "notification",
            _ => "token report",
        };
        let child = Command::new(&self.exe)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .spawn();
        let ran = match child {
            Ok(child) => crate::claude_cli::finish(child, WAIT),
            Err(_) => {
                self.warn(what);
                return None;
            }
        };
        if ran.not_run || ran.code != 0 {
            self.warn(what);
            return None;
        }
        Some(ran.stdout)
    }
}

use std::os::unix::process::CommandExt;

/// The sink the alert engine owns: the herdr CLI and what was last sent.
pub(crate) struct Sink {
    herdr: Box<dyn Herdr>,
    last_refresh: Option<i64>,
    /// Per target (`ws:<id>` or `pane:<id>`): the tokens last sent and when.
    sent: HashMap<String, (String, i64)>,
    /// Panes that carry `ep_burn` now.
    burning: HashSet<String>,
}

/// A workspace or pane id as herdr gives it: a plain label that cannot be read as an option.
fn id(value: &Value) -> Option<&str> {
    let text = value.as_str()?;
    let ok = text.len() <= 64
        && text
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphanumeric())
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b":._-".contains(&b));
    ok.then_some(text)
}

/// The last folder name of a pane's `cwd`; `None` for `/` or an empty one.
fn folder(cwd: &str) -> Option<&str> {
    cwd.trim_end_matches('/')
        .rsplit('/')
        .next()
        .filter(|f| !f.is_empty())
}

fn percent(v: f64) -> String {
    format!("{:.0}%", v.clamp(0.0, 999.0))
}

impl Sink {
    pub(crate) fn new(herdr: Box<dyn Herdr>) -> Sink {
        Sink {
            herdr,
            last_refresh: None,
            sent: HashMap::new(),
            burning: HashSet::new(),
        }
    }

    /// The real sink, from `PATH` and `EASY_PERSONAL_HERDR`. Never in a test build: tests must not reach the owner's herdr.
    pub(crate) fn from_env() -> Option<Sink> {
        if cfg!(test) {
            return None;
        }
        let path = std::env::var_os("PATH");
        let off = std::env::var_os("EASY_PERSONAL_HERDR");
        SystemHerdr::find(path.as_deref(), off.as_deref()).map(|h| Sink::new(Box::new(h)))
    }

    /// One raised alert: a herdr notification for the kinds in [`KINDS`], nothing for the others.
    pub(crate) fn alert(&mut self, alert: &Alert) {
        if !KINDS.contains(&alert.kind) {
            return;
        }
        let body: String = alert.text.chars().take(BODY_MAX).collect();
        self.herdr.run(&[
            "notification",
            "show",
            TITLE,
            "--body",
            &body,
            "--sound",
            "request",
        ]);
    }

    /// The tokens, at most every [`REFRESH_S`]. `now` is seconds since the epoch; `rows` the newest plan-limit round
    /// (`None`: the limit tokens are left as they are); `live` the live snapshot (`None`: `ep_burn` is left as it is).
    pub(crate) fn refresh(
        &mut self,
        now: i64,
        rows: Option<&[LimitPercents]>,
        live: Option<&Value>,
    ) {
        if self
            .last_refresh
            .is_some_and(|last| now - last < REFRESH_S && now >= last)
        {
            return;
        }
        self.last_refresh = Some(now);
        let Some(out) = self.herdr.run(&["api", "snapshot"]) else {
            return;
        };
        let Ok(body) = serde_json::from_str::<Value>(&out) else {
            return;
        };
        let snapshot = &body["result"]["snapshot"];
        if let Some(rows) = rows {
            let top =
                |f: fn(&LimitPercents) -> Option<f64>| rows.iter().filter_map(f).reduce(f64::max);
            let mut tokens = Vec::new();
            tokens.extend(top(|r| r.five_h_pct).map(|v| format!("ep_5h={}", percent(v))));
            tokens.extend(top(|r| r.seven_d_pct).map(|v| format!("ep_7d={}", percent(v))));
            if !tokens.is_empty() {
                for ws in snapshot["workspaces"].as_array().into_iter().flatten() {
                    if let Some(ws) = id(&ws["workspace_id"]) {
                        self.send(now, "workspace", ws, &tokens);
                    }
                }
            }
        }
        if let Some(live) = live {
            let mut burn: HashMap<&str, i64> = HashMap::new();
            for s in live["sessions"].as_array().into_iter().flatten() {
                if let (Some(project), Some(calls)) =
                    (s["project"].as_str(), s["tool_calls"].as_i64())
                    && calls >= RUNAWAY_STEP
                {
                    let most = burn.entry(project).or_default();
                    *most = (*most).max(calls);
                }
            }
            let mut now_burning = HashSet::new();
            for agent in snapshot["agents"].as_array().into_iter().flatten() {
                let Some(pane) = id(&agent["pane_id"]) else {
                    continue;
                };
                let calls = agent["cwd"]
                    .as_str()
                    .and_then(folder)
                    .and_then(|f| burn.get(f));
                if let Some(&calls) = calls {
                    let token = format!("ep_burn={:.1}k calls", calls as f64 / 1000.0);
                    self.send(now, "pane", pane, &[token]);
                    now_burning.insert(pane.to_string());
                }
            }
            for pane in self.burning.difference(&now_burning) {
                self.herdr.run(&[
                    "pane",
                    "report-metadata",
                    pane,
                    "--source",
                    SOURCE,
                    "--clear-token",
                    "ep_burn",
                ]);
                self.sent.remove(&format!("pane:{pane}"));
            }
            self.burning = now_burning;
        }
    }

    /// Sends `tokens` to one workspace or pane, unless the same were sent less than [`RESEND_S`] ago.
    fn send(&mut self, now: i64, kind: &str, target: &str, tokens: &[String]) {
        let key = format!("{kind}:{target}");
        let joined = tokens.join("\n");
        if self
            .sent
            .get(&key)
            .is_some_and(|(last, when)| *last == joined && now - when < RESEND_S && now >= *when)
        {
            return;
        }
        // herdr 0.9.5 reads the target id first: with it last, `--source <ID>` is refused ("unknown option")
        let mut args = vec![
            kind,
            "report-metadata",
            target,
            "--source",
            SOURCE,
            "--ttl-ms",
            TTL_MS,
        ];
        for t in tokens {
            args.extend(["--token", t.as_str()]);
        }
        if self.herdr.run(&args).is_some() {
            self.sent.insert(key, (joined, now));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::{Arc, Mutex};

    /// Records every argv; answers `snapshot` to `api snapshot` and "" to the rest, or `None` for all when `down`.
    #[derive(Clone, Default)]
    struct Fake {
        calls: Arc<Mutex<Vec<Vec<String>>>>,
        snapshot: Arc<Mutex<String>>,
        down: bool,
    }
    impl Herdr for Fake {
        fn run(&mut self, args: &[&str]) -> Option<String> {
            self.calls
                .lock()
                .unwrap()
                .push(args.iter().map(|a| a.to_string()).collect());
            if self.down {
                return None;
            }
            Some(if args == ["api", "snapshot"] {
                self.snapshot.lock().unwrap().clone()
            } else {
                String::new()
            })
        }
    }
    impl Fake {
        fn with(snapshot: Value) -> Fake {
            let fake = Fake::default();
            *fake.snapshot.lock().unwrap() =
                json!({ "result": { "snapshot": snapshot } }).to_string();
            fake
        }
        fn calls(&self) -> Vec<String> {
            self.calls
                .lock()
                .unwrap()
                .iter()
                .map(|c| c.join(" "))
                .collect()
        }
        fn clear(&self) {
            self.calls.lock().unwrap().clear();
        }
    }

    fn alert(kind: &'static str, text: &str) -> Alert {
        Alert {
            t: 0,
            kind,
            text: text.into(),
            account: None,
            session: None,
            open: None,
        }
    }
    fn rows(five: Option<f64>, seven: Option<f64>) -> Vec<LimitPercents> {
        vec![
            LimitPercents {
                id: 1,
                five_h_pct: five,
                seven_d_pct: seven,
                ..Default::default()
            },
            LimitPercents {
                id: 2,
                five_h_pct: Some(10.0),
                seven_d_pct: Some(5.0),
                ..Default::default()
            },
        ]
    }
    fn layout() -> Value {
        json!({
            "workspaces": [{ "workspace_id": "wA" }, { "workspace_id": "wE" }, { "workspace_id": "--evil" }],
            "agents": [
                { "pane_id": "wA:p3M", "cwd": "/home/u/work/orderly", "workspace_id": "wA" },
                { "pane_id": "wE:p1", "cwd": "/home/u/work/web/", "workspace_id": "wE" },
                { "pane_id": "wE:p2", "cwd": "/", "workspace_id": "wE" },
            ],
        })
    }
    fn live(sessions: Value) -> Value {
        json!({ "sessions": sessions })
    }

    /// AC 1: the three kinds that ask the owner to act go to herdr as a notification; the others do not.
    #[test]
    fn only_the_act_kinds_are_notified() {
        let fake = Fake::default();
        let mut sink = Sink::new(Box::new(fake.clone()));
        for kind in [
            "session_waiting",
            "session_failing",
            "session_your_turn",
            "disk",
            "ram",
            "battery",
        ] {
            sink.alert(&alert(kind, "x"));
        }
        assert!(fake.calls().is_empty());
        sink.alert(&alert("limit_pace", "5-hour limit at 60 %"));
        sink.alert(&alert("plan_limit", "Plan limit 7-day at 91 % (account 1)"));
        sink.alert(&alert("session_runaway", &"y".repeat(500)));
        let calls = fake.calls.lock().unwrap().clone();
        assert_eq!(
            calls[0],
            [
                "notification",
                "show",
                "Easy Personal",
                "--body",
                "5-hour limit at 60 %",
                "--sound",
                "request"
            ]
        );
        assert_eq!(calls.len(), 3);
        assert_eq!(
            calls[2][4].chars().count(),
            240,
            "the body is cut to herdr's 240"
        );
    }

    /// AC 2: the highest use over accounts goes to every workspace with a plain id; an id that reads as an option is skipped.
    #[test]
    fn limit_tokens_go_to_every_workspace() {
        let fake = Fake::with(layout());
        let mut sink = Sink::new(Box::new(fake.clone()));
        sink.refresh(1_000, Some(&rows(Some(62.4), Some(39.6))), None);
        assert_eq!(
            fake.calls(),
            [
                "api snapshot",
                "workspace report-metadata wA --source easy-personal --ttl-ms 300000 --token ep_5h=62% --token ep_7d=40%",
                "workspace report-metadata wE --source easy-personal --ttl-ms 300000 --token ep_5h=62% --token ep_7d=40%",
            ]
        );
    }

    /// AC 2: at most one look a minute; unchanged tokens are sent again only after 2 min; a change is sent at once.
    #[test]
    fn tokens_are_sent_on_change_or_every_two_minutes() {
        let fake = Fake::with(layout());
        let mut sink = Sink::new(Box::new(fake.clone()));
        let r = rows(Some(62.0), Some(40.0));
        sink.refresh(1_000, Some(&r), None);
        fake.clear();
        sink.refresh(1_030, Some(&r), None);
        assert!(fake.calls().is_empty(), "inside a minute: no look");
        sink.refresh(1_060, Some(&r), None);
        assert_eq!(fake.calls(), ["api snapshot"], "unchanged, 60 s: not sent");
        fake.clear();
        sink.refresh(1_120, Some(&r), None);
        assert_eq!(fake.calls().len(), 3, "unchanged, 120 s: sent again");
        fake.clear();
        sink.refresh(1_180, Some(&rows(Some(63.0), Some(40.0))), None);
        assert_eq!(fake.calls().len(), 3, "changed: sent");
        assert!(fake.calls()[1].contains("ep_5h=63%"));
    }

    /// AC 2: no plan-limit reading (stale windows) sends no limit token.
    #[test]
    fn no_reading_sends_no_limit_token() {
        let fake = Fake::with(layout());
        let mut sink = Sink::new(Box::new(fake.clone()));
        sink.refresh(1_000, Some(&[]), None);
        sink.refresh(2_000, None, None);
        assert_eq!(fake.calls(), ["api snapshot", "api snapshot"]);
    }

    /// AC 3: a session past 1,000 tool calls marks the panes whose folder is its project; `/` never matches; the mark is
    /// cleared when no runaway session matches any more.
    #[test]
    fn burn_marks_the_matching_pane_and_clears_it() {
        let fake = Fake::with(layout());
        let mut sink = Sink::new(Box::new(fake.clone()));
        let busy = live(json!([
            { "session_id": "s1", "project": "orderly", "tool_calls": 2_049 },
            { "session_id": "s2", "project": "orderly", "tool_calls": 1_200 },
            { "session_id": "s3", "project": "web", "tool_calls": 999 },
            { "session_id": "s4", "project": "", "tool_calls": 5_000 },
        ]));
        sink.refresh(1_000, None, Some(&busy));
        assert_eq!(
            fake.calls(),
            [
                "api snapshot",
                "pane report-metadata wA:p3M --source easy-personal --ttl-ms 300000 --token ep_burn=2.0k calls",
            ]
        );
        fake.clear();
        sink.refresh(1_100, None, Some(&live(json!([]))));
        assert_eq!(
            fake.calls(),
            [
                "api snapshot",
                "pane report-metadata wA:p3M --source easy-personal --clear-token ep_burn",
            ]
        );
        fake.clear();
        sink.refresh(1_200, None, Some(&live(json!([]))));
        assert_eq!(fake.calls(), ["api snapshot"], "cleared once");
    }

    /// AC 4: herdr down or answering junk: nothing breaks, nothing more is tried that round.
    #[test]
    fn a_failing_or_junk_herdr_is_soft() {
        let fake = Fake {
            down: true,
            ..Fake::default()
        };
        let mut sink = Sink::new(Box::new(fake.clone()));
        sink.refresh(1_000, Some(&rows(Some(50.0), None)), Some(&live(json!([]))));
        sink.alert(&alert("plan_limit", "x"));
        assert_eq!(
            fake.calls(),
            [
                "api snapshot",
                "notification show Easy Personal --body x --sound request"
            ]
        );
        let junk = Fake::default();
        *junk.snapshot.lock().unwrap() = "not json".into();
        let mut sink = Sink::new(Box::new(junk.clone()));
        sink.refresh(1_000, Some(&rows(Some(50.0), None)), None);
        assert_eq!(junk.calls(), ["api snapshot"]);
    }

    /// AC 4, 5: the real CLI runner with a fake `herdr` on `PATH`: a fixed argv reaches it, a non-zero exit is `None`,
    /// `EASY_PERSONAL_HERDR=off` or no `herdr` gives no runner.
    #[test]
    fn system_herdr_runs_the_fake_and_honours_off() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("ep-herdr-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("argv.log");
        let exe = dir.join("herdr");
        std::fs::write(
            &exe,
            format!(
                "#!/bin/sh\nprintf '%s|' \"$@\" >> '{}'\necho >> '{}'\n[ \"$1\" = fail ] && exit 3\necho ok\n",
                log.display(),
                log.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
        let path = dir.as_os_str();
        assert!(SystemHerdr::find(Some(path), Some(OsStr::new("off"))).is_none());
        assert!(SystemHerdr::find(Some(OsStr::new("/nonexistent")), None).is_none());
        let mut h = SystemHerdr::find(Some(path), None).unwrap();
        assert_eq!(
            h.run(&["notification", "show", "T", "--body", "a b; $(x)"])
                .as_deref(),
            Some("ok\n")
        );
        assert_eq!(h.run(&["fail"]), None);
        let logged = std::fs::read_to_string(&log).unwrap();
        assert_eq!(logged, "notification|show|T|--body|a b; $(x)|\nfail|\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The test build never makes the real sink.
    #[test]
    fn no_real_sink_in_tests() {
        assert!(Sink::from_env().is_none());
    }
}
