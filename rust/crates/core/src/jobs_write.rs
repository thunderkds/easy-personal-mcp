//! Scheduled jobs the app makes itself (T172, FR-159, DDR-0013): their settings, their two unit files and the check that
//! a pair of files is the app's own.
//!
//! A job is `easy-personal-job-<id>.service` and `.timer` in the user unit folder; `<id>` is 8 lowercase hex characters.
//! Both files start with [`MARKER`]; the service's second line is `# ` and the job as one compact JSON object (`v`, `id`,
//! `settings`, `exec`, `dir`, `config_dir`). A pair is the app's own only when that line reads back, its settings pass
//! [`parse_spec`] again, its command is the preset's, and [`render`] gives both files byte for byte ([`read_own`]): a file
//! changed by hand is read-only, with the reason.
//!
//! The command comes only from a preset ([`Preset`]); the prompt of `claude` is its only free text. `ExecStart` is an
//! argument list: every word is double-quoted, `\` and `"` are escaped, `$` is `$$` (no variable), `%` is `%%` (no
//! specifier) and every control character is a `\x`/`\u` escape, so no text can make a second word, a second command or a
//! second line. This module starts no process and touches no file.

use crate::secret::looks_secret;
use serde_json::{Map, Value, json};

/// The name of every unit the app makes starts with this.
pub const PREFIX: &str = "easy-personal-job-";
/// The first line of both files.
pub const MARKER: &str =
    "# easy-personal-job v1: made by easy-personal; a change by hand makes it read-only in the app";
/// The longest prompt, in characters (as the Brain page's request, FR-148).
pub const MAX_PROMPT: usize = 8_000;
/// The longest job name, in characters.
pub const MAX_NAME: usize = 80;
/// The longest custom `OnCalendar` value, in characters.
pub const MAX_CALENDAR: usize = 200;
/// How long one run may take before systemd stops it.
pub const RUN_LIMIT: &str = "1h";
/// Unset for a `claude` job: another login or provider would bill something else than the chosen account (the agent
/// run's `DROPPED`; `CLAUDE_CONFIG_DIR` is set, or unset for the default account). The agent run drops every
/// `ANTHROPIC_*` by prefix; `UnsetEnvironment=` takes no pattern, so only these known names are unset.
pub const UNSET: [&str; 23] = [
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_PROFILE",
    "ANTHROPIC_BASE_URL",
    "ANTHROPIC_MODEL",
    "ANTHROPIC_SMALL_FAST_MODEL",
    "ANTHROPIC_DEFAULT_OPUS_MODEL",
    "ANTHROPIC_DEFAULT_SONNET_MODEL",
    "ANTHROPIC_DEFAULT_HAIKU_MODEL",
    "ANTHROPIC_CUSTOM_HEADERS",
    "ANTHROPIC_FEDERATION_RULE_ID",
    "ANTHROPIC_ORGANIZATION_ID",
    "ANTHROPIC_FOUNDRY_API_KEY",
    "ANTHROPIC_FOUNDRY_AUTH_TOKEN",
    "ANTHROPIC_AWS_API_KEY",
    "ANTHROPIC_BEDROCK_BASE_URL",
    "ANTHROPIC_VERTEX_BASE_URL",
    "ANTHROPIC_VERTEX_PROJECT_ID",
    "AWS_BEARER_TOKEN_BEDROCK",
    "CLAUDE_CODE_OAUTH_TOKEN",
    "CLAUDE_CODE_USE_BEDROCK",
    "CLAUDE_CODE_USE_VERTEX",
    "CLAUDE_CODE_USE_FOUNDRY",
];
const DAYS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];

/// What a job runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    /// `claude -p <prompt>` in a registered repo, with a chosen Claude account.
    Claude,
    /// This program's `ingest`.
    Ingest,
    /// `easy-brain next`.
    BrainNext,
}

impl Preset {
    pub const ALL: [Preset; 3] = [Preset::Claude, Preset::Ingest, Preset::BrainNext];

    /// The name in a body and in the settings.
    pub fn word(self) -> &'static str {
        match self {
            Preset::Claude => "claude",
            Preset::Ingest => "ingest",
            Preset::BrainNext => "brain-next",
        }
    }

    /// The program's name, as the job list shows a command (its first word).
    pub fn program(self) -> &'static str {
        match self {
            Preset::Claude => "claude",
            Preset::Ingest => "easy-personal",
            Preset::BrainNext => "easy-brain",
        }
    }

    /// The words after the program, for a prompt.
    pub fn args(self, prompt: Option<&str>) -> Vec<String> {
        match self {
            Preset::Claude => vec!["-p".into(), prompt.unwrap_or_default().into()],
            Preset::Ingest => vec!["ingest".into()],
            Preset::BrainNext => vec!["next".into()],
        }
    }
}

/// When a job runs. Hours and minutes are local time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Schedule {
    Hourly,
    Daily(u8, u8),
    Weekdays(u8, u8),
    /// Day 0 is Monday.
    Weekly(u8, u8, u8),
    Custom(String),
}

/// A job's settings, as the page sends them and the marker keeps them. `account` is the store id of a confirmed Claude
/// account once the route has resolved it (the body may name a label).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spec {
    pub name: String,
    pub preset: Preset,
    pub repo: Option<String>,
    pub account: Option<String>,
    pub prompt: Option<String>,
    pub schedule: Schedule,
}

/// A job as written: its id, settings, the full command, the folder it runs in and the `CLAUDE_CONFIG_DIR` it sets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saved {
    pub id: String,
    pub spec: Spec,
    pub exec: Vec<String>,
    pub dir: Option<String>,
    pub config_dir: Option<String>,
}

/// 8 lowercase hex characters: an id can never name a path or an option.
pub fn valid_id(id: &str) -> bool {
    id.len() == 8
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The service and timer names of a job.
pub fn unit_names(id: &str) -> (String, String) {
    (
        format!("{PREFIX}{id}.service"),
        format!("{PREFIX}{id}.timer"),
    )
}

/// A unit-file value may not hold a control character (a second line) or a `\` (a line that goes on).
fn plain(text: &str) -> bool {
    !text.chars().any(|c| c.is_control() || c == '\\')
}

fn text<'a>(body: &'a Map<String, Value>, key: &str) -> Result<Option<&'a str>, ()> {
    match body.get(key) {
        None => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        Some(_) => Err(()),
    }
}

/// `HH:MM`, two digits each, 00:00 to 23:59.
fn hour_minute(at: Option<&Value>) -> Result<(u8, u8), &'static str> {
    const BAD: &str = "schedule.at must be HH:MM (00:00 to 23:59)";
    let at = at.and_then(Value::as_str).ok_or(BAD)?;
    let b = at.as_bytes();
    if b.len() != 5 || b[2] != b':' || ![0, 1, 3, 4].iter().all(|&i| b[i].is_ascii_digit()) {
        return Err(BAD);
    }
    let (h, m) = (
        (b[0] - b'0') * 10 + b[1] - b'0',
        (b[3] - b'0') * 10 + b[4] - b'0',
    );
    if h > 23 || m > 59 {
        return Err(BAD);
    }
    Ok((h, m))
}

/// A `schedule` object of a body.
pub fn parse_schedule(value: Option<&Value>) -> Result<Schedule, &'static str> {
    let schedule = value
        .and_then(Value::as_object)
        .ok_or("schedule must be an object with a kind")?;
    let kind = schedule.get("kind").and_then(Value::as_str).unwrap_or("");
    let allowed: &[&str] = match kind {
        "hourly" => &["kind"],
        "daily" | "weekdays" => &["kind", "at"],
        "weekly" => &["kind", "day", "at"],
        "custom" => &["kind", "calendar"],
        _ => return Err("schedule.kind must be hourly, daily, weekdays, weekly or custom"),
    };
    if schedule.keys().any(|k| !allowed.contains(&k.as_str())) {
        return Err("unknown field in schedule");
    }
    Ok(match kind {
        "hourly" => Schedule::Hourly,
        "daily" => {
            let (h, m) = hour_minute(schedule.get("at"))?;
            Schedule::Daily(h, m)
        }
        "weekdays" => {
            let (h, m) = hour_minute(schedule.get("at"))?;
            Schedule::Weekdays(h, m)
        }
        "weekly" => {
            let day = schedule.get("day").and_then(Value::as_str).unwrap_or("");
            let day = DAYS
                .iter()
                .position(|d| *d == day)
                .ok_or("schedule.day must be mon, tue, wed, thu, fri, sat or sun")?;
            let (h, m) = hour_minute(schedule.get("at"))?;
            Schedule::Weekly(day as u8, h, m)
        }
        _ => {
            const BAD: &str = "schedule.calendar must be a systemd calendar of at most 200 characters, with no quote, %, \\ or line break";
            let value = schedule
                .get("calendar")
                .and_then(Value::as_str)
                .ok_or(BAD)?;
            let fine = !value.trim().is_empty()
                && value.chars().count() <= MAX_CALENDAR
                && plain(value)
                && !value.starts_with('-')
                && !value.contains(['%', '"', '\'']);
            if !fine {
                return Err(BAD);
            }
            Schedule::Custom(value.to_string())
        }
    })
}

/// The settings of a body (`confirmed` is the route's, not a setting). The error is a fixed text naming the field.
pub fn parse_spec(body: &Map<String, Value>) -> Result<Spec, &'static str> {
    const KEYS: [&str; 6] = ["name", "preset", "repo", "account", "prompt", "schedule"];
    if body.keys().any(|k| !KEYS.contains(&k.as_str())) {
        return Err("unknown field");
    }
    const NAME: &str = "name must be text of 1 to 80 characters, with no line break or \\";
    let name = text(body, "name").map_err(|()| NAME)?.ok_or(NAME)?.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME || !plain(name) {
        return Err(NAME);
    }
    let preset = text(body, "preset").ok().flatten().unwrap_or("");
    let preset = Preset::ALL
        .into_iter()
        .find(|p| p.word() == preset)
        .ok_or("preset must be claude, ingest or brain-next")?;
    let schedule = parse_schedule(body.get("schedule"))?;
    let (mut repo, mut account, mut prompt) = (None, None, None);
    if preset == Preset::Claude {
        const REPO: &str = "repo must be the absolute path of a registered repo";
        let path = text(body, "repo").map_err(|()| REPO)?.ok_or(REPO)?;
        if !path.starts_with('/') || !plain(path) {
            return Err(REPO);
        }
        repo = Some(path.to_string());
        const PROMPT: &str = "prompt must be text of 1 to 8,000 characters";
        let words = text(body, "prompt").map_err(|()| PROMPT)?.ok_or(PROMPT)?;
        if words.trim().is_empty() || words.chars().count() > MAX_PROMPT {
            return Err(PROMPT);
        }
        if words.contains('\0') {
            return Err("prompt must not hold a NUL character");
        }
        // `claude -p <prompt>`: a word that starts with `-` would be read as an option, never as the prompt
        if words.trim_start().starts_with('-') {
            return Err("prompt must not start with -");
        }
        if looks_secret(words) {
            return Err("prompt looks like it holds a secret; it is not saved");
        }
        prompt = Some(words.to_string());
        const ACCOUNT: &str = "account must be the id or the label of a confirmed Claude account";
        account = match body.get("account") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) if !s.trim().is_empty() => Some(s.trim().to_string()),
            Some(Value::Number(n)) if n.is_i64() => Some(n.to_string()),
            Some(_) => return Err(ACCOUNT),
        };
    } else if ["repo", "account", "prompt"]
        .iter()
        .any(|k| body.contains_key(*k))
    {
        return Err("repo, account and prompt are only for the claude preset");
    }
    Ok(Spec {
        name: name.to_string(),
        preset,
        repo,
        account,
        prompt,
        schedule,
    })
}

fn at(h: u8, m: u8) -> String {
    format!("{h:02}:{m:02}")
}

/// The settings as JSON: the page's `settings` and the marker's.
pub fn spec_json(spec: &Spec) -> Value {
    let schedule = match &spec.schedule {
        Schedule::Hourly => json!({"kind": "hourly"}),
        Schedule::Daily(h, m) => json!({"kind": "daily", "at": at(*h, *m)}),
        Schedule::Weekdays(h, m) => json!({"kind": "weekdays", "at": at(*h, *m)}),
        Schedule::Weekly(d, h, m) => {
            json!({"kind": "weekly", "day": DAYS[usize::from(*d)], "at": at(*h, *m)})
        }
        Schedule::Custom(c) => json!({"kind": "custom", "calendar": c}),
    };
    let mut out = Map::new();
    out.insert("name".into(), json!(spec.name));
    out.insert("preset".into(), json!(spec.preset.word()));
    for (key, value) in [
        ("repo", &spec.repo),
        ("account", &spec.account),
        ("prompt", &spec.prompt),
    ] {
        if let Some(value) = value {
            out.insert(key.into(), json!(value));
        }
    }
    out.insert("schedule".into(), schedule);
    Value::Object(out)
}

/// The `OnCalendar` value of a schedule.
pub fn calendar(schedule: &Schedule) -> String {
    const NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    match schedule {
        Schedule::Hourly => "hourly".into(),
        Schedule::Daily(h, m) => format!("*-*-* {}:00", at(*h, *m)),
        Schedule::Weekdays(h, m) => format!("Mon..Fri *-*-* {}:00", at(*h, *m)),
        Schedule::Weekly(d, h, m) => format!("{} *-*-* {}:00", NAMES[usize::from(*d)], at(*h, *m)),
        Schedule::Custom(c) => c.clone(),
    }
}

/// One word for a unit file, double-quoted and escaped; `dollar` doubles `$` (in `ExecStart`, not in `Environment`).
pub fn quote(word: &str, dollar: bool) -> String {
    let mut out = String::from("\"");
    for c in word.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '%' => out.push_str("%%"),
            '$' if dollar => out.push_str("$$"),
            c if c.is_control() && u32::from(c) < 0x80 => {
                out.push_str(&format!("\\x{:02x}", u32::from(c)))
            }
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The marker's JSON line of a job.
fn marker_json(saved: &Saved) -> Value {
    json!({
        "v": 1,
        "id": saved.id,
        "settings": spec_json(&saved.spec),
        "exec": saved.exec,
        "dir": saved.dir,
        "config_dir": saved.config_dir,
    })
}

/// The service and the timer text.
pub fn render(saved: &Saved) -> (String, String) {
    let (service_name, _) = unit_names(&saved.id);
    let name = saved.spec.name.replace('%', "%%");
    let dir = saved
        .dir
        .as_deref()
        .map_or_else(|| "~".to_string(), |d| d.replace('%', "%%"));
    let mut environment = String::new();
    if saved.spec.preset == Preset::Claude {
        match &saved.config_dir {
            Some(folder) => {
                environment.push_str(&format!(
                    "Environment={}\nUnsetEnvironment={}\n",
                    quote(&format!("CLAUDE_CONFIG_DIR={folder}"), false),
                    UNSET.join(" ")
                ));
            }
            None => environment.push_str(&format!(
                "UnsetEnvironment=CLAUDE_CONFIG_DIR {}\n",
                UNSET.join(" ")
            )),
        }
    }
    let exec: Vec<String> = saved.exec.iter().map(|w| quote(w, true)).collect();
    let service = format!(
        "{MARKER}\n# {}\n[Unit]\nDescription=easy-personal job: {name}\n\n[Service]\nType=oneshot\nWorkingDirectory={dir}\n\
         {environment}ExecStart={}\nTimeoutStartSec={RUN_LIMIT}\n",
        marker_json(saved),
        exec.join(" ")
    );
    let timer = format!(
        "{MARKER}\n[Unit]\nDescription=easy-personal job timer: {name}\n\n[Timer]\nOnCalendar={}\nPersistent=true\n\
         Unit={service_name}\n\n[Install]\nWantedBy=timers.target\n",
        calendar(&saved.spec.schedule)
    );
    (service, timer)
}

/// The base name of an absolute program path.
fn program_name(path: &str) -> Option<&str> {
    path.starts_with('/')
        .then(|| path.rsplit('/').next())
        .flatten()
}

/// The job in a pair of files when it is the app's own and unchanged; else why not.
pub fn read_own(id: &str, service: &str, timer: &str) -> Result<Saved, &'static str> {
    const NO_MARKER: &str = "not made by this app";
    const UNREADABLE: &str = "its settings line cannot be read";
    const CHANGED: &str = "changed by hand";
    let mut lines = service.splitn(3, '\n');
    if lines.next() != Some(MARKER) || timer.split('\n').next() != Some(MARKER) {
        return Err(NO_MARKER);
    }
    let line = lines
        .next()
        .and_then(|l| l.strip_prefix("# "))
        .ok_or(UNREADABLE)?;
    let marker: Value = serde_json::from_str(line).map_err(|_| UNREADABLE)?;
    let marker = marker.as_object().ok_or(UNREADABLE)?;
    if marker.get("v") != Some(&json!(1)) || marker.get("id").and_then(Value::as_str) != Some(id) {
        return Err(UNREADABLE);
    }
    let spec = parse_spec(
        marker
            .get("settings")
            .and_then(Value::as_object)
            .ok_or(UNREADABLE)?,
    )
    .map_err(|_| UNREADABLE)?;
    let exec: Vec<String> = marker
        .get("exec")
        .and_then(Value::as_array)
        .ok_or(UNREADABLE)?
        .iter()
        .map(|w| w.as_str().map(str::to_string))
        .collect::<Option<_>>()
        .ok_or(UNREADABLE)?;
    let optional = |key: &str| match marker.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(UNREADABLE),
    };
    let saved = Saved {
        id: id.to_string(),
        dir: optional("dir")?,
        config_dir: optional("config_dir")?,
        spec,
        exec,
    };
    let preset = saved.spec.preset;
    let (program, args) = saved.exec.split_first().ok_or(CHANGED)?;
    let program_ok = program_name(program).is_some_and(|n| match preset {
        Preset::Claude => n == "claude",
        Preset::BrainNext => n == "easy-brain",
        Preset::Ingest => true, // this program, wherever and however it is named
    });
    if !program_ok
        || *args != preset.args(saved.spec.prompt.as_deref())[..]
        || saved.dir != saved.spec.repo
        || (preset != Preset::Claude && saved.config_dir.is_some())
    {
        return Err(CHANGED);
    }
    if render(&saved) != (service.to_string(), timer.to_string()) {
        return Err(CHANGED);
    }
    Ok(saved)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    fn claude_spec() -> Spec {
        Spec {
            name: "Morning check".into(),
            preset: Preset::Claude,
            repo: Some("/home/me/repo".into()),
            account: None,
            prompt: Some("look at the board".into()),
            schedule: Schedule::Daily(8, 5),
        }
    }

    fn saved(spec: Spec) -> Saved {
        let program = match spec.preset {
            Preset::Claude => "/home/me/.local/bin/claude",
            Preset::Ingest => "/opt/bin/easy-personal-rs",
            Preset::BrainNext => "/home/me/.cargo/bin/easy-brain",
        };
        let mut exec = vec![program.to_string()];
        exec.extend(spec.preset.args(spec.prompt.as_deref()));
        Saved {
            id: "0a1b2c3d".into(),
            dir: spec.repo.clone(),
            config_dir: None,
            spec,
            exec,
        }
    }

    /// systemd's reading of one unit-file value: `extract_first_word` with `EXTRACT_UNQUOTE | EXTRACT_CUNESCAPE`, then
    /// `$$` -> `$` and `%%` -> `%` (in `ExecStart`). Written here only to check the quoting; never used to run anything.
    fn systemd_words(line: &str) -> Vec<String> {
        let mut words = Vec::new();
        let mut chars = line.chars().peekable();
        loop {
            while chars.peek() == Some(&' ') {
                chars.next();
            }
            if chars.peek().is_none() {
                return words;
            }
            assert_eq!(chars.next(), Some('"'), "every word is quoted: {line}");
            let mut word = String::new();
            loop {
                match chars.next().expect("closed quote") {
                    '"' => break,
                    '\\' => match chars.next().unwrap() {
                        '\\' => word.push('\\'),
                        '"' => word.push('"'),
                        'x' => {
                            let hex: String = (0..2).map(|_| chars.next().unwrap()).collect();
                            word.push(char::from(u8::from_str_radix(&hex, 16).unwrap()));
                        }
                        'u' => {
                            let hex: String = (0..4).map(|_| chars.next().unwrap()).collect();
                            word.push(
                                char::from_u32(u32::from_str_radix(&hex, 16).unwrap()).unwrap(),
                            );
                        }
                        other => panic!("unexpected escape \\{other}"),
                    },
                    '$' => {
                        assert_eq!(chars.next(), Some('$'), "a lone $ would be a variable");
                        word.push('$');
                    }
                    '%' => {
                        assert_eq!(chars.next(), Some('%'), "a lone % would be a specifier");
                        word.push('%');
                    }
                    c => {
                        assert!(!c.is_control(), "raw control character");
                        word.push(c);
                    }
                }
            }
            words.push(word);
        }
    }

    #[test]
    fn ids_are_eight_lowercase_hex_characters() {
        assert!(valid_id("0a1b2c3d"));
        for bad in [
            "",
            "0a1b2c3",
            "0a1b2c3d0",
            "0A1B2C3D",
            "../../x",
            "0a1b2c3g",
            "-a1b2c3d",
        ] {
            assert!(!valid_id(bad), "{bad:?}");
        }
        assert_eq!(
            unit_names("0a1b2c3d"),
            (
                "easy-personal-job-0a1b2c3d.service".to_string(),
                "easy-personal-job-0a1b2c3d.timer".to_string()
            )
        );
    }

    #[test]
    fn each_preset_and_schedule_renders_its_exact_text() {
        let (service, timer) = render(&saved(claude_spec()));
        let json = spec_json(&claude_spec());
        let marker = json!({
            "v": 1, "id": "0a1b2c3d", "settings": json,
            "exec": ["/home/me/.local/bin/claude", "-p", "look at the board"],
            "dir": "/home/me/repo", "config_dir": null,
        });
        assert_eq!(
            service,
            format!(
                "{MARKER}\n# {marker}\n[Unit]\nDescription=easy-personal job: Morning check\n\n[Service]\nType=oneshot\n\
                 WorkingDirectory=/home/me/repo\nUnsetEnvironment=CLAUDE_CONFIG_DIR {}\n\
                 ExecStart=\"/home/me/.local/bin/claude\" \"-p\" \"look at the board\"\nTimeoutStartSec=1h\n",
                UNSET.join(" ")
            )
        );
        assert_eq!(
            timer,
            format!(
                "{MARKER}\n[Unit]\nDescription=easy-personal job timer: Morning check\n\n[Timer]\nOnCalendar=*-*-* 08:05:00\n\
                 Persistent=true\nUnit=easy-personal-job-0a1b2c3d.service\n\n[Install]\nWantedBy=timers.target\n"
            )
        );
        // a named account sets its folder; the default one unsets it
        let mut named = saved(claude_spec());
        named.spec.account = Some("3".into());
        named.config_dir = Some("/home/me/.claude-work".into());
        let (service, _) = render(&named);
        assert!(service.contains(&format!(
            "\nEnvironment=\"CLAUDE_CONFIG_DIR=/home/me/.claude-work\"\nUnsetEnvironment={}\n",
            UNSET.join(" ")
        )));
        // the two presets without a prompt run in the home folder and touch no environment
        for (preset, exec) in [
            (
                Preset::Ingest,
                "ExecStart=\"/opt/bin/easy-personal-rs\" \"ingest\"\n",
            ),
            (
                Preset::BrainNext,
                "ExecStart=\"/home/me/.cargo/bin/easy-brain\" \"next\"\n",
            ),
        ] {
            let spec = Spec {
                preset,
                repo: None,
                prompt: None,
                ..claude_spec()
            };
            let (service, _) = render(&saved(spec));
            assert!(service.contains("\nWorkingDirectory=~\n"), "{service}");
            assert!(service.contains(exec), "{service}");
            assert!(!service.contains("Environment"), "{service}");
        }
        for (schedule, value) in [
            (Schedule::Hourly, "hourly"),
            (Schedule::Daily(0, 0), "*-*-* 00:00:00"),
            (Schedule::Weekdays(7, 30), "Mon..Fri *-*-* 07:30:00"),
            (Schedule::Weekly(6, 23, 59), "Sun *-*-* 23:59:00"),
            (Schedule::Weekly(0, 9, 0), "Mon *-*-* 09:00:00"),
            (Schedule::Custom("*-*-01 06:00".into()), "*-*-01 06:00"),
        ] {
            assert_eq!(calendar(&schedule), value);
            let spec = Spec {
                schedule,
                ..claude_spec()
            };
            let (_, timer) = render(&saved(spec));
            assert!(
                timer.contains(&format!("\nOnCalendar={value}\n")),
                "{timer}"
            );
        }
    }

    #[test]
    fn a_hostile_prompt_stays_one_word_on_one_line() {
        let prompt = "say \"hi\" 'there' \\ $HOME ${X} %h %% ; rm -rf / \n ExecStartPost=/bin/sh\t\u{7f}\u{85}\r end\\";
        let mut spec = claude_spec();
        spec.prompt = Some(prompt.into());
        let job = saved(spec);
        let (service, _) = render(&job);
        let exec: Vec<&str> = service
            .lines()
            .filter(|l| l.starts_with("ExecStart"))
            .collect();
        assert_eq!(exec.len(), 1, "{service}");
        assert!(!service.contains("\nExecStartPost"));
        let words = systemd_words(exec[0].strip_prefix("ExecStart=").unwrap());
        assert_eq!(words, ["/home/me/.local/bin/claude", "-p", prompt]);
        assert_eq!(read_own("0a1b2c3d", &service, &render(&job).1), Ok(job));
    }

    #[test]
    fn quote_doubles_the_dollar_only_when_asked() {
        assert_eq!(quote("a$b%c", true), "\"a$$b%%c\"");
        assert_eq!(quote("a$b%c", false), "\"a$b%%c\"");
        assert_eq!(quote("x\"y\\z\n", true), "\"x\\\"y\\\\z\\x0a\"");
    }

    #[test]
    fn a_good_body_parses_and_its_json_parses_back() {
        let spec = parse_spec(&body(json!({
            "name": "  Morning check ", "preset": "claude", "repo": "/home/me/repo",
            "prompt": "look at the board", "schedule": {"kind": "daily", "at": "08:05"},
        })))
        .unwrap();
        assert_eq!(spec, claude_spec());
        let with_account = parse_spec(&body(json!({
            "name": "n", "preset": "claude", "repo": "/r", "prompt": "p", "account": 3,
            "schedule": {"kind": "weekly", "day": "sun", "at": "23:59"},
        })))
        .unwrap();
        assert_eq!(with_account.account.as_deref(), Some("3"));
        assert_eq!(with_account.schedule, Schedule::Weekly(6, 23, 59));
        for spec in [claude_spec(), with_account] {
            let back = parse_spec(spec_json(&spec).as_object().unwrap()).unwrap();
            assert_eq!(back, spec);
        }
        let ingest = parse_spec(&body(json!({
            "name": "n", "preset": "ingest", "schedule": {"kind": "hourly"},
        })))
        .unwrap();
        assert_eq!(
            (ingest.preset, ingest.schedule),
            (Preset::Ingest, Schedule::Hourly)
        );
        let next = parse_spec(&body(json!({
            "name": "n", "preset": "brain-next", "schedule": {"kind": "weekdays", "at": "07:30"},
        })))
        .unwrap();
        assert_eq!(
            (next.preset, next.schedule),
            (Preset::BrainNext, Schedule::Weekdays(7, 30))
        );
        let custom = parse_spec(&body(json!({
            "name": "n", "preset": "ingest", "schedule": {"kind": "custom", "calendar": "Mon *-*-* 06:00"},
        })))
        .unwrap();
        assert_eq!(custom.schedule, Schedule::Custom("Mon *-*-* 06:00".into()));
    }

    #[test]
    fn every_bad_field_is_refused_with_a_text() {
        let good = json!({
            "name": "n", "preset": "claude", "repo": "/r", "prompt": "p",
            "schedule": {"kind": "daily", "at": "08:00"},
        });
        let with = |key: &str, value: Value| {
            let mut b = body(good.clone());
            b.insert(key.into(), value);
            b
        };
        let without = |key: &str| {
            let mut b = body(good.clone());
            b.remove(key);
            b
        };
        let long = "x".repeat(MAX_PROMPT + 1);
        let cases: Vec<Map<String, Value>> = vec![
            with("extra", json!(1)),
            with("command", json!("/bin/sh")),
            without("name"),
            with("name", json!("")),
            with("name", json!("   ")),
            with("name", json!(1)),
            with("name", json!("a\nb")),
            with("name", json!("a\\")),
            with("name", json!("x".repeat(MAX_NAME + 1))),
            without("preset"),
            with("preset", json!("sh")),
            with("preset", json!("save-report")),
            with("prompt", json!("--permission-mode=bypassPermissions")),
            with("prompt", json!("-x")),
            with("prompt", json!("  -p")),
            without("repo"),
            with("repo", json!("relative/path")),
            with("repo", json!("/a\nb")),
            with("repo", json!("/a\\b")),
            with("repo", json!(["/r"])),
            without("prompt"),
            with("prompt", json!("")),
            with("prompt", json!(" \n ")),
            with("prompt", json!(long)),
            with("prompt", json!("a\u{0}b")),
            with("prompt", json!("use sk-abc123 please")),
            with("account", json!(true)),
            with("account", json!("")),
            without("schedule"),
            with("schedule", json!("daily")),
            with("schedule", json!({"kind": "yearly"})),
            with("schedule", json!({"kind": "hourly", "at": "08:00"})),
            with("schedule", json!({"kind": "daily"})),
            with("schedule", json!({"kind": "daily", "at": "24:00"})),
            with("schedule", json!({"kind": "daily", "at": "08:60"})),
            with("schedule", json!({"kind": "daily", "at": "8:00"})),
            with("schedule", json!({"kind": "daily", "at": "08:00:00"})),
            with("schedule", json!({"kind": "weekly", "at": "08:00"})),
            with(
                "schedule",
                json!({"kind": "weekly", "day": "funday", "at": "08:00"}),
            ),
            with("schedule", json!({"kind": "custom", "calendar": ""})),
            with(
                "schedule",
                json!({"kind": "custom", "calendar": "daily\nExecStart=x"}),
            ),
            with("schedule", json!({"kind": "custom", "calendar": "-daily"})),
            with("schedule", json!({"kind": "custom", "calendar": "%h"})),
            with("schedule", json!({"kind": "custom", "calendar": "a\\"})),
            with("schedule", json!({"kind": "custom", "calendar": "\"x\""})),
            with(
                "schedule",
                json!({"kind": "custom", "calendar": "x".repeat(MAX_CALENDAR + 1)}),
            ),
        ];
        for b in cases {
            let refused = parse_spec(&b);
            assert!(refused.is_err(), "{b:?}");
        }
        // the free fields belong to claude only
        for (key, value) in [
            ("repo", json!("/r")),
            ("prompt", json!("p")),
            ("account", json!(1)),
        ] {
            let mut b =
                body(json!({"name": "n", "preset": "ingest", "schedule": {"kind": "hourly"}}));
            b.insert(key.into(), value);
            assert!(parse_spec(&b).is_err(), "{key}");
        }
        // the longest prompt passes
        let longest = "é".repeat(MAX_PROMPT);
        assert!(parse_spec(&with("prompt", json!(longest))).is_ok());
    }

    #[test]
    fn only_an_unchanged_pair_with_the_marker_is_the_apps_own() {
        let job = saved(claude_spec());
        let (service, timer) = render(&job);
        assert_eq!(read_own("0a1b2c3d", &service, &timer), Ok(job.clone()));
        // another id than the files hold
        assert!(read_own("ffffffff", &service, &timer).is_err());
        // no marker: a timer the owner wrote
        let foreign = "[Unit]\nDescription=mine\n[Service]\nExecStart=/bin/true\n";
        assert!(read_own("0a1b2c3d", foreign, &timer).is_err());
        assert!(read_own("0a1b2c3d", &service, "[Timer]\nOnCalendar=daily\n").is_err());
        // one changed byte anywhere in either file
        for at in [service.len() - 2, service.find("ExecStart").unwrap() + 12] {
            let mut changed = service.clone().into_bytes();
            changed[at] = b'X';
            let changed = String::from_utf8(changed).unwrap();
            assert!(read_own("0a1b2c3d", &changed, &timer).is_err());
        }
        let edited = timer.replace("08:05", "09:05");
        assert!(read_own("0a1b2c3d", &service, &edited).is_err());
        // a settings line that renders back, but whose command is not the preset's
        for exec in [
            vec!["/bin/sh", "-c", "id"],
            vec!["/home/me/.local/bin/claude", "-p", "other"],
            vec!["relative/claude", "-p", "look at the board"],
        ] {
            let mut bad = job.clone();
            bad.exec = exec.iter().map(|s| s.to_string()).collect();
            let (s, t) = render(&bad);
            assert!(read_own("0a1b2c3d", &s, &t).is_err(), "{exec:?}");
        }
        let mut other_brain = saved(Spec {
            preset: Preset::BrainNext,
            repo: None,
            prompt: None,
            ..claude_spec()
        });
        other_brain.exec[0] = "/usr/bin/rm".into();
        let (s, t) = render(&other_brain);
        assert!(read_own("0a1b2c3d", &s, &t).is_err());
    }
}
