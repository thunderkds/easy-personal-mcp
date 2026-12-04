# TASK_REVIEW — T150: Brain page 8, Start and Stop buttons

> **Safety rule for every run of this task, also `/verify`** (owner, 2026-12-03): never run the installed
> `easy-brain`, also not through the app, never stop the live chat or a live window, and never write in the real `~/.easy-brain`
> files. Start the server only with a temp `HOME` that holds its own `.easy-brain/` files and a fake `easy-brain`, and with
> `PATH=/usr/bin:/bin`. `EASY_PERSONAL_HOME` alone is not enough: the app also looks in `$HOME/.cargo/bin` and `$HOME/.local/bin`.
> Check `/proc/<pid>/environ` of the server before the first call.

> Sibling of `tasks/TASK_GUIDE_T150.md`. "Auto decisions" and BEFORE are by the Supervisor; the rest is filled by the reviewer (fresh context).

---

## Auto decisions

Mode: auto
1. The start condition holds: easy-brain's T035 is merged and installed (binary of 2026-12-03 22:27; its source and `docs/format.md` were read, the program was never run) — RULE: `tasks/TASK_GUIDE_T150.md § Mandatory Startup` ("Start condition")
2. The time limit of the four new commands is 30 s. It comes from the constants in easy-brain's source (15 s for its lock, then 10 s until a chat is seen) and was not measured with easy-brain's own tests — RULE: `tasks/TASK_GUIDE_T150.md § Approach` ("Give these four commands a limit of 30 s")
3. *Start* of the chat and of a window asks first too, because both routes need `confirmed: true` — RULE: `tasks/TASK_GUIDE_T150.md § Acceptance Criteria` (row 1)
4. The acting button of a start or a stop takes no click in the first 0.7 s, as T149's *Send*; *Pause* and *Resume* keep T144's behaviour — RULE: `tasks/TASK_GUIDE_T150.md § Files to Change (Predicted)` (the T144 tests are repointed in their labels only)
5. After a run that was cut off, "stopped" in the file is answered as "not known": easy-brain writes that word before it ends the window — RULE: `tasks/TASK_GUIDE_T150.md § Acceptance Criteria` (row 7)
6. `workspaces_parity::edge_store_python_values` fails in this worktree and is left as is — FACT: memory/learnings.md:752 "`edge_store_python_values` passes on `main`"
7. After round 1: a `stop` that failed while the file says "stopped" is now "not known". easy-brain writes the mark at `cli.rs:826` and ends the window at `cli.rs:828`, so a failed `tmux kill-window` leaves the mark over a live window. The exit code never makes a success; it only takes this one away — RULE: the owner, 2026-12-04 ("If the open point is a real fault, fix it test first and get a new review")
8. The six P3 notes of round 1 (F1 to F6 below) are left as they are and are listed under `Not done:` — RULE: the owner, 2026-12-04 ("Leave the six P3 notes as they are, but list them in the ticket")
Checks: by the Supervisor, on the tree of the round 2 commit: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` — clean; `cargo test --workspace --no-fail-fast` — 1 failed (decision 6), all others passed; `parity/leak_rust.py` — 0 hits; the page did not change after round 1, whose checks were: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` — clean; `cargo test --workspace --no-fail-fast` — 1 failed (decision 6), all others passed; `parity/leak_rust.py` — 0 hits over 42 canaries; `npm test` — 2155 passed; `npm run build` — built; `drive.mjs` at 375px and 1280px — 40 runs of fast clicks ran nothing, no focused line under the top bar
Not done: merge (admin: after the auto verify pass); auto verify: not run yet; push (told not to); the owner's checks on the real programs: (a) start and stop the real chat, (b) stop and start one real window, (c) start the chat from the installed tray app, quit the tray, the chat still runs; six P3 notes, left by the owner's word: F1 `PRD.md` FR-145 and DDR-0012 still describe the old "No brain chat seen in Live" with the copy command; F2 the zombie case of the process test does not reach `is_live`; F3 `is_program` reads an empty command line once, easy-brain tries again; F4 the app also asks for the user's own process, easy-brain does not; F5 the line about the last start or stop stays until the next click on a row button; F6 no test of its own for two chats, for an open question of a stopped window, and for a missing `/proc`

Round 1's fault, red before the fix:

```
cargo test -p easy-personal-rs --bin easy-personal-rs the_file_decides_about_a_window
assertion `left == right` failed: {"state":"stopped"}   left: 200   right: 502
test result: FAILED. 0 passed; 1 failed
```

Refused calls: a deny rule ("sed reads 'tasks/TASK_REVIEW_T150.md' after a cd whose target cannot be resolved, and a deny rule (~/.ssh/**) names that file under a directory it may run in") refused one read-only command with `cd -`; the Supervisor stopped, and the owner said to do the reads as plain commands. `pre_bash` ("Auto-mode gate — cannot push/merge: cannot tell …") refused one long command that edited the page tests and ran them; the owner said to make the edits with the Edit tool and to run `npm test` alone, and so it was done. `pre_agent_step_limit` ("T150 has exceeded 90 tool calls without reaching Ready for Review … The counter has been reset automatically, so the next tool call for this task will be allowed.") refused one run of the screenshot script; the Supervisor stopped, and the owner said to go on.

---
Paused: auto-mode check failed — no `Memory:` line in the report — run the memory pass before you stop and record it there (each entry written, or `Memory: nothing new`) [report 573cc9d6e48a]

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☒ pass / ☐ fail | `rust/crates/core/src/brain.rs` (T150 block, 6 tests), `rust/crates/app/src/brain_routes.rs` (11 route tests in `mod tests`), `rust/crates/app/src/api_tests.rs` (`chat_runs`, `started` pins), `web/src/BrainView.test.jsx` ("start and stop (T150, FR-150)", 151 tests in the file), `rust/parity/leak_rust.py` (4 GUARD_CALLS, 7 WRITE_CALLS, 7 `brain()` runs). All 10 criteria and 8 success rows map to a test, see "Criteria" |
| Verification command run | ☒ pass (one known environment failure) / ☐ fail | Run piece by piece in this worktree: `cargo fmt --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` exit 0; `cargo test --workspace --no-fail-fast` exit 101 with exactly ONE failure, `workspaces_parity::edge_store_python_values` (sessions 2 vs 3, the repo path is under `~/.easy-brain/worktrees/`: the hidden-folder rule of memory/learnings.md; the diff touches no workspace code); all other 1580 tests passed, 30 ignored; `cargo build` exit 0; `leak_rust.py` exit 0: "leak check: 0 hits over 42 canaries, 1557 surfaces, 3308402 bytes"; `npm test` 2155 passed (57 files); `npm run build` exit 0. Outputs: /tmp/claude-1000/s/985230733735/scratchpad/qa/{fmt,clippy,test,build,leak,npmtest,npmbuild}.txt. The one command of the guide would exit non-zero here because of that test; I did not run it on `main`, so "environmental" is my judgement from the diff and the path, not a measurement |
| Negative cases hold | ☒ pass / ☐ fail | core: 17 refusal rows of `a_window_that_is_not_the_one_the_owner_saw_is_refused` (old `started`, `lost`/`ended`, `-r`, `-T1`, `T 1`, empty ticket, secret-looking names); routes: `a_window_that_cannot_be_meant_is_refused_and_nothing_runs` (13 windows, fake never ran), `a_start_or_stop_that_is_not_the_confirmed_one_never_runs_the_program` (no token 403, foreign origin 403, GET 405, 7 body variants 400, 6 window-field variants 400); drive.mjs: 40 runs of fast clicks at two widths, all "nothing ran" |
| verify | ☐ pass / ☐ fail | |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☒ pass / ☐ fail | Scope: the 12 changed files plus `claude_cli.rs::kill_group`, `answer_bridge.rs::own_uid`, `session_procs.rs` pattern, easy-brain `src/core/chat.rs` and `docs/format.md` (read only). `scripts/lane_check.py`: `lane: C2, 12 files, 1912 lines, EXCEEDS (lines 1912 > 500); unpredicted: PROJECT_SPEC.md, rust/crates/app/src/api.rs, rust/crates/app/src/api_tests.rs, web/src/BrainView.test.jsx, web/src/api.js, web/src/brain.css` (warn only; api.rs and api_tests.rs are in the guide's table in a combined row, the rest are listed there too, so I read it as the tool's table parsing; the size is real) |
| Full smoke suite still green (no regression) | ☒ pass / ☐ fail | Same runs as above: 1580 Rust tests passed, 1 known environment failure (see row 2); 2155 page tests passed; leak guard 0 hits. Core lib 152 passed; app bin 545 passed, 0 failed, 52.65 s |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☒ N/A | not run by this review |
| **UI: Visual regression (diff or verdict pasted)** | ☒ pass / ☐ fail / ☐ N/A | No baseline tool; 34 images read one by one at 375 and 1280 (see "ux-evaluate"): pass |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☒ pass / ☐ fail / ☐ N/A | `brain.css` diff holds only `var(--space-*)`, `var(--header-height)`, `var(--color-*)`, `var(--fs-h2)` and one `8.5rem` margin; no new colour; same `.card`, `.primary`, `.chip` as T144 to T149 |
| **UI: Responsiveness at target viewports** | ☒ pass / ☐ fail / ☐ N/A | `drive.mjs`: `side` (scrollWidth - clientWidth) 0 in every shot at 375 and 1280; `small` (buttons under 44 px high) empty in every shot |

---

## Demonstration

**BEFORE** (the new tests before any implementation):

```
2026-12-04T10:27:21Z cargo test -p easy-personal-core --lib brain
the new tests did not compile: no `takes_aim`, `Aim`, `NoAim`, `window_state`, `chat_program`
cargo test -p easy-personal-rs --bin easy-personal-rs brain   (with stubs for the core)
test result: FAILED. 35 passed; 12 failed; 0 ignored; 0 measured; 498 filtered out
2026-12-04T10:36Z npm test -- src/BrainView.test.jsx
src/BrainView.test.jsx (151 tests | 44 failed)
```

**AFTER** (reviewer, 2026-12-04, tree of `5cb848af`; outputs in `/tmp/claude-1000/s/985230733735/scratchpad/qa/`):

```
cargo fmt --check                                   -> exit 0
cargo clippy --workspace --all-targets -D warnings  -> exit 0
cargo test --workspace --no-fail-fast               -> exit 101: 1580 passed; 1 failed (edge_store_python_values); 30 ignored
  core lib: 152 passed; app bin: 545 passed, 0 failed (52.65s)
cargo build                                         -> exit 0
leak_rust.py                                        -> leak check: 0 hits over 42 canaries, 1557 surfaces, 3308402 bytes
npm test                                            -> Test Files 57 passed; Tests 2155 passed (2155)
npm run build                                       -> built, exit 0 (chunk size warning only)
drive.mjs 375 + 1280                                -> 40 runs of fast clicks: nothing ran; no DRIVER ERROR; argv of the fake: chat --detach, chat --stop, stop easy-kit --ticket T201 --started 1764800000, resume easy-kit --ticket T202 (x2), off  (twice, once per width)
```

**DELTA**: BEFORE had 12 failing Rust tests (with stubs) and 44 failing page tests; AFTER none of the T150 tests fail: core 152 passed, app 545 passed, page 2155 passed. The one red test of the workspace, `edge_store_python_values`, is not a T150 test and its diff is about sessions of a repo under a hidden folder. 9 mutants: 8 killed, 1 survived (equivalent in practice, finding F2).

**WITNESS**: server started with `HOME` = a temp folder that holds its own `.easy-brain/` and a fake `easy-brain` (`$HOME/.cargo/bin/easy-brain`, a Python script), `PATH=/usr/bin:/bin`; `/usr/bin/easy-brain` and `/bin/easy-brain` do not exist; `/proc/<pid>/environ` was checked by the driver before the first call ("server environment: HOME is the made-up folder, PATH=/usr/bin:/bin"). The real `easy-brain`, `~/.easy-brain` and the tmux session `easy-brain` were not touched (I only read `/proc/<pid>` owner and `comm` of one `claude` process, to check the uid rule).


---

## Independent review

Reviewer: fresh context, from the repo only, commit `5cb848af`, diff `main...5cb848af`. Followed `.claude/skills/code-review/SKILL.md` in this one context (no agents started): always-on correctness, testing, maintainability, standards; conditional security (argument injection, guard, secrets, DDR-0012), adversarial (more than 50 lines), api, ux-evaluate (page files), over-engineering (new `Control`, `Ask`, `Errors`, `Aim`/`NoAim`); performance and migration skipped (one `/proc` scan per 30 s read, run in `spawn_blocking`; no schema).

Phase 0.5: entry point `POST /api/brain/chat` found in `rust/crates/app/src/api.rs` (`.route("/api/brain/chat", post(brain_routes::chat))`) and called by `runBrainChat` in `web/src/api.js`; `POST /api/brain/window` likewise. Reachable.

What I traced and found sound:
- **Read, run, read back** (`brain_routes.rs` `window`, `chat_to`): the mutex `one()` is held over the first read (`takes_aim`), the run and the read back, so two page calls cannot interleave; a second gets 409. `takes_aim` reads `checkpoint.json` and `config.json` once each, anew, and the page's `started` is compared with the fresh value; `--started` is sent only for `stop`; `resume` has no `--started` (easy-brain has none) so a replace between `takes_aim` and `resume` is possible but `resume` acts only on an entry in state `stopped`, which the guide accepts.
- **Read back** is by state, not by exit code; a run that was cut off with "stopped" in the file is "not known" (killed by mutant M3), as the guide asks.
- **/proc check** (`runs_in`, `is_live`, `is_program`) follows easy-brain's `running`/`runs` (`src/core/chat.rs:48-125`): cwd equals the canonical folder, state not `Z`/`X`, argv[0] or argv[1] file name or `comm` (15 bytes). It adds a uid check on `/proc/<pid>` (the owner of that folder is the user for a dumpable process; I confirmed it for one running `claude` here). Suspended counts as running, as the guide says. Differences are F3 and F4.
- **Non-blocking stderr** (`Errors`): `O_NONBLOCK` is set on the read end only (its own open file description), `read` errors count as no data, only 4096 bytes are kept, the rest is read and dropped; `hold` after the exit drains without blocking even when a grandchild (tmux) keeps the write end open. Only `resume` pipes stderr; the four others use `Stdio::null()`.
- **Time limit and group**: `process_group(0)`, `kill_group` (SIGKILL to `-pid`, then `kill` and `wait` of the child, so no zombie); limit is 3 x 10 s for the four commands. The chat that `chat --detach` makes is made by tmux, not in this group; the app sends no signal to anything but its own child. `a_slow_start_or_stop_has_three_times_the_limit_and_is_then_killed` covers both the limit and "no process left".
- **React**: the sent `{started, window, run}` come from `asked` at the click, never from a later refresh; `windowOver` closes a confirmation whose window is gone, replaced, or in another state, before it can be pressed; during `busy` the check is off so the call's own change does not close it, and React 19 batches `setBusy(false)` with `setAsked(null)`; `Ask` focuses its heading, Escape cancels unless busy, Cancel/Escape return the focus to the opener; the acting button of a start or stop ignores a click within 700 ms of the step opening or of the last click (`TOO_SOON_MS`), and killing that guard turns 3 page tests red (M8).
- **Double click**: two clicks in the same tick are stopped by the guard (not by `busy`, which needs a render); in a browser the two clicks are separate tasks and `busy` disables the button. Driver: 40 runs, nothing ran.
- **Standards**: tokens only, no `any`, `@if` not applicable (React), comments in the repo's style; clippy clean; rustfmt clean.
- **Over-engineering**: `Control` and `Ask` replace two copies of the same confirm (the T144 switch and the chat), and have three callers (Pause/Resume, chat, window uses `Ask` alone); `Errors` has one caller but is the only way to read 4 KiB without a second thread. No finding.

## Findings

Gate: P1 to P3 need confidence 75 or more. No P0, no P1, no P2 survived.

| # | Sev | Conf | File:line | Failure scenario | Action |
|---|-----|------|-----------|------------------|--------|
| F1 | P3 | 100 | `PRD.md:247` (FR-145), `docs/ddr/0012-brain-page-files-only.md:374` | FR-145 still says "Otherwise the page says 'No brain chat seen in Live' and shows `easy-brain chat` to copy"; the page now says "Chat: not running" with *Start chat* and no copy command (criterion 5). DDR consequence "The chat button works only when the chat's Claude account is one the app follows" is true of Open only. A later reader of the PRD gets the old behaviour. Neither file is in the guide's "Files to Change" | Supervisor: one line in FR-145 and in the DDR (the stale-reference sweep of the guide named README, PROJECT_SPEC, comments and tests only) |
| F2 | P3 | 75 | `brain_routes.rs:153` (`is_live`) and test `a_chat_runs_when_its_program_works_in_the_chat_folder` | Mutant M2 (`is_live` always true) survives: for a zombie `/proc/<pid>/cwd` is unreadable, so the cwd check already drops it; the test's "a zombie" assertion does not exercise `is_live`. Only state `X` (dead, gone in microseconds) would, so the code is harmless but the test says more than it proves | Optional: drop `is_live`'s `Z` mention from the test name or test `is_live` on a made-up `stat` text |
| F3 | P3 | 75 | `brain_routes.rs:162` (`is_program`) vs easy-brain `src/core/chat.rs:107-117` | easy-brain retries an empty `cmdline` up to 20 x 1 ms because a process in the middle of `exec` has no arguments yet; the app reads once. If the chat's program is a wrapper whose `comm` differs from the file name of `claude_path`, a read in that millisecond says "not running". Effect: a flicker of "Chat: not running" or, right after `chat --detach`, a false "No brain chat runs" error. easy-brain has waited until the chat is seen before it returns, so only the 30 s refresh can hit it | Optional: copy the short retry, or note it as accepted |
| F4 | P3 | 75 | `brain_routes.rs:140-144` (`runs_in`) | The app requires the owner of `/proc/<pid>` to be this uid; easy-brain's `running` has no such check. A chat that is not dumpable (a setuid or `prctl(PR_SET_DUMPABLE,0)` build) shows as "not running", and the page offers *Start chat* while one runs; `chat --detach` is then refused by easy-brain and the read back says "running", so the result is a success. The guide's wording ("a live process of this user") asks for the check | None needed; accepted by the guide. Noted for the owner's real-program check (a) |
| F5 | P3 | 75 | `web/src/BrainView.jsx:1009`, `:1089` (`said`) | The line "easy-kit/T201 is stopped." or the red "Could not start ..." stays above the table until the next click on a row button; it is not cleared by a later refresh, by the window changing state again, or by Cancel on another confirmation. After a failed Start that the owner retries elsewhere (terminal) the red line stays | Optional: clear `said` when `windows` changes or after some time |
| F6 | P3 | 75 | `web/src/BrainView.test.jsx`, `brain_routes.rs` tests | Two edge-case rows of the guide have no test of their own: "Two chats run" (every test starts one process; `any` makes it right by reading) and "an open question of a stopped window stays in the approval box" (no test; `NeedsYou` does not read `checkpoint.windows`, by reading). "No /proc" (macOS) is covered only through the bad-config path (`chat_runs` null, 503), not through a missing `/proc` | Optional: one test each; the Supervisor may record them as accepted |

Not findings, for the record: the response of a stop that fails after easy-brain wrote `stopped` (exit non-zero, window still alive) is shown as a success because the file is the truth (guide, row 7); easy-brain writes the entry before it kills the window, so this needs a failed `tmux kill-window` and has no repo evidence; see "Not checked".

## Security leads

Boundary: the page (and anything with the per-launch token and a matching Host/Origin) names a window or a run flag; the server runs `easy-brain` with fixed words.

| Lead | Verdict | Why |
|------|---------|-----|
| Argument injection through the window name, repo, ticket or `started` | rejected | The page sends a name and a `u64`; the program's arguments are the repo and ticket of the server's own read of `checkpoint.json`, and `takes_aim` requires: repo equal to a `config.json` `repos[].name`, not empty, not starting with `-`; ticket empty-or-`is_ticket` (letter or digit first, then letters, digits, `_`, `-`); `name == repo/ticket`; state matching. The argument vector is built as `["stop", repo, "--ticket", id, "--started", n]` and `Command::args`, no shell. Tests: `-r`, `r/-T1`, `r/T 1`, `r/T1 --x`, empty ticket refused and the fake never ran |
| A free argument or a program path from the body | rejected | `run_or_stop` refuses any key but `run`, `confirmed` (and `window`, `started`); `program`, `args`, `repo` give 400 (test). The program is found only by `which`/`$HOME/.cargo/bin`/`$HOME/.local/bin` (T144 code) |
| Guard and token | rejected | Both routes sit in the same router as T144 to T149; no token and foreign Origin give 403, GET 405 (route test and `leak_rust.py` GUARD_CALLS); `confirmed` must be the boolean `true` |
| Secrets in answers and logs | rejected | Every error text is a fixed string (`no_aim`, `NOT_DONE`, `NO_SLOT_WORDS`, `CHAT_UNKNOWN`, `NOT_KNOWN_WINDOW`); stderr is searched for "no free slot" and dropped; a window with a secret-looking name, repo or ticket is `Hidden` and refused. `chat_runs` is a bool or null: no pid, path or command line (test: "MARK" absent). `leak_rust.py`: 0 hits over 42 canaries, with a canary behind "no free slot" |
| DDR-0012: app writes a file of easy-brain / sends a signal / types into a terminal | rejected | The diff only reads (`/proc`, `checkpoint.json`, `config.json`) and runs the eight listed commands; the one signal is SIGKILL to the process group of its own child on a time out (T144's `kill_group`) |
| Hurdle, not wall: a process of the same uid can call the routes with a stolen token | rejected (accepted risk) | DDR-0012 amendment; same as T144 to T149 |
| Resource: tying up the server | needs_validation | `chat --detach` can hold a worker thread and the one-run mutex for 30 s; a second click gets 409 `BUSY`. Missing fact: whether easy-brain's lock wait (15 s) plus chat-seen wait (10 s) leaves enough of the 30 s under load. Safe check: the owner's real-program check (a); the Supervisor noted that 30 s was not measured |

## Criteria

Acceptance Criteria (guide order):

| # | Verdict | Evidence |
|---|---------|----------|
| 1 | pass | route tests `stop_and_start_run_with_the_window_of_the_file` (args `stop r --ticket T1 --started N`, `stop r --started N`, `resume r --ticket T1`, `resume r`), `start_chat_runs_chat_detach_...` (`chat --detach`, `chat --stop`); `Command::args`, no shell; mutant M6 (no `--started`) red; `leak_rust.py` check "the fake easy-brain ran six times, with these words only: ok"; drive argv |
| 2 | pass | `takes_aim` (`brain.rs`, fresh `window_now`); core test `a_window_that_is_not_the_one_the_owner_saw_is_refused`; route test "the fake never ran" |
| 3 | pass | page test "is stopped after a confirmation that names it, its state, its files and their time" (text pinned); screenshot `window-stop-view-375.png`, `window-stop-1280` |
| 4 | pass | page test "is stopped after one confirmation that says what ends and what goes on" pins the sentence; `chat-stop-375.png` |
| 5 | pass | page tests "stand apart, each beside its state" and "say a paused brain and no chat"; `Start chat` only when `chat_runs === false`; Open stays when `chat` is set; copy command gone (`CopyLine` import removed); labels Pause/Resume; see F1 for the PRD text |
| 6 | pass | `Replaced` in core; page test "a refresh that finds it replaced closes ... "; mutants M1 and M7 red |
| 7 | pass | `the_processes_decide_about_the_chat_and_not_the_exit_code`, `the_file_decides_about_a_window_and_not_the_exit_code`; mutant M3 red |
| 8 | pass | `Hidden`/`BadName` refusals in core and route tests; page test "has no Stop and no Start with a hidden name, with no start time, ..."; mutant M9 red; `windowAct` needs `typeof started === 'number'` |
| 9 | pass | `no_free_slot_and_a_paused_brain_are_said_in_words` (mutant M5 red), page test for 409 texts; screenshots `no-slot-*`, `paused-windows-*` |
| 10 | pass | `a_chat_runs_when_its_program_works_in_the_chat_folder`, `the_chat_program_is_the_one_of_the_config_and_its_path_is_not_sent`; reads only `/proc`; see F2 to F4 for how far it matches easy-brain |

Success Criteria: 1 pass (route tests, fake records args and writes the state); 2 pass (old `started`, `lost`/`ended`, `-r`, no `confirmed`, no token: refused, fake never ran); 3 pass (exit 0 with no change gives 502 "not stopped"; a sleeper is killed, test checks no process is left); 4 pass (helper process: `claude` in the folder true; in `x/home` false; zombie false; SIGSTOP true; none false); 5 pass (paused: `Paused` in core, "the brain is paused" in route and button disabled with reason in the page); 6 pass (canary behind "no free slot": 409 words, canary in no answer; `leak_rust.py` 0 hits); 7 pass (Stop, Cancel, Escape: sentences, no call, focus back on the button); 8 pass (refresh with replaced/gone/ended window closes the confirmation with a note and focus on the note).

Edge Case Checklist: chat ended between read and click: pass (test `the_processes_decide...`, "exit 1" and page test "a chat that ends under an open Stop confirmation never turns it into a Start"); two chats: by reading only (F6); macOS no /proc: `chat_runs` null gives "Chat: not known", no button and 503 (bad-config path tested; missing `/proc` by reading); window ended while confirmation open: pass; uncommitted null: pass ("unknown", test); old checkpoint: pass (`when(at)` in the text); window without ticket: pass (`stop r --started N`, no `--ticket`); open question of a stopped window: by reading (F6); switch labels: pass (Pause/Resume in confirm text and errors); pin-test pre-flight: the row in the guide is filled and the pinned tests were repointed; stale references: README.md, rust/README.md, PROJECT_SPEC.md, source comments updated; PRD.md FR-145 and DDR-0012 not (F1).

UI table: all 6 rows pass, see "ux-evaluate".

## ux-evaluate

`drive.mjs` (read before use: temp HOME, fake `easy-brain` in `$HOME/.cargo/bin`, `PATH=/usr/bin:/bin`, environ checked, a `claude`-named Python process stands for the chat and is killed at the end) at 375 and 1280; 34 images in `/tmp/claude-1000/s/985230733735/scratchpad/qa/ux/`, all opened. Measures from the driver: sideways scroll 0 everywhere; buttons under 44 px high: none; focus after each confirm lands on a visible element ("seen"), none under the top bar. The `wide: TH` hits at 375 are the visually hidden table header of T143 (no sideways scroll). The two `window-stop-375.png` style element shots show the sticky bar over the card top: that is Puppeteer's scrolling for an element shot, the page shot `window-stop-view-375.png` shows the full confirmation.

| Row | Verdict | What I saw |
|-----|---------|------------|
| tell the controls apart | pass | `view-375`: "Brain: ON" + Pause, "Chat: not running" + Start chat, no "stop everything"; `chat-runs-*`: "Chat: running" + Stop chat |
| stop the chat | pass | `chat-stop-375`: "Stop the brain chat?" with "The chat ends, with its loop and any helper job it runs. Ticket windows go on, and nobody answers them until the chat starts again." and Stop chat / Cancel |
| start the chat | pass | `chat-start-*`, `chat-stopped-*`: Start chat, no copy command |
| stop one session | pass | `window-stop-view-375`: "Stop easy-kit/T201?", "State: running. Uncommitted files: 3. As of 4 min ago (12/4/2026, 6:02:35 PM).", the lost-step sentence |
| go on with it | pass | `windows-1280`: "stopped by you" chip and Start in the row of T202 |
| a failure | pass | `no-slot-1280`: red "Could not start easy-kit/T202: there is no free slot for it now: wait until a session has ended, then start it again. The session was not started", the row still "stopped by you"; `paused-windows-*`: Start disabled with the reason |

Baseline: B-a pass (the confirm's primary button is the prominent one); B-b pass; B-c pass (long name wraps in its cell, no overflow, `window-long-*`); B-d pass (measured by the driver: none under 44 px high; widths 66 px or more); B-e pass (existing text size); B-f pass (empty/error/success/not-known states exist: `not-known-375` shows "Not supported" and the switch disabled with the reason); B-g pass (status line gets the focus); B-h pass (side 0, rows stack as label/value at 375, empty Action cell hidden); B-i pass (existing tokens). Not seen: the page during a slow call (the fake sleeps 0.4 s; "Stopping..." text is pinned in a page test only).

## Mutants

Each one line changed, one test command, the line put back with `git checkout -- <file>` (the files had no other edit; `git status` at the end shows only this file). Script and outputs: `/tmp/claude-1000/s/985230733735/scratchpad/qa/mutate.py`, `M1.txt` to `M9.txt`.

| # | Change | Result |
|---|--------|--------|
| M1 | `brain.rs` `takes_aim`: the `Replaced` check never fires | red: `a_window_that_is_not_the_one_the_owner_saw_is_refused` |
| M2 | `brain_routes.rs` `is_live`: always true | survived: 47 passed (F2) |
| M3 | `window`: drop the arm "cut off and file says stopped is not known" | red: `a_slow_start_or_stop_has_three_times_the_limit_and_is_then_killed` |
| M4 | `LONGER` 3 to 1 | red: same test |
| M5 | `Errors::hold` never finds "no free slot" | red: `no_free_slot_and_a_paused_brain_are_said_in_words` |
| M6 | `--started` not sent by `stop` | red: `stop_and_start_run_with_the_window_of_the_file` |
| M7 | page: a replaced window is not noticed | red: "a refresh that finds it replaced closes the open confirmation with a note" |
| M8 | page: too-soon guard off | red: 3 tests ("a run of fast clicks stops nothing" x2, "one call goes out for two fast clicks...") |
| M9 | page: hidden name gets a button | red: "has no Stop and no Start with a hidden name, ..." |

## Not checked

- The real `easy-brain`, the real chat, a real window, a real tmux: forbidden by the owner's rule. So not checked: the real exit codes and texts (`no free slot (...)`) against the fake's, that `chat --detach` survives the tray's end, and the 30 s limit under a real lock wait. These stay the owner's checks (a), (b), (c) of the Supervisor's section.
- `easy-brain`'s side of a failed `stop` (does it exit non-zero after writing `stopped` if `tmux kill-window` fails?). I read `docs/format.md` (it says the entry is written before the window is killed) but not the code of `stop`; if that case exists, the page would say "is stopped" for a live window. Not a finding without evidence.
- The edge store test on `main`: I judged `edge_store_python_values` from the path and the diff, I did not run it on `main` (outside this worktree).
- Pause/Resume with a real `easy-brain on/off`; macOS (no `/proc`); a page with more than the first 50 windows; screen reader output (the roles and names were read, not heard).
- `verify` row of the Evidence table: left to the hook, as asked. The line "Paused: auto-mode check failed" under the Auto decisions was added by a hook of the Supervisor's session, not by this review; it is left as found.
