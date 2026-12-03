# TASK_GUIDE — T150: Brain page 8 — Start and Stop buttons
**Date**: 2026-12-03
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/backend.md`, `agents/frontend.md`

> EP-5 of the Brain page plan (`~/.easy-brain/home/brain-page-plan.md`, section 6). This guide holds all that is needed from it.
> The plan says C1. It is C2 by the matrix in `agents/backend.md`: more than two files and a new check of running processes.
> Risk Medium: it ends running sessions.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `docs/ddr/0012-brain-page-files-only.md` (with its amendment), PRD FR-150, FR-144, FR-145 and FR-116, and in the sibling repo `easy-brain/docs/format.md` (`checkpoint.json`, the state `stopped`, `started`, the chat commands) and `easy-brain/src/core/chat.rs` (how it finds a chat). **Those win over this guide where they differ.** Read `memory/codebase-map.md` (C2). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

**Start condition**: the start and stop commands of easy-brain (its T035, PRD XR-5) are merged **and installed**. If not, stop and say so.

---

## Requirement (Pillar 1)

The owner, 2026-12-03: "support to stop/start from UI also", and "yes for all" to the plan (PRD question 51). Its decision B: three separate controls. *Pause* is the on/off switch, and sessions go on. *Stop chat* ends the chat, its loop and any helper job it runs; ticket windows go on. *Stop* is for one session. There is no "stop everything" button.

**Restated intent**:
> From the Brain page the owner stops and starts the brain chat, and stops one session and later goes on with it. Each Stop says first what is lost and what stays.

**Out of scope**:
- Starting a new ticket: use the request box
- A "stop everything" button
- Deleting files, branches or worktrees
- Any change of Live's own Stop (FR-124) or of T145's Open button

**Requirement Refs**: FR-150, FR-147, FR-145, FR-144, FR-116, NFR-008, US-047.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words and decision B (2026-12-03, PRD question 51)
- [x] Terms align with the glossary (*brain chat*, *brain window*, *stopped*)
- [x] Every criterion traces to the requirement
- [x] Refs exist in `PRD.md`

---

## Dependencies & Reachability

**Depends on**: T145 and T149 — the chat button in Live, and the runner and cards of the page

**Entry point**: `POST /api/brain/chat`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|----------------------|-----------|
| 1 | `POST /api/brain/chat {run, confirmed: true}` runs exactly `easy-brain chat --detach` or `easy-brain chat --stop`. `POST /api/brain/window {window, started, run, confirmed: true}` runs exactly `easy-brain stop <repo> [--ticket <ID>] --started <time>` or `easy-brain resume <repo> [--ticket <ID>]`. No shell, no other argument | FR-150, FR-116 |
| 2 | The server takes repo, ticket and start time from its own fresh read of `checkpoint.json`. A window that is not there is refused, and the program never ran | FR-150 |
| 3 | The Stop confirmation names the window, its state and its uncommitted files "as of" the checkpoint time. It says that the current step is lost, the files stay, and the brain will not reopen it until Start | FR-150 |
| 4 | The Stop chat confirmation says that the loop and any helper job end, ticket windows go on, and nobody answers them until the chat starts again | FR-150 |
| 5 | *Start chat* shows only when no chat runs. It replaces the copy command of T145's "no chat" state; T145's Open button stays. T144's switch gets the label *Pause* / *Resume* | FR-150, FR-145 |
| 6 | A window that was replaced since the page was read is not stopped | FR-150 |
| 7 | Success is read back, never taken from the exit code: a window from `checkpoint.json`, the chat from the running processes | FR-150 |
| 8 | A window with a hidden name (T147), or with no `started`, has no Stop and no Start button, and the server refuses it | FR-150, FR-147 |
| 9 | No free slot, or a paused brain, is said in words | FR-150 |
| 10 | `GET /api/brain` says whether a brain chat runs, by easy-brain's own rule: a live process of this user with the chat program's name whose folder is `~/.easy-brain/home`. The check only reads `/proc`. No pid, path or command line is in the answer | FR-150, NFR-002 |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|-------|--------|------------------|
| 1 | a fake `easy-brain` that records its arguments and writes `stopped`, or `running`, to the checkpoint | the exact arguments for `r/T1` and for `r`; success | route test |
| 2 | a window not in the file; an old `started`; a window in state `lost` or `ended`; a repo name that starts with `-`; no `confirmed`; no token | refused with a reason; the fake never ran | route test |
| 3 | a fake that exits 0 and changes nothing; one that sleeps past a short limit | error; error, no process left | route test |
| 4 | a process named `claude` with its folder at `<temp home>/.easy-brain/home`; one in `/x/home`; a zombie; a suspended one; none | running; not; not; running; not | test with a helper process |
| 5 | `config.json` says `off`, then Start of a window | "the brain is paused" in words, the program never ran | route and page test |
| 6 | a fake that prints `no free slot (…)` with a canary behind it and fails | "no free slot" in words; the canary is in no answer and no log | route test and `leak_rust.py` |
| 7 | a click on Stop; Cancel; Escape | the sentences of criterion 3; no call; no call, the focus is back on the button | page test |
| 8 | a refresh while a Stop confirmation is open and the window was replaced | the confirmation closes with a note | page test |

### Verification Command

```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py) && (cd web && npm test && npm run build)
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T150.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T150.md`.

---

## UI / Design Acceptance Criteria

Existing tokens and work-view styles only; no new colour. Checked with `ux-evaluate` screenshots at 375px and 1280px, read one by one: no sideways scroll, every control reached by keyboard, targets at least 44px high.

| User story | User goal | Flow / state | Pass condition (observable) |
|------------|-----------|--------------|-----------------------------|
| US-047 | tell the controls apart | brain on, chat running | *Pause* beside "Brain: ON", *Stop chat* beside "Chat: running"; no "stop everything" |
| US-047 | stop the chat | click *Stop chat* | one confirmation with the sentences of criterion 4 and Cancel |
| US-047 | start the chat | no chat runs | "Chat: not running" and *Start chat*; no copy command |
| US-047 | stop one session | click Stop in its row | the confirmation names that window, its state, its files and their time |
| US-047 | go on with it | state `stopped` | "stopped by you" and Start in that row |
| US-047 | a failure | no free slot; paused; timed out | the reason in words; the row shows the real state |

## Approach

**Pattern reference**: the runner, `Switch` and the confirm cards of T144, T148 and T149; `session_procs.rs` (`/proc` read with a uid, start time and program name check); `running` and `runs` in `easy-brain/src/core/chat.rs`.

**Vital slice**: two routes, one process check, one confirm per control.
**Cut list**:
- A Stop for a window in state `lost` or `ended`: easy-brain's `recover --forget` and `close` are there
- A progress view of the starting chat: T145's Open button shows it in Live
- Ending the chat by the app itself with a signal: only easy-brain ends it

Facts checked on 2026-12-03 (this repo at `875a4fb`; easy-brain's guide T035 at `7c3862d`, not built):
- **No file of easy-brain says whether a chat runs.** The owner chose on 2026-12-03 that the app checks the processes itself (PRD question 51). The program's name is the file name of `claude_path` in `config.json`, else `claude`. The path itself is never sent.
- T145's field (a live session of that folder in Live) is another thing: it is missing when the chat's Claude account is not followed. Use it only for the Open button.
- `checkpoint.json` `windows[]` gets the optional `started` (Unix seconds or null), and `state` gets `stopped`. `stop` writes the entry at once, and `resume` sets `running` after the new window is open, so the file can be read back right after the run.
- `resume` has no `--started`. The server compares the page's `started` and the state `stopped` with its fresh read before it runs.
- `resume` needs a free slot and a brain that is on. The app cannot compute the slots, and T144's output is dropped. So for `resume` alone the runner may look in the first 4 KiB of the output for the fixed words `no free slot` and answers with a fixed text of its own. The output itself goes nowhere.
- A paused brain is read from `config.json` before the run. `stop`, `chat --stop` and `chat --detach` work while it is off; check this again in `docs/format.md`.
- `chat --stop` can need more than 5 s for one chat (`chat::end`: 3 s, then 2 s), and `chat --detach` waits some seconds for a trust dialog. Give these four commands a limit of 30 s; measure with easy-brain's own tests, and keep 10 s for the others.
- The limit kills the program's process group. The chat that `chat --detach` started must live on: easy-brain's T035 covers that. Test here only that the app adds nothing that ends it.

**Safety rules that bind this ticket** (DDR-0012): the page names no program and no free argument; it names a window, and the server finds it in its own read. Arguments are checked before the run: the repo is a registered name that does not start with `-`, and the ticket has letters, digits, `_` and `-` only, with a letter or digit first. The app sends no signal and writes no file of easy-brain.

## Edge Case Checklist

- [ ] The chat ends between the read and the click: *Stop chat* on no chat is a success, as easy-brain says
- [ ] Two chats run: "running"; *Stop chat* ends both, and the confirmation does not say "one"
- [ ] The app cannot read `/proc` (macOS): the chat state is unknown, no Start or Stop chat button, and a sentence says why
- [ ] The window ended by itself while the confirmation was open
- [ ] Uncommitted files unknown (null): "unknown", never 0
- [ ] The checkpoint is old (the loop has stopped): the time stands in the confirmation
- [ ] A window without a ticket (`<repo>`): no `--ticket`
- [ ] An open question of a stopped window stays in the approval box
- [ ] The switch's new labels: its confirm text and errors say Pause and Resume too
- [ ] Pin-test pre-flight: the row below is filled before work starts
- [ ] Stale references: "never starts a brain chat" and "Turn the brain on/off" in `README.md`, `rust/README.md`, `PROJECT_SPEC.md`, comments and tests

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/core/src/brain.rs` | `started`, the state `stopped`, one window by name |
| `rust/crates/app/src/brain_routes.rs`, `api.rs`, `api_tests.rs` | the two routes, the process check, tests |
| `web/src/BrainView.jsx`, `brain.css`, `api.js`, `BrainView.test.jsx` | the controls and confirmations |
| `rust/parity/leak_rust.py` | the new routes in the guard and write-call lists |
| `README.md`, `rust/README.md` | the routes and the controls |
| Pre-existing pin tests | `BrainView.test.jsx` "the on/off switch (T144, FR-144)": repoint the labels only. The tests of T145's "No brain chat seen in Live" with the copy command: narrow to the new state. `brain.rs` and `api_tests.rs` tests that pin a window's fields: add `started`. `brain_routes.rs` `the_limit_is_ten_seconds`: stays for the switch, the request and the answer |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `~/.easy-brain/`, the `easy-brain` repo, the live tmux session `easy-brain` | Owned by easy-brain; tests use a temp home |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Kit-managed; standing owner rule |
| `schema_v11.sql`, the MCP tool list | Nothing is stored; no new tool |
| `session_procs.rs` `stop` | Live's Stop; this ticket sends no signal |

## Test Plan

Core, route and page tests first, red before the code, with a fake `easy-brain` in a temp home and a harmless helper process that stands for the chat. Then the app from this branch on a server with a temp `HOME`, a fake `easy-brain` in it and `PATH=/usr/bin:/bin`, at both widths. `EASY_PERSONAL_HOME` alone still finds the real program. **Never run the real `easy-brain`, and never stop the live chat or a live window**: ask the owner before any such check, or leave it as the owner's pending check in the review file. That includes: start the chat from the installed tray app, quit the tray, and the chat still runs.

## Completion Checklist

- [ ] Implementation done, test first
- [ ] `code-review` and `security-review` run (Medium risk)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T150.md` (Hard-Stop Gate 5)
- [ ] The three UI Evidence rows are filled (Hard-Stop Gate 6)
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
