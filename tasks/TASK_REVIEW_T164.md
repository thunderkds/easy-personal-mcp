# TASK_REVIEW — T164: Add a note button: the page adds a note through the owner's own easy-note

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT`, a temp `EASY_PERSONAL_HOME`, and a fake `easy-note` **first** on `PATH` (`/usr/bin/easy-note`
> is the owner's real one and `/usr/bin` is on `PATH`). Never add a note to the owner's notes. Never run the installed
> `easy-brain`. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T164.md`. "Supervisor's checks" and "Supervisor's real run" are by the Supervisor (who wrote
> the change); the rest is filled by the reviewer (fresh context).

---

## Supervisor's checks

Code commit: `7b4174c02357d8561479b4c86ba7feab075248ae` (branch `T164`, from `main` at `89f3d2a3`).

- Test first, routes: `cargo test -p easy-personal-rs note_routes` with the module and the `Api` field but no route — 7 failed
  (404), 2 passed (the limit and the program search); with the route — 9 passed.
- Test first, page: `npx vitest run src/NoteButton.test.jsx` with an empty `NoteButton.jsx` — 10 failed; after — 10 passed.
  `App.test.jsx` "the top bar holds the Note button on every view (T164)" fails with the `<NoteButton />` line removed, passes with it.
- Verification Command, piece by piece on the code commit's tree:
  - `cargo fmt --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` exit 0.
  - `cargo test --workspace --no-fail-fast` exit 101: 1614 passed, **1 failed**, 30 ignored. The one failure is
    `workspaces_parity::edge_store_python_values`, the known hidden-folder worktree failure (memory: "edge_store test fails only
    in hidden-folder worktrees"); this diff touches no workspace code. Not run on `main` here.
  - `leak_rust.py` (with `parity/.venv` of the main checkout, `CLAUDE_CONFIG_DIR` unset because the script refuses a real one)
    exit 0: `leak check: 0 hits over 42 canaries, 1569 surfaces, 3302030 bytes`; the four T164 checks `ok`.
  - `npm test` 59 files, 2236 passed; `npm run build` exit 0.
- Program search and runner reuse `which`, `is_executable`, `kill_group` of `claude_cli.rs`; `brain_routes.rs` is unchanged.
- Working folder: easy-note's `context.rs` takes `std::env::current_dir()` as the note's folder when no root is given, so the
  route runs it with `current_dir(HOME)`. The environment is passed as it is (no `HOME` or notes dir set).
- Mistake found and fixed while writing the tests: the first fake script wrote to `$HOME`, and the route does not set `HOME`,
  so one test run wrote `args`, `stdin`, `cwd`, `pid`, `grandchild` into the real home folder (all with the one time stamp of
  that run; checked and deleted). The fakes now write only to their own temp folder by its full path.

## Supervisor's real run (2026-12-08)

The branch's app (`target/debug/easy-personal-rs serve --no-ingest --static-dir <built page>`) on a copy of
`parity/store-v11.sqlite`, `HOME` a temp folder, an empty agent folder, started twice: server A with
`PATH=<temp bin>:/usr/bin:/bin` (a fake `easy-note` that logs its arguments and exits with a set code, and a fake
`easy-brain`), server B with a `PATH` of one empty folder. Driven with playwright-core and Google Chrome at 375 and 1280.
Screenshots outside the repo (`/tmp/claude-1000/s/952623141320/scratchpad/ux/tmp.oc86JRXZDv/shots/`).

| Step (both widths) | Seen |
|---|---|
| Open | the box opens under the top bar, focus in the text area; no sideways scroll; box inside the screen |
| Type, Enter, Enter | one call `add|--|<text>|`; "Saved" beside the button; box gone; focus on Note |
| Fake exits 1 | text kept; "easy-note did not take it. The note was not saved; run easy-note add in a terminal to see why" |
| Escape | box gone, focus on Note, no call |
| Enter on the focused Note button | box opens |
| Server B (no easy-note) | "easy-note was not found on the PATH, in ~/.cargo/bin or in ~/.local/bin; install it first. The note was not saved" |
| Logs | the typed texts are in neither server's stdout or stderr (0 matches); the fake `easy-brain` never ran |
| Targets | no button of the Note button or box under 44 px (first run had Save/Cancel at 32 px and the box off screen at 375: fixed in the CSS before the commit) |

**Not done: the check with the real `/usr/bin/easy-note`** (that `--` is not saved into the note, and what it keeps of a line
break). `easy-note path` under a temp `HOME` printed a temp folder, but the next command, four `easy-note add -- <text>` into that
temp folder, was refused by the `pre_bash` hook: "Auto-mode gate — cannot push/merge: • cannot tell: the command may run git
push, merge or pull in a hidden form (... a wrapper chain such as `env` ...)". It ran no git; per the rules it was not run in
another form. Left for the owner after merge, against a temp notes folder only. Code read (easy-note-mcp `30e94a8`): `add` has
`trailing_var_arg` and `allow_hyphen_values`, so `--` ends the flags and the text is the one positional.

---

## Reviewer

Reviewer: fresh context, 2026-12-08, on branch `T164` at `0cf2c086` (the diff `main...7b4174c0`; `7b4174c0..0cf2c086` adds only this review file).
Role file: `agents/qa-expert.md` is missing in this repo; `agents/backend.md` and `agents/frontend.md` were read as told. The
`Skill` tool is not in my tool set, so `skills/code-review/SKILL.md` and `references/security-reviewer.md` were applied by hand.
Safety rule kept: no run of `/usr/bin/easy-note` or the installed `easy-brain`, no note added to the owner's notes, nothing
written to the real home folder (every run below used a temp `HOME`, a temp `EASY_PERSONAL_HOME`, an empty
`EASY_PERSONAL_AGENT_ROOT` and a fake `easy-note` first on `PATH`). No push, no merge, no board or memory edit, no `/verify`.
A `post_bash` hook note asked for a memory-update pass after a git command; I did not do it (memory edits are barred for me).

### Lane check (code-review Phase 0)

`python3 scripts/lane_check.py tasks/TASK_GUIDE_T164.md main...7b4174c0` ->
`lane: C2, 12 files, 943 lines, EXCEEDS (lines 943 > 500); unpredicted: rust/crates/app/src/main.rs, web/src/App.jsx, web/src/App.test.jsx, web/src/NoteButton.test.jsx, web/src/api.js, web/src/app.css`.
Warn-only. Of the 943 lines, about 510 are the Rust file (half of it tests), 175 the page test and 51 `leak_rust.py`; the unpredicted
files are the ones the guide's own Files table names in other words (`main.rs` help line, `App.jsx`, `api.js`, `app.css`) or tests.
I do not read it as an under-labelled task. Entry point (Phase 0.5): `<NoteButton />` is in `web/src/App.jsx` and routes to
`POST /api/note` in `api.rs`: reachable.

### Findings (code-review, gate applied)

**P0 — None.   P1 — None.**

| Sev | File | Finding | Conf. | Action |
|---|---|---|---|---|
| P2 | `PROJECT_SPEC.md` (Critical Constraints, "Writes allowed only to ..." and the Brain-page paragraph) | The app now starts the owner's `easy-note`, which writes the owner's notes folder. Every other outside-program write path (write sessions DDR-0006, diff view DDR-0010, Brain page DDR-0012) has a named line in Critical Constraints; this one has none, and the guide's stale-reference list did not name `PROJECT_SPEC.md`, `PRD.md` or `memory/decisions.md`. The code is safe; the written constraint is now behind it. | 75 | Supervisor: add one named line (and an FR or DDR if wanted) before or at merge; no code change. |
| P3 | `web/src/NoteButton.jsx:28-31, 43-46` | Two small page gaps. (a) `close()` does not clear `error`: after a failed save, Escape and Note again, the box reopens with the old error under the kept text. (b) Escape or Cancel while a save is in flight: the box closes, and if the call then fails nobody sees the error (the text is kept, the next open shows the error). No test covers either. | 75 | Optional: clear `error` on open; or keep Cancel disabled while `busy`. The guide's UI rows do not require it. |
| P3 | `rust/crates/app/src/note_routes.rs:112-118` | `try_wait` errors are dropped (`if let Ok(Some(..))`), so a wait error loops to the 10 s limit and ends as "not known". Safe and honest, only slow. Same style as the brain runner. | 75 | None needed. |

Not findings (checked): `which`, `is_executable`, `kill_group` are reused from `claude_cli.rs`, `object` from `agent_routes.rs`, `fail`
from `writes.rs`, `MAX_REQUEST_CHARS` from the core; `brain_routes.rs` is not in the diff. One new module with one caller each,
no new dependency, no flag nothing sets (over-engineering reviewer: none). `Note::new(None, None, ..)` is test-only in effect
but small. Stale-reference sweep: `README.md`, `rust/README.md`, `api.rs` module comment, the `serve` help text in `main.rs`
are updated in the diff; `grep` for the sibling brain routes found no other route list (`api_tests.rs` has none to update;
`leak_rust.py` has `API_CALLS`, `GUARD_CALLS`, `WRITE_CALLS` updated).
If `HOME` is unset the program runs in the app's own folder (a note could take it as its repo): an edge for a desktop session, no finding.

### Security review (`security-reviewer.md`: boundary, resource, result, then verdict)

Lower-trust actor: a web page in the owner's browser (or any local process) that can reach `127.0.0.1`. Boundary: the dashboard
guard. Resource: starting `easy-note` with chosen text on the owner's machine. Result sought: run another program, make a note
the owner did not write, hold the machine, or leak text.

| Lead | Verdict | Why (code and run) |
|---|---|---|
| Shell or argument injection through the text | rejected | `Command::new(program).args(["add","--",text])`, no shell, stdin `/dev/null` (`note_routes.rs:97-103`). My live run of the built app: for `$(id) \`id\` ; rm -rf x`, `-e`, `--help`, `-e open`, `-- already`, quotes and a line break, the fake got `add\0--\0<text>\0` byte for byte, stdin 0 bytes, cwd = HOME. |
| `--` is kept in the note by the real easy-note | rejected for the flag risk; the real binary was not run | easy-note-mcp `30e94a8` `Add.text` is `trailing_var_arg + allow_hyphen_values` (read). I built a 15-line copy of that one `Add` definition against `clap 4.6` (scratchpad, not the real program): `add -- -e` -> `text=["-e"]`, `add -- --help` -> `["--help"]`, `add -- "-- already"` -> `["-- already"]`, `add -e` -> `edit=true`. So `--` is consumed and a leading `-e` is text. The owner's own check of the real binary against a temp notes dir stays open (Supervisor's note). |
| CSRF or DNS rebinding makes the browser add notes | rejected | No token, wrong token, wrong `Host`, foreign `Origin`: 403 (live run and tests). `text/plain` (a form post): 415. The fake never ran in any refused case (calls unchanged). |
| Program planted via `PATH` | rejected (hardening note) | The search is the owner's `PATH` then `~/.cargo/bin`, `~/.local/bin`, as for `easy-brain` (T144); an attacker who controls these already runs code as the owner. |
| Hold the machine (many calls, huge text, hung program) | rejected | One run at a time (live run: second call during a run -> 409, first -> 200); 10 s limit then group kill (test, with a grandchild); 8,000 characters (8,001 -> 400; 8,000 four-byte characters -> 200 and exact); body over 1 MiB -> 413. |
| The text or the program's output leaks (log, answer, store, MCP) | rejected | Output goes to `/dev/null` and is never read; no `log`/`println` of the text in the diff; server stdout and stderr of my run (2 lines) hold none of the typed texts; `leak_rust.py` 0 hits over 42 canaries and the four T164 checks `ok`; no store write or MCP tool added. |
| A text that looks like a secret reaches the notes | note, not a finding | Sent as typed by design; easy-note masks on its side (`guard::mask`, read in the sibling repo). |
| NUL, empty, white space only | rejected | NUL, empty and blank texts are 400 before any program starts. |

No `confirmed` or `needs_validation` item. A second reader re-read the code path `add -> bad_text -> save -> Command` from the
claims above and found no way to reach a shell, a second argument or the app's own stdin.

### Acceptance Criteria

| # | Criterion | Verdict | Evidence |
|---|---|---|---|
| 1 | one argument after `add --`, no shell/stdin/`-e`; program found as T144 | PASS | `note_routes.rs:97-103`; test `the_text_is_one_argument_after_add_and_a_double_dash_whatever_it_holds` (10 texts) and `the_program_is_looked_for_on_path_then_in_cargo_bin_then_in_local_bin` pass; live run above (7 texts exact). Uses `claude_cli::{which, is_executable}` as `easy-brain` does. |
| 2 | own process group, stdin `/dev/null`, 10 s then group killed, one at a time (409), output nowhere | PASS | `process_group(0)`, `Stdio::null()` x3, `LIMIT = 10 s` (`the_limit_is_ten_seconds`); `a_slow_program_is_killed_at_the_limit_with_what_it_started` and `a_second_call_during_a_run_is_a_409_and_the_next_one_runs` pass; live 409 seen. |
| 3 | success only on exit 0; not found names `easy-note` and where; non-zero/kill/start failure says not saved or not known | PASS | tests `no_easy_note_anywhere_is_a_clear_error_and_nothing_runs` (503), `a_failed_run_is_not_saved_...` (502), `a_program_that_cannot_start_is_not_saved` (502), slow (504 "not known"); live: exit 1 -> 502 "The note was not saved"; server B screenshot run says "easy-note was not found on the PATH, in ~/.cargo/bin or in ~/.local/bin; install it first. The note was not saved". |
| 4 | refused cases never run the program | PASS | `a_refused_call_never_runs_the_program` (4 guard cases, 16 bodies, 415, 413, 405, then 8,000 x 4-byte = 200); live run: 12 refused cases (403 x4, 415, 400 x5, 413, 405) and the call count unchanged. |
| 5 | the page: button, box, Save/Cancel, Enter, Shift+Enter, Escape, double send = one call | PASS | `NoteButton.test.jsx` 10 tests pass; browser run at 375 and 1280 (below). |
| 6 | text in no log, store, MCP answer, alert, popup | PASS | `leak_rust.py` and server-log checks above; page keeps the text in component state only (`NoteButton.jsx`); no store or MCP change in the diff. |

### Success Criteria

| # | Given -> Expect | Verdict | How I checked |
|---|---|---|---|
| 1 | fake records argv and stdin: `add`, `--`, text byte for byte for spaces, line breaks, quotes, `$(id)`, `; rm -rf x`, leading `-e`, `--help`; stdin empty | PASS | route test, plus my live run (above) |
| 2 | no `easy-note` anywhere -> "not found", nothing ran | PASS | route test (503, text names `easy-note` and `~/.local/bin`) |
| 3 | exit 1 / sleeps past limit / exit 0 -> "not saved" / "not known" and group gone / `{"saved":true}` | PASS | route tests; live exit 1 and exit 0 |
| 4 | each refused case; 8,000 and 8,001 four-byte characters -> fake never ran; 8,000 works | PASS | route test; live: 8,001 -> 400, 8,000 -> 200 and exact argv |
| 5 | two calls at once with a slow fake -> one 409 | PASS | route test; live (slow fake: second 409, first 200) |
| 6 | page with a mocked `api.js` (here: a mocked `fetch`): open, type, Enter; error; Shift+Enter; Escape; Enter twice; IME composition | PASS | `NoteButton.test.jsx`, 10 tests, all pass; `App.test.jsx` "top bar holds the Note button on every view" passes. Caveat: the test mocks `fetch`, not `api.js`; it checks the call shape (url, method, token header, body keys), which is stronger for this purpose. |
| 7 | route and canary in guard/write lists; canary in no log or answer | PASS | `leak_rust.py` output below |

### Verification Command, run piece by piece (on `0cf2c086`, code tree of `7b4174c0`)

| Piece | Command | Result |
|---|---|---|
| fmt | `cd rust && cargo fmt --check` | exit 0 |
| clippy | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 (`Finished dev profile`) |
| tests | `cargo test --workspace --no-fail-fast` (run twice) | Second, clean run: 1614 passed, **1 failed**, 30 ignored; the one failure is `workspaces_parity::edge_store_python_values` (`crates/core/tests/workspaces_parity.rs:795`, a different repo list for a path under `.easy-brain/worktrees/...`), the known hidden-folder worktree failure from memory; `crates/core` is not in the diff (`git diff --stat main...7b4174c0 -- rust/crates/core` is empty). Not run on `main` by me. My first run also failed `live::ten_streams_get_the_events_while_one_client_never_reads` while two shell loops of mine ran beside it; alone it passes (`test result: ok. 9 passed`) and in the second full run it passed: a load flake, not this diff. The nine `note_routes::tests::*` pass in both runs. |
| leak | `(unset CLAUDE_CONFIG_DIR; /home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp/rust/parity/.venv/bin/python parity/leak_rust.py)` from `rust/` | exit 0; last line `leak check: 0 hits over 42 canaries, 1569 surfaces, 3303032 bytes`; `check T164 note not saved  ok (status 502)`, `check T164 note that works  ok (status 200)`, `check T164 the fake easy-note got add -- and the text as one argument  ok`, `check T164 a refused note call runs nothing  ok` |
| page tests | `cd web && npm test` | exit 0; `Test Files  59 passed (59)`, `Tests  2236 passed (2236)` |
| build | `npm run build` | exit 0 (`built in 321ms`; the chunk-size warning is old) |

So the guide's single chained command ends red only on the known, unrelated `edge_store_python_values` failure; it is not caused by T164.

### UI rows (browser run: the branch's app, temp store, temp HOME, fake `easy-note` first on `PATH`; Chrome via playwright-core at 375 and 1280; screenshots in `/tmp/claude-1000/s/952623141320/scratchpad/rv2/tmp.Ku5NVuq0Ev/shots/`; I looked at `default-375.png` and `error-375.png`)

| User goal | Flow | Pass condition | Seen (both widths) |
|---|---|---|---|
| add a note | Note, type, Enter, Enter | "Saved", box empty and closed | one call logged `add\|--\|<text>\|`; box gone; status "Saved"; focus back on Note |
| a failed save | fake exits 1 | typed text kept, error under it | text kept; "easy-note did not take it. The note was not saved; run easy-note add in a terminal to see why" |
| no easy-note | server B with a `PATH` of an empty folder | error names `easy-note` and where it looked | "easy-note was not found on the PATH, in ~/.cargo/bin or in ~/.local/bin; install it first. The note was not saved" |
| change of mind | Escape | box closes, nothing sent | box gone, 0 calls, focus on Note; Enter on the focused Note opens the box |
| layout | open, saved, error, escaped | no sideways scroll, targets >= 44 px, box inside the screen, focus in the text area on open | `side 0`, `small []`, `box inside true`, `focus TEXTAREA` on open at 375 and 1280 |
| logs | typed `SHOTTEXT ...` | none in server output | 0 matches in all four server files; the fake `easy-brain` never ran |

At 375 the status chips next to the button are cut at the right edge as they were before this change (they scroll); the Note button stays on the first row.

### Demonstration

- **BEFORE** (`main`, by code read and `grep -rn "api/note" rust web/src`): no `/api/note` route, no Note button, `web/src/api.js` has no `addNote`; the only outside-program writes are the `easy-brain` routes.
- **AFTER** (branch app, live run above): `POST /api/note {"text":"-e open","confirmed":true}` -> `200 {"saved":true}`; the fake `easy-note` got `add`, `--`, `-e open` as three arguments, empty stdin, working folder = the temp `HOME`. In the page the same text via Note + Enter gives "Saved" and one logged call.
- **DELTA**: one route (`note_routes.rs`, 509 lines with tests), one component (`NoteButton.jsx`, 120 lines), 4 `leak_rust.py` checks, docs in `README.md` and `rust/README.md`. No store, MCP tool, or other route changed (`brain_routes.rs` untouched).
- **WITNESS**: `cargo test` `note_routes::tests::*` 9/9, `NoteButton.test.jsx` 10/10, `leak_rust.py` `0 hits over 42 canaries`, the live run lines (`argv exact: True` x8, `calls after refusals unchanged: True`, `second during run -> (409, ...)`, `brain ran: False`, `typed text in server log: False`), the Chrome run (`375/1280 saved: calls 1, box gone true`).

### Not done or left open

- The real `/usr/bin/easy-note` was not run (rule and the Supervisor's refused command); what it keeps of a line break and that `--` is not saved stay for the owner after merge, against a temp notes folder only. My `clap` copy and the code read make a failure unlikely.
- `edge_store_python_values` was not run on `main`.

**Verdict: PASS** (no P0 or P1; one P2 to settle at merge: name the new write path in `PROJECT_SPEC.md`; two P3 optional).

---

## Auto decisions

Mode: auto
1. A new `note_routes.rs` with its own lock, reusing `which`, `is_executable` and `kill_group`; `brain_routes.rs` untouched — RULE: `tasks/TASK_GUIDE_T164.md:112` (Approach, option A picked)
2. easy-note runs with the working folder set to `HOME` and the app's environment as it is — RULE: `tasks/TASK_GUIDE_T164.md:123` (Approach, "Run it with the working folder set to `HOME`")
3. A text with a NUL is not refused up front: its start fails and the answer is the 502 "could not be started. The note was not saved" (the up-front 400 of `7b4174c0` removed) — DEBATED: B (Advocate 1: A, keep the 400, criterion 4's "the program never ran"; Advocate 2: B, drop it, criterion 3 already covers a start failure and `AGENTS.md:97` "Reject any feature or abstraction not explicitly requested") — settled by `AGENTS.md:97` and `tasks/TASK_GUIDE_T164.md:56` ⚠ decided for you — please review
4. The page tests stub `fetch` (the real `addNote` runs) instead of a mocked `api.js` as Success row 6 words it — DEBATED: A (Advocate 1: A, it checks path, token and body too; Advocate 2: A, the repo convention, no test mocks `api.js`) ⚠ decided for you — please review
5. Every run of the app and of `leak_rust.py` has a fake `easy-note` first on `PATH`; no note was ever added with `/usr/bin/easy-note` — RULE: `tasks/TASK_GUIDE_T164.md:160` (Test Plan: "put the fake first on `PATH`"; "Never add a note to the owner's real notes dir")
6. `leak_rust.py` run with `CLAUDE_CONFIG_DIR` unset for that command — FACT: rust/parity/leak_rust.py:18 "Refuses to run when an env var or the temp folder points at the owner's real home"
7. The 375 px box overflow and the 32 px Save/Cancel of the first screenshot run fixed before the code commit (box hangs under the top bar's right edge; Note stays on the first row at phone width) — RULE: `skills/ux-evaluate/SKILL.md:99` ("fix every baseline `fail`")
8. A save that fails after the box was closed opens it again with the text and the error; closing clears an old error (code-review P2, reviewer P3) — RULE: `tasks/TASK_GUIDE_T164.md:58` (criterion 5: "on error the typed text stays and the error shows")
9. A Critical Constraints line for the note route in `PROJECT_SPEC.md` (reviewer's P2) — RULE: `tasks/TASK_REVIEW_T164.md:89` (the reviewer's P2 finding)
10. No index line added to `memory/MEMORY.md`: it is at 55,594 characters, over its cap — RULE: `docs/claude-md/memory-write-protocol.md:6` ("≤50,000 characters")
Memory: memory/learnings.md — "2026-12-08 — a test fake that writes to `$HOME`; the leak check's planted `bin`; vitest 5 and a rejecting module mock (T164)"; memory/MEMORY.md — no index line (over its 50,000-character cap: /compact-memory, yours)
Checks: tests on the tree of `df0d876a`: `cargo fmt --check` 0, `cargo clippy --workspace --all-targets -- -D warnings` 0, `cargo test --workspace --no-fail-fast` 1614 passed, 2 failed (`edge_store_python_values`, the known hidden-folder failure; `ten_streams_get_the_events_while_one_client_never_reads`, a load flake: passes alone), 30 ignored; `leak_rust.py` "leak check: 0 hits over 42 canaries, 1569 surfaces, 3304066 bytes", four T164 checks ok; `npm test` 2238 passed; `npm run build` 0. Reviews: code-review (Supervisor) no P0/P1, one P2, two P3 (`reports/code-review_T164_20261208T155128.html`); security-review no findings (`reports/security-review_T164_20261208T155504.html`); independent reviewer on `7b4174c0` PASS; a new reviewer runs on `df0d876a`. Real run: the branch's app with a fake `easy-note` first on `PATH`, Chrome at 375 and 1280 — "Saved", the kept text with "The note was not saved", the not-found error, one call for Enter twice (auto-checked, not /verify)
Not done: merge (admin: after the auto verify pass); auto verify: pass on `2f035fa3` (log .claude/verify-runs/T164-2f035fa33b5d.log; the hook did not move the row: "Gate 5: no test run in memory/event-trace/T164.jsonl"); the real `/usr/bin/easy-note` check against a temp notes folder (`--` not saved, what a line break keeps): the `pre_bash` hook refused that command (yours); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours); `memory/MEMORY.md` over its cap (yours)

---
Paused: done not moved — Gate 5: no test run in memory/event-trace/T164.jsonl; report incomplete: auto verify slot

## Reviewer (round 2)

Reviewer: fresh context, 2026-12-08, on branch `T164`, `HEAD` `31ab634b`. The code tree is that of `df0d876a`: `df0d876a..31ab634b` changes only
`memory/learnings.md` and this file. Scope: the whole diff `main...df0d876a`, with attention to `7b4174c0..df0d876a` (six files:
`PROJECT_SPEC.md`, `rust/README.md`, `note_routes.rs`, `NoteButton.jsx`, `NoteButton.test.jsx`, and this file).
Role file: `agents/qa-expert.md` is missing; `agents/backend.md` and `agents/frontend.md` were read as told. The `Skill` tool is not in my
tool set, so `skills/code-review/SKILL.md` and `references/security-reviewer.md` were applied by hand (as in round 1).
Safety rule kept: `/usr/bin/easy-note` and the installed `easy-brain` were never run; no note was added to the owner's notes; every app
run used a temp `HOME`, a temp `EASY_PERSONAL_HOME`, an empty `EASY_PERSONAL_AGENT_ROOT` and a fake `easy-note` first on `PATH`
(`env -i` for the browser run). Nothing was written to the real home folder (after the runs `~/args ~/stdin ~/cwd ~/pid ~/grandchild`
still do not exist). No push, no merge, no board or memory edit, no `/verify`, no code or test change. One slip of mine: a
`cargo test` command of mine wrote its output to `/tmp/null` (a typing error for `/dev/null`); I copied it to the scratchpad and
deleted that stray file.

### What changed since round 1, and how each change was judged

| Change (`7b4174c0..df0d876a`) | Judgement |
|---|---|
| `note_routes.rs`: the up-front 400 for a NUL text is removed; a new test `a_text_with_a_nul_cannot_be_an_argument_and_is_not_saved`; the NUL body is dropped from the refused list | OK. Rust's `Command::spawn` returns `InvalidInput` for a NUL in an argument before any fork, so the program never runs; the test asserts 502 `NOT_RUN` and `!home.ran()`. Live run on the built app: `{"text":"a\u0000b"}` -> `502 {"error":"easy-note could not be started. The note was not saved"}`, the fake's call count unchanged, and the next call (`after nul`) -> 200 with the argv exact, so the lock is not stuck. Criterion 4's list (empty, over 8,000, no `confirmed`, unknown field, content type, size, guard) does not name NUL, and criterion 3 names "a start failure", so no criterion is narrowed. It is a taste call already flagged in Auto decision 3. |
| `NoteButton.jsx`: `close()` clears `error`; a failed save calls `setOpen(true)` | Fixes both round 1 P3 items. Page tests added and mutation-checked (below). Live in Chrome (below). |
| `rust/README.md`: the NUL sentence now says 502, not saved | Matches the code. `grep` of `README.md`, `api.rs`, `main.rs`, `leak_rust.py` finds no other NUL sentence for this route. |
| `PROJECT_SPEC.md:135`: a Critical Constraints line "Note button (owner, 2026-12-08, T164, Rust app only)" | Closes round 1's P2. It states: one argument after `--`, never a shell or standard input, nothing kept, text in no log/store/MCP/alert/popup, fake first on `PATH` in tests. Matches the code. |

### Findings (code-review, gate applied)

**P0 - None.   P1 - None.   P2 - None open** (round 1's P2 about `PROJECT_SPEC.md` is closed by line 135).

| Sev | File | Finding | Conf. | Action |
|---|---|---|---|---|
| P3 | `web/src/NoteButton.jsx:40-43` | A late success wipes newer typing. `save()` awaits `addNote(text)`, then calls `setText('')` on the **current** state. Path: Enter, Escape (the box closes, the call is in flight), click Note and type more, then the first call succeeds: the new typing is cleared and the box closes. Also, `close()` after a success that arrives while the box is already closed moves focus to the Note button. Not a leak and not a lost note (the sent text was saved); only the later typing is lost. Not covered by a test. | 75 | Optional: clear the text only when it still equals the text that was sent, or keep Cancel and Escape inactive while `busy`. The guide's UI rows do not require it. |
| P3 | `rust/crates/app/src/note_routes.rs:112-118` | (from round 1, unchanged) a `try_wait` error is dropped and the loop runs to the 10 s limit, ending as "not known". Safe, honest, slow; same style as the brain runner. | 75 | None needed. |
| P3 | `note_routes.rs:128-137` | A NUL text is now "could not be started" (502) where it was "text must not hold a NUL character" (400). Same outcome (not saved, the program never starts), a less exact word. A browser textarea cannot normally hold a NUL, so only a direct caller sees it. Decision 3 is flagged for the owner. | 60 | None; the owner may prefer the 400. |

Not findings (checked): the round 1 P3 (a) and (b) are fixed and covered: the two new page tests fail on the `7b4174c0` page and pass on `df0d876a` (mutation run below).
No new dependency, flag, abstraction or unused code in the round 2 diff (over-engineering reviewer: none). The comment on `bad_text` is
correct. `brain_routes.rs` and `crates/core` are not in the diff (`git diff --stat main...df0d876a -- rust/crates/core rust/crates/app/src/brain_routes.rs` is empty).
The Auto decisions' cited rules exist: `AGENTS.md:97` ("Reject any feature or abstraction not explicitly requested"),
`docs/claude-md/memory-write-protocol.md:6` ("<=50,000 characters"), `skills/ux-evaluate/SKILL.md:99` ("fix every baseline `fail`"),
`rust/parity/leak_rust.py:18` ("Refuses to run when an env var or the temp folder points at the owner's real home"). I did not edit that section.
The Checks line there says 2 cargo tests failed (one a load flake); in my run only the known one failed (below).

### Security review (round 2; `security-reviewer.md`: boundary, resource, result, then verdict)

Lower-trust actor, boundary, resource and result as in round 1 (a page or local process reaching `127.0.0.1`; the dashboard guard;
starting `easy-note` with chosen text; run another program, add a note the owner did not write, hold the machine, leak text).

| Lead | Verdict | Why (code and run) |
|---|---|---|
| The removed NUL check lets a NUL reach the program or a shell | rejected | The text only enters `Command::args(["add","--",text])`; std refuses a NUL argument at spawn (`InvalidInput`), so nothing starts and no argument is truncated at the NUL. Test and live run: 502, program not run, call count unchanged, next call works. The error answer holds no text (`NOT_RUN` is a constant; `map_err(|_| ...)` drops the I/O error). |
| The reopened error box leaks the text | rejected | The text is in component state only; the error string is the server's constant or the fixed "not known" sentence. Live run: typed `R2TEXT ...` is in no server stdout or stderr (0 matches in 4 files). |
| Shell or argument injection, CSRF, rebinding, planted `PATH`, resource hold, text leaks (round 1 leads) | rejected | Round 1's verdicts stand: the Rust path is unchanged except the NUL branch. Re-run live: 7 hostile texts byte for byte (`$(id) \`id\` ; rm -rf x`, `-e`, `--help`, `-e open`, `-- already`, quotes, a line break), stdin 0 bytes, cwd = HOME; 403 x4, 415, 400 x4, 413, 405 with the call count unchanged; 8,000 four-byte characters 200 and exact; a second call during a run 409; the fake `easy-brain` never ran; `leak_rust.py` 0 hits. |
| The real `easy-note` keeps `--` in the note | open, as in round 1 | Not run, by rule. Round 1's `clap` copy and the code read make it unlikely. The owner's check against a temp notes folder after merge stays. |

No `confirmed` or `needs_validation` item. Security verdict: no finding.

### Acceptance Criteria (on `df0d876a`)

| # | Criterion | Verdict | Evidence |
|---|---|---|---|
| 1 | one argument after `add --`; no shell, stdin or `-e`; program found as T144 | PASS | `note_routes.rs:97-103`; tests `the_text_is_one_argument_after_add_and_a_double_dash_whatever_it_holds`, `the_program_is_looked_for_on_path_then_in_cargo_bin_then_in_local_bin` pass; live: 7 texts `argv exact: True`, stdin 0 bytes |
| 2 | own group, stdin `/dev/null`, 10 s then group kill, one run (409), output nowhere | PASS | `process_group(0)`, three `Stdio::null()`, `LIMIT` 10 s; tests `the_limit_is_ten_seconds`, `a_slow_program_is_killed_at_the_limit_with_what_it_started`, `a_second_call_during_a_run_is_a_409_and_the_next_one_runs` pass; live 409 then 200 |
| 3 | success only on exit 0; not found names `easy-note` and where; non-zero, kill or start failure says not saved / not known | PASS | tests `no_easy_note_anywhere_...` (503), `a_failed_run_is_not_saved_...` (502), `a_program_that_cannot_start_is_not_saved` (502), `a_text_with_a_nul_...` (502), slow (504 "not known"); live: exit 1 -> 502 "The note was not saved"; NUL -> 502 |
| 4 | each refused case never runs the program | PASS | `a_refused_call_never_runs_the_program` passes (the NUL body no longer in it, by design); live: 11 refused calls (403 x4, 415, 400 x4, 413, 405), call count unchanged |
| 5 | page: button, box, Save/Cancel, Enter, Shift+Enter, Escape, double send = one call; saved line; on error the text stays and the error shows | PASS | `NoteButton.test.jsx` 12 tests pass; Chrome at 375 and 1280: Enter twice = 1 call and "Saved", the box gone; a failed save keeps the text and shows the error; a failure after Escape reopens the box with text and error |
| 6 | text in no log, store, MCP answer, alert, popup | PASS | `leak_rust.py` 0 hits over 42 canaries; 0 matches of the typed texts in all four server output files; the page keeps the text in state only; no store or MCP change |

### Success Criteria (on `df0d876a`)

| # | Given -> Expect | Verdict | How I checked |
|---|---|---|---|
| 1 | fake records argv and stdin; the hostile texts -> `add`, `--`, the text byte for byte, stdin empty | PASS | route test; live run (7 texts) |
| 2 | no `easy-note` anywhere -> "not found", nothing ran | PASS | route test (503); round 1's browser run of the not-found server (the code path is unchanged in round 2) |
| 3 | exit 1 / sleeps past the limit / exit 0 -> "not saved" / "not known" and the group gone / `{"saved": true}` | PASS | route tests; live exit 1 and exit 0 |
| 4 | each refused case; 8,000 and 8,001 four-byte characters -> the fake never ran; 8,000 works | PASS | route test; live: 8,001 -> 400, 8,000 -> 200 and exact |
| 5 | two calls at once with a slow fake -> one 409 | PASS | route test; live 409 / 200 |
| 6 | page with a mocked call: open, type, Enter; error; Shift+Enter; Escape; Enter twice; IME composition | PASS | `NoteButton.test.jsx` 12/12 (`fetch` is mocked, the real `addNote` runs: Auto decision 4, agreed: it checks URL, method, token and body too); `App.test.jsx` Note-button test passes (89 tests in the two files) |
| 7 | route and canary in guard and write lists; the canary in no log or answer | PASS | `leak_rust.py`: four `check T164 ...  ok` lines, `0 hits` |

### Verification Command, run piece by piece (on `HEAD` `31ab634b`, code tree of `df0d876a`)

| Piece | Command | Result |
|---|---|---|
| fmt | `cd rust && cargo fmt --check` | exit 0 |
| clippy | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 (`Finished dev profile`) |
| tests | `cargo test --workspace --no-fail-fast` (output kept in the scratchpad: `/tmp/claude-1000/s/952623141320/scratchpad/cargo-test-r2.txt`) | summed over every `test result:` line: 1615 passed, **1 failed**, 30 ignored. The failure is `edge_store_python_values` (`crates/core/tests/workspaces_parity.rs:795`, an `assert_eq` on a repo list for a path under `.easy-brain/worktrees/...`: `api_equivalent_cost.usd` 0.01767 against 0.018825), the known hidden-folder worktree failure; `crates/core` is not in the diff. I did not run it on `main`. All ten `note_routes::tests::*` pass, including the new NUL test; `ten_streams_get_the_events_while_one_client_never_reads` passed this time (a load flake in earlier runs). |
| leak | `cd rust && (unset CLAUDE_CONFIG_DIR; /home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp/rust/parity/.venv/bin/python parity/leak_rust.py)` | exit 0; `leak check: 0 hits over 42 canaries, 1569 surfaces, 3304564 bytes`; `check T164 note not saved  ok (status 502)`, `check T164 note that works  ok (status 200)`, `check T164 the fake easy-note got add -- and the text as one argument  ok`, `check T164 a refused note call runs nothing  ok` |
| page tests | `cd web && npm test` | exit 0; `Test Files  59 passed (59)`, `Tests  2238 passed (2238)` |
| build | `npm run build` | exit 0 (the chunk-size warning is old) |

The guide's single chained command therefore ends red on the cargo step only because of the known, unrelated `edge_store_python_values`
failure; every other piece is green.

Negative check (mutation, outside the repo, the repo untouched): a copy of `web/` in the scratchpad (`.../scratchpad/mut`, `node_modules` linked) with
`NoteButton.jsx` from `7b4174c0` and the current tests -> `Tests  2 failed | 10 passed (12)`: `a save that fails after the box was closed opens it again with the text and the error`
and `closing the box clears an old error` fail. With the `df0d876a` page, 12 pass. The Rust side: the NUL test would fail against the `7b4174c0` code (400, not 502); I did not run that mutation.

Live run of the built app (`target/debug/easy-personal-rs serve --no-ingest --static-dir src/easy_personal/dashboard/static`, a copy of
`parity/store-v11.sqlite`, temp `HOME`, fake `easy-note` first on `PATH`; driver and fake in `/tmp/claude-1000/s/952623141320/scratchpad/r3/`):
`NUL text -> 502 {"error":"easy-note could not be started. The note was not saved"} | calls unchanged: True`;
`next call after NUL -> 200 {"saved":true} | ran: True argv exact: True`; `second during run -> (409, ...)`, `first -> (200, ...)`; `brain ran: False`; `typed text in server log: False`.
Chrome (playwright-core, `env -i`, 375 and 1280): `A saved: calls 1 box gone true side 0`; `B1 error shown true text kept true`; `B2 reopened: error cleared true text kept true`;
`C1 closed during flight true`; `C2 reopened with error: "easy-note did not take it. The note was not saved; run easy-note add in a terminal to see why" text kept true calls 1 side 0 focus TEXTAREA`.
I took no new screenshots in round 2 (the CSS and markup are unchanged since round 1, whose screenshots were looked at).

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/app/src/note_routes.rs` (10 `note_routes::tests::*`, incl. `a_text_with_a_nul_cannot_be_an_argument_and_is_not_saved`), `web/src/NoteButton.test.jsx` (12 tests), `web/src/App.test.jsx` (Note button on every view), `rust/parity/leak_rust.py` (4 T164 checks) |
| Verification command run | ☑ pass (with one known unrelated failure) | fmt 0, clippy 0, `cargo test --workspace --no-fail-fast`: 1615 passed, 1 failed (`workspaces_parity::edge_store_python_values`, hidden-folder worktree, `crates/core` not in the diff), 30 ignored; `leak check: 0 hits over 42 canaries, 1569 surfaces, 3304564 bytes`; `Tests  2238 passed (2238)`; build exit 0. Not "pass" in the strict sense: the chained command exits non-zero on the cargo step in this worktree |
| Negative cases hold | ☑ pass | the two round 2 page tests are red on the `7b4174c0` `NoteButton.jsx` (`Tests  2 failed | 10 passed (12)`) and green on `df0d876a`; live: 11 refused calls and a NUL text leave the call count unchanged |
| verify | ☑ pass | auto-run by hook, session 2be5b6c8-a056-4502-9cf0-1fbd7e1e33d5, commit 2f035fa33b5d87737f19bc258a1d77fca4d521d0, log .claude/verify-runs/T164-2f035fa33b5d.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T164.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | read: `note_routes.rs` (route, runner, tests), `NoteButton.jsx`, its tests, the round 2 diff, `PROJECT_SPEC.md:135`, `rust/README.md`; skipped: the rest of the Rust app and `crates/core` (not in the diff), `brain_routes.rs` (unchanged) |
| Full smoke suite still green (no regression) | ☑ pass | the suites above; the one red test is not in this diff's blast radius (memory: passes on `main`; I did not run it there) |
| **Companion score (easy-verifier)** | ☑ N/A | not run |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | round 1 screenshots at 375 and 1280 (`default-375.png`, `error-375.png` looked at); round 2 markup and CSS unchanged, behaviour re-run in Chrome (rows above), no new screenshot |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | `git diff main...df0d876a -- web/src/app.css`: every colour, space, radius and font size is a `var(--...)` token; no hex, `rgb` or `hsl` |
| **UI: Responsiveness at target viewports** | ☑ pass | 375 and 1280 in Chrome: `side 0` (no sideways scroll) in the saved, error and reopened-error states; focus on the text area when the box (re)opens |

## Demonstration

**BEFORE** (`main`, by `git diff --stat main...df0d876a` and `grep -rn "api/note" rust web/src` on `main`): no `/api/note` route, no Note button, no `addNote` in `web/src/api.js`; the only outside-program writes are the `easy-brain` routes.

**AFTER** (`df0d876a`, live run above, 2026-12-08): `POST /api/note {"text":"-e open","confirmed":true}` -> `200 {"saved":true}`; the fake `easy-note` got `add`, `--`, `-e open` as three arguments, empty stdin, folder = the temp `HOME`. `{"text":"a\u0000b"}` -> `502 {"error":"easy-note could not be started. The note was not saved"}` and the fake did not run. In the page: Note, type, Enter, Enter -> "Saved", one call; a failing save keeps the text with the error, also when the box was closed meanwhile (it reopens).

**DELTA**: from the dashboard's top bar the owner can add a note through the installed `easy-note add`, with a clear answer saved / not saved / not known; the app keeps no note and the text is in no log.

**WITNESS**: this reviewer (fresh context), 2026-12-08, on `HEAD` `31ab634b`: `cargo test` 10/10 `note_routes::tests::*`, `NoteButton.test.jsx` 12/12, `leak_rust.py` `0 hits over 42 canaries`, the live run lines above (`argv exact: True` x7, `NUL text -> 502`, `second during run -> (409, ...)`, `brain ran: False`), the Chrome run (`C2 reopened with error ... text kept true`).

### Not done or left open (round 2)

- The real `/usr/bin/easy-note` was not run (rule): that `--` is not saved into the note and what a line break keeps stay for the owner after merge, against a temp notes folder only.
- `edge_store_python_values` was not run on `main`; the Rust NUL test was not mutation-run against the old code.
- Optional P3: a late success clears newer typing (`NoteButton.jsx:40-43`).

Verdict: PASS
