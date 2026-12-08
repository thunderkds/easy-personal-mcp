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
Not done: merge (admin: after the auto verify pass); auto verify: not started yet (after the second review); the real `/usr/bin/easy-note` check against a temp notes folder (`--` not saved, what a line break keeps): the `pre_bash` hook refused that command (yours); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours); `memory/MEMORY.md` over its cap (yours)
