//! The Brain page's routes (DDR-0012): `GET /api/brain` (T143, FR-142), `POST /api/brain/state` (T144, FR-144),
//! `POST /api/brain/request` (T148, FR-148), `POST /api/brain/answer` (T149, FR-149), and `POST /api/brain/chat` and
//! `POST /api/brain/window` (T150, FR-150).
//!
//! `GET` is the core's read of four files of `~/.easy-brain/` and its `requests/` and `questions/` plus `program`: whether an `easy-brain` program was found, and
//! `chat` (T145, FR-145): the id of the newest session of the live list that was started in `~/.easy-brain/home`, else null.
//! `chat_runs` (T150): whether a brain chat runs, which no file says. It is looked up in `/proc` by easy-brain's own rule, and null
//! when that cannot be known.
//!
//! `POST {"on": bool, "confirmed": true}` runs the installed `easy-brain on` or `easy-brain off`. It sits behind the guard in
//! `server.rs` and uses the body rules of `writes.rs` (content type 415, size 413, JSON object 400). The page picks one of two
//! fixed words; it never names the program, and no other field is taken.
//!
//! - The program is the first executable regular file `easy-brain` on `PATH`, else in `~/.cargo/bin`, else in `~/.local/bin`
//!   (an app started from the menu has neither on its `PATH`, T114).
//! - It runs with fixed arguments, never a shell, in a process group of its own, for at most 10 s: then the whole group is
//!   killed. One run at a time (409). Its output goes to `/dev/null` and is never read (NFR-002), except for `next` and `run`
//!   below.
//! - The answer is the state read again from `config.json`, and a success only when that is the wanted one: the exit code
//!   decides nothing. This app writes no file of easy-brain.
//!
//! `POST {"text": "...", "confirmed": true}` runs `easy-brain request add -` by the same rules, the text on standard input only. It
//! answers the id of the new file in `requests/` that holds this text. The file decides, also when the run failed or was
//! stopped; else the error says whether the request is in the list.
//!
//! `POST {"id": "Q7", "hash": "...", "option": 2, "confirmed": true}`, or `"text": "..."` in place of `option`, runs `easy-brain
//! answer Q7 --hash <hash> --option 2`, or `... -` with the text on standard input, by the same rules. It answers that question
//! or none: its file is read anew first, and a question that is not open, has another hash, is for the owner to do by hand, or
//! whose text or whole command the page does not show is refused before anything runs. Each argument is made from a value this
//! file checked. Success is read back from the question's file.
//!
//! `POST {"run": bool, "confirmed": true}` to `chat` runs `easy-brain chat --detach` or `chat --stop`; success is read back from the
//! processes. `POST {"window": "r/T1", "started": n, "run": bool, "confirmed": true}` to `window` runs `easy-brain resume <repo>
//! [--ticket <ID>]` or `stop <repo> [--ticket <ID>] --started <n>`: the repo, the ticket and the time come from a fresh read of
//! `checkpoint.json`, and a window that is not there, was replaced, or is not in the state for it is refused before anything runs.
//! Success is read back from that file; a `stop` that failed is "not known" when the file says "stopped". These four have three times the limit. Only for `resume` the first 4 KiB of the error
//! output are searched for one fixed text, "no free slot"; the output goes nowhere. The app sends no signal to a chat or a session.
//!
//! T184 (FR-161, DDR-0014): `GET /api/brain/next` runs `easy-brain next` and answers its rows, typed by the core; `POST /api/brain/run
//! {"act": ..., "confirmed": true}` runs one argument list of a closed table ([`Act`]): `start`, `send`, `close`, `view`, `recover`,
//! `view --chat`, `view --shell`. Each value is checked at the call (a registered repo, a ticket id, a window in `checkpoint.json`,
//! a text of at most 8,000 characters as one argument after `--`), and the answer is what it printed, at most 40 lines and 8 KiB,
//! cleaned, and hidden whole when a line looks like a secret; never stored. A non-zero exit is `ok: false` with those lines. No act
//! starts the brain chat.
//!
//! T186 (FR-161): `GET /api/brain/settings` runs `profile`, `profile --list`, `notify`, `loop`, `remote-control` and `timer`, each with
//! fixed arguments and the same limits, and answers one field of each, typed by the core: a command that fails is `unknown` for its
//! field only, and an easy-brain with no `timer` command has the timer `unavailable`. The act table gains `profile -- <name>` (a
//! name of a fresh `profile --list`), `repo add -- <path>` (an absolute path with no `..`, a folder of this user at the call),
//! `init`, `init --update`, `notify on|off`, `mcp --install`, `loop <n>` (1, 2, 5, 10, 15 or 30), `remote-control on|off` and
//! `timer install|remove`. None of them starts or stops the brain chat: a new loop interval or Remote Control waits for its next
//! start.

#![allow(clippy::result_large_err)]

use crate::agent_routes::object;
use crate::answer_bridge::own_uid;
use crate::api::{Api, INTERNAL, error_body, respond};
use crate::claude_cli::{is_executable, kill_group, which};
use crate::transcript_route::answer;
use crate::writes::fail;
use axum::extract::{Request, State};
use axum::http::{StatusCode, Uri};
use axum::response::Response;
use easy_personal_core::brain::{
    self, Aim, Bad, LOOP_MINUTES, MAX_REQUEST_CHARS, NoAim, NoReply, Records, Reply, Saved,
    Setting, request_key,
};
use easy_personal_core::memgraph::transcript_start_folder;
use serde_json::{Map, Value, json};
use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

const PROGRAM: &str = "easy-brain";
/// The brain chat's folder, under the home folder.
const CHAT_FOLDER: &str = ".easy-brain/home";
/// Under the home folder, in this order, when `PATH` has none.
const HOME_BINS: [&str; 2] = [".cargo/bin", ".local/bin"];
const LIMIT: Duration = Duration::from_secs(10);
/// A start or a stop may take this many times the limit: easy-brain waits up to 15 s for another start or stop of a chat, and up to
/// 10 s for the new chat to be seen.
const LONGER: u32 = 3;
const POLL: Duration = Duration::from_millis(10);

const NOT_FOUND: &str =
    "easy-brain was not found on the PATH, in ~/.cargo/bin or in ~/.local/bin; install it first";
const BUSY: &str = "easy-brain is already running for this page; try again in a moment";
const NOT_RUN: &str = "easy-brain could not be started";
const TOO_SLOW: &str = "easy-brain did not finish in time and was stopped";
const UNCHANGED: &str =
    "easy-brain ran, but its state did not change; run it in a terminal to see why";

const UNCONFIRMED: &str = "confirmed must be true: this runs easy-brain on your computer";

const REFUSED: &str = "easy-brain did not take it; it refuses one when a Claude session started this app: then close it and start the app from the menu";
const NO_REQUESTS: &str = "easy-brain has no requests/ folder; update easy-brain, and this works once the updated one has run";
const UNREADABLE: &str =
    "easy-brain's requests/ folder cannot be read: it must be a real folder that you own";
/// Ends every error after which the request is surely not there.
const NOT_LISTED: &str = "The request is not in the list";
const NOT_KNOWN: &str = "It is not known whether the request is in the list, because easy-brain's requests cannot be read; look at the list before you send it again";

/// Ends every error after which the answer is surely not saved.
const NOT_SAVED: &str = "The answer was not saved";
const NOT_KNOWN_ANSWER: &str = "It is not known whether the answer was saved, because the question cannot be read now; look at it again before you answer";
const OTHER_SAVED: &str =
    "the question was answered or closed another way at the same moment; this answer was not saved";
const GONE: &str = "this question is gone: it was closed. Nothing was sent";
const UNREAD: &str = "this question cannot be read now. Nothing was sent";

/// What easy-brain writes when `resume` finds no slot, and how much of its error output is searched for it.
const NO_SLOT: &str = "no free slot";
const SEARCHED: usize = 4096;
/// What is kept of what `next` prints, and of its error output (T184).
const NEXT_KEPT: usize = 256 * 1024;
const NEXT_ERRORS: usize = 16 * 1024;
/// What is kept of what an act prints: one byte more than the page gets, so that "more" is known (FR-161).
const SAID_KEPT: usize = 8 * 1024 + 1;
/// Reads of a pipe after its run ended.
const DRAINS: usize = 64;
const NO_SLOT_WORDS: &str =
    "there is no free slot for it now: wait until a session has ended, then start it again";
const NOT_DONE: &str = "easy-brain did not do it; run it in a terminal to see why";
const CHAT_UNKNOWN: &str = "it cannot be seen whether a brain chat runs: easy-brain's config.json or this computer's processes cannot be read";
const NOT_KNOWN_WINDOW: &str =
    "It is not known whether the session was started or stopped; look at its window";

/// The status and the words of a window that is refused before anything runs.
fn no_aim(why: NoAim) -> (StatusCode, String) {
    let words = match why {
        NoAim::Unread => "easy-brain's files cannot be read now",
        NoAim::Gone => "this window is no longer in easy-brain's list",
        NoAim::Hidden => "the name of this window looks like it holds a secret",
        NoAim::BadName => "easy-brain has no registered repo and ticket of this name",
        NoAim::Replaced => "this window was replaced since the page was read",
        NoAim::NotRunning => "this window does not run",
        NoAim::NotStopped => "this window was not stopped by you, or it runs again",
        NoAim::Paused => "the brain is paused: resume it first",
    };
    let status = if why == NoAim::Unread {
        StatusCode::SERVICE_UNAVAILABLE
    } else {
        StatusCode::CONFLICT
    };
    (status, format!("{words}. Nothing was done"))
}

/// Whether a live process of this user runs the program `name` in `folder`: easy-brain's own rule (`running` and `runs` in its
/// `src/core/chat.rs`). None when there is no `/proc`.
fn runs_in(folder: &Path, name: &str) -> Option<bool> {
    let mut processes = fs::read_dir("/proc").ok()?.flatten().filter(|entry| {
        let pid = entry.file_name();
        pid.to_str()
            .is_some_and(|pid| pid.bytes().all(|b| b.is_ascii_digit()))
    });
    let Ok(folder) = folder.canonicalize() else {
        return Some(false); // no folder, no chat in it
    };
    Some(processes.any(|entry| {
        let dir = entry.path();
        fs::metadata(&dir).is_ok_and(|meta| meta.uid() == own_uid())
            && fs::read_link(dir.join("cwd")).is_ok_and(|cwd| cwd == folder)
            && is_live(&dir)
            && is_program(&dir, name)
    }))
}

/// Not a zombie: the state is the field after the program's name, which stands in brackets.
fn is_live(dir: &Path) -> bool {
    let stat = fs::read_to_string(dir.join("stat")).unwrap_or_default();
    let state = stat
        .rsplit_once(')')
        .and_then(|(_, rest)| rest.trim_start().chars().next());
    !matches!(state, None | Some('Z' | 'X'))
}

/// The program's file name is that of its first argument, of its second (a script that an interpreter runs), or its command name.
fn is_program(dir: &Path, name: &str) -> bool {
    let cmdline = fs::read(dir.join("cmdline")).unwrap_or_default();
    let cmdline = String::from_utf8_lossy(&cmdline);
    let called = cmdline
        .split('\0')
        .take(2)
        .any(|arg| Path::new(arg).file_name().is_some_and(|file| file == name));
    // the kernel keeps 15 bytes of the command name
    let short: String = name.chars().take(15).collect();
    called || fs::read_to_string(dir.join("comm")).is_ok_and(|comm| comm.trim_end() == short)
}

/// An output pipe of a run, read without waiting: only its first `cap` bytes are kept. Of `resume`, none leaves this file; of
/// `next` and an act (T184), the core's checks decide what does.
struct Kept<R> {
    pipe: R,
    kept: Vec<u8>,
    cap: usize,
    /// More came than was kept.
    more: bool,
}

impl<R: Read + AsRawFd> Kept<R> {
    fn new(pipe: R, cap: usize) -> Self {
        // SAFETY: plain flag calls on a descriptor that `pipe` owns
        unsafe {
            let flags = libc::fcntl(pipe.as_raw_fd(), libc::F_GETFL);
            libc::fcntl(pipe.as_raw_fd(), libc::F_SETFL, flags | libc::O_NONBLOCK);
        }
        Kept {
            pipe,
            kept: Vec::new(),
            cap,
            more: false,
        }
    }

    /// One read; false when there was nothing. What is too much is read too, so that a program with a lot to say is not held up.
    fn read(&mut self) -> bool {
        let mut chunk = [0; 16 * 1024];
        let n = self.pipe.read(&mut chunk).unwrap_or(0);
        let room = self.cap - self.kept.len();
        self.kept.extend(&chunk[..n.min(room)]);
        self.more |= n > room;
        n > 0
    }

    /// After the run: what is still in the pipe, at most [`DRAINS`] reads (a process it left behind may go on writing).
    fn rest(mut self) -> Self {
        for _ in 0..DRAINS {
            if !self.read() {
                break;
            }
        }
        self
    }

    /// What was kept, and whether more came.
    fn done(self) -> (Vec<u8>, bool) {
        (self.kept, self.more)
    }
}

/// The status and the words of an answer that is refused before anything runs.
fn refusal(why: NoReply) -> Failed {
    let words = match why {
        NoReply::Gone => GONE,
        NoReply::Unread => UNREAD,
        NoReply::Answered => "this question is already answered. Nothing was sent",
        NoReply::Closed => "this question was closed. Nothing was sent",
        NoReply::Changed => "this question was changed: read it again. Nothing was sent",
        NoReply::ByHand => "this is for you to do by hand: it takes no answer. Nothing was sent",
        NoReply::Hidden => {
            "this question looks like it holds a secret: answer it in the brain chat. Nothing was sent"
        }
        NoReply::NoYes => {
            "a Yes needs the whole command, shown as it is: look at the window. Nothing was sent"
        }
        NoReply::NoOption => "this question has no such option. Nothing was sent",
    };
    let status = if why == NoReply::NoOption {
        StatusCode::BAD_REQUEST
    } else {
        StatusCode::CONFLICT
    };
    (status, words)
}

/// The status and the text of a failure.
type Failed = (StatusCode, &'static str);

/// What is read of a run's output.
#[derive(Clone, Copy)]
enum Out<'a> {
    /// Nothing: both go to `/dev/null`.
    Nothing,
    /// The first [`SEARCHED`] bytes of the error output are searched for these words.
    Find(&'a str),
    /// The output and the error output apart (`next`).
    Apart,
    /// Both in one pipe, in the order they were printed (an act).
    Together,
}

/// A run that ended by itself.
struct Ran {
    /// By its exit code. It never makes a success, and only takes one away: see [`Brain::window`].
    failed: bool,
    /// Its error output held the words that were looked for.
    found: bool,
    /// What was kept of its output: with [`Out::Together`] also its error output.
    out: Vec<u8>,
    /// What was kept of its error output, with [`Out::Apart`].
    err: Vec<u8>,
    /// More was printed than was kept.
    more: bool,
}

/// Where easy-brain is, and the one run at a time.
pub(crate) struct Brain {
    /// The folder that holds `.easy-brain/`, also the program's `HOME`, so both mean the same files.
    home: Option<PathBuf>,
    /// The `PATH` the program is looked up on.
    search: Option<OsString>,
    limit: Duration,
    run: Mutex<()>,
}

impl Brain {
    /// The real one: this process's `HOME` and `PATH`.
    pub(crate) fn system() -> Self {
        Brain::new(
            std::env::var_os("HOME").map(PathBuf::from),
            std::env::var_os("PATH"),
            LIMIT,
        )
    }

    /// An empty `home` is none.
    pub(crate) fn new(home: Option<PathBuf>, search: Option<OsString>, limit: Duration) -> Self {
        Brain {
            home: home.filter(|home| !home.as_os_str().is_empty()),
            search,
            limit,
            run: Mutex::new(()),
        }
    }

    fn program(&self) -> Option<PathBuf> {
        which(self.search.as_deref(), PROGRAM).or_else(|| {
            let home = self.home.as_ref()?;
            HOME_BINS
                .iter()
                .map(|bin| home.join(bin).join(PROGRAM))
                .find(|path| is_executable(path))
        })
    }

    /// The first of `listed` (session id, transcript file) that was started in the chat's folder. The start folder decides,
    /// not the project: that is the whole home folder when the home folder is a git repo, and it moves with a `cd`.
    fn chat(&self, listed: Vec<(String, String)>) -> Option<String> {
        let home = self.home.as_ref()?;
        let real = home.canonicalize(); // Claude Code writes the real path, also when `HOME` is a link
        let folders: Vec<PathBuf> = [Some(home), real.as_ref().ok()]
            .into_iter()
            .flatten()
            .map(|home| home.join(CHAT_FOLDER))
            .collect();
        listed
            .into_iter()
            .find(|(_, file)| {
                transcript_start_folder(file)
                    .is_some_and(|start| folders.iter().any(|f| f == Path::new(&start)))
            })
            .map(|(id, _)| id)
    }

    fn read(&self, now: i64) -> Value {
        brain::read(self.home.as_deref(), now)
    }

    /// The one run at a time: held over the run and the look at what it wrote.
    fn one(&self) -> Result<MutexGuard<'_, ()>, Failed> {
        match self.run.try_lock() {
            Ok(one) => Ok(one),
            Err(TryLockError::Poisoned(poisoned)) => Ok(poisoned.into_inner()),
            Err(TryLockError::WouldBlock) => Err((StatusCode::CONFLICT, BUSY)),
        }
    }

    /// Runs easy-brain with `args` and `input` on its standard input (none: empty). Ok when it ended by itself, whatever its
    /// exit code. The caller holds [`Brain::one`].
    fn run(&self, args: &[&str], input: Option<&str>) -> Result<(), Failed> {
        self.run_for(self.limit, args, input, Out::Nothing)
            .map(|_| ())
    }

    /// [`Brain::run`] for at most `limit`, reading of its output what `out` says.
    fn run_for(
        &self,
        limit: Duration,
        args: &[&str],
        input: Option<&str>,
        out: Out,
    ) -> Result<Ran, Failed> {
        let program = self
            .program()
            .ok_or((StatusCode::SERVICE_UNAVAILABLE, NOT_FOUND))?;
        let mut command = Command::new(program);
        command
            .args(args)
            .stdin(if input.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0); // its own group: the limit kills what it started too
        let mut together = None;
        match out {
            Out::Nothing => {}
            Out::Find(_) => {
                command.stderr(Stdio::piped());
            }
            Out::Apart => {
                command.stdout(Stdio::piped()).stderr(Stdio::piped());
            }
            Out::Together => {
                let (reader, writer) =
                    std::io::pipe().map_err(|_| (StatusCode::BAD_GATEWAY, NOT_RUN))?;
                let copy = writer
                    .try_clone()
                    .map_err(|_| (StatusCode::BAD_GATEWAY, NOT_RUN))?;
                command.stdout(writer).stderr(copy);
                together = Some(Kept::new(reader, SAID_KEPT));
            }
        }
        if let Some(home) = &self.home {
            command.env("HOME", home);
        }
        let spawned = command.spawn();
        drop(command); // its ends of the pipe: else the pipe never ends
        let mut child = spawned.map_err(|_| (StatusCode::BAD_GATEWAY, NOT_RUN))?;
        if let (Some(mut stdin), Some(input)) = (child.stdin.take(), input) {
            // at most 32,000 bytes, less than a pipe holds, so this does not wait; a program that does not read it is no error
            let _ = stdin.write_all(input.as_bytes());
        }
        let cap = if matches!(out, Out::Find(_)) {
            SEARCHED
        } else {
            NEXT_ERRORS
        };
        let mut errors = child.stderr.take().map(|pipe| Kept::new(pipe, cap));
        let mut output = child.stdout.take().map(|pipe| Kept::new(pipe, NEXT_KEPT));
        let deadline = Instant::now() + limit;
        let ended = loop {
            if let Ok(Some(ended)) = child.try_wait() {
                break ended;
            }
            errors.as_mut().map(Kept::read);
            output.as_mut().map(Kept::read);
            together.as_mut().map(Kept::read);
            if Instant::now() >= deadline {
                kill_group(&mut child);
                return Err((StatusCode::GATEWAY_TIMEOUT, TOO_SLOW));
            }
            std::thread::sleep(POLL);
        };
        let errors = errors.map(|e| e.rest().done());
        let output = match together {
            Some(together) => Some(together.rest().done()),
            None => output.map(|o| o.rest().done()),
        };
        let found = match (out, &errors) {
            (Out::Find(words), Some((kept, _))) => String::from_utf8_lossy(kept).contains(words),
            _ => false,
        };
        let more = errors
            .as_ref()
            .is_some_and(|(_, more)| *more && !matches!(out, Out::Find(_)))
            || output.as_ref().is_some_and(|(_, more)| *more);
        Ok(Ran {
            failed: !ended.success(),
            found,
            out: output.map(|(kept, _)| kept).unwrap_or_default(),
            err: errors.map(|(kept, _)| kept).unwrap_or_default(),
            more,
        })
    }

    /// Runs `easy-brain on` or `easy-brain off`; the state it left, or the status and text of the failure.
    fn turn(&self, on: bool, now: i64) -> Result<&'static str, Failed> {
        let _one = self.one()?;
        let wanted = if on { "on" } else { "off" };
        self.run(&[wanted], None)?;
        // compared with the wanted state, not the old one: it may have been there already
        if self.read(now)["config"]["state"] == wanted {
            Ok(wanted)
        } else {
            Err((StatusCode::BAD_GATEWAY, UNCHANGED))
        }
    }

    /// Runs `easy-brain request add -`; the id of the request it wrote, or the status and text of the failure.
    fn add(&self, text: &str) -> Result<String, (StatusCode, String)> {
        let not_listed = |(status, cause): Failed| (status, format!("{cause}. {NOT_LISTED}"));
        let _one = self.one().map_err(not_listed)?;
        let home = self.home.as_deref();
        let last = brain::last_request(home).map_err(|bad| {
            let cause = if bad == Bad::Missing {
                NO_REQUESTS
            } else {
                UNREADABLE
            };
            not_listed((StatusCode::SERVICE_UNAVAILABLE, cause))
        })?;
        let ran = self.run(&["request", "add", "-"], Some(text));
        let failed = ran.err().unwrap_or((StatusCode::BAD_GATEWAY, REFUSED));
        match brain::find_request(home, last, text) {
            Ok(Some(id)) => Ok(id),
            Ok(None) => Err(not_listed(failed)),
            Err(_) => Err((failed.0, NOT_KNOWN.into())),
        }
    }

    /// Runs `easy-brain answer` for question `n`, whose content the owner saw as `hash`; Ok when the question now holds this answer.
    fn reply(&self, n: u64, hash: &str, reply: &Reply) -> Result<(), (StatusCode, String)> {
        let not_saved = |(status, cause): Failed| (status, format!("{cause}. {NOT_SAVED}"));
        let _one = self.one().map_err(not_saved)?;
        let home = self.home.as_deref();
        brain::takes_reply(home, n, hash, reply).map_err(|why| {
            let (status, words) = refusal(why);
            (status, words.to_string())
        })?;
        let id = format!("Q{n}");
        let ran = match reply {
            Reply::Option(option) => {
                let option = option.to_string();
                self.run(&["answer", &id, "--hash", hash, "--option", &option], None)
            }
            Reply::Text(text) => self.run(&["answer", &id, "--hash", hash, "-"], Some(text)),
        };
        let failed = ran.err().unwrap_or((StatusCode::BAD_GATEWAY, REFUSED));
        match brain::saved_reply(home, n, hash, reply) {
            Saved::This => Ok(()),
            Saved::Nothing => Err(not_saved(failed)),
            Saved::Another => Err((StatusCode::CONFLICT, OTHER_SAVED.into())),
            Saved::NotKnown => Err((failed.0, NOT_KNOWN_ANSWER.into())),
        }
    }

    /// Whether a brain chat runs now, or None when that cannot be known.
    fn chat_runs(&self) -> Option<bool> {
        let name = brain::chat_program(self.home.as_deref())?;
        runs_in(&self.home.as_ref()?.join(CHAT_FOLDER), &name)
    }

    /// Runs `easy-brain chat --detach` or `easy-brain chat --stop`; whether a chat runs then, when that is what was wanted.
    fn chat_to(&self, run: bool) -> Result<bool, (StatusCode, String)> {
        let state = |runs| {
            if runs {
                "A brain chat still runs"
            } else {
                "No brain chat runs"
            }
        };
        let said = |(status, cause): Failed| (status, cause.to_string());
        let _one = self.one().map_err(said)?;
        if self.chat_runs().is_none() {
            return Err((
                StatusCode::SERVICE_UNAVAILABLE,
                format!("{CHAT_UNKNOWN}. Nothing was done"),
            ));
        }
        let word = if run { "--detach" } else { "--stop" };
        let ran = self.run_for(self.limit * LONGER, &["chat", word], None, Out::Nothing);
        let (status, cause) = ran.err().unwrap_or((StatusCode::BAD_GATEWAY, NOT_DONE));
        match self.chat_runs() {
            Some(runs) if runs == run => Ok(runs),
            Some(runs) => Err((status, format!("{cause}. {}", state(runs)))),
            None => Err((status, format!("{cause}, and {CHAT_UNKNOWN}"))),
        }
    }

    /// Runs `easy-brain resume` or `easy-brain stop` for the window that the owner saw as `name`, started at `started`; the state
    /// that easy-brain's file gives it then, when that is the wanted one.
    fn window(
        &self,
        name: &str,
        started: u64,
        run: bool,
    ) -> Result<&'static str, (StatusCode, String)> {
        let (wanted, not_done) = if run {
            ("running", "The session was not started")
        } else {
            ("stopped", "The session was not stopped")
        };
        let failed = |(status, cause): Failed| (status, format!("{cause}. {not_done}"));
        let _one = self.one().map_err(failed)?;
        let home = self.home.as_deref();
        let Aim {
            repo,
            ticket,
            started,
        } = brain::takes_aim(home, name, started, run).map_err(no_aim)?;
        let started = started.to_string();
        let mut args = vec![if run { "resume" } else { "stop" }, &repo];
        if let Some(id) = &ticket {
            args.extend(["--ticket", id]);
        }
        if !run {
            args.extend(["--started", &started]);
        }
        let out = if run {
            Out::Find(NO_SLOT)
        } else {
            Out::Nothing
        };
        let ran = self.run_for(self.limit * LONGER, &args, None, out);
        // easy-brain writes "stopped" before it ends the window, and "running" after it has opened one: of a run that was cut off, and
        // of a stop that failed, "stopped" in the file does not say that no session runs
        let unsure = match &ran {
            Ok(ran) => !run && ran.failed,
            Err((status, _)) => *status == StatusCode::GATEWAY_TIMEOUT,
        };
        let why = match ran {
            Ok(Ran { found: true, .. }) => (StatusCode::CONFLICT, NO_SLOT_WORDS),
            Ok(_) => (StatusCode::BAD_GATEWAY, NOT_DONE),
            Err(why) => why,
        };
        let not_known = (why.0, NOT_KNOWN_WINDOW.to_string());
        match brain::window_state(home, name) {
            Ok(Some(state)) if unsure && state == "stopped" => Err(not_known),
            Ok(Some(state)) if state == wanted => Ok(wanted),
            Ok(Some(_)) => Err(failed(why)),
            Ok(None) | Err(_) => Err(not_known),
        }
    }
    /// Runs `easy-brain next` and answers its rows (T184, FR-161): `{status: "no_program"}` with no program, the status of
    /// `config.json` when its repos cannot be read, else the core's [`brain::next_rows`].
    fn next(&self) -> Result<Value, (StatusCode, String)> {
        if self.program().is_none() {
            return Ok(json!({"status": "no_program"}));
        }
        let said = |(status, cause): Failed| (status, cause.to_string());
        let _one = self.one().map_err(said)?;
        let repos = match brain::repo_names(self.home.as_deref()) {
            Ok(repos) => repos,
            Err(bad) => return Ok(bad.json()),
        };
        // a non-zero exit is no failure: easy-brain ends so when a board cannot be read, and prints the rest
        let ran = self
            .run_for(self.limit, &["next"], None, Out::Apart)
            .map_err(said)?;
        let (out, err) = (
            String::from_utf8_lossy(&ran.out),
            String::from_utf8_lossy(&ran.err),
        );
        Ok(brain::next_rows(&out, &err, ran.more, &repos))
    }

    /// Runs the one argument list of `act` (T184, FR-161), after its checks on fresh reads of easy-brain's files; what it printed,
    /// as the core's [`brain::said_lines`] gives it, with `ok` from its exit code.
    fn act(&self, act: &Act) -> Result<Value, (StatusCode, String)> {
        let said = |(status, cause): Failed| (status, cause.to_string());
        let refused = |words: &str| (StatusCode::CONFLICT, format!("{words}. Nothing was done"));
        let unread = || {
            (
                StatusCode::SERVICE_UNAVAILABLE,
                "easy-brain's files cannot be read now. Nothing was done".to_string(),
            )
        };
        self.program()
            .ok_or((StatusCode::SERVICE_UNAVAILABLE, NOT_FOUND))
            .map_err(said)?;
        let _one = self.one().map_err(said)?;
        let home = self.home.as_deref();
        if let Some((repo, ticket, window)) = act.target() {
            let repos = brain::repo_names(home).map_err(|_| unread())?;
            if !repos.iter().any(|known| known == repo) {
                return Err(refused("easy-brain has no registered repo of this name"));
            }
            if window {
                let name = ticket.map_or(repo.to_string(), |id| format!("{repo}/{id}"));
                if !brain::has_window(home, &name).map_err(|_| unread())? {
                    return Err(refused("this window is no longer in easy-brain's list"));
                }
            }
        }
        if let Act::Profile { name } = act {
            let ran = self
                .run_for(self.limit, Setting::Profiles.args(), None, Out::Apart)
                .map_err(said)?;
            let (out, err) = (
                String::from_utf8_lossy(&ran.out),
                String::from_utf8_lossy(&ran.err),
            );
            let rows = brain::setting(Setting::Profiles, &out, &err, ran.failed);
            let listed = rows
                .as_array()
                .is_some_and(|rows| rows.iter().any(|row| row["name"] == name.as_str()));
            if !listed {
                return Err(refused(
                    "easy-brain profile --list does not list this profile",
                ));
            }
        }
        if let Act::RepoAdd { path } = act {
            let mine = fs::metadata(path).is_ok_and(|m| m.is_dir() && m.uid() == own_uid());
            if !mine {
                return Err(refused("there is no folder of yours at this path"));
            }
        }
        if let Some((of, key, value)) = act.record() {
            let rows = self.list(of).map_err(said)?;
            let listed = rows["rows"]
                .as_array()
                .is_some_and(|rows| rows.iter().any(|row| row[key] == value));
            if !listed {
                return Err(refused("this record is no longer in easy-brain's list"));
            }
        }
        let args = act.args();
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let limit = if act.longer() {
            self.limit * LONGER
        } else {
            self.limit
        };
        let ran = self
            .run_for(limit, &args, None, Out::Together)
            .map_err(said)?;
        let mut answer = brain::said_lines(&ran.out, ran.more);
        answer["ok"] = json!(!ran.failed);
        Ok(answer)
    }
}

impl Brain {
    /// Runs each settings command of easy-brain in turn and answers its fields (T186, FR-161): `{status: "no_program"}` with no
    /// program; a command that fails or is stopped at the limit gives `unknown` for its field only. A read waits for the run
    /// before it, as [`Brain::records`].
    fn settings(&self) -> Value {
        if self.program().is_none() {
            return json!({"status": "no_program"});
        }
        let _one = self
            .run
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut answer = json!({"status": "ok"});
        for of in Setting::ALL {
            answer[of.key()] = match self.run_for(self.limit, of.args(), None, Out::Apart) {
                Ok(ran) => brain::setting(
                    of,
                    &String::from_utf8_lossy(&ran.out),
                    &String::from_utf8_lossy(&ran.err),
                    ran.failed,
                ),
                Err(_) => brain::setting(of, "", "", true),
            };
        }
        answer
    }
}

/// The arguments that print one record list (T185).
fn list_args(of: Records) -> [&'static str; 2] {
    match of {
        Records::Memory => ["memory", "list"],
        Records::Decisions => ["decision", "list"],
        Records::Learned => ["learned", "list"],
    }
}

impl Brain {
    /// Runs the list `of` and answers its rows (T185, FR-161): `{status: "no_program"}` with no program, else the core's
    /// [`brain::record_rows`].
    fn records(&self, of: Records) -> Result<Value, (StatusCode, String)> {
        if self.program().is_none() {
            return Ok(json!({"status": "no_program"}));
        }
        let said = |(status, cause): Failed| (status, cause.to_string());
        // a read waits for the run before it (at most that run's limit), where an act is refused: the page opens two parts at once
        let _one = self
            .run
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.list(of).map_err(said)
    }

    /// One run of the list `of`, with the one run already held. A non-zero exit is no failure by itself: easy-brain prints the
    /// rows it could read and names the rest on its error output.
    fn list(&self, of: Records) -> Result<Value, Failed> {
        let ran = self.run_for(self.limit, &list_args(of), None, Out::Apart)?;
        let (out, err) = (
            String::from_utf8_lossy(&ran.out),
            String::from_utf8_lossy(&ran.err),
        );
        Ok(brain::record_rows(of, &out, &err, ran.failed, ran.more))
    }
}

/// One act of `POST /api/brain/run` (T184, FR-161), each value checked by [`Act::from_body`]: a closed table, as Brain Assistant's
/// `Control::commands`. None of them is `chat`: the brain chat is started only by `POST /api/brain/chat` (FR-150).
#[derive(Debug, PartialEq)]
enum Act {
    Start {
        repo: String,
        ticket: Option<String>,
        text: Option<String>,
    },
    Send {
        repo: String,
        ticket: Option<String>,
        text: String,
    },
    Close {
        repo: String,
        ticket: Option<String>,
    },
    View {
        repo: String,
        ticket: Option<String>,
    },
    Recover,
    ViewChat,
    Shell,
    /// T185: `memory edit` or `memory forget` of one note.
    Memory {
        verb: &'static str,
        name: String,
    },
    /// T185: `learned accept`, `reject` or `forget` of one entry.
    Learned {
        verb: &'static str,
        id: String,
    },
    /// T185: `learned on` or `learned off`.
    Learning {
        on: bool,
    },
    /// T186: `profile -- <name>`, a name of a fresh `profile --list`.
    Profile {
        name: String,
    },
    /// T186: `repo add -- <path>`, an absolute path with no `..`, a folder of this user at the call.
    RepoAdd {
        path: String,
    },
    /// T186: `init`, or `init --update`.
    Init {
        update: bool,
    },
    /// T186: `mcp --install`.
    McpInstall,
    /// T186: `notify on|off`, `remote-control on|off` or `timer install|remove`.
    Switch {
        verb: &'static str,
        on: bool,
    },
    /// T186: `loop <n>`, n one of [`LOOP_MINUTES`].
    Loop {
        minutes: u64,
    },
}

impl Act {
    /// The act of a request body: `act`, `confirmed` and only the fields of that act, each of its type and checked.
    fn from_body(body: &Map<String, Value>) -> Result<Act, &'static str> {
        let act = body.get("act").and_then(Value::as_str).unwrap_or_default();
        let fields: &[&str] = match act {
            "start" => &["repo", "ticket", "text"],
            "send" => &["repo", "ticket", "text"],
            "close" | "view" => &["repo", "ticket"],
            "recover" | "view_chat" | "shell" => &[],
            "memory_open" | "memory_forget" => &["name"],
            "learned_accept" | "learned_reject" | "learned_forget" => &["id"],
            "learning" | "notify" | "remote_control" | "timer" => &["on"],
            "profile" => &["name"],
            "repo_add" => &["path"],
            "init" | "init_update" | "mcp_install" => &[],
            "loop" => &["minutes"],
            _ => {
                return Err(
                    "act must be one of start, send, close, view, recover, view_chat, shell, memory_open, memory_forget, \
                     learned_accept, learned_reject, learned_forget, learning, profile, repo_add, init, init_update, notify, \
                     mcp_install, loop, remote_control, timer",
                );
            }
        };
        if !body
            .keys()
            .all(|k| k == "act" || k == "confirmed" || fields.contains(&k.as_str()))
        {
            return Err("unknown field");
        }
        if body.get("confirmed") != Some(&Value::Bool(true)) {
            return Err(UNCONFIRMED);
        }
        if let Some(verb) = act.strip_prefix("memory_") {
            let name = body
                .get("name")
                .and_then(Value::as_str)
                .filter(|name| brain::is_note(name));
            let name = name
                .ok_or("name must be the name of a memory note")?
                .to_string();
            let verb = if verb == "open" { "edit" } else { "forget" };
            return Ok(Act::Memory { verb, name });
        }
        if let Some(verb) = act.strip_prefix("learned_") {
            let id = body
                .get("id")
                .and_then(Value::as_str)
                .filter(|id| brain::is_learned_id(id));
            let id = id
                .ok_or("id must be the id of a learned entry")?
                .to_string();
            let verb = match verb {
                "accept" => "accept",
                "reject" => "reject",
                _ => "forget",
            };
            return Ok(Act::Learned { verb, id });
        }
        if let Some(settings) = Act::setting(act, body) {
            return settings;
        }
        if act == "learning" {
            let Some(&Value::Bool(on)) = body.get("on") else {
                return Err("on must be true or false");
            };
            return Ok(Act::Learning { on });
        }
        let text = |key: &str| match body.get(key) {
            None => Ok(None),
            Some(Value::String(text)) => Ok(Some(text.clone())),
            Some(_) => Err("repo, ticket and text must be strings"),
        };
        let repo = || {
            text("repo")?
                .filter(|r| !r.is_empty())
                .ok_or("repo must be the name of a registered repo")
        };
        let ticket = text("ticket")?;
        if ticket.as_deref().is_some_and(|id| !brain::is_ticket(id)) {
            return Err(
                "ticket must be a ticket id: a letter or digit first, then only letters, digits, _ and -",
            );
        }
        let words = text("text")?;
        if let Some(why) = words.as_deref().and_then(bad_text) {
            return Err(why);
        }
        Ok(match act {
            "start" => Act::Start {
                repo: repo()?,
                ticket,
                text: words,
            },
            "send" => Act::Send {
                repo: repo()?,
                ticket,
                text: words.ok_or("text must not be empty")?,
            },
            "close" => Act::Close {
                repo: repo()?,
                ticket,
            },
            "view" => Act::View {
                repo: repo()?,
                ticket,
            },
            "recover" => Act::Recover,
            "view_chat" => Act::ViewChat,
            _ => Act::Shell,
        })
    }

    /// The settings act `act` of a body whose fields are known and confirmed (T186), each value checked; None for another act.
    fn setting(act: &str, body: &Map<String, Value>) -> Option<Result<Act, &'static str>> {
        let on = || match body.get("on") {
            Some(&Value::Bool(on)) => Ok(on),
            _ => Err("on must be true or false"),
        };
        let text = |key| body.get(key).and_then(Value::as_str);
        Some(match act {
            "notify" => on().map(|on| Act::Switch { verb: "notify", on }),
            "remote_control" => on().map(|on| Act::Switch {
                verb: "remote-control",
                on,
            }),
            "timer" => on().map(|on| Act::Switch { verb: "timer", on }),
            "init" | "init_update" => Ok(Act::Init {
                update: act == "init_update",
            }),
            "mcp_install" => Ok(Act::McpInstall),
            "loop" => body
                .get("minutes")
                .and_then(Value::as_u64)
                .filter(|n| LOOP_MINUTES.contains(n))
                .map(|minutes| Act::Loop { minutes })
                .ok_or("minutes must be one of 1, 2, 5, 10, 15, 30"),
            "profile" => text("name")
                .filter(|name| brain::is_profile(name))
                .map(|name| Act::Profile { name: name.into() })
                .ok_or("name must be a profile that easy-brain profile --list names"),
            "repo_add" => text("path")
                .filter(|path| {
                    let p = Path::new(path);
                    p.is_absolute()
                        && !path.contains('\0')
                        && !p.components().any(|c| c == std::path::Component::ParentDir)
                })
                .map(|path| Act::RepoAdd { path: path.into() })
                .ok_or("path must be an absolute folder path with no .. in it"),
            _ => return None,
        })
    }

    /// The repo, the ticket, and whether its window must be in `checkpoint.json`; None for an act on no repo.
    fn target(&self) -> Option<(&str, Option<&str>, bool)> {
        match self {
            Act::Start { repo, ticket, .. } => Some((repo, ticket.as_deref(), false)),
            Act::Send { repo, ticket, .. }
            | Act::Close { repo, ticket }
            | Act::View { repo, ticket } => Some((repo, ticket.as_deref(), true)),
            Act::Recover
            | Act::ViewChat
            | Act::Shell
            | Act::Memory { .. }
            | Act::Learned { .. }
            | Act::Learning { .. }
            | Act::Profile { .. }
            | Act::RepoAdd { .. }
            | Act::Init { .. }
            | Act::McpInstall
            | Act::Switch { .. }
            | Act::Loop { .. } => None,
        }
    }

    /// The list a record act's name or id must be in at the call, the field that holds it there, and its value (T185).
    fn record(&self) -> Option<(Records, &'static str, &str)> {
        match self {
            Act::Memory { name, .. } => Some((Records::Memory, "name", name)),
            Act::Learned { id, .. } => Some((Records::Learned, "id", id)),
            _ => None,
        }
    }

    /// `<verb> [--ticket=<ID>] -- <repo> [<text>]`: a name or a text is one argument after `--`, never an option.
    fn args(&self) -> Vec<String> {
        let on = |verb: &str, repo: &str, ticket: &Option<String>, text: Option<&String>| {
            let mut args = vec![verb.to_string()];
            args.extend(ticket.as_ref().map(|id| format!("--ticket={id}")));
            args.extend(["--".to_string(), repo.to_string()]);
            args.extend(text.cloned());
            args
        };
        match self {
            Act::Start { repo, ticket, text } => on("start", repo, ticket, text.as_ref()),
            Act::Send { repo, ticket, text } => on("send", repo, ticket, Some(text)),
            Act::Close { repo, ticket } => on("close", repo, ticket, None),
            Act::View { repo, ticket } => on("view", repo, ticket, None),
            Act::Recover => vec!["recover".into()],
            Act::ViewChat => vec!["view".into(), "--chat".into()],
            Act::Shell => vec!["view".into(), "--shell".into()],
            Act::Memory { verb, name } => {
                vec!["memory".into(), (*verb).into(), "--".into(), name.clone()]
            }
            Act::Learned { verb, id } => {
                vec!["learned".into(), (*verb).into(), "--".into(), id.clone()]
            }
            Act::Learning { on } => vec!["learned".into(), (if *on { "on" } else { "off" }).into()],
            Act::Profile { name } => vec!["profile".into(), "--".into(), name.clone()],
            Act::RepoAdd { path } => vec!["repo".into(), "add".into(), "--".into(), path.clone()],
            Act::Init { update: false } => vec!["init".into()],
            Act::Init { update: true } => vec!["init".into(), "--update".into()],
            Act::McpInstall => vec!["mcp".into(), "--install".into()],
            Act::Switch { verb, on } => {
                let word = match (*verb, *on) {
                    ("timer", true) => "install",
                    ("timer", false) => "remove",
                    (_, true) => "on",
                    (_, false) => "off",
                };
                vec![(*verb).into(), word.into()]
            }
            Act::Loop { minutes } => vec!["loop".into(), minutes.to_string()],
        }
    }

    /// `start`, `recover`, a view and an opened note may wait for a terminal, a session or an editor, and the timer for
    /// `systemctl`: three times the limit.
    fn longer(&self) -> bool {
        matches!(
            self,
            Act::Start { .. }
                | Act::Recover
                | Act::View { .. }
                | Act::ViewChat
                | Act::Shell
                | Act::Memory { verb: "edit", .. }
                | Act::Switch { verb: "timer", .. }
        )
    }
}

/// Why a text of the owner is not sent, or None.
fn bad_text(text: &str) -> Option<&'static str> {
    if request_key(text).is_empty() {
        Some("text must not be empty")
    } else if text.chars().count() > MAX_REQUEST_CHARS {
        Some("text must be at most 8,000 characters")
    } else {
        None
    }
}

/// `GET /api/brain`: always a 200; each part says itself when it has no data.
pub(crate) async fn get(State(api): State<Api>) -> Response {
    let now = api.now();
    let read = move || {
        let mut body = api.brain.read(now);
        body["program"] = json!(api.brain.program().is_some());
        body["chat"] = json!(api.brain.chat(api.live_listed_files()));
        body["chat_runs"] = json!(api.brain.chat_runs());
        body
    };
    match tokio::task::spawn_blocking(read).await {
        Ok(body) => answer(StatusCode::OK, &body),
        Err(_) => respond(StatusCode::INTERNAL_SERVER_ERROR, &error_body(INTERNAL)),
    }
}

/// `POST /api/brain/state` `{"on": bool, "confirmed": true}` -> `{"state": "on" | "off"}`.
pub(crate) async fn state(State(api): State<Api>, req: Request) -> Response {
    let body = match object(req, false).await {
        Ok(body) => body,
        Err(answer) => return answer,
    };
    if body.keys().any(|k| k != "on" && k != "confirmed") {
        return fail(StatusCode::BAD_REQUEST, "unknown field");
    }
    let Some(&Value::Bool(on)) = body.get("on") else {
        return fail(StatusCode::BAD_REQUEST, "on must be true or false");
    };
    if body.get("confirmed") != Some(&Value::Bool(true)) {
        return fail(StatusCode::BAD_REQUEST, UNCONFIRMED);
    }
    let now = api.now();
    match tokio::task::spawn_blocking(move || api.brain.turn(on, now)).await {
        Ok(Ok(state)) => respond(StatusCode::OK, &json!({ "state": state })),
        Ok(Err((status, text))) => fail(status, text),
        Err(_) => fail(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL),
    }
}

/// `POST /api/brain/request` `{"text": "...", "confirmed": true}` -> `{"id": "R<n>"}`.
pub(crate) async fn add(State(api): State<Api>, req: Request) -> Response {
    let mut body = match object(req, false).await {
        Ok(body) => body,
        Err(answer) => return answer,
    };
    if body.keys().any(|k| k != "text" && k != "confirmed") {
        return fail(StatusCode::BAD_REQUEST, "unknown field");
    }
    let Some(Value::String(text)) = body.remove("text") else {
        return fail(StatusCode::BAD_REQUEST, "text must be a string");
    };
    if let Some(why) = bad_text(&text) {
        return fail(StatusCode::BAD_REQUEST, why);
    }
    if body.get("confirmed") != Some(&Value::Bool(true)) {
        return fail(StatusCode::BAD_REQUEST, UNCONFIRMED);
    }
    match tokio::task::spawn_blocking(move || api.brain.add(&text)).await {
        Ok(Ok(id)) => respond(StatusCode::OK, &json!({ "id": id })),
        Ok(Err((status, text))) => fail(status, &text),
        Err(_) => fail(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL),
    }
}

/// `POST /api/brain/answer` `{"id": "Q<n>", "hash": "...", "option": n | "text": "...", "confirmed": true}` -> `{"id": "Q<n>"}`.
pub(crate) async fn reply(State(api): State<Api>, req: Request) -> Response {
    let body = match object(req, false).await {
        Ok(body) => body,
        Err(answer) => return answer,
    };
    let known = ["id", "hash", "option", "text", "confirmed"];
    if body.keys().any(|k| !known.contains(&k.as_str())) {
        return fail(StatusCode::BAD_REQUEST, "unknown field");
    }
    let id = body.get("id").and_then(Value::as_str).unwrap_or_default();
    let Some(n) = brain::question_number(id) else {
        return fail(StatusCode::BAD_REQUEST, "id must be the id of a question");
    };
    let hash = body.get("hash").and_then(Value::as_str).unwrap_or_default();
    if hash.len() != 16 || !hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return fail(
            StatusCode::BAD_REQUEST,
            "hash must be the hash of the question",
        );
    }
    let reply = match (body.get("option"), body.get("text")) {
        (Some(option), None) => match option.as_u64() {
            Some(option) => Reply::Option(option),
            None => return fail(StatusCode::BAD_REQUEST, "option must be a number"),
        },
        (None, Some(Value::String(text))) => match bad_text(text) {
            None => Reply::Text(text.clone()),
            Some(why) => return fail(StatusCode::BAD_REQUEST, why),
        },
        _ => {
            return fail(
                StatusCode::BAD_REQUEST,
                "give either option, a number, or text, a string",
            );
        }
    };
    if body.get("confirmed") != Some(&Value::Bool(true)) {
        return fail(StatusCode::BAD_REQUEST, UNCONFIRMED);
    }
    let hash = hash.to_string();
    match tokio::task::spawn_blocking(move || api.brain.reply(n, &hash, &reply)).await {
        Ok(Ok(())) => respond(StatusCode::OK, &json!({ "id": format!("Q{n}") })),
        Ok(Err((status, text))) => fail(status, &text),
        Err(_) => fail(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL),
    }
}

/// The body of a start or a stop: `run` and the confirmation, and no field but these and `more`.
fn run_or_stop(body: &Map<String, Value>, more: &[&str]) -> Result<bool, &'static str> {
    let known = |key: &str| key == "run" || key == "confirmed" || more.contains(&key);
    if !body.keys().all(|key| known(key)) {
        return Err("unknown field");
    }
    let Some(&Value::Bool(run)) = body.get("run") else {
        return Err("run must be true or false");
    };
    if body.get("confirmed") != Some(&Value::Bool(true)) {
        return Err(UNCONFIRMED);
    }
    Ok(run)
}

/// `POST /api/brain/chat` `{"run": bool, "confirmed": true}` -> `{"runs": bool}`.
pub(crate) async fn chat(State(api): State<Api>, req: Request) -> Response {
    let body = match object(req, false).await {
        Ok(body) => body,
        Err(answer) => return answer,
    };
    let run = match run_or_stop(&body, &[]) {
        Ok(run) => run,
        Err(why) => return fail(StatusCode::BAD_REQUEST, why),
    };
    match tokio::task::spawn_blocking(move || api.brain.chat_to(run)).await {
        Ok(Ok(runs)) => respond(StatusCode::OK, &json!({ "runs": runs })),
        Ok(Err((status, text))) => fail(status, &text),
        Err(_) => fail(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL),
    }
}

/// `POST /api/brain/window` `{"window": "<name>", "started": n, "run": bool, "confirmed": true}` -> `{"state": "running" | "stopped"}`.
pub(crate) async fn window(State(api): State<Api>, req: Request) -> Response {
    let body = match object(req, false).await {
        Ok(body) => body,
        Err(answer) => return answer,
    };
    let run = match run_or_stop(&body, &["window", "started"]) {
        Ok(run) => run,
        Err(why) => return fail(StatusCode::BAD_REQUEST, why),
    };
    let Some(name) = body.get("window").and_then(Value::as_str) else {
        return fail(StatusCode::BAD_REQUEST, "window must be a string");
    };
    let Some(started) = body.get("started").and_then(Value::as_u64) else {
        return fail(StatusCode::BAD_REQUEST, "started must be a number");
    };
    let name = name.to_string();
    match tokio::task::spawn_blocking(move || api.brain.window(&name, started, run)).await {
        Ok(Ok(state)) => respond(StatusCode::OK, &json!({ "state": state })),
        Ok(Err((status, text))) => fail(status, &text),
        Err(_) => fail(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL),
    }
}

/// `GET /api/brain/next` (T184, FR-161): runs `easy-brain next` -> `{status, ready, held, lost, errors, unread, cut}`.
pub(crate) async fn next(State(api): State<Api>) -> Response {
    match tokio::task::spawn_blocking(move || api.brain.next()).await {
        Ok(Ok(rows)) => answer(StatusCode::OK, &rows),
        Ok(Err((status, text))) => fail(status, &text),
        Err(_) => fail(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL),
    }
}

/// `POST /api/brain/run` `{"act": "...", <its fields>, "confirmed": true}` (T184, FR-161) -> `{ok, lines, cut, hidden}`.
pub(crate) async fn run(State(api): State<Api>, req: Request) -> Response {
    let body = match object(req, false).await {
        Ok(body) => body,
        Err(answer) => return answer,
    };
    let act = match Act::from_body(&body) {
        Ok(act) => act,
        Err(why) => return fail(StatusCode::BAD_REQUEST, why),
    };
    match tokio::task::spawn_blocking(move || api.brain.act(&act)).await {
        Ok(Ok(said)) => respond(StatusCode::OK, &said),
        Ok(Err((status, text))) => fail(status, &text),
        Err(_) => fail(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL),
    }
}

/// `GET /api/brain/records?of=memory|decisions|learned` (T185, FR-161): runs that list of easy-brain -> its rows.
pub(crate) async fn records(State(api): State<Api>, uri: Uri) -> Response {
    let of = match uri.query() {
        Some("of=memory") => Records::Memory,
        Some("of=decisions") => Records::Decisions,
        Some("of=learned") => Records::Learned,
        _ => {
            return fail(
                StatusCode::BAD_REQUEST,
                "of must be memory, decisions or learned",
            );
        }
    };
    match tokio::task::spawn_blocking(move || api.brain.records(of)).await {
        Ok(Ok(rows)) => answer(StatusCode::OK, &rows),
        Ok(Err((status, text))) => fail(status, &text),
        Err(_) => fail(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL),
    }
}

/// `GET /api/brain/settings` (T186, FR-161): runs easy-brain's settings commands -> `{status, profile, profiles, notices,
/// loop_minutes, remote_control, timer}`.
pub(crate) async fn settings(State(api): State<Api>) -> Response {
    match tokio::task::spawn_blocking(move || api.brain.settings()).await {
        Ok(body) => answer(StatusCode::OK, &body),
        Err(_) => fail(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL),
    }
}

/// Every test has a temp home and a `PATH` of its own, with a fake program: the installed easy-brain is never run.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::server::router;
    use axum::Router;
    use axum::body::Body;
    use easy_personal_core::live::{LiveTail, Root};
    use easy_personal_core::prices::PriceTable;
    use easy_personal_core::store::StoreError;
    use http_body_util::BodyExt;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tower::ServiceExt;

    const TOKEN: &str = "test-token";
    const PORT: u16 = 4242;
    const ON: &str = r#"{"on":true,"confirmed":true}"#;
    const OFF: &str = r#"{"on":false,"confirmed":true}"#;
    /// What easy-brain does with its switch: one field of `config.json`.
    const WRITES: &str =
        r#"printf '{"v":1,"repos":[],"state":"%s"}' "$1" > "$HOME/.easy-brain/config.json""#;

    struct Home(PathBuf);

    impl Home {
        /// A temp home with `config.json` (on), and a fake in `pathdir` that logs its arguments and then runs `tail`.
        fn new(tail: &str) -> Home {
            let home = Home::bare();
            home.put("pathdir", tail);
            home
        }

        fn bare() -> Home {
            static N: AtomicUsize = AtomicUsize::new(0);
            let n = N.fetch_add(1, Ordering::SeqCst);
            let dir = std::env::temp_dir().join(format!("ep-t144-{}-{n}", std::process::id()));
            fs::create_dir_all(dir.join(".easy-brain")).unwrap();
            let home = Home(dir);
            home.config(r#"{"v":1,"repos":[],"state":"on"}"#);
            home
        }

        fn config(&self, text: &str) {
            fs::write(self.0.join(".easy-brain/config.json"), text).unwrap();
        }

        fn put(&self, bin: &str, tail: &str) -> PathBuf {
            let file = self.0.join(bin).join(PROGRAM);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            let log =
                "for a in \"$0\" \"$#\" \"$@\"; do printf '%s\\n' \"$a\" >> \"$HOME/log\"; done";
            fs::write(&file, format!("#!/bin/sh\n{log}\n{tail}\n")).unwrap();
            fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
            file
        }

        fn brain(&self, limit: Duration) -> Brain {
            let search = format!("/nonexistent-t144::{}", self.0.join("pathdir").display());
            Brain::new(Some(self.0.clone()), Some(search.into()), limit)
        }

        fn app_with(&self, limit: Duration) -> Router {
            let api = Api::new(|| Err(StoreError::NoStore), || 0).with_brain(self.brain(limit));
            router(TOKEN.into(), PORT, api)
        }

        fn app(&self) -> Router {
            self.app_with(LIMIT)
        }

        /// The lines the fake wrote: its path, the number of arguments, the arguments.
        fn log(&self) -> Vec<String> {
            let text = fs::read_to_string(self.0.join("log")).unwrap_or_default();
            text.lines().map(str::to_string).collect()
        }

        fn ran(&self, bin: &str, word: &str) -> Vec<String> {
            let path = self.0.join(bin).join(PROGRAM);
            vec![path.display().to_string(), "1".into(), word.into()]
        }
    }

    impl Drop for Home {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    async fn send(app: &Router, request: axum::http::request::Builder, body: &str) -> (u16, Value) {
        let request = request.body(Body::from(body.to_string())).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status().as_u16();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    fn request(method: &str, path: &str) -> axum::http::request::Builder {
        Request::builder()
            .method(method)
            .uri(path)
            .header("content-type", "application/json")
    }

    fn good(method: &str, path: &str) -> axum::http::request::Builder {
        request(method, path)
            .header("host", format!("127.0.0.1:{PORT}"))
            .header("x-dashboard-token", TOKEN)
    }

    async fn post(app: &Router, body: &str) -> (u16, Value) {
        send(app, good("POST", "/api/brain/state"), body).await
    }

    async fn read(app: &Router) -> Value {
        send(app, good("GET", "/api/brain"), "").await.1
    }

    // ---- T145: the brain chat in the live list (FR-145) ----

    /// 2026-01-19T23:46:40Z in microseconds.
    const NOW: i64 = 1_768_866_400_000_000;

    /// One transcript: a main-thread record in each of `cwds`, the newest `secs_ago` old, with no open call and no ended turn.
    fn transcript(home: &Home, id: &str, secs_ago: i64, cwds: &[&Path]) {
        let folder = home.0.join("projects/p");
        fs::create_dir_all(&folder).unwrap();
        let mut text = String::new();
        for (i, cwd) in cwds.iter().enumerate() {
            let before = secs_ago + (cwds.len() - 1 - i) as i64;
            let at = jiff::Timestamp::from_microsecond(NOW - before * 1_000_000).unwrap();
            let line = json!({"type": "assistant", "sessionId": id, "cwd": cwd, "timestamp": at.to_string(),
                "message": {"id": format!("m{i}"), "model": "x", "content": [{"type": "text", "text": "hi"}]}});
            text.push_str(&format!("{line}\n"));
        }
        fs::write(folder.join(format!("{id}.jsonl")), text).unwrap();
    }

    /// `chat` of `GET /api/brain` with a live tail that has read the transcripts of `home`; `at` is the `HOME` of the app.
    async fn chat_at(home: &Home, at: &Path) -> Value {
        let mut tail = LiveTail::new(PriceTable::shipped().unwrap());
        let roots = [Root {
            account: None,
            projects: home.0.join("projects"),
        }];
        tail.poll_once(&roots, NOW, None);
        let api = Api::new(|| Err(StoreError::NoStore), || NOW)
            .with_brain(Brain::new(Some(at.into()), Some("".into()), LIMIT))
            .with_live(Some(Arc::new(Mutex::new(tail))), Arc::default());
        read(&router(TOKEN.into(), PORT, api)).await["chat"].take()
    }

    async fn chat(home: &Home) -> Value {
        chat_at(home, &home.0).await
    }

    #[tokio::test]
    async fn the_chat_is_the_newest_listed_session_started_in_the_brains_folder() {
        let home = Home::bare();
        let folder = home.0.join(".easy-brain/home");
        fs::create_dir_all(&folder).unwrap();
        assert_eq!(chat(&home).await, Value::Null, "no session");
        transcript(&home, "chat-old", 90, &[&folder]);
        assert_eq!(chat(&home).await, "chat-old");
        transcript(&home, "chat-new", 30, &[&folder]);
        transcript(&home, "chat-mid", 60, &[&folder]);
        transcript(&home, "elsewhere", 1, &[&home.0]);
        assert_eq!(chat(&home).await, "chat-new");
    }

    #[tokio::test]
    async fn a_session_in_another_folder_named_home_is_not_the_chat() {
        let home = Home::bare();
        let folder = home.0.join(".easy-brain/home");
        for (i, other) in [
            PathBuf::from("/x/home"),
            PathBuf::from("/x/.easy-brain/home"),
            home.0.join("home"),
            home.0.join(".easy-brain"),
            folder.join("sub"),
        ]
        .iter()
        .enumerate()
        {
            transcript(&home, &format!("other-{i}"), 5, &[other]);
        }
        assert_eq!(chat(&home).await, Value::Null);
    }

    #[tokio::test]
    async fn the_start_folder_decides_also_when_the_home_folder_is_a_git_repo() {
        let home = Home::bare();
        let folder = home.0.join(".easy-brain/home");
        fs::create_dir_all(&folder).unwrap();
        let git = Command::new("git")
            .args(["init", "-q"])
            .arg(&home.0)
            .status();
        assert!(git.unwrap().success());
        transcript(&home, "in-the-repo", 1, &[&home.0]);
        transcript(&home, "moved-in", 2, &[Path::new("/x"), &folder]);
        assert_eq!(chat(&home).await, Value::Null);
        transcript(&home, "moved-out", 9, &[&folder, Path::new("/x")]);
        assert_eq!(chat(&home).await, "moved-out");
    }

    #[tokio::test]
    async fn a_session_the_live_list_does_not_show_is_not_the_chat() {
        let home = Home::bare();
        let folder = home.0.join(".easy-brain/home");
        transcript(&home, "quiet", 301, &[&folder]);
        assert_eq!(chat(&home).await, Value::Null);
        transcript(&home, "quiet", 299, &[&folder]);
        assert_eq!(chat(&home).await, "quiet");
    }

    /// Claude Code writes the real path, also when `HOME` is a link.
    #[tokio::test]
    async fn a_home_that_is_a_link_is_the_same_folder() {
        let home = Home::bare();
        let real = home.0.canonicalize().unwrap();
        transcript(&home, "chat", 5, &[&real.join(".easy-brain/home")]);
        let link = home.0.join("link");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        assert_eq!(chat_at(&home, &link).await, "chat");
    }

    #[tokio::test]
    async fn the_switch_runs_the_program_with_one_word_and_answers_the_state_it_wrote() {
        let home = Home::new(WRITES);
        let app = home.app();
        assert_eq!(post(&app, OFF).await, (200, json!({"state": "off"})));
        assert_eq!(home.log(), home.ran("pathdir", "off"));
        assert_eq!(read(&app).await["config"]["state"], "off");
        assert_eq!(post(&app, ON).await, (200, json!({"state": "on"})));
        assert_eq!(home.log()[3..], home.ran("pathdir", "on"));
        assert_eq!(read(&app).await["config"]["state"], "on");
    }

    #[tokio::test]
    async fn a_request_that_is_not_the_confirmed_one_never_runs_the_program() {
        let home = Home::new(WRITES);
        let app = home.app();
        let host = format!("127.0.0.1:{PORT}");
        let path = "/api/brain/state";
        for (label, refused) in [
            ("no token", request("POST", path).header("host", &host)),
            (
                "wrong token",
                request("POST", path)
                    .header("host", &host)
                    .header("x-dashboard-token", "x"),
            ),
            (
                "wrong host",
                request("POST", path)
                    .header("host", "localhost:1")
                    .header("x-dashboard-token", TOKEN),
            ),
            (
                "foreign origin",
                good("POST", path).header("origin", "http://evil.invalid"),
            ),
        ] {
            assert_eq!(send(&app, refused, OFF).await.0, 403, "{label}");
        }
        for body in [
            r#"{"on":false}"#,
            r#"{"on":false,"confirmed":false}"#,
            r#"{"on":false,"confirmed":"true"}"#,
            r#"{"on":false,"confirmed":1}"#,
            r#"{"confirmed":true}"#,
            r#"{"on":"off","confirmed":true}"#,
            r#"{"on":0,"confirmed":true}"#,
            r#"{"on":null,"confirmed":true}"#,
            r#"{"on":false,"confirmed":true,"program":"/bin/sh"}"#,
            r#"{"on":false,"confirmed":true,"args":["status"]}"#,
            r#"[false,true]"#,
            "{",
            "",
        ] {
            let (status, answer) = post(&app, body).await;
            assert_eq!(status, 400, "{body}");
            assert!(answer["error"].is_string(), "{body}");
        }
        let form = Request::builder()
            .method("POST")
            .uri(path)
            .header("host", &host)
            .header("x-dashboard-token", TOKEN)
            .header("content-type", "text/plain");
        assert_eq!(send(&app, form, OFF).await.0, 415);
        assert_eq!(send(&app, good("GET", path), "").await.0, 405);
        assert_eq!(home.log(), Vec::<String>::new(), "the fake never ran");
    }

    #[tokio::test]
    async fn the_program_is_looked_for_on_path_then_in_cargo_bin_then_in_local_bin() {
        let home = Home::bare();
        let app = home.app();
        assert_eq!(read(&app).await["program"], false);
        assert_eq!(post(&app, OFF).await, (503, json!({"error": NOT_FOUND})));
        assert_eq!(read(&app).await["config"]["state"], "on");
        for bin in [".local/bin", ".cargo/bin", "pathdir"] {
            let _ = fs::remove_file(home.0.join("log"));
            home.put(bin, WRITES);
            assert_eq!(read(&app).await["program"], true, "{bin}");
            assert_eq!(post(&app, OFF).await.0, 200, "{bin}");
            assert_eq!(home.log(), home.ran(bin, "off"), "{bin} comes before");
        }
    }

    #[test]
    fn a_folder_a_plain_file_no_home_and_an_empty_path_entry_give_no_program() {
        let home = Home::bare();
        fs::create_dir_all(home.0.join(".cargo/bin").join(PROGRAM)).unwrap();
        let plain = home.put(".local/bin", "");
        fs::set_permissions(&plain, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(home.brain(LIMIT).program(), None);
        // with no home nothing is joined to a relative path, and an empty entry is not the current folder
        for search in ["", ":", "::"] {
            let brain = Brain::new(None, Some(search.into()), LIMIT);
            assert_eq!(brain.program(), None, "{search:?}");
        }
        // an empty `HOME` is no home: joined, it would give `.cargo/bin/easy-brain` under the current folder
        assert_eq!(Brain::new(Some(PathBuf::new()), None, LIMIT).home, None);
        let exe = home.put("pathdir", "");
        assert_eq!(home.brain(LIMIT).program(), Some(exe));
    }

    #[tokio::test]
    async fn a_program_that_changes_nothing_or_cannot_start_is_an_error_whatever_it_exits_with() {
        for tail in ["exit 0", "exit 3"] {
            let home = Home::new(tail);
            let app = home.app();
            assert_eq!(post(&app, OFF).await, (502, json!({"error": UNCHANGED})));
            assert_eq!(home.log(), home.ran("pathdir", "off"));
            assert_eq!(read(&app).await["config"]["state"], "on");
        }
        let broken = Home::new("rm \"$HOME/.easy-brain/config.json\"");
        assert_eq!(
            post(&broken.app(), OFF).await,
            (502, json!({"error": UNCHANGED}))
        );
        let home = Home::new("");
        fs::write(
            home.0.join("pathdir").join(PROGRAM),
            "#!/nonexistent/t144\n",
        )
        .unwrap();
        assert_eq!(
            post(&home.app(), OFF).await,
            (502, json!({"error": NOT_RUN}))
        );
    }

    #[tokio::test]
    async fn a_state_that_is_already_the_wanted_one_is_a_success() {
        let home = Home::new("exit 0");
        home.config(r#"{"v":1,"repos":[],"state":"off"}"#);
        assert_eq!(post(&home.app(), OFF).await, (200, json!({"state": "off"})));
        // easy-brain's own rule: no `state` is on
        home.config(r#"{"v":1,"repos":[]}"#);
        assert_eq!(post(&home.app(), ON).await, (200, json!({"state": "on"})));
    }

    fn runs(pid_file: &Path) -> bool {
        let pid = fs::read_to_string(pid_file).unwrap();
        // a zombie its new parent has not reaped yet runs no more
        fs::read_to_string(format!("/proc/{}/stat", pid.trim())).is_ok_and(|stat| {
            !stat
                .rsplit(')')
                .next()
                .unwrap()
                .trim_start()
                .starts_with('Z')
        })
    }

    #[tokio::test]
    async fn a_slow_program_is_killed_at_the_limit_with_what_it_started() {
        let tail = "sleep 30 & echo $! > \"$HOME/grandchild\"; echo $$ > \"$HOME/pid\"; wait";
        // on a loaded machine the shell may not get to its last line in time: then a longer limit (T079)
        for limit in [1, 2, 4, 8].map(Duration::from_secs) {
            let home = Home::new(tail);
            let started = Instant::now();
            let got = post(&home.app_with(limit), OFF).await;
            assert_eq!(got, (504, json!({"error": TOO_SLOW})));
            assert!(started.elapsed() < limit + Duration::from_secs(10));
            if !home.0.join("pid").exists() {
                continue;
            }
            let deadline = Instant::now() + Duration::from_secs(5);
            for file in ["pid", "grandchild"] {
                while runs(&home.0.join(file)) {
                    assert!(Instant::now() < deadline, "{file} still runs");
                    std::thread::sleep(POLL);
                }
            }
            return;
        }
        panic!("the fake never got to its last line");
    }

    #[test]
    fn the_limit_is_ten_seconds() {
        assert_eq!(LIMIT, Duration::from_secs(10));
    }

    #[tokio::test]
    async fn a_second_call_during_a_run_is_a_409_and_the_next_one_runs() {
        let home = Home::new(&format!(
            "n=0; while [ ! -e \"$HOME/go\" ] && [ $n -lt 150 ]; do n=$((n+1)); sleep 0.05; done\n{WRITES}"
        ));
        let app = home.app();
        let first = tokio::spawn({
            let app = app.clone();
            async move { post(&app, OFF).await }
        });
        let deadline = Instant::now() + Duration::from_secs(8);
        while home.log().len() < 3 {
            assert!(Instant::now() < deadline, "the fake never started");
            tokio::time::sleep(POLL).await;
        }
        assert_eq!(post(&app, ON).await, (409, json!({"error": BUSY})));
        fs::write(home.0.join("go"), "").unwrap();
        assert_eq!(first.await.unwrap(), (200, json!({"state": "off"})));
        assert_eq!(home.log().len(), 3, "the refused call ran nothing");
        assert_eq!(post(&app, ON).await.0, 200);
    }

    #[tokio::test]
    async fn the_programs_output_is_in_no_answer() {
        for tail in [WRITES, "exit 1"] {
            let home = Home::new(&format!("echo OUTMARK; echo ERRMARK >&2\n{tail}"));
            let app = home.app();
            let (_, answer) = post(&app, OFF).await;
            let all = format!("{answer}{}", read(&app).await);
            assert!(!all.contains("MARK"), "{all}");
            assert_eq!(home.log(), home.ran("pathdir", "off"), "it did run");
        }
    }

    // ---- T148: the request box (FR-148) ----

    const ADD: &str = "/api/brain/request";
    /// The fake saves its standard input and then copies the file this test prepared, as easy-brain would write it.
    const SAVES: &str = r#"cat > "$HOME/stdin"; cp "$HOME/next.json" "$HOME/.easy-brain/requests/$(cat "$HOME/next")""#;

    impl Home {
        /// A home with an empty `requests/`, whose fake runs `tail`.
        fn box_with(tail: &str) -> Home {
            let home = Home::new(tail);
            fs::create_dir(home.0.join(".easy-brain/requests")).unwrap();
            home
        }

        /// What the fake writes next: `R<n>.json` with this text.
        fn next(&self, n: u64, text: &str) {
            fs::write(self.0.join("next"), format!("R{n}.json")).unwrap();
            fs::write(self.0.join("next.json"), a_request(n, text)).unwrap();
        }

        fn put_request(&self, n: u64, text: &str) {
            let file = self.0.join(format!(".easy-brain/requests/R{n}.json"));
            fs::write(file, a_request(n, text)).unwrap();
        }

        fn stdin(&self) -> String {
            fs::read_to_string(self.0.join("stdin")).unwrap()
        }
    }

    fn a_request(n: u64, text: &str) -> String {
        json!({"v": 1, "id": format!("R{n}"), "at": "2026-12-04T05:00:00Z", "text": text, "state": "sent",
               "taken_at": null, "taken_by": null, "done_at": null, "answer": null})
        .to_string()
    }

    async fn add(app: &Router, text: &str) -> (u16, Value) {
        let body = json!({"text": text, "confirmed": true}).to_string();
        send(app, good("POST", ADD), &body).await
    }

    fn said(answer: &Value) -> &str {
        answer["error"].as_str().unwrap()
    }

    #[tokio::test]
    async fn a_request_goes_in_on_standard_input_only_and_its_id_is_answered() {
        for text in [
            "Start T40 first.\nThen \"tell\" me 'what' is left; $(id) `id` \\ $HOME",
            "--help",
            "- a list\n- é 😀",
        ] {
            let home = Home::box_with(SAVES);
            home.next(1, text);
            let app = home.app();
            assert_eq!(add(&app, text).await, (200, json!({"id": "R1"})));
            let path = home.0.join("pathdir").join(PROGRAM).display().to_string();
            assert_eq!(home.log(), [path.as_str(), "3", "request", "add", "-"]);
            assert_eq!(home.stdin(), text);
            assert_eq!(read(&app).await["requests"]["list"][0]["text"], text);
        }
    }

    #[tokio::test]
    async fn the_file_decides_and_not_the_exit_code() {
        let nothing = Home::box_with("cat > \"$HOME/stdin\"; exit 0");
        let (status, answer) = add(&nothing.app(), "hello").await;
        assert_eq!(status, 502);
        assert!(
            said(&answer).contains("start the app from the menu"),
            "{answer}"
        );
        assert!(said(&answer).ends_with(NOT_LISTED), "{answer}");
        assert!(!answer.to_string().contains("hello"));

        let home = Home::box_with(&format!("{SAVES}; exit 1"));
        home.next(1, "hello");
        assert_eq!(add(&home.app(), "hello").await, (200, json!({"id": "R1"})));

        let unread = Home::box_with("exit 0"); // it never reads its input
        assert_eq!(add(&unread.app(), &"😀".repeat(8_000)).await.0, 502);
    }

    #[tokio::test]
    async fn a_run_that_is_stopped_at_the_limit_is_a_success_only_when_the_file_is_there() {
        let limit = Duration::from_secs(2);
        let home = Home::box_with("cat > \"$HOME/stdin\"; sleep 30");
        let (status, answer) = add(&home.app_with(limit), "hello").await;
        assert_eq!(status, 504);
        assert_eq!(said(&answer), format!("{TOO_SLOW}. {NOT_LISTED}"));

        let home = Home::box_with(&format!("{SAVES}; sleep 30"));
        home.next(1, "hello");
        assert_eq!(
            add(&home.app_with(limit), "hello").await,
            (200, json!({"id": "R1"}))
        );
    }

    #[tokio::test]
    async fn only_a_higher_id_with_the_same_text_is_this_request() {
        // the same text was sent before, and the new run writes nothing
        let home = Home::box_with("exit 0");
        home.put_request(4, "again");
        assert_eq!(add(&home.app(), "again").await.0, 502);
        // sent twice on purpose: the new id; a broken file before the run does not matter
        let home = Home::box_with(SAVES);
        home.put_request(4, "again");
        fs::write(home.0.join(".easy-brain/requests/R5.json"), "{").unwrap();
        home.next(6, "again");
        assert_eq!(add(&home.app(), "again").await, (200, json!({"id": "R6"})));
        // another program added another text at the same moment
        let home = Home::box_with(SAVES);
        home.next(1, "other");
        assert_eq!(add(&home.app(), "mine").await.0, 502);
        // easy-brain removes hidden characters and the white space at the end
        let home = Home::box_with(SAVES);
        home.next(1, "a b\nc");
        assert_eq!(
            add(&home.app(), "a\u{200b} b\r\nc \n\n").await,
            (200, json!({"id": "R1"}))
        );
        // a text that looks like a secret is sent as typed and found, and only its display is hidden
        let home = Home::box_with(SAVES);
        home.next(1, "use sk-abc123");
        let app = home.app();
        assert_eq!(add(&app, "use sk-abc123").await, (200, json!({"id": "R1"})));
        assert_eq!(home.stdin(), "use sk-abc123");
        assert_eq!(
            read(&app).await["requests"]["list"][0]["text"],
            json!({"hidden": true})
        );
    }

    #[tokio::test]
    async fn when_the_list_cannot_be_read_after_the_run_the_error_says_it_is_not_known() {
        for tail in [
            "rm -r \"$HOME/.easy-brain/requests\"",
            "printf '{' > \"$HOME/.easy-brain/requests/R1.json\"",
        ] {
            let home = Home::box_with(tail);
            let (status, answer) = add(&home.app(), "hello").await;
            assert_eq!((status, said(&answer)), (502, NOT_KNOWN), "{tail}");
        }
    }

    #[tokio::test]
    async fn a_refused_request_never_runs_the_program() {
        let home = Home::box_with(SAVES);
        home.next(1, "hello");
        let app = home.app();
        let host = format!("127.0.0.1:{PORT}");
        let fine = r#"{"text":"hello","confirmed":true}"#;
        for (label, refused) in [
            ("no token", request("POST", ADD).header("host", &host)),
            (
                "wrong host",
                request("POST", ADD)
                    .header("host", "localhost:1")
                    .header("x-dashboard-token", TOKEN),
            ),
            (
                "foreign origin",
                good("POST", ADD).header("origin", "http://evil.invalid"),
            ),
        ] {
            assert_eq!(send(&app, refused, fine).await.0, 403, "{label}");
        }
        let long = json!({"text": "😀".repeat(8_001), "confirmed": true}).to_string();
        for body in [
            long.as_str(),
            r#"{"text":"hello"}"#,
            r#"{"text":"hello","confirmed":false}"#,
            r#"{"text":"hello","confirmed":"true"}"#,
            r#"{"confirmed":true}"#,
            r#"{"text":null,"confirmed":true}"#,
            r#"{"text":["hello"],"confirmed":true}"#,
            r#"{"text":"","confirmed":true}"#,
            r#"{"text":" \n\t ","confirmed":true}"#,
            r#"{"text":"\u200b \u0007","confirmed":true}"#,
            r#"{"text":"hello","confirmed":true,"args":["list"]}"#,
            r#"{"text":"hello","confirmed":true,"program":"/bin/sh"}"#,
            "{",
            "",
        ] {
            let (status, answer) = send(&app, good("POST", ADD), body).await;
            assert_eq!(status, 400, "{answer}");
        }
        assert_eq!(send(&app, good("GET", ADD), "").await.0, 405);
        assert_eq!(home.log(), Vec::<String>::new(), "the fake never ran");
        let longest = "😀".repeat(8_000);
        home.next(1, &longest);
        assert_eq!(add(&app, &longest).await, (200, json!({"id": "R1"})));
    }

    #[tokio::test]
    async fn an_easy_brain_without_requests_and_no_program_are_refused_without_a_run() {
        let old = Home::new(SAVES);
        let (status, answer) = add(&old.app(), "hello").await;
        assert_eq!(status, 503);
        assert!(said(&answer).contains("update easy-brain"), "{answer}");
        assert!(said(&answer).ends_with(NOT_LISTED), "{answer}");
        std::os::unix::fs::symlink(&old.0, old.0.join(".easy-brain/requests")).unwrap();
        let (status, answer) = add(&old.app(), "hello").await;
        assert_eq!(status, 503);
        assert!(!said(&answer).contains("update"), "{answer}");
        assert_eq!(old.log(), Vec::<String>::new(), "the fake never ran");

        let none = Home::bare();
        fs::create_dir(none.0.join(".easy-brain/requests")).unwrap();
        let (status, answer) = add(&none.app(), "hello").await;
        assert_eq!(status, 503);
        assert_eq!(said(&answer), format!("{NOT_FOUND}. {NOT_LISTED}"));
    }

    #[tokio::test]
    async fn a_request_during_a_switch_is_a_409_and_runs_nothing() {
        let home = Home::box_with(&format!(
            "n=0; while [ ! -e \"$HOME/go\" ] && [ $n -lt 150 ]; do n=$((n+1)); sleep 0.05; done\n{WRITES}"
        ));
        let app = home.app();
        let first = tokio::spawn({
            let app = app.clone();
            async move { post(&app, OFF).await }
        });
        let deadline = Instant::now() + Duration::from_secs(8);
        while home.log().len() < 3 {
            assert!(Instant::now() < deadline, "the fake never started");
            tokio::time::sleep(POLL).await;
        }
        let (status, answer) = add(&app, "hello").await;
        assert_eq!(
            (status, said(&answer)),
            (409, format!("{BUSY}. {NOT_LISTED}").as_str())
        );
        fs::write(home.0.join("go"), "").unwrap();
        assert_eq!(first.await.unwrap(), (200, json!({"state": "off"})));
        assert_eq!(home.log().len(), 3, "the refused call ran nothing");
    }

    #[tokio::test]
    async fn the_output_of_request_add_is_in_no_answer() {
        for tail in [SAVES, "exit 1"] {
            let home = Home::box_with(&format!("echo OUTMARK; echo ERRMARK >&2\n{tail}"));
            home.next(1, "hello");
            let app = home.app();
            let (_, answer) = add(&app, "hello").await;
            assert!(!format!("{answer}{}", read(&app).await).contains("MARK"));
            assert_eq!(home.log().len(), 5, "it did run");
        }
    }

    // ---- T149: the approval box (FR-149) ----

    const ANSWER: &str = "/api/brain/answer";
    /// The fake saves its standard input (if any) and then copies the file this test prepared, as easy-brain would write it.
    const ANSWERS: &str =
        r#"cat > "$HOME/stdin"; cp "$HOME/next.json" "$HOME/.easy-brain/questions/Q7.json""#;

    /// Q7, open, with these fields changed and the hash of its content.
    fn a_question(changes: &[(&str, Value)]) -> Value {
        let mut data = json!({"v": 1, "id": "Q7", "repo": "kit", "ticket": "T1", "window": "kit/T1", "question": "Merge T1?",
            "options": ["Merge it", "Wait"], "recommended": 1, "owner_only": false, "prompt": null, "command": null, "hash": "",
            "since": "2026-12-04T05:00:00Z", "state": "open", "option": null, "answer": null, "answered_at": null, "closed_at": null});
        for (key, value) in changes {
            data[*key] = value.clone();
        }
        let content = [
            "repo",
            "ticket",
            "question",
            "options",
            "recommended",
            "owner_only",
            "prompt",
            "command",
        ];
        let content: Vec<&Value> = content.iter().map(|key| &data[*key]).collect();
        let hash = json!(content)
            .to_string()
            .bytes()
            .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
            });
        data["hash"] = json!(format!("{hash:016x}"));
        data
    }

    fn answered(key: &str, value: Value) -> Value {
        let at = json!("2026-12-04T05:01:00Z");
        a_question(&[
            ("state", json!("answered")),
            (key, value),
            ("answered_at", at),
        ])
    }

    impl Home {
        /// A home with this one question, whose fake runs `tail`.
        fn asks(question: &Value, tail: &str) -> Home {
            let home = Home::new(tail);
            fs::create_dir(home.0.join(".easy-brain/questions")).unwrap();
            home.put_question(question);
            home
        }

        fn put_question(&self, question: &Value) {
            let file = self.0.join(".easy-brain/questions/Q7.json");
            fs::write(file, question.to_string()).unwrap();
        }

        /// What the fake writes next.
        fn writes(&self, question: &Value) {
            fs::write(self.0.join("next.json"), question.to_string()).unwrap();
        }
    }

    /// The call of the page for `question` with this answer: `("option", n)` or `("text", words)`.
    async fn reply(app: &Router, question: &Value, (key, value): (&str, Value)) -> (u16, Value) {
        let body = json!({"id": "Q7", "hash": question["hash"], key: value, "confirmed": true});
        send(app, good("POST", ANSWER), &body.to_string()).await
    }

    #[tokio::test]
    async fn an_option_runs_answer_with_the_id_the_hash_and_its_number() {
        let question = a_question(&[]);
        let home = Home::asks(&question, ANSWERS);
        home.writes(&answered("option", json!(2)));
        let app = home.app();
        assert_eq!(
            reply(&app, &question, ("option", json!(2))).await,
            (200, json!({"id": "Q7"}))
        );
        let path = home.0.join("pathdir").join(PROGRAM).display().to_string();
        let hash = question["hash"].as_str().unwrap();
        assert_eq!(
            home.log(),
            [&path, "6", "answer", "Q7", "--hash", hash, "--option", "2"]
        );
        assert_eq!(home.stdin(), "");
        let card = &read(&app).await["questions"]["list"][0];
        assert_eq!(
            (&card["state"], &card["answer"]),
            (&json!("answered"), &json!("Wait"))
        );
    }

    #[tokio::test]
    async fn a_free_text_goes_in_on_standard_input_only() {
        let question = a_question(&[("options", json!([])), ("recommended", json!(null))]);
        for text in [
            "Neither.\nFirst \"ask\" 'T2'; $(id) `id` \\ $HOME",
            "--option 1",
            "- é 😀",
            "use sk-abc123",
        ] {
            let home = Home::asks(&question, ANSWERS);
            let mut saved = question.clone();
            (saved["state"], saved["answer"]) = (json!("answered"), json!(text));
            home.writes(&saved);
            assert_eq!(
                reply(&home.app(), &question, ("text", json!(text))).await,
                (200, json!({"id": "Q7"}))
            );
            let path = home.0.join("pathdir").join(PROGRAM).display().to_string();
            let hash = question["hash"].as_str().unwrap();
            assert_eq!(
                home.log(),
                [&path, "5", "answer", "Q7", "--hash", hash, "-"]
            );
            assert_eq!(home.stdin(), text);
        }
        // easy-brain removes hidden characters and the white space at the end
        let home = Home::asks(&question, ANSWERS);
        let mut saved = question.clone();
        (saved["state"], saved["answer"]) = (json!("closed"), json!("a b\nc"));
        home.writes(&saved);
        let typed = json!("a\u{200b} b\r\nc \n\n");
        assert_eq!(
            reply(&home.app(), &question, ("text", typed)).await.0,
            200,
            "also when the brain closed it at once"
        );
    }

    #[tokio::test]
    async fn the_file_decides_about_an_answer_and_not_the_exit_code() {
        let question = a_question(&[]);
        let merge = || ("option", json!(1));
        let nothing = Home::asks(&question, "exit 0");
        let (status, said_no) = reply(&nothing.app(), &question, merge()).await;
        assert_eq!(status, 502);
        assert_eq!(said(&said_no), format!("{REFUSED}. {NOT_SAVED}"));

        let home = Home::asks(&question, &format!("{ANSWERS}; exit 1"));
        home.writes(&answered("option", json!(1)));
        assert_eq!(reply(&home.app(), &question, merge()).await.0, 200);

        // the owner answered in the chat at the same moment
        for other in [
            answered("option", json!(2)),
            answered("answer", json!("1")),
            a_question(&[("state", json!("closed"))]),
            a_question(&[
                ("question", json!("Delete T1?")),
                ("state", json!("answered")),
                ("option", json!(1)),
            ]),
        ] {
            let home = Home::asks(&question, ANSWERS);
            home.writes(&other);
            let (status, answer) = reply(&home.app(), &question, merge()).await;
            assert_eq!((status, said(&answer)), (409, OTHER_SAVED), "{other}");
        }
        for tail in [
            "rm \"$HOME/.easy-brain/questions/Q7.json\"",
            "printf '{' > \"$HOME/.easy-brain/questions/Q7.json\"",
        ] {
            let home = Home::asks(&question, tail);
            let (status, answer) = reply(&home.app(), &question, merge()).await;
            assert_eq!((status, said(&answer)), (502, NOT_KNOWN_ANSWER), "{tail}");
        }
    }

    #[tokio::test]
    async fn an_answer_stopped_at_the_limit_is_a_success_only_when_it_is_saved() {
        let limit = Duration::from_secs(2);
        let question = a_question(&[]);
        let home = Home::asks(&question, "sleep 30");
        let (status, answer) = reply(&home.app_with(limit), &question, ("option", json!(1))).await;
        assert_eq!(status, 504);
        assert_eq!(said(&answer), format!("{TOO_SLOW}. {NOT_SAVED}"));
        assert_eq!(home.log().len(), 8, "it did run");

        let home = Home::asks(&question, &format!("{ANSWERS}; sleep 30"));
        home.writes(&answered("option", json!(1)));
        let got = reply(&home.app_with(limit), &question, ("option", json!(1))).await;
        assert_eq!(got, (200, json!({"id": "Q7"})));
    }

    #[tokio::test]
    async fn a_question_that_cannot_take_this_answer_is_a_409_and_nothing_runs() {
        let shown = a_question(&[]);
        let permission = |command: Value| {
            let options = json!(["Yes, run it this once", "No, do not run it"]);
            a_question(&[
                ("options", options),
                ("recommended", json!(null)),
                ("prompt", json!("k")),
                ("command", command),
            ])
        };
        let closed = a_question(&[
            ("state", json!("closed")),
            ("closed_at", json!("2026-12-04T05:01:00Z")),
        ]);
        let changed = a_question(&[("question", json!("Delete T1?"))]);
        let by_hand = a_question(&[("owner_only", json!(true))]);
        let secret = a_question(&[("question", json!("Use sk-abc123?"))]);
        let secret_name = a_question(&[("repo", json!("sk-abc123"))]);
        let (no_command, unseen) = (permission(json!(null)), permission(json!("ls\u{200b}")));
        let one = || ("option", json!(1));
        let words = || ("text", json!("hello"));
        for (label, now, seen, with, status, word) in [
            (
                "answered",
                &answered("option", json!(1)),
                &shown,
                one(),
                409,
                "already answered",
            ),
            ("closed", &closed, &shown, one(), 409, "closed"),
            ("another hash", &changed, &shown, one(), 409, "changed"),
            ("by hand", &by_hand, &by_hand, one(), 409, "by hand"),
            ("by hand, text", &by_hand, &by_hand, words(), 409, "by hand"),
            ("secret", &secret, &secret, one(), 409, "in the brain chat"),
            (
                "secret, text",
                &secret,
                &secret,
                words(),
                409,
                "in the brain chat",
            ),
            (
                "secret name",
                &secret_name,
                &secret_name,
                one(),
                409,
                "in the brain chat",
            ),
            (
                "yes, no command",
                &no_command,
                &no_command,
                one(),
                409,
                "Yes",
            ),
            ("yes, not exact", &unseen, &unseen, one(), 409, "Yes"),
            (
                "option 0",
                &shown,
                &shown,
                ("option", json!(0)),
                400,
                "option",
            ),
            (
                "option 3 of 2",
                &shown,
                &shown,
                ("option", json!(3)),
                400,
                "option",
            ),
        ] {
            let home = Home::asks(now, ANSWERS);
            home.writes(&answered("option", json!(1)));
            let app = home.app();
            let (got, answer) = reply(&app, seen, with).await;
            assert_eq!(got, status, "{label}: {answer}");
            assert!(said(&answer).contains(word), "{label}: {answer}");
            assert!(!answer.to_string().contains("sk-"), "{label}");
            assert_eq!(
                home.log(),
                Vec::<String>::new(),
                "{label}: the fake never ran"
            );
        }
        // the other option and the owner's words are fine without the command
        for with in [("option", json!(2)), ("text", json!("later"))] {
            let home = Home::asks(&no_command, ANSWERS);
            let mut saved = no_command.clone();
            let key = if with.0 == "text" { "answer" } else { "option" };
            (saved["state"], saved[key]) = (json!("answered"), with.1.clone());
            home.writes(&saved);
            assert_eq!(reply(&home.app(), &no_command, with).await.0, 200);
        }

        let home = Home::asks(&shown, ANSWERS);
        fs::remove_file(home.0.join(".easy-brain/questions/Q7.json")).unwrap();
        let (status, answer) = reply(&home.app(), &shown, one()).await;
        assert_eq!((status, said(&answer)), (409, GONE), "unknown");
        fs::write(home.0.join(".easy-brain/questions/Q7.json"), "{").unwrap();
        let (status, answer) = reply(&home.app(), &shown, one()).await;
        assert_eq!((status, said(&answer)), (409, UNREAD), "broken");
        assert_eq!(home.log(), Vec::<String>::new());
    }

    #[tokio::test]
    async fn an_answer_that_is_not_the_confirmed_one_never_runs_the_program() {
        let question = a_question(&[]);
        let home = Home::asks(&question, ANSWERS);
        home.writes(&answered("option", json!(1)));
        let app = home.app();
        let fine = json!({"id": "Q7", "hash": question["hash"], "option": 1, "confirmed": true});
        let host = format!("127.0.0.1:{PORT}");
        for (label, refused) in [
            ("no token", request("POST", ANSWER).header("host", &host)),
            (
                "wrong host",
                request("POST", ANSWER)
                    .header("host", "localhost:1")
                    .header("x-dashboard-token", TOKEN),
            ),
            (
                "foreign origin",
                good("POST", ANSWER).header("origin", "http://evil.invalid"),
            ),
        ] {
            let status = send(&app, refused, &fine.to_string()).await.0;
            assert_eq!(status, 403, "{label}");
        }
        let long = json!("😀".repeat(8_001));
        for (key, value) in [
            ("confirmed", json!(false)),
            ("confirmed", json!("true")),
            ("confirmed", json!(null)),
            ("id", json!("Q1 --x")),
            ("id", json!("../R1")),
            ("id", json!("Q07")),
            ("id", json!("Q+7")),
            ("id", json!("Q0")),
            ("id", json!("R7")),
            ("id", json!("-Q7")),
            ("id", json!("Q7\n")),
            ("id", json!(7)),
            ("hash", json!("--option")),
            ("hash", json!("")),
            ("hash", json!("221D663B33BE9E86")),
            ("hash", json!("221d663b33be9e8")),
            ("hash", json!("221d663b33be9e86 ")),
            ("hash", json!(null)),
            ("option", json!("1")),
            ("option", json!(1.5)),
            ("option", json!(-1)),
            ("option", json!(null)),
            ("text", json!("also a text")),
            ("text", json!(null)),
            ("program", json!("/bin/sh")),
        ] {
            let mut body = fine.clone();
            body[key] = value.clone();
            let (status, answer) = send(&app, good("POST", ANSWER), &body.to_string()).await;
            assert_eq!(status, 400, "{key} {value}");
            assert!(answer["error"].is_string());
        }
        for text in [json!(""), json!(" \n\u{200b}"), json!(["x"]), long] {
            assert_eq!(reply(&app, &question, ("text", text)).await.0, 400);
        }
        for key in ["id", "hash", "option", "confirmed"] {
            let mut body = fine.clone();
            body.as_object_mut().unwrap().remove(key);
            let status = send(&app, good("POST", ANSWER), &body.to_string()).await.0;
            assert_eq!(status, 400, "no {key}");
        }
        assert_eq!(send(&app, good("GET", ANSWER), "").await.0, 405);
        assert_eq!(home.log(), Vec::<String>::new(), "the fake never ran");
        let got = send(&app, good("POST", ANSWER), &fine.to_string()).await;
        assert_eq!(got.0, 200, "the one all these differ from");
    }

    #[tokio::test]
    async fn no_program_and_a_run_that_is_going_save_no_answer() {
        let question = a_question(&[]);
        let none = Home::bare();
        fs::create_dir(none.0.join(".easy-brain/questions")).unwrap();
        none.put_question(&question);
        let (status, answer) = reply(&none.app(), &question, ("option", json!(1))).await;
        assert_eq!(status, 503);
        assert_eq!(said(&answer), format!("{NOT_FOUND}. {NOT_SAVED}"));

        let home = Home::asks(
            &question,
            &format!(
                "n=0; while [ ! -e \"$HOME/go\" ] && [ $n -lt 150 ]; do n=$((n+1)); sleep 0.05; done\n{WRITES}"
            ),
        );
        let app = home.app();
        let first = tokio::spawn({
            let app = app.clone();
            async move { post(&app, OFF).await }
        });
        let deadline = Instant::now() + Duration::from_secs(8);
        while home.log().len() < 3 {
            assert!(Instant::now() < deadline, "the fake never started");
            tokio::time::sleep(POLL).await;
        }
        let (status, answer) = reply(&app, &question, ("option", json!(1))).await;
        assert_eq!(status, 409);
        assert_eq!(said(&answer), format!("{BUSY}. {NOT_SAVED}"));
        fs::write(home.0.join("go"), "").unwrap();
        assert_eq!(first.await.unwrap().0, 200);
        assert_eq!(home.log().len(), 3, "the refused call ran nothing");
    }

    #[tokio::test]
    async fn the_output_of_answer_is_in_no_answer() {
        let question = a_question(&[]);
        for tail in [ANSWERS, "exit 1"] {
            let home = Home::asks(
                &question,
                &format!("echo OUTMARK; echo ERRMARK >&2\n{tail}"),
            );
            home.writes(&answered("option", json!(1)));
            let app = home.app();
            let (_, answer) = reply(&app, &question, ("option", json!(1))).await;
            assert!(!format!("{answer}{}", read(&app).await).contains("MARK"));
            assert_eq!(home.log().len(), 8, "it did run");
        }
    }

    // ---- T150: start and stop (FR-150) ----

    const CHAT: &str = "/api/brain/chat";
    const WINDOW: &str = "/api/brain/window";
    const STARTED: u64 = 1_764_800_000;
    /// What stands for the chat: a script named `claude` that only waits, at most 30 s.
    const WAITS: &str =
        "echo $$ > \"$HOME/chatpid\"; n=0; while [ $n -lt 300 ]; do n=$((n+1)); sleep 0.1; done";
    /// easy-brain's `chat --detach` and `chat --stop` with that script.
    const CHATS: &str = r#"case "$2" in
--detach) cd "$HOME/.easy-brain/home"; setsid /bin/sh "$HOME/claude" > /dev/null 2>&1 &
  while [ ! -s "$HOME/chatpid" ]; do sleep 0.02; done;;
--stop) kill "$(cat "$HOME/chatpid")"; while kill -0 "$(cat "$HOME/chatpid")" 2> /dev/null; do sleep 0.02; done;;
esac"#;
    /// The fake copies the checkpoint that this test prepared, as easy-brain would write it.
    const MARKS: &str = r#"cp "$HOME/next.json" "$HOME/.easy-brain/checkpoint.json""#;

    /// Ended when the test is over.
    struct Process(std::process::Child);

    impl Drop for Process {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    impl Home {
        /// A home with the chat folder and the script `claude`, whose fake runs `tail`.
        fn chats(tail: &str) -> Home {
            let home = Home::new(tail);
            fs::create_dir(home.0.join(CHAT_FOLDER)).unwrap();
            fs::write(home.0.join("claude"), WAITS).unwrap();
            fs::write(home.0.join("other"), WAITS).unwrap();
            home
        }

        /// Runs `script` of this home in `folder` until the value is dropped.
        fn process(&self, script: &str, folder: &Path) -> Process {
            let _ = fs::remove_file(self.0.join("chatpid"));
            let child = Command::new("/bin/sh")
                .arg(self.0.join(script))
                .current_dir(folder)
                .env("HOME", &self.0)
                .spawn()
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(10);
            while fs::read_to_string(self.0.join("chatpid"))
                .unwrap_or_default()
                .is_empty()
            {
                assert!(Instant::now() < deadline, "{script} never started");
                std::thread::sleep(POLL);
            }
            Process(child)
        }

        /// A home with the repos `r` and `-r` and these windows, whose fake runs `tail`.
        fn windows(windows: Value, tail: &str) -> Home {
            let home = Home::new(tail);
            home.config(
                r#"{"v":1,"state":"on","repos":[{"name":"r"},{"name":"-r"},{"name":"sk-abc123"}]}"#,
            );
            fs::write(
                home.0.join(".easy-brain/checkpoint.json"),
                a_checkpoint(windows),
            )
            .unwrap();
            home
        }

        fn marks(&self, windows: Value) {
            fs::write(self.0.join("next.json"), a_checkpoint(windows)).unwrap();
        }

        fn ran_args(&self) -> Vec<String> {
            self.log().into_iter().skip(2).collect()
        }
    }

    fn a_checkpoint(windows: Value) -> String {
        json!({"v": 1, "at": "2026-12-04T05:00:00Z", "report": "r", "windows": windows}).to_string()
    }

    fn a_window(repo: &str, ticket: Option<&str>, state: &str) -> Value {
        let name = ticket.map_or(repo.into(), |id| format!("{repo}/{id}"));
        json!({"name": name, "repo": repo, "ticket": ticket, "session_id": "SESSIONMARK", "cwd": "/w/CWDMARK", "branch": null,
               "head": null, "uncommitted": 2, "state": state, "started": STARTED})
    }

    async fn chat_to(app: &Router, run: bool) -> (u16, Value) {
        let body = json!({"run": run, "confirmed": true}).to_string();
        send(app, good("POST", CHAT), &body).await
    }

    async fn window_to(app: &Router, name: &str, started: u64, run: bool) -> (u16, Value) {
        let body = json!({"window": name, "started": started, "run": run, "confirmed": true});
        send(app, good("POST", WINDOW), &body.to_string()).await
    }

    #[tokio::test]
    async fn a_chat_runs_when_its_program_works_in_the_chat_folder() {
        let home = Home::chats("");
        let app = home.app();
        let folder = home.0.join(CHAT_FOLDER);
        let other = home.0.join("x/home");
        fs::create_dir_all(&other).unwrap();
        assert_eq!(read(&app).await["chat_runs"], false, "none");
        {
            let _elsewhere = home.process("claude", &other);
            let _not_claude = home.process("other", &folder);
            assert_eq!(
                read(&app).await["chat_runs"],
                false,
                "another folder, another program"
            );
        }
        let chat = home.process("claude", &folder);
        assert_eq!(read(&app).await["chat_runs"], true);
        let pid = i32::try_from(chat.0.id()).unwrap();
        // SAFETY: a signal to the process that this test started and has not reaped
        assert_eq!(unsafe { libc::kill(pid, libc::SIGSTOP) }, 0);
        assert_eq!(read(&app).await["chat_runs"], true, "suspended");
        // SAFETY: as above
        assert_eq!(unsafe { libc::kill(pid, libc::SIGKILL) }, 0);
        let deadline = Instant::now() + Duration::from_secs(5);
        while runs(&home.0.join("chatpid")) {
            assert!(Instant::now() < deadline, "the chat does not end");
            std::thread::sleep(POLL);
        }
        assert!(
            Path::new(&format!("/proc/{pid}")).exists(),
            "a zombie until it is reaped"
        );
        assert_eq!(read(&app).await["chat_runs"], false, "a zombie");
    }

    #[tokio::test]
    async fn the_chat_program_is_the_one_of_the_config_and_its_path_is_not_sent() {
        let home = Home::chats("");
        let app = home.app();
        home.config(r#"{"v":1,"repos":[],"claude_path":"/PATHMARK/other"}"#);
        let _other = home.process("other", &home.0.join(CHAT_FOLDER));
        let body = read(&app).await;
        assert_eq!(body["chat_runs"], true);
        assert!(!body.to_string().contains("MARK"), "{body}");
        for bad in [r#"{"v":1,"repos":[],"claude_path":5}"#, "{"] {
            home.config(bad);
            assert_eq!(read(&app).await["chat_runs"], Value::Null, "{bad}");
            assert_eq!(chat_to(&app, false).await.0, 503);
        }
        assert_eq!(home.log(), Vec::<String>::new());
    }

    #[tokio::test]
    async fn start_chat_runs_chat_detach_and_the_chat_lives_on_and_stop_chat_ends_it() {
        let home = Home::chats(CHATS);
        let app = home.app();
        assert_eq!(chat_to(&app, true).await, (200, json!({"runs": true})));
        assert_eq!(home.ran_args(), ["chat", "--detach"]);
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(runs(&home.0.join("chatpid")), "nothing of the app ends it");
        assert_eq!(read(&app).await["chat_runs"], true);
        fs::remove_file(home.0.join("log")).unwrap();
        assert_eq!(chat_to(&app, false).await, (200, json!({"runs": false})));
        assert_eq!(home.ran_args(), ["chat", "--stop"]);
        assert!(!runs(&home.0.join("chatpid")));
    }

    #[tokio::test]
    async fn the_processes_decide_about_the_chat_and_not_the_exit_code() {
        // it ended by itself before the click: easy-brain says so and that is a success
        let home = Home::chats("exit 1");
        assert_eq!(
            chat_to(&home.app(), false).await,
            (200, json!({"runs": false}))
        );
        let home = Home::chats("echo OUTMARK; echo ERRMARK >&2; exit 0");
        let (status, answer) = chat_to(&home.app(), true).await;
        assert_eq!(status, 502);
        assert!(said(&answer).ends_with("No brain chat runs"), "{answer}");
        let _chat = home.process("claude", &home.0.join(CHAT_FOLDER));
        let (status, answer) = chat_to(&home.app(), false).await;
        assert_eq!(status, 502);
        assert!(
            said(&answer).ends_with("A brain chat still runs"),
            "{answer}"
        );
        assert!(!answer.to_string().contains("MARK"), "{answer}");
    }

    #[tokio::test]
    async fn stop_and_start_run_with_the_window_of_the_file() {
        for (ticket, name) in [(Some("T1"), "r/T1"), (None, "r")] {
            let home = Home::windows(json!([a_window("r", ticket, "running")]), MARKS);
            let app = home.app();
            let args = |words: &[&str]| -> Vec<String> {
                let ticket = ticket.map_or(vec![], |id| vec!["--ticket", id]);
                let all = [words, &ticket].concat();
                all.into_iter().map(String::from).collect()
            };
            home.marks(json!([a_window("r", ticket, "stopped")]));
            let stopped = (200, json!({"state": "stopped"}));
            assert_eq!(window_to(&app, name, STARTED, false).await, stopped);
            let mut want = args(&["stop", "r"]);
            want.extend(["--started".into(), STARTED.to_string()]);
            assert_eq!(home.ran_args(), want);
            assert_eq!(
                read(&app).await["checkpoint"]["windows"][0]["state"],
                "stopped"
            );

            fs::remove_file(home.0.join("log")).unwrap();
            let mut again = a_window("r", ticket, "running");
            again["started"] = json!(STARTED + 60);
            home.marks(json!([again]));
            let running = (200, json!({"state": "running"}));
            assert_eq!(window_to(&app, name, STARTED, true).await, running);
            assert_eq!(home.ran_args(), args(&["resume", "r"]));
        }
    }

    #[tokio::test]
    async fn a_window_that_cannot_be_meant_is_refused_and_nothing_runs() {
        let home = Home::windows(
            json!([
                a_window("r", Some("T1"), "running"),
                a_window("r", Some("T2"), "lost"),
                a_window("r", Some("T3"), "ended"),
                a_window("r", Some("T4"), "stopped"),
                a_window("-r", None, "running"),
                a_window("sk-abc123", None, "running"),
                a_window("x", None, "running"),
            ]),
            MARKS,
        );
        let app = home.app();
        for (name, started, run) in [
            ("r/T9", STARTED, false),
            ("r/T1 --x", STARTED, false),
            ("r/T1", STARTED - 1, false),
            ("r/T1", STARTED, true),
            ("r/T2", STARTED, false),
            ("r/T2", STARTED, true),
            ("r/T3", STARTED, false),
            ("r/T3", STARTED, true),
            ("r/T4", STARTED, false),
            ("r/T4", STARTED - 1, true),
            ("-r", STARTED, false),
            ("sk-abc123", STARTED, false),
            ("x", STARTED, false),
        ] {
            let (status, answer) = window_to(&app, name, started, run).await;
            assert_eq!(status, 409, "{name} {started} {run}");
            assert!(said(&answer).ends_with("Nothing was done"), "{answer}");
            assert!(
                name.len() < 3 || !said(&answer).contains(name),
                "fixed words only: {answer}"
            );
        }
        fs::write(home.0.join(".easy-brain/checkpoint.json"), "{").unwrap();
        assert_eq!(window_to(&app, "r/T1", STARTED, false).await.0, 503);
        assert_eq!(home.log(), Vec::<String>::new(), "the fake never ran");
    }

    #[tokio::test]
    async fn a_start_or_stop_that_is_not_the_confirmed_one_never_runs_the_program() {
        let home = Home::windows(json!([a_window("r", Some("T1"), "running")]), MARKS);
        let app = home.app();
        let host = format!("127.0.0.1:{PORT}");
        let window = json!({"window": "r/T1", "started": STARTED, "run": false, "confirmed": true});
        let chat = json!({"run": true, "confirmed": true});
        for (path, fine) in [(WINDOW, &window), (CHAT, &chat)] {
            let no_token = request("POST", path).header("host", &host);
            assert_eq!(send(&app, no_token, &fine.to_string()).await.0, 403);
            let foreign = good("POST", path).header("origin", "http://evil.invalid");
            assert_eq!(send(&app, foreign, &fine.to_string()).await.0, 403);
            assert_eq!(send(&app, good("GET", path), "").await.0, 405);
            for (key, value) in [
                ("confirmed", json!(false)),
                ("confirmed", json!("true")),
                ("confirmed", json!(null)),
                ("run", json!("--detach")),
                ("run", json!(null)),
                ("program", json!("/bin/sh")),
                ("args", json!(["status"])),
            ] {
                let mut body = fine.clone();
                body[key] = value;
                let (status, answer) = send(&app, good("POST", path), &body.to_string()).await;
                assert_eq!(status, 400, "{path} {body} {answer}");
            }
        }
        for (key, value) in [
            ("window", json!(5)),
            ("window", json!(null)),
            ("started", json!("1764800000")),
            ("started", json!(-1)),
            ("started", json!(null)),
            ("repo", json!("r")),
        ] {
            let mut body = window.clone();
            body[key] = value;
            assert_eq!(
                send(&app, good("POST", WINDOW), &body.to_string()).await.0,
                400,
                "{body}"
            );
        }
        assert_eq!(home.log(), Vec::<String>::new(), "the fake never ran");
    }

    #[tokio::test]
    async fn the_file_decides_about_a_window_and_a_failed_stop_proves_nothing() {
        let before = json!([a_window("r", Some("T1"), "running")]);
        let nothing = Home::windows(before.clone(), "exit 0");
        let (status, answer) = window_to(&nothing.app(), "r/T1", STARTED, false).await;
        assert_eq!(status, 502);
        assert!(
            said(&answer).ends_with("The session was not stopped"),
            "{answer}"
        );

        // a start that says it failed, with the window marked as running again
        let after = json!([a_window("r", Some("T1"), "stopped")]);
        let home = Home::windows(after.clone(), &format!("{MARKS}; exit 1"));
        home.marks(before.clone());
        assert_eq!(window_to(&home.app(), "r/T1", STARTED, true).await.0, 200);

        // easy-brain marks the window before it ends it, so a stop that failed after the mark proves no stop
        let home = Home::windows(before.clone(), &format!("{MARKS}; exit 1"));
        home.marks(after);
        let (status, answer) = window_to(&home.app(), "r/T1", STARTED, false).await;
        assert_eq!(status, 502, "{answer}");
        assert!(said(&answer).starts_with("It is not known"), "{answer}");

        for tail in [
            "rm \"$HOME/.easy-brain/checkpoint.json\"",
            "printf '{' > \"$HOME/.easy-brain/checkpoint.json\"",
        ] {
            let home = Home::windows(before.clone(), tail);
            let (status, answer) = window_to(&home.app(), "r/T1", STARTED, false).await;
            assert_eq!(status, 502);
            assert!(said(&answer).starts_with("It is not known"), "{answer}");
        }
    }

    #[tokio::test]
    async fn no_free_slot_and_a_paused_brain_are_said_in_words() {
        let before = json!([a_window("r", Some("T1"), "stopped")]);
        let full = "echo \"error: r/T1: no free slot (total 4 OUTMARK)\" >&2; exit 1";
        let home = Home::windows(before.clone(), full);
        let (status, answer) = window_to(&home.app(), "r/T1", STARTED, true).await;
        assert_eq!(status, 409);
        assert!(said(&answer).contains("no free slot"), "{answer}");
        assert!(!answer.to_string().contains("MARK"), "{answer}");

        // the words are looked for in the first 4 KiB of `resume` only, and a lot of output blocks nothing
        let late = "head -c 5000 /dev/zero | tr '\\0' x >&2; echo 'no free slot (' >&2; head -c 200000 /dev/zero >&2; exit 1";
        let home = Home::windows(before.clone(), late);
        let (status, answer) = window_to(&home.app(), "r/T1", STARTED, true).await;
        assert_eq!(status, 502);
        assert!(
            said(&answer).ends_with("The session was not started"),
            "{answer}"
        );

        let home = Home::windows(before, MARKS);
        home.config(r#"{"v":1,"state":"off","repos":[{"name":"r"}]}"#);
        let (status, answer) = window_to(&home.app(), "r/T1", STARTED, true).await;
        assert_eq!(status, 409);
        assert!(said(&answer).contains("the brain is paused"), "{answer}");
        assert_eq!(home.log(), Vec::<String>::new(), "the fake never ran");
    }

    #[tokio::test]
    async fn a_slow_start_or_stop_has_three_times_the_limit_and_is_then_killed() {
        assert_eq!(LIMIT * LONGER, Duration::from_secs(30));
        let limit = Duration::from_secs(1);
        let before = json!([a_window("r", Some("T1"), "running")]);
        let tail = "echo $$ > \"$HOME/pid\"; sleep 30";
        let home = Home::windows(before.clone(), tail);
        let begun = Instant::now();
        let (status, answer) = window_to(&home.app_with(limit), "r/T1", STARTED, false).await;
        assert_eq!(status, 504);
        assert_eq!(
            said(&answer),
            format!("{TOO_SLOW}. The session was not stopped")
        );
        assert!(begun.elapsed() >= limit * 3);
        assert!(!runs(&home.0.join("pid")));
        // easy-brain marks the window before it ends it, so a run that was cut off proves no stop
        let home = Home::windows(before, &format!("{MARKS}; sleep 30"));
        home.marks(json!([a_window("r", Some("T1"), "stopped")]));
        let (status, answer) = window_to(&home.app_with(limit), "r/T1", STARTED, false).await;
        assert_eq!(status, 504);
        assert!(said(&answer).starts_with("It is not known"), "{answer}");
    }

    #[tokio::test]
    async fn a_start_or_stop_shares_the_one_run_and_needs_a_program() {
        let home = Home::windows(json!([a_window("r", Some("T1"), "running")]), MARKS);
        let brain = home.brain(LIMIT);
        let one = brain.one().ok();
        assert_eq!(brain.window("r/T1", STARTED, false).unwrap_err().0, 409);
        assert_eq!(brain.chat_to(true).unwrap_err().0, 409);
        drop(one);
        fs::remove_file(home.0.join("pathdir").join(PROGRAM)).unwrap();
        assert_eq!(brain.window("r/T1", STARTED, false).unwrap_err().0, 503);
        assert_eq!(brain.chat_to(true).unwrap_err().0, 503);
    }

    // ---- T184: ready tickets and the actions run by the CLI (FR-161, DDR-0014) ----

    const NEXT_PATH: &str = "/api/brain/next";
    const RUN: &str = "/api/brain/run";
    const SECRET: &str = "sk-ant-api03-abcdefghijklmnopqrstuvwxyz0123456789";
    /// What the fake prints for `next`: one row of each section, and one board error.
    const PRINTS_NEXT: &str = r#"if [ "$1" = next ]; then printf 'ready:\nP1  r  T12  Brain records\nP2  r  T13  key sk-ant-api03-abcdefghijklmnopqrstuvwxyz0123456789\nP3  x  T14  not registered\n\nheld:\nr  T20  Sync -- waits: T19 is In Progress\n\nlost:\nr  T30  Live -- In Progress with no running window: `easy-brain recover` reopens it\n'; echo 'other: board cannot be read' >&2; exit 1; fi"#;

    impl Home {
        /// A home with the repos `r` and `-r`, the windows `r/T1` and `r`, whose fake runs `tail`.
        fn acts(tail: &str) -> Home {
            Home::windows(
                json!([
                    a_window("r", Some("T1"), "running"),
                    a_window("r", None, "running")
                ]),
                tail,
            )
        }
    }

    async fn run(app: &Router, body: Value) -> (u16, Value) {
        send(app, good("POST", RUN), &body.to_string()).await
    }

    #[tokio::test]
    async fn next_runs_easy_brain_next_and_answers_typed_rows() {
        let home = Home::acts(PRINTS_NEXT);
        let (status, rows) = send(&home.app(), good("GET", NEXT_PATH), "").await;
        assert_eq!(status, 200, "{rows}");
        assert_eq!(home.ran_args(), ["next"]);
        assert_eq!(rows["status"], "ok");
        assert_eq!(
            rows["ready"],
            json!([
                {"priority": 1, "repo": "r", "id": "T12", "title": "Brain records"},
                {"priority": 2, "repo": "r", "id": "T13", "title": {"hidden": true}},
            ])
        );
        assert_eq!(
            rows["held"],
            json!([{"repo": "r", "id": "T20", "title": "Sync", "why": "waits: T19 is In Progress"}])
        );
        assert_eq!(
            rows["lost"],
            json!([{"repo": "r", "id": "T30", "title": "Live"}])
        );
        assert_eq!(rows["errors"], json!(["other: board cannot be read"]));
        assert_eq!(rows["unread"], 1);
        assert!(!rows.to_string().contains("sk-ant"), "{rows}");
    }

    #[tokio::test]
    async fn next_with_no_program_says_so_and_a_slow_one_is_killed() {
        let home = Home::bare();
        let (status, rows) = send(&home.app(), good("GET", NEXT_PATH), "").await;
        assert_eq!((status, rows), (200, json!({"status": "no_program"})));
        let home = Home::acts("echo $$ > \"$HOME/pid\"; sleep 30");
        let (status, _) = send(
            &home.app_with(Duration::from_secs(1)),
            good("GET", NEXT_PATH),
            "",
        )
        .await;
        assert_eq!(status, 504);
        assert!(!runs(&home.0.join("pid")));
        let token = request("GET", NEXT_PATH).header("host", format!("127.0.0.1:{PORT}"));
        assert_eq!(send(&home.app(), token, "").await.0, 403, "the guard");
    }

    #[tokio::test]
    async fn each_act_runs_exactly_its_fixed_argument_list() {
        let cases: Vec<(Value, Vec<&str>)> = vec![
            (
                json!({"act": "start", "repo": "r", "ticket": "T9"}),
                vec!["start", "--ticket=T9", "--", "r"],
            ),
            (
                json!({"act": "start", "repo": "-r", "text": "go -on"}),
                vec!["start", "--", "-r", "go -on"],
            ),
            (
                json!({"act": "send", "repo": "r", "ticket": "T1", "text": "go on"}),
                vec!["send", "--ticket=T1", "--", "r", "go on"],
            ),
            (
                json!({"act": "send", "repo": "r", "text": "a\nb"}),
                vec!["send", "--", "r", "a", "b"],
            ),
            (
                json!({"act": "close", "repo": "r", "ticket": "T1"}),
                vec!["close", "--ticket=T1", "--", "r"],
            ),
            (json!({"act": "view", "repo": "r"}), vec!["view", "--", "r"]),
            (json!({"act": "recover"}), vec!["recover"]),
            (json!({"act": "view_chat"}), vec!["view", "--chat"]),
            (json!({"act": "shell"}), vec!["view", "--shell"]),
        ];
        for (mut body, args) in cases {
            let home = Home::acts("echo \"did $1\"; echo warn >&2");
            body["confirmed"] = json!(true);
            let (status, answer) = run(&home.app(), body.clone()).await;
            assert_eq!(status, 200, "{body} {answer}");
            assert_eq!(
                answer,
                json!({"ok": true, "lines": [format!("did {}", args[0]), "warn"], "cut": false, "hidden": false})
            );
            // the log has one line per argument: a text with a line break is one argument, shown as two log lines
            assert_eq!(home.ran_args(), args, "{body}");
        }
    }

    #[tokio::test]
    async fn a_value_that_fails_its_check_is_refused_and_nothing_runs() {
        let home = Home::acts("echo ran");
        let app = home.app();
        let long = "x".repeat(8_001);
        for (body, want) in [
            (json!({"act": "start", "repo": "gone"}), 409),
            (json!({"act": "start", "repo": "r", "ticket": "../x"}), 400),
            (json!({"act": "start", "repo": "r", "ticket": "-x"}), 400),
            (
                json!({"act": "send", "repo": "r", "ticket": "T9", "text": "hi"}),
                409,
            ),
            (json!({"act": "close", "repo": "-r"}), 409),
            (json!({"act": "view", "repo": "r", "ticket": "T2"}), 409),
            (json!({"act": "send", "repo": "r", "text": " \n"}), 400),
            (json!({"act": "send", "repo": "r", "text": long}), 400),
            (json!({"act": "send", "repo": "r"}), 400),
            (json!({"act": "start"}), 400),
            (json!({"act": "start", "repo": 5}), 400),
            (json!({"act": "recover", "repo": "r"}), 400),
            (json!({"act": "close", "repo": "r", "text": "x"}), 400),
            (json!({"act": "status"}), 400),
            (json!({"act": "start", "repo": "r", "args": ["x"]}), 400),
            (
                json!({"act": "start", "repo": "r", "program": "/bin/sh"}),
                400,
            ),
        ] {
            let mut body = body;
            body["confirmed"] = json!(true);
            let (status, answer) = run(&app, body.clone()).await;
            assert_eq!(status, want, "{body} {answer}");
            assert!(answer["error"].is_string(), "{answer}");
        }
        for confirmed in [json!(false), json!("true"), Value::Null] {
            let body = json!({"act": "recover", "confirmed": confirmed});
            assert_eq!(run(&app, body).await.0, 400);
        }
        assert_eq!(run(&app, json!({"act": "recover"})).await.0, 400);
        let no_token = request("POST", RUN).header("host", format!("127.0.0.1:{PORT}"));
        assert_eq!(
            send(&app, no_token, r#"{"act":"recover","confirmed":true}"#)
                .await
                .0,
            403
        );
        home.config("{");
        let (status, _) = run(
            &app,
            json!({"act": "start", "repo": "r", "confirmed": true}),
        )
        .await;
        assert_eq!(status, 503);
        assert_eq!(home.log(), Vec::<String>::new(), "the fake never ran");
    }

    #[tokio::test]
    async fn the_printed_lines_are_capped_and_hidden_whole_on_a_secret_and_a_failure_is_ok_false() {
        let home = Home::acts(&format!("echo fine; echo 'key {SECRET}' >&2; exit 2"));
        let (status, answer) = run(&home.app(), json!({"act": "recover", "confirmed": true})).await;
        assert_eq!(
            (status, answer),
            (
                200,
                json!({"ok": false, "lines": null, "cut": false, "hidden": true})
            )
        );
        let home = Home::acts(
            "i=0; while [ $i -lt 100 ]; do echo line $i; i=$((i+1)); done; head -c 300000 /dev/zero | tr '\\0' ' '",
        );
        let (status, answer) = run(&home.app(), json!({"act": "recover", "confirmed": true})).await;
        assert_eq!(status, 200);
        assert_eq!(answer["lines"].as_array().unwrap().len(), 40);
        assert_eq!(answer["lines"][39], "line 39");
        assert_eq!(answer["cut"], true);
    }

    #[tokio::test]
    async fn a_slow_act_is_killed_at_its_limit_and_what_it_printed_is_dropped() {
        let limit = Duration::from_secs(1);
        let home = Home::acts("echo PRINTMARK; echo $$ > \"$HOME/pid\"; sleep 30");
        let begun = Instant::now();
        let (status, answer) = run(
            &home.app_with(limit),
            json!({"act": "send", "repo": "r", "text": "x", "confirmed": true}),
        )
        .await;
        assert_eq!(status, 504);
        assert!(begun.elapsed() < limit * 3, "send has the plain limit");
        assert!(!answer.to_string().contains("MARK"), "{answer}");
        assert!(!runs(&home.0.join("pid")));
        let home = Home::acts("echo $$ > \"$HOME/pid\"; sleep 30");
        let begun = Instant::now();
        let (status, _) = run(
            &home.app_with(limit),
            json!({"act": "recover", "confirmed": true}),
        )
        .await;
        assert_eq!(status, 504);
        assert!(
            begun.elapsed() >= limit * 3,
            "recover has three times the limit"
        );
        assert!(!runs(&home.0.join("pid")));
    }

    #[tokio::test]
    async fn an_act_shares_the_one_run_needs_a_program_and_never_starts_the_chat() {
        let home = Home::acts("echo ran");
        let brain = home.brain(LIMIT);
        let one = brain.one().ok();
        assert_eq!(brain.act(&Act::Recover).unwrap_err().0, 409);
        assert_eq!(brain.next().unwrap_err().0, 409);
        drop(one);
        fs::remove_file(home.0.join("pathdir").join(PROGRAM)).unwrap();
        assert_eq!(brain.act(&Act::Recover).unwrap_err().0, 503);
        assert_eq!(home.log(), Vec::<String>::new());
        // no act of the table is `chat`: the brain chat is only started by `POST /api/brain/chat`
        for act in ["chat", "chat_detach", "detach"] {
            let body = json!({"act": act, "confirmed": true});
            assert_eq!(run(&home.app(), body).await.0, 400, "{act}");
        }
    }

    const RECORDS: &str = "/api/brain/records";
    /// What the fake prints for each list (T185): a row a page can act on, one more, and a secret one.
    const PRINTS_LISTS: &str = r#"case "$1 $2" in
"memory list") printf 'a.md  feedback  > Prefer small tickets\n-n.md  -  > dash first\nk.md  project  > sk-ant-api03-abcdefghijklmnopqrstuvwxyz0123456789\n';;
"decision list") printf 'D1  2026-12-01T10:00:00Z  r  scope  for Q3  > Keep the API\nD2  2026-12-03T09:00:00Z  r/T9  design  > Use the card\n'; echo 'D7.json: not valid JSON' >&2; exit 1;;
"learned list") printf 'learning: off\nL1  proposed  rule  sources Q1  > Ask first\nL2  accepted  rule  sources R2  > Run tests\n';;
esac"#;

    impl Home {
        /// The argument lists of each run of the fake, in order.
        fn arg_lists(&self) -> Vec<Vec<String>> {
            let (log, mut lists, mut i) = (self.log(), vec![], 0);
            while i + 1 < log.len() {
                let n: usize = log[i + 1].parse().unwrap();
                lists.push(log[i + 2..i + 2 + n].to_vec());
                i += 2 + n;
            }
            lists
        }
    }

    #[tokio::test]
    async fn records_run_each_list_and_answer_its_rows() {
        let home = Home::acts(PRINTS_LISTS);
        let app = home.app();
        let get = |of: &str| good("GET", &format!("{RECORDS}?of={of}"));
        let (status, memory) = send(&app, get("memory"), "").await;
        assert_eq!(status, 200, "{memory}");
        assert_eq!(
            memory["rows"],
            json!([
                {"name": "a.md", "type": "feedback", "description": "Prefer small tickets"},
                {"name": "-n.md", "type": null, "description": "dash first"},
                {"name": "k.md", "type": "project", "description": {"hidden": true}},
            ])
        );
        let (_, decisions) = send(&app, get("decisions"), "").await;
        assert_eq!(
            decisions["status"], "ok",
            "a list with an error line is still shown"
        );
        assert_eq!(decisions["groups"][0]["repo"], "r");
        assert_eq!(
            decisions["groups"][0]["rows"][0]["id"], "D2",
            "newest first"
        );
        assert_eq!(decisions["errors"], json!(["D7.json: not valid JSON"]));
        let (_, learned) = send(&app, get("learned"), "").await;
        assert_eq!(learned["learning"], "off");
        assert_eq!(learned["rows"][0]["state"], "proposed");
        assert_eq!(
            home.arg_lists(),
            [
                ["memory", "list"],
                ["decision", "list"],
                ["learned", "list"]
            ]
        );
        for bad in ["", "?of=", "?of=windows", "?of=memory&of=x"] {
            let (status, answer) = send(&app, good("GET", &format!("{RECORDS}{bad}")), "").await;
            assert_eq!(status, 400, "{bad} {answer}");
        }
        assert_eq!(home.arg_lists().len(), 3, "a bad list name runs nothing");
        assert!(!memory.to_string().contains("sk-ant"));
        let token = request("GET", &format!("{RECORDS}?of=memory"))
            .header("host", format!("127.0.0.1:{PORT}"));
        assert_eq!(send(&app, token, "").await.0, 403, "the guard");
    }

    #[tokio::test]
    async fn two_record_reads_at_once_both_answer_one_after_the_other() {
        let home = Home::acts(&format!("sleep 1\n{PRINTS_LISTS}"));
        let app = home.app();
        let get = |of: &str| send(&app, good("GET", &format!("{RECORDS}?of={of}")), "");
        let (memory, learned) = tokio::join!(get("memory"), get("learned"));
        assert_eq!(
            (memory.0, learned.0),
            (200, 200),
            "{} {}",
            memory.1,
            learned.1
        );
        assert_eq!(home.arg_lists().len(), 2);
    }

    #[tokio::test]
    async fn records_say_no_program_and_an_easy_brain_with_no_such_command() {
        let home = Home::bare();
        let (status, rows) = send(
            &home.app(),
            good("GET", &format!("{RECORDS}?of=learned")),
            "",
        )
        .await;
        assert_eq!((status, rows), (200, json!({"status": "no_program"})));
        let home = Home::acts("echo \"error: unrecognized subcommand '$1'\" >&2; exit 2");
        let (status, rows) = send(
            &home.app(),
            good("GET", &format!("{RECORDS}?of=decisions")),
            "",
        )
        .await;
        assert_eq!((status, rows), (200, json!({"status": "no_command"})));
    }

    #[tokio::test]
    async fn each_record_act_reads_its_list_anew_then_runs_its_fixed_arguments() {
        let cases: Vec<(Value, Vec<Vec<&str>>)> = vec![
            (
                json!({"act": "memory_open", "name": "a.md"}),
                vec![vec!["memory", "list"], vec!["memory", "edit", "--", "a.md"]],
            ),
            (
                json!({"act": "memory_forget", "name": "-n.md"}),
                vec![
                    vec!["memory", "list"],
                    vec!["memory", "forget", "--", "-n.md"],
                ],
            ),
            (
                json!({"act": "learned_accept", "id": "L1"}),
                vec![
                    vec!["learned", "list"],
                    vec!["learned", "accept", "--", "L1"],
                ],
            ),
            (
                json!({"act": "learned_reject", "id": "L1"}),
                vec![
                    vec!["learned", "list"],
                    vec!["learned", "reject", "--", "L1"],
                ],
            ),
            (
                json!({"act": "learned_forget", "id": "L2"}),
                vec![
                    vec!["learned", "list"],
                    vec!["learned", "forget", "--", "L2"],
                ],
            ),
            (
                json!({"act": "learning", "on": true}),
                vec![vec!["learned", "on"]],
            ),
            (
                json!({"act": "learning", "on": false}),
                vec![vec!["learned", "off"]],
            ),
        ];
        for (body, want) in cases {
            let home = Home::acts(PRINTS_LISTS);
            let mut body = body;
            body["confirmed"] = json!(true);
            let (status, said) = run(&home.app(), body.clone()).await;
            assert_eq!(status, 200, "{body} {said}");
            assert_eq!(said["ok"], true, "{body}");
            assert_eq!(home.arg_lists(), want, "{body}");
        }
    }

    #[tokio::test]
    async fn a_record_not_in_the_fresh_list_or_of_a_bad_shape_is_refused_and_nothing_runs() {
        for (body, want, lists) in [
            (json!({"act": "memory_forget", "name": "z.md"}), 409, 1),
            (json!({"act": "memory_open", "name": "k.md"}), 200, 1),
            (json!({"act": "learned_accept", "id": "L9"}), 409, 1),
            (json!({"act": "memory_forget", "name": "a/b.md"}), 400, 0),
            (json!({"act": "memory_forget", "name": "MEMORY.md"}), 400, 0),
            (json!({"act": "memory_forget"}), 400, 0),
            (json!({"act": "memory_forget", "name": 5}), 400, 0),
            (json!({"act": "learned_reject", "id": "x"}), 400, 0),
            (
                json!({"act": "learned_forget", "id": "L1", "name": "a.md"}),
                400,
                0,
            ),
            (json!({"act": "learning", "on": "off"}), 400, 0),
            (json!({"act": "learning"}), 400, 0),
        ] {
            let home = Home::acts(PRINTS_LISTS);
            let mut body = body;
            body["confirmed"] = json!(true);
            let (status, answer) = run(&home.app(), body.clone()).await;
            assert_eq!(status, want, "{body} {answer}");
            assert_eq!(
                home.arg_lists().len(),
                lists + usize::from(want == 200),
                "{body}"
            );
        }
        let home = Home::acts("echo \"error: unrecognized subcommand '$1'\" >&2; exit 2");
        let body = json!({"act": "learned_accept", "id": "L1", "confirmed": true});
        assert_eq!(run(&home.app(), body).await.0, 409, "no list: refused");
        assert_eq!(home.arg_lists(), [["learned", "list"]]);
    }

    // ---- T186: settings ----

    const SETTINGS: &str = "/api/brain/settings";
    /// What the fake prints for each settings command (T186), easy-brain's shapes; `timer` as T084's easy-brain prints it.
    const PRINTS_SETTINGS: &str = r#"case "$1 $2" in
"profile --list") printf 'claude  /h/.claude\nclaude-b  /h/.claude-b  (runs the brain)\nclaude-k  /h/sk-ant-api03-abcdefghijklmnopqrstuvwxyz0123456789\n';;
"profile ") echo 'profile: /h/.claude-b (config.json)';;
"profile --") echo "profile: /h/.$3 (config.json)";;
"notify ") echo 'notices: off';;
"loop ") echo 'loop: every 10 minutes'; echo 'the brain chat (pid 7) runs every 5 minutes';;
"remote-control ") echo 'remote control: on';;
"timer ") echo 'timer: installed, every 10 min (/h/.config/systemd/user/easy-brain-tick.timer)';;
*) echo "did $*";;
esac"#;
    /// The easy-brain of today: no `timer` command, and a `notify` that fails.
    const NO_TIMER: &str = r#"case "$1" in
timer) echo "error: unrecognized subcommand 'timer'" >&2; exit 2;;
notify) echo 'notify: config.json cannot be read' >&2; exit 1;;
loop) echo 'loop: every 5 minutes';;
*) echo 'odd';;
esac"#;

    #[tokio::test]
    async fn settings_run_each_command_and_answer_its_fields() {
        let home = Home::acts(PRINTS_SETTINGS);
        let (status, settings) = send(&home.app(), good("GET", SETTINGS), "").await;
        assert_eq!(status, 200, "{settings}");
        assert_eq!(
            settings,
            json!({
                "status": "ok",
                "profile": "/h/.claude-b (config.json)",
                "profiles": [
                    {"name": "claude", "path": "/h/.claude", "brain": false},
                    {"name": "claude-b", "path": "/h/.claude-b", "brain": true},
                    {"name": "claude-k", "path": {"hidden": true}, "brain": false},
                ],
                "notices": "off",
                "loop_minutes": 10,
                "remote_control": "on",
                "timer": {"state": "on", "every": 10},
            })
        );
        assert_eq!(
            home.arg_lists(),
            [
                vec!["profile"],
                vec!["profile", "--list"],
                vec!["notify"],
                vec!["loop"],
                vec!["remote-control"],
                vec!["timer"]
            ]
        );
        assert!(!settings.to_string().contains("sk-ant"));
        let token = request("GET", SETTINGS).header("host", format!("127.0.0.1:{PORT}"));
        assert_eq!(send(&home.app(), token, "").await.0, 403, "the guard");
    }

    #[tokio::test]
    async fn a_failed_command_is_unknown_for_its_field_only_and_no_timer_is_unavailable() {
        let home = Home::acts(NO_TIMER);
        let (status, settings) = send(&home.app(), good("GET", SETTINGS), "").await;
        assert_eq!(status, 200, "{settings}");
        assert_eq!(
            settings["timer"],
            json!({"state": "unavailable", "every": null})
        );
        assert_eq!(settings["notices"], "unknown");
        assert_eq!(settings["loop_minutes"], 5);
        assert_eq!(settings["profile"], "unknown");
        assert_eq!(settings["profiles"], json!([]));
        let home = Home::acts(
            "echo PID $$ > \"$HOME/pid\"; [ \"$1\" = notify ] && sleep 30; echo 'loop: every 2 minutes'",
        );
        let (status, settings) = send(
            &home.app_with(Duration::from_secs(1)),
            good("GET", SETTINGS),
            "",
        )
        .await;
        assert_eq!(
            status, 200,
            "a slow command is unknown, the others still run"
        );
        assert_eq!(settings["notices"], "unknown");
        assert_eq!(settings["loop_minutes"], 2);
        assert_eq!(home.arg_lists().len(), 6);
        let home = Home::bare();
        let (status, settings) = send(&home.app(), good("GET", SETTINGS), "").await;
        assert_eq!((status, settings), (200, json!({"status": "no_program"})));
    }

    /// A folder of this user for `repo add`, with a space and a dash in its name.
    fn a_repo(home: &Home) -> String {
        let dir = home.0.join("my -repo");
        fs::create_dir_all(&dir).unwrap();
        dir.display().to_string()
    }

    #[tokio::test]
    async fn each_settings_act_runs_exactly_its_fixed_argument_list_and_none_runs_the_chat() {
        let folder = |home: &Home| a_repo(home);
        let cases: Vec<(Value, Vec<Vec<String>>)> = vec![
            (
                json!({"act": "profile", "name": "claude"}),
                vec![
                    vec!["profile".into(), "--list".into()],
                    vec!["profile".into(), "--".into(), "claude".into()],
                ],
            ),
            (json!({"act": "init"}), vec![vec!["init".into()]]),
            (
                json!({"act": "init_update"}),
                vec![vec!["init".into(), "--update".into()]],
            ),
            (
                json!({"act": "notify", "on": true}),
                vec![vec!["notify".into(), "on".into()]],
            ),
            (
                json!({"act": "notify", "on": false}),
                vec![vec!["notify".into(), "off".into()]],
            ),
            (
                json!({"act": "mcp_install"}),
                vec![vec!["mcp".into(), "--install".into()]],
            ),
            (
                json!({"act": "loop", "minutes": 15}),
                vec![vec!["loop".into(), "15".into()]],
            ),
            (
                json!({"act": "remote_control", "on": true}),
                vec![vec!["remote-control".into(), "on".into()]],
            ),
            (
                json!({"act": "remote_control", "on": false}),
                vec![vec!["remote-control".into(), "off".into()]],
            ),
            (
                json!({"act": "timer", "on": true}),
                vec![vec!["timer".into(), "install".into()]],
            ),
            (
                json!({"act": "timer", "on": false}),
                vec![vec!["timer".into(), "remove".into()]],
            ),
        ];
        for (body, want) in cases {
            let home = Home::acts(PRINTS_SETTINGS);
            let mut body = body;
            body["confirmed"] = json!(true);
            let (status, said) = run(&home.app(), body.clone()).await;
            assert_eq!(status, 200, "{body} {said}");
            assert_eq!(said["ok"], true, "{body}");
            assert_eq!(home.arg_lists(), want, "{body}");
            assert!(
                !home.log().iter().any(|arg| arg.contains("chat")),
                "{body}: never the brain chat"
            );
        }
        let home = Home::acts(PRINTS_SETTINGS);
        let path = folder(&home);
        let body = json!({"act": "repo_add", "path": path, "confirmed": true});
        let (status, said) = run(&home.app(), body).await;
        assert_eq!(status, 200, "{said}");
        assert_eq!(
            home.arg_lists(),
            [vec![
                "repo".to_string(),
                "add".into(),
                "--".into(),
                path.clone()
            ]]
        );
        assert_eq!(said["lines"], json!([format!("did repo add -- {path}")]));
    }

    #[tokio::test]
    async fn a_settings_value_that_fails_its_check_is_refused_and_nothing_runs() {
        let home = Home::acts(PRINTS_SETTINGS);
        let file = home.0.join("a-file");
        fs::write(&file, "x").unwrap();
        let gone = home.0.join("gone").display().to_string();
        let mine = a_repo(&home);
        for (body, want, lists) in [
            (json!({"act": "loop", "minutes": 7}), 400, 0),
            (json!({"act": "loop", "minutes": "5"}), 400, 0),
            (json!({"act": "loop", "minutes": 5.0}), 400, 0),
            (json!({"act": "loop"}), 400, 0),
            (json!({"act": "repo_add", "path": "../x"}), 400, 0),
            (json!({"act": "repo_add", "path": "x"}), 400, 0),
            (
                json!({"act": "repo_add", "path": format!("{mine}/../my -repo")}),
                400,
                0,
            ),
            (json!({"act": "repo_add", "path": "/tmp/a\u{0}b"}), 400, 0),
            (json!({"act": "repo_add", "path": ""}), 400, 0),
            (json!({"act": "repo_add", "path": 5}), 400, 0),
            (json!({"act": "repo_add", "path": gone}), 409, 0),
            (
                json!({"act": "repo_add", "path": file.display().to_string()}),
                409,
                0,
            ),
            (json!({"act": "repo_add", "path": "/"}), 409, 0),
            (json!({"act": "profile", "name": "claude-x"}), 409, 1),
            (json!({"act": "profile", "name": "claude-k"}), 200, 1),
            (json!({"act": "profile", "name": "/h/.claude"}), 400, 0),
            (json!({"act": "profile", "name": "a b"}), 400, 0),
            (json!({"act": "profile"}), 400, 0),
            (json!({"act": "notify", "on": "on"}), 400, 0),
            (json!({"act": "timer", "on": "install"}), 400, 0),
            (json!({"act": "remote_control"}), 400, 0),
            (json!({"act": "init", "update": true}), 400, 0),
            (json!({"act": "mcp_install", "path": "/x"}), 400, 0),
            (json!({"act": "timer", "on": true, "minutes": 5}), 400, 0),
        ] {
            fs::remove_file(home.0.join("log")).ok();
            let mut body = body;
            body["confirmed"] = json!(true);
            let (status, answer) = run(&home.app(), body.clone()).await;
            assert_eq!(status, want, "{body} {answer}");
            if want != 200 {
                assert!(answer["error"].is_string(), "{answer}");
            }
            assert_eq!(
                home.arg_lists().len(),
                lists + usize::from(want == 200),
                "{body}"
            );
        }
        fs::remove_file(home.0.join("log")).ok();
        for body in [
            json!({"act": "init"}),
            json!({"act": "timer", "on": false, "confirmed": false}),
        ] {
            assert_eq!(run(&home.app(), body).await.0, 400);
        }
        assert_eq!(home.log(), Vec::<String>::new());
    }
}
