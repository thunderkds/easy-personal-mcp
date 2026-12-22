# TASK_REVIEW — T198: Chat text goes into the herdr pane, so commands and skills run

> Sibling of `tasks/TASK_GUIDE_T198.md`. Reviewer: fresh context, commit `1553d63ecb82822ea475b01354ed90c2c23fb4c4`, diff `main...1553d63e`, worktree `wt-T198`.

## Verdict: PASS (review 3, commit `42ca0f7a`; review 2 passed `2ac91855`, the auto verify run then failed it on a moved pane; review 1 failed `1553d63e`)

Review 3 closes the moved-pane failure and found nothing new: see [Review 3](#review-3).

No P0, P1 or P2 is open. Four P3 notes are in [Review 2](#review-2). The text below up to "Review 2" is the record of review 1.

### Review 1 verdict (superseded): FAIL, one P1 and four P2

The route works against a fake herdr: the text goes to the right pane, bad bodies are refused and the text is found in no file, log or stream of the app. Four things stop a pass:

1. The new Rust tests are flaky. The verification command failed on my first run (P1-1).
2. A draft whose first line is empty is typed over, so AC 4 does not hold in full (P2-1).
3. A refused send drops the waiting reply of a session outside herdr (P2-2).
4. The route's own refusals (AC 5) have no test (P2-3).

Web: 73 files, 2587 tests passed; build, `cargo fmt` and `clippy` are green. I ran 29 mutations (18 Rust, 11 web): 20 were caught and 9 survived. All were restored; `git status --short` showed only `?? .cargo/` before this file.

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | fail | `rust/crates/app/src/herdr_send.rs` (9 tests: AC1, 3, 4, 6), `rust/crates/app/src/answer_bridge.rs` `a_session_in_herdr_is_not_held_and_a_hold_from_before_is_released` (AC7), `web/src/HerdrBox.test.jsx` (7 tests: AC2, 4, 8). AC5 has no test (P2-3). |
| Verification command run | fail | `cargo test ... -p easy-personal-core -p easy-personal-rs --no-fail-fast`: 1750 passed, **1 failed**, 30 ignored (`herdr_send::tests::a_text_goes_to_the_pane_of_the_process_as_typed`, `herdr_send.rs:496`). `npx vitest run --maxWorkers=6`: `Test Files 73 passed (73)`, `Tests 2587 passed (2587)`. `npm run build`: rc 0. |
| Negative cases hold | fail | Rig results under AC 4, 5 and 7; P2-1 and P2-2 are negative cases that do not hold. |
| verify | ☑ fail | auto-run by hook, session a4ce028e-6028-4973-af6f-12094c87b580, commit 2ac918555c0ba70908672f7417866fcc3c50e316, log .claude/verify-runs/T198-2ac918555c0b.log — fail |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | pass | Read the whole diff (16 files). Traced `read_all`, `checked`/`stop`, `wanted`/`add_hold`/`release_session`, `procs_due`/`set_procs`, `key_body`, `LivePass`, `term_session::session_id` (second caller of `read_all`), `Composer`, `ReplyBox`, `api.js`. Skipped: tray, alerts, usage, store. |
| Full smoke suite still green (no regression) | fail | See P1-1. No other failure. `cargo fmt --all -- --check` rc 0; `cargo clippy ... --all-targets` rc 0, 0 warnings. |
| **Companion score (easy-verifier)** | N/A | not run |
| **UI: Visual regression (diff or verdict pasted)** | not run | No screenshot taken. The new box reuses `BoxField`; the diff adds no CSS. |
| **UI: Design-system compliance (tokens/colors/typography verified)** | pass (by reading) | Only existing classes (`message-box`, `muted box-line`, `field-error`). |
| **UI: Responsiveness at target viewports** | not run | |
| NFR-002 (the text is stored and logged nowhere) | pass | Rig: canary texts sent with a 200 and with a lost answer. `canary in files: [] \| in serve.err: False \| in stream: False`. The text goes in the socket's JSON line, never in an argument list. |

## Acceptance criteria

| # | Criterion | Status | Evidence |
|---|-----------|--------|----------|
| 1 | Text arrives in the pane's prompt with Enter; commands run | pass at the socket, **not verified live** | Rig: `-> 200`, `params {'target': 'w1:p1', 'text': '/wake CANARY_T198_TEXT\nline\ttab'}`. That a real built-in and project command run needs a real herdr and Claude, which I was not allowed to start. The guide points here for that live check, and the repo holds no record of it (P3-6). |
| 2 | Works idle and working, bridge off | pass | Rig sent with no hooks installed. `HerdrBox.test.jsx` covers idle and busy lines; W1 caught. |
| 3 | Pane holds the session's pid; none means nothing sent | pass | Unit tests; R1 and R6 caught. Rig: a session with no herdr env -> 409, `typed=0`. |
| 4 | Nothing typed while Claude asks, a menu is open or a draft is unsent | **fail** | Menu -> 409 `typed=0`; one-line draft -> 409 `typed=0`; `agent_blocked` -> 409. R2, R3, R4 caught. A draft with an empty first line is typed over (P2-1). |
| 5 | 400 / 404 / 409 cases | pass, untested | Rig: no `confirmed`, `"true"`, `false`, empty, blank, 8,001 chars, ESC, CR, NUL, ^C, DEL, C1, extra key, non-string -> 400; 8,000 ASCII and 8,000 `é` -> 200; 201-char id -> 400; unknown id -> 404; outside herdr -> 409; `sdk` -> 409; no token, foreign Origin, wrong Host -> 403; GET -> 405. |
| 6 | Text in no argument list, log or file; no retry | pass | NFR-002 row; R12 caught; `a_refusal_and_a_lost_answer...` counts 3 calls for 3 sends. |
| 7 | herdr session not held; outside as before | **partly** | Rig with hooks: `outside held: True pending_reply: True \| herdr held: False`. Then a refused send to the outside session: `still held: False` (P2-2). R17 caught. |
| 8 | Outside herdr a `/` text gets a line | pass | `HerdrBox.test.jsx` (queue box); W8, W9 caught. The reply box line is untested (W10). |
| 9 | Existing Rust and web tests pass | **fail** | P1-1. |

## Edge Case Checklist

| Case | Result | Evidence |
|------|--------|----------|
| A moved pane | pass | `a_moved_pane_is_found_by_the_process`; R6 caught |
| Claude suspended, another program in front | pass | only `foreground_processes` count; `a_pane_with_another_process_in_front_gets_nothing`; R1 caught |
| A dead or foreign socket path | pass, partly by reading | a file and a missing path are tested; a relative path is refused (R13 caught). A foreign owner or peer cannot be made here (R14, R15 survive). |
| A process file whose pid was reused | pass | `a_process_that_is_not_the_session_gets_nothing`; R5 caught |
| A hold taken before the process file was read is released before the text is typed | pass, route part untested | `release_session` is unit-tested; removing the call from the route is not noticed (R10). See P2-2. |
| Two quick sends | pass for one box | web guard (W6 caught). The server does not serialize: two parallel requests gave `pane.read, pane.read, agent.prompt, agent.prompt` (P3-4). |

## Mutations (all restored with `git checkout -- <file>`)

Rust runs: `--bin easy-personal-rs -- herdr_send:: a_session_in_herdr session_procs::`, with the P1-1 wait patched into the test helper so the flake could not count as "caught".

| # | Change | Result |
|---|--------|--------|
| R1 | any foreground process matches | caught |
| R2 | a draft counts as open | caught |
| R3 | a hidden prompt is typed into | caught |
| R4 | dim hint counts as a draft | caught |
| R5 | no `checked()` in `send` | caught |
| R6 | no moved-pane search | caught |
| **R7** | route: no control-character check | **survived** (19 passed) |
| **R8** | route: no empty or length check | **survived** |
| **R9** | route: app session not refused | **survived** |
| **R10** | route: hold not released | **survived** |
| **R11** | route: unknown field allowed | **survived** |
| R12 | lost answer reported as refused | caught |
| R13 | a relative socket path is taken | caught |
| R14 | socket type and owner not checked | survived (expected, see edge cases) |
| R15 | peer uid not checked | survived (same) |
| **R16** | an `sdk` process counts as in herdr | **survived** |
| R17 | a herdr session is held | caught |
| R18 | snapshot says no herdr | caught |
| W1-W6 | herdr flag dropped; queued text hidden; session still attended; no "asks" line; typed text cleared; no second-send guard | caught |
| **W7** | a lost answer shows the raw error, not the "not known" line | **survived** |
| W8, W9 | no `/` line; queue box without it | caught |
| **W10** | reply box without the `/` line | **survived** |
| **W11** | a text over 8,000 characters is posted | **survived** |

## Findings

### P0

None.

### P1

- **P1-1. The new tests are flaky.** `rust/crates/app/src/herdr_send.rs:402-423` (`Fake::claude`). `herdr_send::` alone failed **17 of 200** runs, at `:480` and `:496`; the whole unit binary failed 2 of 6. Cause: `spawn()` can return before `/proc/<pid>/environ` of the new program is filled, so `place_of` reads nothing and the answer is "not in front in a herdr pane". With a wait added to the helper: **0 of 300**. Fix: in `claude()`, loop until `/proc/<pid>/environ` parses with `place` before returning the child. This is a test defect only; a real session is long-lived.

### P2

- **P2-1. A multi-line draft with an empty first line counts as an empty prompt.** `herdr_send.rs:164-176` (`prompt`) looks only at the `❯` line. Rig screen `rule / ❯ / "  second line of a draft" / rule` -> `200, typed=1`; two empty lines first, the same. The new text joins the owner's draft and Enter submits both. It happens when the draft starts with Shift+Enter or a pasted blank line. Fix: also call it a draft when any line between the `❯` line and the closing rule holds non-dim text, and add that screen to `only_an_empty_prompt_in_view_is_open`.
- **P2-2. A refused send still releases the session's hold.** `herdr_send.rs:298` calls `release_session` before the pane is confirmed. Rig: a marked session outside herdr was held; `POST .../send` answered 409 "nothing was sent", and the hold and `pending_reply` were gone. The terminal gets its prompt back and the owner's reply box disappears. The page shows that box only for `proc.herdr`, so it needs a stale flag (a pane closed or Claude suspended in the last 2 s) or a direct API call. Fix: release after `find` succeeded (inside `send`), and test it.
- **P2-3. The route has no test.** AC 5 and the route half of AC 4, 6 and 7 rest on `send_route`, and nothing calls it: R7-R11 survive, and R16 (`session_procs.rs:66`) too. The control-character check is the guard DDR-0015 point 6 names. `leak_rust.py` adds guard calls but checks token, Host and method, not these refusals, and it was not run. Fix: one integration test in `rust/crates/app/tests/answer_bridge.rs` with a fake socket.
- **P2-4. The integration tests reach the herdr of whoever runs them.** `rust/crates/app/tests/answer_bridge.rs:54-61` passes `HERDR_PANE_ID` and `HERDR_SOCKET_PATH` to the app and the dummy `claude` processes; the `cfg!(test)` guard at `herdr_send.rs:135` does not cover the real binary. With those two set to my fake socket: 4 `pane.process_info` calls arrived and `stop_of_a_terminal_session_signals_only_a_checked_claude_process_and_leaks_nowhere` failed (`:1751`, 18 passed 1 failed). The calls only read, but a run by hand in a herdr pane asks the owner's herdr and can fail. Fix: `.env_remove` both (and on `Dummy`), or set `EASY_PERSONAL_HERDR=off`.

### P3

- **P3-1.** Web survivors W7, W10, W11: the lost-answer line, the reply box's `/` line and the 8,000 limit of `PaneBox` have no test.
- **P3-2.** A process with a herdr environment that no pane holds (tmux inside herdr, a suspended Claude) asks `agent.list` and up to 64 panes on every 2 s scan: with 70 fake agent panes, 330 `pane.process_info` calls in 10 s. `session_procs.rs:66`.
- **P3-3.** `live_feed.rs:550-556` starts a new scan every 2 s whether the last one ended. With a herdr that accepts and does not answer, each session now costs about 1 s, so scans can overlap and an older result can overwrite a newer one. Other routes still answered. `term_session.rs:340` also calls `read_all`, so it now asks herdr while it waits for its child's file.
- **P3-4.** The server does not serialize sends to one pane; two tabs can both pass the screen check before either types.
- **P3-5.** `prompt()` takes the last `rule + ❯` match and does not require that box to be the live one: a synthetic screen with a menu below a still visible empty box gave `200`. I do not know that Claude Code draws that. Also, a placeholder drawn with an inverse-video cursor on its first letter reads as a draft (refused, the safe side). Both need a look on a real screen.
- **P3-6.** The Completion Checklist ticks "Live check on an own herdr server", and the guide says its evidence is in this file, but the repo holds no output of it. The Supervisor should paste the commands and results.

### Security review (Risk High)

No new P0 to P2 security finding.

- The route has the same token, Host and Origin guard as the other write routes (403 in the rig), needs `confirmed: true`, and refuses control characters; the text is JSON-encoded, so it cannot add a second request line.
- The pane id and socket come from the environment of a process found by a process file in a confirmed account. Writing either needs the same user. The socket must be the owner's socket file with the owner as peer.
- Note: a text that starts with `!` is Claude Code's shell mode, so it runs a command with no permission prompt. A holder of the dashboard token can already start a terminal session (T133), so this is no new class of access, but it is worth a line in DDR-0015.
- The screen read by `pane.read` is looked at and dropped; no error text carries it or the sent text.

## Could not check

- Anything on a real herdr or a real Claude: whether `agent.prompt` pastes a line break or tab safely (DDR-0015 point 6), how a real menu, draft, hint or vim mode looks, and whether commands run.
- `leak_rust.py` (no `rust/parity/.venv` in this worktree).
- The screens at 375 and 1280 px.
- A socket or peer owned by another user.

## Commands run

All from the worktree, with every `HERDR_*` variable unset (the review shell itself runs in a herdr pane).

- `python3 scripts/agent_ws.py run -- cargo test --manifest-path rust/Cargo.toml -j 4 -p easy-personal-core -p easy-personal-rs --no-fail-fast`
- Flake: the test binary `easy_personal_rs-f79cd0ff3076700b herdr_send::`, 200 runs without and 300 with the wait.
- `cd web && npx vitest run --maxWorkers=6`, `npm run build`; `cargo fmt --all -- --check`; `cargo clippy ... --all-targets`.
- Scripts and logs in `/tmp/claude-1000/s/462449822096/scratchpad/review-T198`: `rig.py`, `run1.py`, `run2.py` (real binary, temp `HOME` and `EASY_PERSONAL_HOME`, `PATH=/usr/bin:/bin`, fake herdr socket, dummy `claude` shells), `mut.py`, `mut13.py`, `wmut.py`, `wait.py`, `fakeall.py`. Every process they started has ended.

## Fixes after review 1 (Supervisor, 2026-12-22)

| Finding | What was done |
|---|---|
| P1-1 | `Fake::claude` waits for the child's environment: 0 of 60 runs failed |
| P2-1 | `prompt` reads the whole box up to its closing line; unit test, and seen live (409, nothing typed) |
| P2-2 | the hold is handed back only when the prompt can take the text; tests |
| P2-3 | `a_text_for_a_herdr_pane_is_checked_and_typed_once_and_leaks_nowhere` over the real binary |
| P2-4 | the integration tests drop `HERDR_*` for the app and the dummies |
| P3-1 | three web tests |
| P3-3 | no second scan while one runs |
| P3-4 | one send at a time |
| P3-6 | live results are in the guide's Demonstration |
| P3-2, P3-5 | left: P3-2 costs local socket calls only for a session no pane holds; P3-5 was not seen on a real screen |
| `!` note | in DDR-0015 |

## Review 2

> Fresh context, commit `2ac918555c0ba70908672f7417866fcc3c50e316`, range `1553d63e..2ac91855`, worktree `wt-T198`.

**Verdict: PASS.** The P1 and all four P2 are closed. No new defect found in the range.

### Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| Verification command run | pass | `cargo test ... -p easy-personal-core -p easy-personal-rs --no-fail-fast` (through `agent_ws.py run`, `HERDR_*` unset): **1752 passed, 0 failed, 30 ignored**, rc 0. `npx vitest run --maxWorkers=6`: `Test Files 73 passed (73)`, `Tests 2590 passed (2590)`. `npm run build`: rc 0. |
| Lint | pass | `cargo fmt --all -- --check` rc 0; `cargo clippy ... --all-targets` rc 0, 0 warnings. |
| Full smoke suite still green (no regression) | pass | rows above |
| New test(s) cover Acceptance Criteria | pass | new: `rust/crates/app/tests/answer_bridge.rs` `a_text_for_a_herdr_pane_is_checked_and_typed_once_and_leaks_nowhere` (AC 5, 6), more asserts in `herdr_send.rs`, 3 tests in `web/src/HerdrBox.test.jsx` |
| Negative cases hold | pass | real-binary rig below |
| verify | ☐ | not run by this review (no real herdr or Claude allowed) |

### Review 1 findings

| Finding | State | How it was checked |
|---|---|---|
| P1-1 flaky tests | closed | unit binary `herdr_send::`, 300 runs: **0 failed** |
| P2-1 draft with an empty first line | closed | rig: empty first line, two empty lines, box never closed -> 409 `typed=0`; empty box with blank lines and the dim hint -> 200. Mutations "only the marker line is read" and "open before the box ends" caught |
| P2-2 refused send drops the hold | closed | rig, real binary and hooks: held session outside herdr, send -> 409, `hook held True pending_reply True`. See P3-A for the test |
| P2-3 route untested | closed | R7, R8, R9, R11, R16 are all caught by the new route test. R10 still survives (P3-A) |
| P2-4 tests reach the owner's herdr | closed | `answer_bridge` test binary with `HERDR_PANE_ID` and `HERDR_SOCKET_PATH` set to a fake socket: 20 passed, **0 calls** |
| P3-1 web survivors | closed | W7, W10, W11: 1 test fails for each |
| P3-3 overlapping scans | closed | rig, herdr accepts and never answers, 14 s: 25 calls, smallest gap 0.50 s (one scan at a time). See P3-B |
| P3-4 two parallel sends | closed | rig, 4 parallel sends: `pane.read, agent.prompt` four times in turn. See P3-B |
| P3-6 live results | partly | in the guide's Demonstration. See P3-C |
| P3-2, P3-5 | open, accepted by the Supervisor | unchanged |

Mutations: Rust 13, caught 9, survived 4 (below); web 3, all caught. Every one restored with `git checkout`; `git status --short` showed only `?? .cargo/` before this section.

### Findings (all P3, none blocks)

- **P3-A. No test sees the route's hand-back of a hold.** `rust/crates/app/src/herdr_send.rs:317`. Two mutations survive: `|| ()` in place of the release (R10), and a `release_session` before `send` (the P2-2 defect again). The unit tests only check that `send` calls `ready` at the right time. The code is correct today (rig above). The hand-back matters only in a narrow race, so the risk is low.
- **P3-B. Two fixes have no test.** Removing the one-send lock (`herdr_send.rs:250-251`) or the scan guard (`answer_bridge.rs:1066-1071`) fails nothing. Both were shown to work on the real binary.
- **P3-C. The live record does not show all of AC 1.** AC 1 asks that "a built-in and a project command run". The Demonstration table of `tasks/TASK_GUIDE_T198.md` shows a project command (`/eptest`) sent through the route; `/config` appears only as an open menu. It also does not say that the answer bridge was off (AC 2; at socket level review 1 sent with no hooks installed). Add one built-in command to the table, or have the owner try one in the final check.
- **P3-D. The new route test checks only stdout and stderr** for the planted text, not files, although its name says "leaks nowhere" (`rust/crates/app/tests/answer_bridge.rs`, end of the test). Review 1 searched the files and found nothing, and the range adds no write.

### Could not check

- A real herdr or Claude: the Supervisor's live table, a built-in command, how a real multi-line draft is drawn.
- `rust/parity/leak_rust.py` (no `rust/parity/.venv` in this worktree).
- Screens at 375 and 1280 px (no CSS changed).
- A socket or peer owned by another user.

### Commands and scripts

In `/tmp/claude-1000/s/462449822096/scratchpad/review2-T198`: `verify.sh`, `mut.py`, `run.py` (with a copy of review 1's `rig.py`: temp `HOME`, `PATH=/usr/bin:/bin`, fake herdr socket, dummy `claude` shells), `fakeherdr.py` and their logs. Every process they started has ended.

## After review 2 (Supervisor, 2026-12-22)

- P3-3: `/context`, a built-in command, sent through the route with the answer bridge off (`/api/hooks`: status `off`): 200, and the terminal showed `❯ /context` and its *Context usage* table.
- P3-1, P3-2, P3-4: left; missing tests of code the review saw working.
- Leak gate on `2ac91855`: 0 hits over 42 canaries, 1660 surfaces.

## Review 3

> Fresh context, commit `42ca0f7a`, range `4851cefe..42ca0f7a` (`herdr_send.rs`, `tests/answer_bridge.rs`), worktree `wt-T198`.

**Verdict: PASS.** The failure of the auto verify run (moved pane: 409, "herdr did not take the text") is closed. No new P0 to P3 finding. The `verify` row is not changed by this review: it still shows the fail on `2ac91855`.

### Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| Verification command (Rust half) | pass | `cargo test ... -p easy-personal-core -p easy-personal-rs --no-fail-fast` through `agent_ws.py run`, `HERDR_*` unset: **1753 passed, 0 failed, 30 ignored**, rc 0. `cargo fmt --all -- --check` rc 0; `cargo clippy ... --all-targets` rc 0. The web half was not run again: the range has no web file. |
| Real herdr 0.9.5, private server | pass | own socket, throwaway `HOME`, real `easy-personal-rs` binary, a stand-in `claude` (python drawing the prompt box and logging the bytes it reads). Table below. |
| The cause, seen again | pass | after `pane move`: `process_info w1:p1` -> `w2:p1`; `agent.prompt w1:p1` -> `agent_not_found` |
| Fakes match herdr | pass | the unit fake now does both of those; `herdr api schema --json`: `PaneProcessInfo.required = ["pane_id"]`. The fake in `answer_bridge.rs` echoes the asked id, which is right for a pane that did not move. |

| Sent through the route | Answer | Pane of the session | Pane of a second `claude` |
|---|---|---|---|
| not moved | 200 | `ONE\r` | nothing |
| moved to a new workspace (the old one closed) | 200 | `TWO\r` | nothing |
| then a second `claude` in a new pane, and more moves | 200 | `THREE\r`, `FOUR\r` | nothing |
| moved while the old workspace stays, then 3 splits there (herdr gave no old id again) | 200 | `TWO\r` | nothing |
| moved back into the first workspace (third id; both older ids resolve to it) | 200 | `THREE\r` | nothing |
| the process is gone | 409, gone | nothing | nothing |

`agent rename` refuses a pane id as an agent name (`invalid_agent_name`), so `target` cannot resolve to another agent by name.

**Wrong pane:** the id typed into and the foreground pid come from one `process_info` answer, and the pid has to be in that answer. A pane moved between that answer and `agent.prompt` makes the id old, which herdr refuses (nothing typed). The window between the check and the typing is the one that was there before this change.

### Mutations of the changed code (all restored; `git status --short` showed only `?? .cargo/` before this section)

| # | Change | Result |
|---|--------|--------|
| M1 | `holds` gives the asked id | caught (the new alias test) |
| M2 | any foreground process matches | caught |
| M3 | `find` keeps the environment's id on the first hit | caught (the new alias test) |
| M4 | a missing `pane_id` falls back to the asked id | survived: herdr's schema requires the field |
| M5 | no moved-pane search | caught |
| M6 | the search returns the listed id, not the answered one | survived: `agent.list` already gives present ids |
| M7 | the environment's id is not filtered from the search | survived: only saves one call |

### Could not check

- A real Claude Code (a stand-in drew the prompt). The auto verify run used a real one, on `2ac91855`.
- A pane moved after a herdr server restart or live handoff, and a herdr older than 0.9.5 (without `pane_id` in the answer every send would be refused, nothing typed).
- Web tests, the leak gate, the screens.
- The app's port: `serve` has no port option, so it took a free loopback port, not one of 18700-18709.

Scripts and logs: `/tmp/claude-1000/s/214293570392/scratchpad/review-T198` (`verify.sh`, `live.py`, `live2.py`, `live3.py`, `fakeui.py`, `mut.py`). Every process they started has ended.
