//! Scheduled jobs the app makes itself (T172, FR-159, DDR-0013): `GET /api/jobs` (the list of `jobs.rs` plus the app's own
//! jobs), `POST /api/jobs`, `PUT /api/jobs/{id}`, `POST /api/jobs/{id}/pause|resume|run`, `DELETE /api/jobs/{id}`,
//! `GET /api/jobs/{id}/output` and `POST /api/jobs/preview`.
//!
//! - A job is two unit files in the user unit folder, written by `jobs_write.rs` (mode 0600, a temporary file renamed). Every
//!   write route first checks that the job is the app's own and unchanged (`jobs_write::read_own`); a timer the app did not
//!   make, or one changed by hand, is a 409 and nothing runs.
//! - The only programs started are the calls of [`allowed`]: `systemctl --user` with a fixed verb on a unit of the app,
//!   `systemd-analyze calendar` and `journalctl --user -u` of a service of the app. Each is an argument list (never a
//!   shell), found on `PATH`, with stdin on `/dev/null`, in a process group of its own, killed with its group after
//!   [`LIMIT`]. Its output is read only for the calendar check and the output route, capped.
//! - One write at a time: a second one is a 409. The writes sit behind the guard in `server.rs` and use the body rules of
//!   `writes.rs`; a refused body starts nothing and writes nothing.
//! - The job's settings with its prompt, and its journal output on request, are shown on the Jobs page only (NFR-002's
//!   ninth exception): a secret-looking prompt is refused, a secret-looking output line is hidden, nothing is logged.

#![allow(clippy::result_large_err)] // a route's early answer is a `Response`, as in `agent_routes.rs`

use crate::agent_routes::object;
use crate::api::{Api, INTERNAL, respond};
use crate::claude_cli::{find_claude, is_executable, kill_group, which};
use crate::writes::fail;
use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use easy_personal_core::jobs::{OwnTimer, ProcessEnv, list_jobs_full};
use easy_personal_core::jobs_write::{
    PREFIX, Preset, Saved, Spec, calendar, parse_schedule, parse_spec, read_own, render, spec_json,
    unit_names, valid_id,
};
use easy_personal_core::scope::{account_config_dir_env, claude_account_id};
use easy_personal_core::secret::looks_secret;
use easy_personal_core::store::open_checked;
use jiff::tz::TimeZone;
use serde_json::{Map, Value, json};
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::sync::{Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

/// The longest one call may take; then its whole process group is killed.
pub(crate) const LIMIT: Duration = Duration::from_secs(10);
/// The most output read from one call.
const MAX_OUTPUT: u64 = 1024 * 1024;
/// The most bytes read of one unit file; a bigger one is not the app's.
const MAX_UNIT: u64 = 256 * 1024;
/// Output lines shown, and the longest one, in characters.
const OUTPUT_LINES: usize = 50;
const LINE_CHARS: usize = 2_000;
const HIDDEN: &str = "(hidden: looks like a secret)";
/// Where `easy-brain` is looked for under the home folder when `PATH` has none (as `brain_routes.rs`).
const HOME_BINS: [&str; 2] = [".cargo/bin", ".local/bin"];
const WANTS: &str = "timers.target.wants";

const BUSY: &str = "another change to a scheduled job is going on; try again in a moment";
const UNCONFIRMED: &str = "confirmed must be true: this changes a scheduled job on your computer";
const NO_JOB: &str = "no such job";
const READ_ONLY: &str = "this job is read-only";
const NO_UNITS: &str = "cannot find the systemd user folder: set XDG_CONFIG_HOME or HOME";
const NO_SYSTEMD: &str =
    "no systemd user session was found (systemctl --user); nothing was written";
const NO_ANALYZE: &str = "systemd-analyze was not found, so the schedule cannot be checked";
const NO_JOURNAL: &str = "journalctl was not found, so the output cannot be read";
const BAD_CALENDAR: &str = "schedule is not a calendar systemd can read";
const NEVER: &str = "this schedule never runs again";
const SLOW: &str = "systemd did not answer in time; try again";
const STORE: &str = "the store cannot be read right now; try again in a moment";
const NOT_REPO: &str = "repo must be a repo of a workspace";
const REPO_GONE: &str = "the repo folder is missing";
const ACCOUNT: &str = "account must be the id or the label of a confirmed Claude account";
const NO_CLAUDE: &str = "claude was not found on the PATH, in ~/.local/bin or in ~/.claude/local";
const NO_BRAIN: &str = "easy-brain was not found on the PATH, in ~/.cargo/bin or in ~/.local/bin";
const NO_EXE: &str = "cannot find the path of this program";
const NOT_UTF8: &str = "a program path is not UTF-8; it cannot go in a unit file";
const SAME_NAME: &str = "a job with this name exists";
const NOT_WRITTEN: &str = "the unit files could not be written";
const NOT_TAKEN: &str = "systemd did not take the job; nothing was kept";
const NOT_CHANGED: &str = "systemd did not take the change; the job was put back as it was";
const NOT_DONE: &str = "systemctl did not do it";
const NOT_REMOVED: &str = "the timer is off, but its files could not be removed";
const NOT_RELOADED: &str =
    "the files are removed, but systemd was not reloaded; run systemctl --user daemon-reload";

/// Where the unit files are, how the tools and programs are found, and the one write at a time.
pub(crate) struct Jobs {
    env: ProcessEnv,
    search: Option<OsString>,
    home: Option<PathBuf>,
    units: Option<PathBuf>,
    exe: Option<PathBuf>,
    limit: Duration,
    write: Mutex<()>,
}

/// Why a call gave nothing.
#[derive(Debug, PartialEq)]
enum Failed {
    /// The tool is not on `PATH`, or it could not start.
    Missing,
    /// It ended with another code than 0, or printed too much.
    Refused,
    /// It ran past the limit and was killed with its group.
    Slow,
}

impl Jobs {
    /// The real one: this process's environment, its `PATH` and `HOME`, the user unit folder and this program.
    pub(crate) fn system() -> Self {
        let home = std::env::var_os("HOME")
            .filter(|h| !h.is_empty())
            .map(PathBuf::from);
        Jobs {
            env: ProcessEnv::inherited(),
            search: std::env::var_os("PATH"),
            home,
            units: crate::schedule_cmd::unit_dir().ok(),
            exe: std::env::current_exe().ok(),
            limit: LIMIT,
            write: Mutex::new(()),
        }
    }

    /// A test's: the tools and programs are found on `search` only; the fakes themselves may use `/usr/bin` and `/bin`.
    #[cfg(test)]
    pub(crate) fn new(
        home: Option<PathBuf>,
        search: OsString,
        units: Option<PathBuf>,
        exe: Option<PathBuf>,
        limit: Duration,
    ) -> Self {
        let mut child_path = search.clone();
        child_path.push(":/usr/bin:/bin");
        Jobs {
            env: ProcessEnv::only_path(child_path),
            search: Some(search),
            home,
            units,
            exe,
            limit,
            write: Mutex::new(()),
        }
    }

    /// One allowed call; its stdout. Never a shell: `argv` is the argument list.
    fn call(&self, argv: &[&str]) -> Result<Vec<u8>, Failed> {
        if !allowed(argv) {
            return Err(Failed::Refused);
        }
        let program = which(self.search.as_deref(), argv[0]).ok_or(Failed::Missing)?;
        let mut child = Command::new(program)
            .args(&argv[1..])
            .env_clear()
            .envs(self.env.0.iter().map(|(k, v)| (k, v)))
            .env("LC_ALL", "C")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .process_group(0) // its own group: the limit kills what it started too
            .spawn()
            .map_err(|_| Failed::Missing)?;
        let Some(stdout) = child.stdout.take() else {
            kill_group(&mut child);
            return Err(Failed::Missing);
        };
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = stdout.take(MAX_OUTPUT + 1).read_to_end(&mut buf);
            let _ = tx.send(buf);
        });
        let deadline = Instant::now() + self.limit;
        let Ok(buf) = rx.recv_timeout(self.limit) else {
            kill_group(&mut child);
            return Err(Failed::Slow);
        };
        loop {
            match child.try_wait() {
                Ok(Some(status)) if status.success() && buf.len() as u64 <= MAX_OUTPUT => {
                    return Ok(buf);
                }
                Ok(Some(_)) => return Err(Failed::Refused),
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                _ => {
                    kill_group(&mut child);
                    return Err(Failed::Slow);
                }
            }
        }
    }

    fn systemctl(&self, args: &[&str]) -> Result<(), Failed> {
        let mut argv = vec!["systemctl", "--user"];
        argv.extend_from_slice(args);
        self.call(&argv).map(|_| ())
    }

    fn units(&self) -> Result<&PathBuf, Response> {
        self.units
            .as_ref()
            .ok_or_else(|| fail(StatusCode::SERVICE_UNAVAILABLE, NO_UNITS))
    }

    fn read_unit(&self, name: &str) -> Option<String> {
        let file = fs::File::open(self.units.as_ref()?.join(name)).ok()?;
        let mut text = String::new();
        file.take(MAX_UNIT + 1).read_to_string(&mut text).ok()?;
        (text.len() as u64 <= MAX_UNIT).then_some(text)
    }

    /// The job's files read and checked: 404 when there is no such job, 409 when it is not the app's or was changed.
    fn own(&self, id: &str) -> Result<Saved, Response> {
        if !valid_id(id) {
            return Err(fail(StatusCode::NOT_FOUND, NO_JOB));
        }
        let (service, timer) = unit_names(id);
        let Some(timer) = self.read_unit(&timer) else {
            return Err(fail(StatusCode::NOT_FOUND, NO_JOB));
        };
        let service = self.read_unit(&service).unwrap_or_default();
        read_own(id, &service, &timer)
            .map_err(|why| fail(StatusCode::CONFLICT, &format!("{READ_ONLY}: {why}")))
    }

    /// Every job with the app's prefix in the unit folder: its id and the job, or why it is read-only.
    fn all_own(&self) -> Vec<(String, Result<Saved, &'static str>)> {
        let Some(dir) = &self.units else {
            return Vec::new();
        };
        let mut ids: Vec<String> = fs::read_dir(dir)
            .map(|entries| {
                entries
                    .flatten()
                    .filter_map(|e| {
                        let name = e.file_name().into_string().ok()?;
                        let id = name.strip_prefix(PREFIX)?.strip_suffix(".timer")?;
                        valid_id(id).then(|| id.to_string())
                    })
                    .collect()
            })
            .unwrap_or_default();
        ids.sort();
        ids.into_iter()
            .map(|id| {
                let (service, timer) = unit_names(&id);
                let found = match (self.read_unit(&service), self.read_unit(&timer)) {
                    (Some(service), Some(timer)) => read_own(&id, &service, &timer),
                    (None, Some(_)) => Err("its service file is missing or too big"),
                    _ => Err("its timer file cannot be read"),
                };
                (id, found)
            })
            .collect()
    }

    /// Paused: the timer is not enabled (no link in `timers.target.wants`).
    fn paused(&self, timer: &str) -> bool {
        self.units
            .as_ref()
            .is_none_or(|dir| fs::symlink_metadata(dir.join(WANTS).join(timer)).is_err())
    }

    fn lock(&self) -> Result<MutexGuard<'_, ()>, Response> {
        match self.write.try_lock() {
            Ok(guard) => Ok(guard),
            Err(TryLockError::Poisoned(poisoned)) => Ok(poisoned.into_inner()),
            Err(TryLockError::WouldBlock) => Err(fail(StatusCode::CONFLICT, BUSY)),
        }
    }

    /// The next 3 runs of a calendar, from `systemd-analyze` (a value it cannot read is a 400).
    fn next_runs(&self, value: &str) -> Result<Vec<String>, Response> {
        match self.call(&["systemd-analyze", "calendar", "--iterations=3", "--", value]) {
            Ok(out) => {
                let runs = utc_runs(&String::from_utf8_lossy(&out));
                if runs.is_empty() {
                    Err(fail(StatusCode::BAD_REQUEST, NEVER))
                } else {
                    Ok(runs)
                }
            }
            Err(Failed::Missing) => Err(fail(StatusCode::SERVICE_UNAVAILABLE, NO_ANALYZE)),
            Err(Failed::Refused) => Err(fail(StatusCode::BAD_REQUEST, BAD_CALENDAR)),
            Err(Failed::Slow) => Err(fail(StatusCode::GATEWAY_TIMEOUT, SLOW)),
        }
    }

    fn easy_brain(&self) -> Option<PathBuf> {
        which(self.search.as_deref(), "easy-brain").or_else(|| {
            let home = self.home.as_ref()?;
            HOME_BINS
                .iter()
                .map(|bin| home.join(bin).join("easy-brain"))
                .find(|path| is_executable(path))
        })
    }

    /// The job as it will be written: the repo and the account checked in the store, the program found, the account's
    /// folder. `spec.account` becomes the account's id.
    fn resolve(&self, api: &Api, mut spec: Spec, id: &str) -> Result<Saved, Response> {
        let bad = |text: &str| fail(StatusCode::BAD_REQUEST, text);
        let unavailable = |text: &str| fail(StatusCode::SERVICE_UNAVAILABLE, text);
        let (program, config_dir) = match spec.preset {
            Preset::Claude => {
                let path = (api.store_path)().map_err(|_| unavailable(STORE))?;
                let conn = open_checked(&path).map_err(|_| unavailable(STORE))?;
                let repo = spec.repo.clone().unwrap_or_default();
                let known = conn
                    .query_row(
                        "SELECT 1 FROM workspace_repos WHERE repo_path = ?1",
                        [&repo],
                        |_| Ok(()),
                    )
                    .is_ok();
                if !known {
                    return Err(bad(NOT_REPO));
                }
                if !std::path::Path::new(&repo).is_dir() {
                    return Err(bad(REPO_GONE));
                }
                let config_dir = match spec.account.as_deref() {
                    None => None,
                    Some(reference) => {
                        let account =
                            claude_account_id(&conn, reference).map_err(|_| bad(ACCOUNT))?;
                        spec.account = Some(account.to_string());
                        account_config_dir_env(&conn, &account.to_string())
                            .map_err(|_| bad(ACCOUNT))?
                    }
                };
                let home = self.home.as_ref().map(|h| h.as_os_str());
                let claude = find_claude(self.search.as_deref(), home)
                    .ok_or_else(|| unavailable(NO_CLAUDE))?;
                (claude, config_dir)
            }
            Preset::Ingest => (self.exe.clone().ok_or_else(|| unavailable(NO_EXE))?, None),
            Preset::BrainNext => (
                self.easy_brain().ok_or_else(|| unavailable(NO_BRAIN))?,
                None,
            ),
        };
        let program = std::path::absolute(&program).map_err(|_| unavailable(NO_EXE))?;
        let program = program
            .to_str()
            .ok_or_else(|| unavailable(NOT_UTF8))?
            .to_string();
        let mut exec = vec![program];
        exec.extend(spec.preset.args(spec.prompt.as_deref()));
        Ok(Saved {
            id: id.to_string(),
            dir: spec.repo.clone(),
            exec,
            config_dir,
            spec,
        })
    }

    /// 409 when another job of the app (not `id`) has this name.
    fn name_free(&self, name: &str, id: &str) -> Result<(), Response> {
        let taken = self.all_own().into_iter().any(|(other, found)| {
            other != id
                && found.is_ok_and(|saved| saved.spec.name.to_lowercase() == name.to_lowercase())
        });
        if taken {
            Err(fail(StatusCode::CONFLICT, SAME_NAME))
        } else {
            Ok(())
        }
    }

    /// Both files, each written to a temporary file (mode 0600) and renamed over the old one.
    fn write_files(&self, saved: &Saved) -> std::io::Result<()> {
        let dir = self.units.as_ref().ok_or(std::io::ErrorKind::NotFound)?;
        fs::create_dir_all(dir)?;
        let (service_name, timer_name) = unit_names(&saved.id);
        let (service, timer) = render(saved);
        for (name, text) in [(service_name, service), (timer_name, timer)] {
            let temp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
            let _ = fs::remove_file(&temp);
            let written = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&temp)
                .and_then(|mut file| {
                    file.write_all(text.as_bytes())
                        .and_then(|()| file.sync_all())
                })
                .and_then(|()| fs::rename(&temp, dir.join(&name)));
            if written.is_err() {
                let _ = fs::remove_file(&temp);
                return written;
            }
        }
        Ok(())
    }

    fn remove_files(&self, id: &str) -> std::io::Result<()> {
        let dir = self.units.as_ref().ok_or(std::io::ErrorKind::NotFound)?;
        let (service, timer) = unit_names(id);
        for name in [timer, service] {
            match fs::remove_file(dir.join(name)) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
        }
        Ok(())
    }

    /// A new id no file of the unit folder uses.
    fn fresh_id(&self) -> Result<String, Response> {
        let dir = self.units()?;
        for _ in 0..16 {
            let mut bytes = [0u8; 4];
            getrandom::fill(&mut bytes)
                .map_err(|_| fail(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL))?;
            let id: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
            let (service, timer) = unit_names(&id);
            if !dir.join(service).exists() && !dir.join(timer).exists() {
                return Ok(id);
            }
        }
        Err(fail(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL))
    }

    fn create(&self, api: &Api, body: Map<String, Value>) -> Response {
        let spec = match settings(body) {
            Ok(spec) => spec,
            Err(answer) => return answer,
        };
        let _one = match self.lock() {
            Ok(one) => one,
            Err(answer) => return answer,
        };
        let done = (|| {
            self.units()?;
            let saved = self.resolve(api, spec, "00000000")?;
            self.name_free(&saved.spec.name, "")?;
            self.next_runs(&calendar(&saved.spec.schedule))?;
            if self.systemctl(&["show-environment"]).is_err() {
                return Err(fail(StatusCode::SERVICE_UNAVAILABLE, NO_SYSTEMD));
            }
            let saved = Saved {
                id: self.fresh_id()?,
                ..saved
            };
            if self.write_files(&saved).is_err() {
                let _ = self.remove_files(&saved.id);
                return Err(fail(StatusCode::INTERNAL_SERVER_ERROR, NOT_WRITTEN));
            }
            let (_, timer) = unit_names(&saved.id);
            let taken = self.systemctl(&["daemon-reload"]).is_ok()
                && self.systemctl(&["enable", "--now", &timer]).is_ok();
            if !taken {
                let _ = self.systemctl(&["disable", "--now", &timer]);
                let _ = self.remove_files(&saved.id);
                let _ = self.systemctl(&["daemon-reload"]);
                return Err(fail(StatusCode::BAD_GATEWAY, NOT_TAKEN));
            }
            Ok(saved.id)
        })();
        match done {
            Ok(id) => respond(StatusCode::CREATED, &json!({ "id": id })),
            Err(answer) => answer,
        }
    }

    fn edit(&self, api: &Api, id: &str, body: Map<String, Value>) -> Response {
        let spec = match settings(body) {
            Ok(spec) => spec,
            Err(answer) => return answer,
        };
        let _one = match self.lock() {
            Ok(one) => one,
            Err(answer) => return answer,
        };
        let done = (|| {
            let old = self.own(id)?;
            let saved = self.resolve(api, spec, id)?;
            self.name_free(&saved.spec.name, id)?;
            self.next_runs(&calendar(&saved.spec.schedule))?;
            if saved == old {
                return Ok(());
            }
            let (_, timer) = unit_names(id);
            if self.write_files(&saved).is_err() {
                let _ = self.write_files(&old);
                return Err(fail(StatusCode::INTERNAL_SERVER_ERROR, NOT_WRITTEN));
            }
            let running = !self.paused(&timer);
            let taken = self.systemctl(&["daemon-reload"]).is_ok()
                && (!running || self.systemctl(&["restart", &timer]).is_ok());
            if !taken {
                let _ = self.write_files(&old);
                let _ = self.systemctl(&["daemon-reload"]);
                if running {
                    let _ = self.systemctl(&["restart", &timer]);
                }
                return Err(fail(StatusCode::BAD_GATEWAY, NOT_CHANGED));
            }
            Ok(())
        })();
        match done {
            Ok(()) => respond(StatusCode::OK, &json!({ "id": id })),
            Err(answer) => answer,
        }
    }

    /// Pause, resume and run: one `systemctl` call on an own job.
    fn act(&self, id: &str, verb: &str) -> Response {
        let _one = match self.lock() {
            Ok(one) => one,
            Err(answer) => return answer,
        };
        if let Err(answer) = self.own(id) {
            return answer;
        }
        let (service, timer) = unit_names(id);
        let (args, status, answer) = match verb {
            "pause" => (
                ["disable", "--now", &timer],
                StatusCode::OK,
                json!({"paused": true}),
            ),
            "resume" => (
                ["enable", "--now", &timer],
                StatusCode::OK,
                json!({"paused": false}),
            ),
            _ => (
                ["start", "--no-block", &service],
                StatusCode::ACCEPTED,
                json!({"started": true}),
            ),
        };
        match self.systemctl(&args) {
            Ok(()) => respond(status, &answer),
            Err(Failed::Slow) => fail(StatusCode::GATEWAY_TIMEOUT, SLOW),
            Err(Failed::Missing) => fail(StatusCode::SERVICE_UNAVAILABLE, NO_SYSTEMD),
            Err(Failed::Refused) => fail(StatusCode::BAD_GATEWAY, NOT_DONE),
        }
    }

    fn delete(&self, id: &str) -> Response {
        let _one = match self.lock() {
            Ok(one) => one,
            Err(answer) => return answer,
        };
        if let Err(answer) = self.own(id) {
            return answer;
        }
        let (_, timer) = unit_names(id);
        if self.systemctl(&["disable", "--now", &timer]).is_err() {
            return fail(StatusCode::BAD_GATEWAY, NOT_DONE);
        }
        if self.remove_files(id).is_err() {
            return fail(StatusCode::INTERNAL_SERVER_ERROR, NOT_REMOVED);
        }
        match self.systemctl(&["daemon-reload"]) {
            Ok(()) => respond(StatusCode::OK, &json!({"deleted": true})),
            Err(_) => fail(StatusCode::BAD_GATEWAY, NOT_RELOADED),
        }
    }

    fn output(&self, id: &str) -> Response {
        if let Err(answer) = self.own(id) {
            return answer;
        }
        let (service, _) = unit_names(id);
        let n = OUTPUT_LINES.to_string();
        let argv = [
            "journalctl",
            "--user",
            "-u",
            &service,
            "-n",
            &n,
            "--no-pager",
            "-o",
            "short-iso",
        ];
        match self.call(&argv) {
            Ok(out) => {
                let text = String::from_utf8_lossy(&out);
                let all: Vec<&str> = text.lines().collect();
                let lines: Vec<String> = all[all.len().saturating_sub(OUTPUT_LINES)..]
                    .iter()
                    .map(|line| {
                        if looks_secret(line) {
                            HIDDEN.to_string()
                        } else {
                            line.chars().take(LINE_CHARS).collect()
                        }
                    })
                    .collect();
                respond(StatusCode::OK, &json!({ "lines": lines }))
            }
            Err(Failed::Missing) => fail(StatusCode::SERVICE_UNAVAILABLE, NO_JOURNAL),
            Err(Failed::Slow) => fail(StatusCode::GATEWAY_TIMEOUT, SLOW),
            Err(Failed::Refused) => fail(StatusCode::BAD_GATEWAY, NOT_DONE),
        }
    }

    fn preview(&self, body: Map<String, Value>) -> Response {
        if body.keys().any(|k| k != "schedule") {
            return fail(StatusCode::BAD_REQUEST, "unknown field");
        }
        let schedule = match parse_schedule(body.get("schedule")) {
            Ok(schedule) => schedule,
            Err(why) => return fail(StatusCode::BAD_REQUEST, why),
        };
        let value = calendar(&schedule);
        match self.next_runs(&value) {
            Ok(next) => respond(StatusCode::OK, &json!({"calendar": value, "next": next})),
            Err(answer) => answer,
        }
    }

    /// The list of `jobs.rs`, with the app's own jobs added from their files and the timer states.
    fn list(&self, now: i64) -> Value {
        let (mut list, timers) = list_jobs_full(&self.env, now, &TimeZone::system());
        let state = |unit: &str| timers.iter().find(|t| t.unit == unit).cloned();
        let mut own = Vec::new();
        for (id, found) in self.all_own() {
            let (_, timer) = unit_names(&id);
            let OwnTimer {
                next_run,
                last_run,
                last_exit,
                ..
            } = state(&timer).unwrap_or(OwnTimer {
                unit: String::new(),
                next_run: None,
                last_run: None,
                last_exit: None,
            });
            let mut row = json!({
                "kind": "systemd",
                "own": true,
                "id": id,
                "unit": timer,
                "paused": self.paused(&timer),
                "next_run": next_run,
                "last_run": last_run,
                "last_exit": last_exit,
                "last_result": last_exit.map(|code| if code == 0 { "ok" } else { "failed" }),
            });
            match found {
                Ok(saved) => {
                    row["name"] = json!(saved.spec.name);
                    row["command"] = json!(saved.spec.preset.program());
                    row["schedule"] = json!(calendar(&saved.spec.schedule));
                    row["editable"] = json!(true);
                    row["settings"] = spec_json(&saved.spec);
                }
                Err(why) => {
                    row["name"] = json!(timer);
                    row["command"] = Value::Null;
                    row["schedule"] = Value::Null;
                    row["editable"] = json!(false);
                    row["reason"] = json!(why);
                }
            }
            own.push(row);
        }
        if let Some(Value::Array(jobs)) = list.get_mut("jobs") {
            jobs.extend(own);
        }
        list
    }
}

/// The settings of a write body: `confirmed` must be `true`; the rest goes to `parse_spec`.
fn settings(mut body: Map<String, Value>) -> Result<Spec, Response> {
    if body.remove("confirmed") != Some(Value::Bool(true)) {
        return Err(fail(StatusCode::BAD_REQUEST, UNCONFIRMED));
    }
    parse_spec(&body).map_err(|why| fail(StatusCode::BAD_REQUEST, why))
}

/// An own unit name: the prefix, a valid id, and `suffix`.
fn own_unit(unit: &str, suffix: &str) -> bool {
    unit.strip_prefix(PREFIX)
        .and_then(|rest| rest.strip_suffix(suffix))
        .is_some_and(valid_id)
}

/// Whether `argv` (tool first) is one of the calls this module may make.
pub(crate) fn allowed(argv: &[&str]) -> bool {
    match argv {
        ["systemctl", "--user", "show-environment" | "daemon-reload"] => true,
        ["systemctl", "--user", "enable" | "disable", "--now", unit]
        | ["systemctl", "--user", "restart", unit] => own_unit(unit, ".timer"),
        ["systemctl", "--user", "start", "--no-block", unit] => own_unit(unit, ".service"),
        ["systemd-analyze", "calendar", "--iterations=3", "--", _] => true,
        [
            "journalctl",
            "--user",
            "-u",
            unit,
            "-n",
            "50",
            "--no-pager",
            "-o",
            "short-iso",
        ] => own_unit(unit, ".service"),
        _ => false,
    }
}

/// The next runs in `systemd-analyze calendar` output, as UTC times: each `Next elapse:` or `Iteration #n:` line, through
/// the `(in UTC):` line after it, or itself when it is already in UTC (the machine's zone is UTC).
pub(crate) fn utc_runs(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let mut runs = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let is_run = line.starts_with("Next elapse:")
            || line.starts_with("Iteration #")
            || line.starts_with("Iter. #");
        if !is_run {
            continue;
        }
        let utc = match lines.get(i + 1).and_then(|l| l.strip_prefix("(in UTC):")) {
            Some(value) => value,
            None => line.split_once(':').map_or("", |(_, value)| value),
        };
        let words: Vec<&str> = utc.split_whitespace().collect();
        if let [_, day, time, "UTC"] = words[..] {
            runs.push(format!("{day}T{time}Z"));
        }
    }
    runs
}

async fn blocking(work: impl FnOnce() -> Response + Send + 'static) -> Response {
    tokio::task::spawn_blocking(work)
        .await
        .unwrap_or_else(|_| fail(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL))
}

/// `GET /api/jobs` (T044, T172): the agent jobs of `jobs.rs` and the app's own jobs.
pub(crate) async fn list(State(api): State<Api>) -> Response {
    let now = api.now();
    blocking(move || respond(StatusCode::OK, &api.jobs.list(now))).await
}

/// `POST /api/jobs` `{name, preset, repo?, account?, prompt?, schedule, confirmed: true}` -> 201 `{id}`.
pub(crate) async fn create(State(api): State<Api>, req: Request) -> Response {
    match object(req, false).await {
        Ok(body) => blocking(move || api.jobs.create(&api, body)).await,
        Err(answer) => answer,
    }
}

/// `PUT /api/jobs/{id}`, the same body -> `{id}`.
pub(crate) async fn edit(State(api): State<Api>, Path(id): Path<String>, req: Request) -> Response {
    match object(req, false).await {
        Ok(body) => blocking(move || api.jobs.edit(&api, &id, body)).await,
        Err(answer) => answer,
    }
}

/// A body that is empty or `{}`, or `{"confirmed": true}` when `confirm`.
async fn empty_or_confirmed(req: Request, confirm: bool) -> Result<(), Response> {
    let mut body = object(req, !confirm).await?;
    if confirm && body.remove("confirmed") != Some(Value::Bool(true)) {
        return Err(fail(StatusCode::BAD_REQUEST, UNCONFIRMED));
    }
    if !body.is_empty() {
        return Err(fail(StatusCode::BAD_REQUEST, "unknown field"));
    }
    Ok(())
}

/// `POST /api/jobs/{id}/pause` (empty body) -> `{paused: true}`.
pub(crate) async fn pause(
    State(api): State<Api>,
    Path(id): Path<String>,
    req: Request,
) -> Response {
    match empty_or_confirmed(req, false).await {
        Ok(()) => blocking(move || api.jobs.act(&id, "pause")).await,
        Err(answer) => answer,
    }
}

/// `POST /api/jobs/{id}/resume` (empty body) -> `{paused: false}`.
pub(crate) async fn resume(
    State(api): State<Api>,
    Path(id): Path<String>,
    req: Request,
) -> Response {
    match empty_or_confirmed(req, false).await {
        Ok(()) => blocking(move || api.jobs.act(&id, "resume")).await,
        Err(answer) => answer,
    }
}

/// `POST /api/jobs/{id}/run` `{confirmed: true}` -> 202 `{started: true}`: the service starts, the answer does not wait.
pub(crate) async fn run(State(api): State<Api>, Path(id): Path<String>, req: Request) -> Response {
    match empty_or_confirmed(req, true).await {
        Ok(()) => blocking(move || api.jobs.act(&id, "run")).await,
        Err(answer) => answer,
    }
}

/// `DELETE /api/jobs/{id}` `{confirmed: true}` -> `{deleted: true}`.
pub(crate) async fn delete(
    State(api): State<Api>,
    Path(id): Path<String>,
    req: Request,
) -> Response {
    match empty_or_confirmed(req, true).await {
        Ok(()) => blocking(move || api.jobs.delete(&id)).await,
        Err(answer) => answer,
    }
}

/// `GET /api/jobs/{id}/output` -> `{lines}`: the last 50 journal lines, a secret-looking one hidden.
pub(crate) async fn output(State(api): State<Api>, Path(id): Path<String>) -> Response {
    blocking(move || api.jobs.output(&id)).await
}

/// `POST /api/jobs/preview` `{schedule}` -> `{calendar, next}`: the next 3 runs, in UTC.
pub(crate) async fn preview(State(api): State<Api>, req: Request) -> Response {
    match object(req, false).await {
        Ok(body) => blocking(move || api.jobs.preview(body)).await,
        Err(answer) => answer,
    }
}

/// Every test has a temp home, a temp unit folder and a `PATH` of fakes that log their argument lists: the owner's user
/// systemd, `claude` and `easy-brain` are never run.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_claude_job_unsets_every_variable_the_agent_run_drops() {
        use easy_personal_core::jobs_write::UNSET;
        for name in crate::agent_run::DROPPED {
            assert!(UNSET.contains(&name), "{name}");
        }
        // the agent run drops every `ANTHROPIC_*` by prefix; systemd has no pattern, so the known names are listed
        for name in [
            "ANTHROPIC_API_KEY",
            "ANTHROPIC_AUTH_TOKEN",
            "ANTHROPIC_PROFILE",
            "ANTHROPIC_BASE_URL",
            "ANTHROPIC_FEDERATION_RULE_ID",
            "ANTHROPIC_ORGANIZATION_ID",
            "ANTHROPIC_FOUNDRY_API_KEY",
            "ANTHROPIC_FOUNDRY_AUTH_TOKEN",
            "ANTHROPIC_AWS_API_KEY",
            "ANTHROPIC_CUSTOM_HEADERS",
            "ANTHROPIC_MODEL",
        ] {
            assert!(UNSET.contains(&name), "{name}");
        }
    }
    use crate::server::router;
    use axum::Router;
    use axum::body::Body;
    use easy_personal_core::jobs_write::{MARKER, read_own};
    use http_body_util::BodyExt;
    use serde_json::{Value, json};
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tower::ServiceExt;

    const TOKEN: &str = "test-token";
    const PORT: u16 = 4242;
    const ID: &str = "0a1b2c3d";
    const ANALYZE: &str = "  Original form: x\nNormalized form: x\n    Next elapse: Thu 2026-12-10 08:00:00 +07\n       (in UTC): Thu 2026-12-10 01:00:00 UTC\n       From now: 1h left\n   Iteration #2: Fri 2026-12-11 08:00:00 +07\n       (in UTC): Fri 2026-12-11 01:00:00 UTC\n       From now: 1 day left\n   Iteration #3: Sat 2026-12-12 08:00:00 +07\n       (in UTC): Sat 2026-12-12 01:00:00 UTC\n       From now: 2 days left\n";

    /// A temp world: `bin/` with fake `systemctl`, `systemd-analyze`, `journalctl`, `claude`, `easy-brain`; `units/`; a store
    /// with a workspace repo and two Claude accounts. Each fake appends `tool args` (NUL-split) to `log`.
    struct World {
        root: PathBuf,
    }

    impl World {
        fn new() -> World {
            static N: AtomicUsize = AtomicUsize::new(0);
            let n = N.fetch_add(1, Ordering::SeqCst);
            let root = std::env::temp_dir().join(format!("ep-t172-{}-{n}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("bin")).unwrap();
            fs::create_dir_all(root.join("repo")).unwrap();
            let root = root.canonicalize().unwrap();
            let world = World { root };
            let d = world.root.display().to_string();
            // systemctl: `enable --now X` makes the wants link and `disable --now X` removes it, as systemd does;
            // `$D/fail-<verb>` makes that verb fail; `list-timers` and `show` answer `$D/timers.json` and `$D/show.txt`
            world.fake(
                "systemctl",
                &format!(
                    r#"D='{d}'
printf '%s\0' systemctl "$@" >> "$D/log"; printf '\n' >> "$D/log"
[ -e "$D/fail-$2" ] && exit 1
case "$2" in
  enable) mkdir -p "$D/units/timers.target.wants"; ln -sf "$D/units/$4" "$D/units/timers.target.wants/$4";;
  disable) rm -f "$D/units/timers.target.wants/$4";;
  list-timers) [ -e "$D/timers.json" ] && cat "$D/timers.json" || printf '[]';;
  show) [ -e "$D/show.txt" ] && cat "$D/show.txt";;
esac
exit 0"#
                ),
            );
            world.fake(
                "systemd-analyze",
                &format!(
                    r#"D='{d}'
printf '%s\0' systemd-analyze "$@" >> "$D/log"; printf '\n' >> "$D/log"
case "$4" in *bad*) echo "Failed to parse" >&2; exit 1;; *never*) printf '    Next elapse: never\n'; exit 0;; esac
cat <<'END'
{ANALYZE}END"#
                ),
            );
            world.fake(
                "journalctl",
                &format!(
                    r#"D='{d}'
printf '%s\0' journalctl "$@" >> "$D/log"; printf '\n' >> "$D/log"
i=0; while [ $i -lt 60 ]; do i=$((i+1)); echo "line $i"; done
echo "token sk-abcdef123456 leaked"
exit 0"#
                ),
            );
            for program in ["claude", "easy-brain"] {
                world.fake(
                    program,
                    &format!("printf '%s\\0' {program} \"$@\" >> '{d}/log'; exit 0"),
                );
            }
            world.fake(
                "easy-personal-rs",
                &format!("printf '%s\\0' ep \"$@\" >> '{d}/log'; exit 0"),
            );
            let store = world.root.join("data/store.sqlite");
            fs::create_dir_all(store.parent().unwrap()).unwrap();
            drop(easy_personal_core::writer::open_for_write(&store).unwrap());
            let conn = rusqlite::Connection::open(&store).unwrap();
            conn.execute_batch(&format!(
                "INSERT INTO agent_accounts (id, provider, folder, label, status, config_dir_env) VALUES \
                 (1, 'claude', '/acc/.claude', 'home', 'confirmed', NULL), \
                 (2, 'claude', '/acc/.claude-work', 'work', 'confirmed', '/acc/.claude-work'), \
                 (4, 'codex', '/acc/.codex', 'cx', 'confirmed', NULL); \
                 INSERT INTO workspaces (id, name) VALUES (50, 'acme'); \
                 INSERT INTO workspace_repos VALUES (50, '{}');",
                world.repo()
            ))
            .unwrap();
            world
        }

        fn fake(&self, name: &str, body: &str) {
            let path = self.root.join("bin").join(name);
            fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }

        fn repo(&self) -> String {
            self.root.join("repo").display().to_string()
        }

        fn units(&self) -> PathBuf {
            self.root.join("units")
        }

        fn jobs(&self) -> Jobs {
            Jobs::new(
                Some(self.root.clone()),
                self.root.join("bin").into_os_string(),
                Some(self.units()),
                Some(self.root.join("bin/easy-personal-rs")),
                Duration::from_secs(5),
            )
        }

        fn app(&self) -> Router {
            let store = self.root.join("data/store.sqlite");
            let api = Api::new(move || Ok(store.clone()), || 0).with_jobs(self.jobs());
            router(TOKEN.into(), PORT, api)
        }

        /// Each call the fakes logged, as its argument list.
        fn calls(&self) -> Vec<Vec<String>> {
            let text = fs::read_to_string(self.root.join("log")).unwrap_or_default();
            text.lines()
                .filter(|l| !l.is_empty())
                .map(|l| {
                    l.trim_end_matches('\0')
                        .split('\0')
                        .map(str::to_string)
                        .collect()
                })
                .collect()
        }

        fn systemctl_calls(&self) -> Vec<String> {
            self.calls()
                .into_iter()
                .filter(|c| c[0] == "systemctl")
                .map(|c| c[1..].join(" "))
                .filter(|c| !c.starts_with("--user list-timers") && !c.starts_with("--user show "))
                .collect()
        }

        fn clear_log(&self) {
            let _ = fs::remove_file(self.root.join("log"));
        }

        fn files(&self) -> Vec<String> {
            let mut names: Vec<String> = fs::read_dir(self.units())
                .map(|d| {
                    d.flatten()
                        .map(|e| e.file_name().to_string_lossy().into_owned())
                        .collect()
                })
                .unwrap_or_default();
            names.sort();
            names
        }

        fn read(&self, name: &str) -> String {
            fs::read_to_string(self.units().join(name)).unwrap()
        }
    }

    impl Drop for World {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn request(method: &str, uri: &str) -> axum::http::request::Builder {
        Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .header("host", format!("127.0.0.1:{PORT}"))
            .header("x-dashboard-token", TOKEN)
    }

    async fn send(app: &Router, method: &str, uri: &str, body: &str) -> (u16, Value) {
        let request = request(method, uri)
            .body(Body::from(body.to_string()))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status().as_u16();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    fn claude_body(world: &World) -> Value {
        json!({
            "name": "Morning check", "preset": "claude", "repo": world.repo(),
            "prompt": "look at the board", "schedule": {"kind": "daily", "at": "08:00"}, "confirmed": true,
        })
    }

    async fn create(world: &World, app: &Router, body: &Value) -> String {
        let (status, answer) = send(app, "POST", "/api/jobs", &body.to_string()).await;
        assert_eq!(status, 201, "{answer}");
        let id = answer["id"].as_str().unwrap().to_string();
        assert!(easy_personal_core::jobs_write::valid_id(&id));
        let _ = world;
        id
    }

    #[test]
    fn only_the_fixed_calls_on_the_apps_own_units_are_allowed() {
        let t = format!("easy-personal-job-{ID}.timer");
        let s = format!("easy-personal-job-{ID}.service");
        for ok in [
            vec!["systemctl", "--user", "show-environment"],
            vec!["systemctl", "--user", "daemon-reload"],
            vec!["systemctl", "--user", "enable", "--now", &t],
            vec!["systemctl", "--user", "disable", "--now", &t],
            vec!["systemctl", "--user", "restart", &t],
            vec!["systemctl", "--user", "start", "--no-block", &s],
            vec![
                "systemd-analyze",
                "calendar",
                "--iterations=3",
                "--",
                "daily",
            ],
            vec![
                "journalctl",
                "--user",
                "-u",
                &s,
                "-n",
                "50",
                "--no-pager",
                "-o",
                "short-iso",
            ],
        ] {
            assert!(allowed(&ok), "{ok:?}");
        }
        for bad in [
            vec!["systemctl", "enable", "--now", &t],
            vec!["systemctl", "--user", "enable", "--now", "other.timer"],
            vec![
                "systemctl",
                "--user",
                "enable",
                "--now",
                "easy-personal-job-../../x.timer",
            ],
            vec!["systemctl", "--user", "enable", "--now", &s],
            vec!["systemctl", "--user", "start", "--no-block", &t],
            vec!["systemctl", "--user", "start", &s],
            vec!["systemctl", "--user", "stop", &t],
            vec!["systemctl", "--user", "daemon-reload", "x"],
            vec!["systemctl", "--user", "enable", "--now", &t, "other.timer"],
            vec!["systemd-analyze", "calendar", "daily"],
            vec!["systemd-analyze", "verify", "--", "x"],
            vec![
                "journalctl",
                "--user",
                "-u",
                "other.service",
                "-n",
                "50",
                "--no-pager",
                "-o",
                "short-iso",
            ],
            vec![
                "journalctl",
                "-u",
                &s,
                "-n",
                "50",
                "--no-pager",
                "-o",
                "short-iso",
            ],
            vec!["sh", "-c", "id"],
            vec![],
        ] {
            assert!(!allowed(&bad), "{bad:?}");
        }
    }

    #[tokio::test]
    async fn create_writes_two_private_files_reloads_and_enables_the_timer() {
        let world = World::new();
        let app = world.app();
        let id = create(&world, &app, &claude_body(&world)).await;
        let (service, timer) = (
            format!("easy-personal-job-{id}.service"),
            format!("easy-personal-job-{id}.timer"),
        );
        assert_eq!(
            world.files(),
            [service.clone(), timer.clone(), "timers.target.wants".into()]
        );
        for name in [&service, &timer] {
            let mode = fs::metadata(world.units().join(name))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600, "{name}");
        }
        let saved = read_own(&id, &world.read(&service), &world.read(&timer)).unwrap();
        assert_eq!(
            saved.exec,
            [
                world.root.join("bin/claude").display().to_string(),
                "-p".into(),
                "look at the board".into()
            ]
        );
        assert_eq!(saved.dir, Some(world.repo()));
        assert_eq!(saved.config_dir, None);
        assert!(
            world
                .read(&timer)
                .contains("\nOnCalendar=*-*-* 08:00:00\nPersistent=true\n")
        );
        assert_eq!(
            world.systemctl_calls(),
            [
                "--user show-environment",
                "--user daemon-reload",
                &format!("--user enable --now {timer}")
            ]
        );
        let analyze: Vec<Vec<String>> = world
            .calls()
            .into_iter()
            .filter(|c| c[0] == "systemd-analyze")
            .collect();
        assert_eq!(
            analyze,
            [[
                "systemd-analyze",
                "calendar",
                "--iterations=3",
                "--",
                "*-*-* 08:00:00"
            ]]
        );
        assert!(
            !world.calls().iter().any(|c| c[0] == "claude"),
            "create runs nothing of the job"
        );
    }

    #[tokio::test]
    async fn a_named_account_is_resolved_to_its_folder_and_the_other_presets_need_no_store() {
        let world = World::new();
        let app = world.app();
        let mut body = claude_body(&world);
        body["account"] = json!("work");
        let id = create(&world, &app, &body).await;
        let service = world.read(&format!("easy-personal-job-{id}.service"));
        assert!(
            service.contains("\nEnvironment=\"CLAUDE_CONFIG_DIR=/acc/.claude-work\"\n"),
            "{service}"
        );
        let timer = world.read(&format!("easy-personal-job-{id}.timer"));
        assert_eq!(
            read_own(&id, &service, &timer)
                .unwrap()
                .spec
                .account
                .as_deref(),
            Some("2")
        );
        for (preset, program, arg) in [
            ("ingest", "bin/easy-personal-rs", "ingest"),
            ("brain-next", "bin/easy-brain", "next"),
        ] {
            let body = json!({"name": preset, "preset": preset, "schedule": {"kind": "hourly"}, "confirmed": true});
            let id = create(&world, &app, &body).await;
            let service = world.read(&format!("easy-personal-job-{id}.service"));
            let saved = read_own(
                &id,
                &service,
                &world.read(&format!("easy-personal-job-{id}.timer")),
            )
            .unwrap();
            assert_eq!(
                saved.exec,
                [
                    world.root.join(program).display().to_string(),
                    arg.to_string()
                ]
            );
            assert_eq!(saved.dir, None);
        }
    }

    #[tokio::test]
    async fn a_refused_body_runs_nothing_and_writes_nothing() {
        let world = World::new();
        let app = world.app();
        let good = claude_body(&world);
        let with = |key: &str, value: Value| {
            let mut b = good.clone();
            b[key] = value;
            b.to_string()
        };
        let mut no_confirm = good.clone();
        no_confirm.as_object_mut().unwrap().remove("confirmed");
        for (body, want) in [
            (no_confirm.to_string(), 400),
            (with("confirmed", json!(false)), 400),
            (with("confirmed", json!("true")), 400),
            (with("command", json!("/bin/sh -c id")), 400),
            (with("preset", json!("sh")), 400),
            (with("repo", json!("/not/registered")), 400),
            (with("account", json!("nobody")), 400),
            (with("account", json!("cx")), 400),
            (with("prompt", json!("")), 400),
            (with("prompt", json!("x".repeat(8_001))), 400),
            (with("prompt", json!("a\u{0}b")), 400),
            (with("prompt", json!("key sk-abcdef123456")), 400),
            (with("name", json!("a\nb")), 400),
            (
                with("schedule", json!({"kind": "daily", "at": "25:00"})),
                400,
            ),
            ("[1]".to_string(), 400),
            ("{".to_string(), 400),
        ] {
            let (status, answer) = send(&app, "POST", "/api/jobs", &body).await;
            assert_eq!(status, want, "{body} {answer}");
            assert!(answer["error"].is_string(), "{body}");
        }
        assert!(world.calls().is_empty(), "{:?}", world.calls());
        assert!(world.files().is_empty());
        // a schedule systemd refuses, or one that never runs: the calendar check ran, nothing else
        for calendar in ["bad one", "never again"] {
            let body = with("schedule", json!({"kind": "custom", "calendar": calendar}));
            assert_eq!(
                send(&app, "POST", "/api/jobs", &body).await.0,
                400,
                "{calendar}"
            );
        }
        assert!(world.calls().iter().all(|c| c[0] == "systemd-analyze"));
        assert!(world.files().is_empty());
        // the repo folder is registered but gone
        fs::remove_dir_all(world.root.join("repo")).unwrap();
        assert_eq!(
            send(&app, "POST", "/api/jobs", &good.to_string()).await.0,
            400
        );
        assert!(world.files().is_empty());
    }

    #[tokio::test]
    async fn a_refused_request_never_reaches_the_route() {
        let world = World::new();
        let app = world.app();
        let body = claude_body(&world).to_string();
        let host = format!("127.0.0.1:{PORT}");
        for (method, uri) in [
            ("POST", "/api/jobs".to_string()),
            ("PUT", format!("/api/jobs/{ID}")),
            ("POST", format!("/api/jobs/{ID}/pause")),
            ("POST", format!("/api/jobs/{ID}/resume")),
            ("POST", format!("/api/jobs/{ID}/run")),
            ("DELETE", format!("/api/jobs/{ID}")),
            ("POST", "/api/jobs/preview".to_string()),
        ] {
            for refused in [
                Request::builder()
                    .method(method)
                    .uri(&uri)
                    .header("host", &host),
                Request::builder()
                    .method(method)
                    .uri(&uri)
                    .header("host", "evil.invalid:1")
                    .header("x-dashboard-token", TOKEN),
                request(method, &uri).header("origin", "http://evil.invalid"),
            ] {
                let refused = refused
                    .header("content-type", "application/json")
                    .body(Body::from(body.clone()))
                    .unwrap();
                let status = app
                    .clone()
                    .oneshot(refused)
                    .await
                    .unwrap()
                    .status()
                    .as_u16();
                assert_eq!(status, 403, "{method} {uri}");
            }
        }
        assert!(world.calls().is_empty());
        assert!(world.files().is_empty());
    }

    #[tokio::test]
    async fn two_jobs_cannot_share_a_name() {
        let world = World::new();
        let app = world.app();
        create(&world, &app, &claude_body(&world)).await;
        let (status, answer) =
            send(&app, "POST", "/api/jobs", &claude_body(&world).to_string()).await;
        assert_eq!(status, 409, "{answer}");
        assert_eq!(world.files().len(), 3);
    }

    #[tokio::test]
    async fn no_user_systemd_refuses_the_create_and_a_failed_enable_keeps_nothing() {
        let world = World::new();
        let app = world.app();
        fs::write(world.root.join("fail-show-environment"), "").unwrap();
        let (status, answer) =
            send(&app, "POST", "/api/jobs", &claude_body(&world).to_string()).await;
        assert_eq!(status, 503, "{answer}");
        assert!(answer["error"].as_str().unwrap().contains("systemd"));
        assert!(world.files().is_empty());
        fs::remove_file(world.root.join("fail-show-environment")).unwrap();
        fs::write(world.root.join("fail-enable"), "").unwrap();
        world.clear_log();
        let (status, _) = send(&app, "POST", "/api/jobs", &claude_body(&world).to_string()).await;
        assert_eq!(status, 502);
        assert!(
            world.files().iter().all(|f| f == "timers.target.wants"),
            "{:?}",
            world.files()
        );
        let calls = world.systemctl_calls();
        assert_eq!(calls.last().unwrap(), "--user daemon-reload", "{calls:?}");
    }

    #[tokio::test]
    async fn pause_resume_run_and_delete_make_their_one_call_each() {
        let world = World::new();
        let app = world.app();
        let id = create(&world, &app, &claude_body(&world)).await;
        let timer = format!("easy-personal-job-{id}.timer");
        let service = format!("easy-personal-job-{id}.service");
        let base = format!("/api/jobs/{id}");
        world.clear_log();
        assert_eq!(
            send(&app, "POST", &format!("{base}/pause"), "").await,
            (200, json!({"paused": true}))
        );
        assert_eq!(
            world.systemctl_calls(),
            [format!("--user disable --now {timer}")]
        );
        world.clear_log();
        assert_eq!(
            send(&app, "POST", &format!("{base}/resume"), "{}").await,
            (200, json!({"paused": false}))
        );
        assert_eq!(
            world.systemctl_calls(),
            [format!("--user enable --now {timer}")]
        );
        world.clear_log();
        assert_eq!(
            send(&app, "POST", &format!("{base}/run"), "").await.0,
            400,
            "run needs confirmed"
        );
        assert!(world.calls().is_empty());
        assert_eq!(
            send(
                &app,
                "POST",
                &format!("{base}/run"),
                r#"{"confirmed":true}"#
            )
            .await,
            (202, json!({"started": true}))
        );
        assert_eq!(
            world.systemctl_calls(),
            [format!("--user start --no-block {service}")]
        );
        world.clear_log();
        assert_eq!(
            send(&app, "DELETE", &base, "{}").await.0,
            400,
            "delete needs confirmed"
        );
        assert!(world.calls().is_empty());
        assert_eq!(
            send(&app, "DELETE", &base, r#"{"confirmed":true}"#).await,
            (200, json!({"deleted": true}))
        );
        assert_eq!(
            world.systemctl_calls(),
            [
                format!("--user disable --now {timer}"),
                "--user daemon-reload".to_string()
            ]
        );
        assert!(!world.units().join(&timer).exists() && !world.units().join(&service).exists());
        assert_eq!(
            send(&app, "POST", &format!("{base}/pause"), "").await.0,
            404
        );
    }

    #[tokio::test]
    async fn edit_rewrites_the_files_and_restarts_only_a_running_timer() {
        let world = World::new();
        let app = world.app();
        let id = create(&world, &app, &claude_body(&world)).await;
        let timer = format!("easy-personal-job-{id}.timer");
        let mut body = claude_body(&world);
        body["prompt"] = json!("a new prompt");
        body["schedule"] = json!({"kind": "weekly", "day": "fri", "at": "17:30"});
        world.clear_log();
        assert_eq!(
            send(&app, "PUT", &format!("/api/jobs/{id}"), &body.to_string()).await,
            (200, json!({"id": id}))
        );
        let saved = read_own(
            &id,
            &world.read(&format!("easy-personal-job-{id}.service")),
            &world.read(&timer),
        )
        .unwrap();
        assert_eq!(saved.spec.prompt.as_deref(), Some("a new prompt"));
        assert!(
            world
                .read(&timer)
                .contains("\nOnCalendar=Fri *-*-* 17:30:00\n")
        );
        assert_eq!(
            world.systemctl_calls(),
            [
                "--user daemon-reload".to_string(),
                format!("--user restart {timer}")
            ]
        );
        // the same name as itself is fine; paused, it is not restarted
        send(&app, "POST", &format!("/api/jobs/{id}/pause"), "").await;
        body["prompt"] = json!("third");
        world.clear_log();
        assert_eq!(
            send(&app, "PUT", &format!("/api/jobs/{id}"), &body.to_string())
                .await
                .0,
            200
        );
        assert_eq!(world.systemctl_calls(), ["--user daemon-reload"]);
        // a failed reload puts the old files back
        let before = (
            world.read(&format!("easy-personal-job-{id}.service")),
            world.read(&timer),
        );
        fs::write(world.root.join("fail-daemon-reload"), "").unwrap();
        body["prompt"] = json!("fourth");
        assert_eq!(
            send(&app, "PUT", &format!("/api/jobs/{id}"), &body.to_string())
                .await
                .0,
            502
        );
        assert_eq!(
            (
                world.read(&format!("easy-personal-job-{id}.service")),
                world.read(&timer)
            ),
            before
        );
    }

    #[tokio::test]
    async fn a_foreign_or_hand_edited_job_is_never_changed() {
        let world = World::new();
        let app = world.app();
        let id = create(&world, &app, &claude_body(&world)).await;
        let timer_path = world.units().join(format!("easy-personal-job-{id}.timer"));
        let edited = world
            .read(&format!("easy-personal-job-{id}.timer"))
            .replace("08:00", "09:00");
        fs::write(&timer_path, &edited).unwrap();
        // a timer with the prefix that the app never wrote
        fs::write(
            world.units().join(format!("easy-personal-job-{ID}.timer")),
            "[Timer]\nOnCalendar=daily\n",
        )
        .unwrap();
        fs::write(
            world
                .units()
                .join(format!("easy-personal-job-{ID}.service")),
            "[Service]\nExecStart=/bin/true\n",
        )
        .unwrap();
        world.clear_log();
        for target in [id.as_str(), ID] {
            let base = format!("/api/jobs/{target}");
            for (method, uri, body) in [
                ("PUT", base.clone(), claude_body(&world).to_string()),
                ("POST", format!("{base}/pause"), String::new()),
                ("POST", format!("{base}/resume"), String::new()),
                (
                    "POST",
                    format!("{base}/run"),
                    r#"{"confirmed":true}"#.to_string(),
                ),
                ("DELETE", base.clone(), r#"{"confirmed":true}"#.to_string()),
            ] {
                let (status, answer) = send(&app, method, &uri, &body).await;
                assert_eq!(status, 409, "{method} {uri} {answer}");
                assert!(
                    answer["error"].as_str().unwrap().contains("read-only"),
                    "{answer}"
                );
            }
            assert_eq!(
                send(&app, "GET", &format!("{base}/output"), "").await.0,
                409
            );
        }
        assert!(
            world.systemctl_calls().is_empty(),
            "{:?}",
            world.systemctl_calls()
        );
        assert_eq!(fs::read_to_string(&timer_path).unwrap(), edited);
        // a bad id never names a file
        for bad in ["..%2F..%2Fx", "0A1B2C3D", "zzzzzzzz", "0a1b2c3"] {
            assert_eq!(
                send(&app, "POST", &format!("/api/jobs/{bad}/pause"), "")
                    .await
                    .0,
                404,
                "{bad}"
            );
        }
        assert!(world.systemctl_calls().is_empty());
        // the list shows both as the app's but read-only, with the reason
        let (status, list) = send(&app, "GET", "/api/jobs", "").await;
        assert_eq!(status, 200);
        let own: Vec<&Value> = list["jobs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|j| j["own"] == true)
            .collect();
        assert_eq!(own.len(), 2, "{list}");
        for row in own {
            assert_eq!(row["editable"], false, "{row}");
            assert!(row["reason"].is_string(), "{row}");
            assert!(row.get("settings").is_none(), "{row}");
        }
    }

    #[tokio::test]
    async fn the_list_adds_the_apps_jobs_with_their_state_and_keeps_the_others() {
        let world = World::new();
        let app = world.app();
        let id = create(&world, &app, &claude_body(&world)).await;
        let paused = create(&world, &app, &json!({"name": "ingest", "preset": "ingest", "schedule": {"kind": "hourly"}, "confirmed": true})).await;
        send(&app, "POST", &format!("/api/jobs/{paused}/pause"), "").await;
        fs::write(
            world.root.join("timers.json"),
            format!(
                r#"[{{"unit":"easy-personal-job-{id}.timer","activates":"easy-personal-job-{id}.service","next":1765328400000000,"last":1765242000000000}},{{"unit":"other.timer","activates":"other.service","next":0,"last":0}}]"#
            ),
        )
        .unwrap();
        fs::write(
            world.root.join("show.txt"),
            format!("Id=easy-personal-job-{id}.service\nExecMainStatus=1\n\nId=other.service\nExecStart={{ path=/x/claude ; argv[]=/x/claude -p secret ; ignore_errors=no }}\nExecMainStatus=0\n\nId=other.timer\nTimersCalendar={{ OnCalendar=daily ; next_elapse=0 }}\n"),
        )
        .unwrap();
        let (status, list) = send(&app, "GET", "/api/jobs", "").await;
        assert_eq!(status, 200, "{list}");
        let rows = list["jobs"].as_array().unwrap();
        let other = rows.iter().find(|r| r["name"] == "other.timer").unwrap();
        assert!(other.get("own").is_none());
        assert_eq!(other["command"], "claude");
        let mine = rows.iter().find(|r| r["id"] == json!(id)).unwrap();
        assert_eq!(mine["own"], true);
        assert_eq!(mine["editable"], true);
        assert_eq!(mine["name"], "Morning check");
        assert_eq!(mine["command"], "claude");
        assert_eq!(mine["schedule"], "*-*-* 08:00:00");
        assert_eq!(mine["paused"], false);
        assert_eq!(mine["next_run"], "2025-12-10T01:00:00Z");
        assert_eq!(mine["last_run"], "2025-12-09T01:00:00Z");
        assert_eq!(mine["last_exit"], 1);
        assert_eq!(mine["last_result"], "failed");
        assert_eq!(mine["settings"]["prompt"], "look at the board");
        assert_eq!(mine["settings"]["repo"], json!(world.repo()));
        let ingest = rows.iter().find(|r| r["id"] == json!(paused)).unwrap();
        assert_eq!(
            (ingest["paused"].clone(), ingest["command"].clone()),
            (json!(true), json!("easy-personal"))
        );
        assert_eq!(ingest["next_run"], Value::Null);
        assert_eq!(ingest["last_result"], Value::Null);
        assert!(
            !list.to_string().contains("secret"),
            "a foreign command's arguments never leave"
        );
    }

    #[tokio::test]
    async fn the_output_is_the_last_fifty_lines_with_a_secret_hidden() {
        let world = World::new();
        let app = world.app();
        let id = create(&world, &app, &claude_body(&world)).await;
        world.clear_log();
        let (status, answer) = send(&app, "GET", &format!("/api/jobs/{id}/output"), "").await;
        assert_eq!(status, 200, "{answer}");
        let lines = answer["lines"].as_array().unwrap();
        assert_eq!(lines.len(), 50);
        assert_eq!(lines[0], "line 12");
        assert_eq!(lines[49], "(hidden: looks like a secret)");
        assert!(!answer.to_string().contains("sk-"));
        let service = format!("easy-personal-job-{id}.service");
        assert_eq!(
            world.calls(),
            [[
                "journalctl",
                "--user",
                "-u",
                service.as_str(),
                "-n",
                "50",
                "--no-pager",
                "-o",
                "short-iso"
            ]]
        );
        assert_eq!(
            send(&app, "GET", &format!("/api/jobs/{ID}/output"), "")
                .await
                .0,
            404
        );
    }

    #[tokio::test]
    async fn the_preview_gives_the_calendar_and_the_next_three_runs() {
        let world = World::new();
        let app = world.app();
        let (status, answer) = send(
            &app,
            "POST",
            "/api/jobs/preview",
            r#"{"schedule":{"kind":"weekdays","at":"08:00"}}"#,
        )
        .await;
        assert_eq!(status, 200, "{answer}");
        assert_eq!(
            answer,
            json!({"calendar": "Mon..Fri *-*-* 08:00:00", "next": ["2026-12-10T01:00:00Z", "2026-12-11T01:00:00Z", "2026-12-12T01:00:00Z"]})
        );
        for body in [
            r#"{"schedule":{"kind":"custom","calendar":"bad"}}"#,
            r#"{"schedule":{"kind":"custom","calendar":"never"}}"#,
            r#"{"schedule":{"kind":"x"}}"#,
            r#"{"schedule":{"kind":"hourly"},"x":1}"#,
            "{}",
        ] {
            assert_eq!(
                send(&app, "POST", "/api/jobs/preview", body).await.0,
                400,
                "{body}"
            );
        }
        assert!(world.systemctl_calls().is_empty());
        assert!(world.files().is_empty());
    }

    #[test]
    fn the_calendar_reader_takes_the_utc_lines_or_the_utc_elapse_lines() {
        assert_eq!(
            utc_runs(ANALYZE),
            [
                "2026-12-10T01:00:00Z",
                "2026-12-11T01:00:00Z",
                "2026-12-12T01:00:00Z"
            ]
        );
        let utc_zone = "Normalized form: daily\n    Next elapse: Thu 2026-12-10 00:00:00 UTC\n       From now: 1h left\n   Iteration #2: Fri 2026-12-11 00:00:00 UTC\n";
        assert_eq!(
            utc_runs(utc_zone),
            ["2026-12-10T00:00:00Z", "2026-12-11T00:00:00Z"]
        );
        assert!(utc_runs("    Next elapse: never\n").is_empty());
        assert!(MARKER.starts_with("# "));
    }

    #[tokio::test]
    async fn a_second_write_during_a_write_is_a_409() {
        let world = World::new();
        let app = world.app();
        let id = create(&world, &app, &claude_body(&world)).await;
        let d = world.root.display().to_string();
        // systemctl waits for `$D/go` while a write runs
        world.fake(
            "systemctl",
            &format!("D='{d}'\ntouch \"$D/started\"; n=0; while [ ! -e \"$D/go\" ] && [ $n -lt 100 ]; do n=$((n+1)); sleep 0.05; done; exit 0"),
        );
        let first = tokio::spawn({
            let app = app.clone();
            let uri = format!("/api/jobs/{id}/pause");
            async move { send(&app, "POST", &uri, "").await }
        });
        while !world.root.join("started").exists() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert_eq!(
            send(&app, "POST", &format!("/api/jobs/{id}/resume"), "")
                .await
                .0,
            409
        );
        fs::write(world.root.join("go"), "").unwrap();
        assert_eq!(first.await.unwrap().0, 200);
    }
}
