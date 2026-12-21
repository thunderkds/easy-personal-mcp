# TASK_REVIEW — T196: Sessions as a tree, sub-agents and sub-processes inside their main session

> Sibling of `tasks/TASK_GUIDE_T196.md`. Reviewer: fresh context, commit `b4345e89cdb541df8b198d0fe666bf626dd521d8`, diff `main...b4345e89`, worktree `wt-T196`.

## Verdict: PASS (with one P2 test gap and P3 notes, none blocking)

All 11 Acceptance Criteria hold. Rust (core 714, app 1026 = 1740 passed, 0 failed), web (2578 passed), build, fmt and clippy are green. The page was run in an isolated rig (made-up sessions, temp account) at 1280 and 375 px, Live and Past. I ran 22 mutations of the important guards (15 Rust, 7 web): 18 were caught, 4 survived (P2-1, P3-3). Every mutation was restored; `git status --short` shows only `?? .cargo/`.

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | pass | `rust/crates/core/tests/live_parent.rs` (AC2, AC7), `rust/crates/core/tests/families.rs` (8 tests: AC9, AC10, counts, command), `rust/crates/core/tests/past_sessions.rs` (`a_page_holds_main_sessions_only`, `pages_of_50_with_a_cursor_and_no_session_twice_or_missed`: AC8), `rust/crates/app/src/families.rs` tests (4: AC1, AC8, AC9, route), `web/src/Inside.test.jsx` (AC1, 3-6, 8). Uncovered branch: P2-1. |
| Verification command run | pass | `python3 scripts/agent_ws.py run -- cargo test --manifest-path rust/Cargo.toml -j 4 -p easy-personal-core -p easy-personal-rs --no-fail-fast`: exit 0, 1740 passed, 0 failed (core 714, app 1026; `tests/families.rs` 8 passed, `tests/live_parent.rs` 6 passed, `tests/past_sessions.rs` 9 passed 1 ignored, app `families::tests::*` 4 ok). `cd web && npx vitest run --maxWorkers=6`: `Test Files 72 passed (72)`, `Tests 2578 passed (2578)`. `npm run build`: rc 0, `built in 318ms` (chunk-size warning only; output folder is git-ignored). |
| Negative cases hold | pass (4 survivors) | Mutations, each restored with `git checkout -- <file>`; list in "Mutations" below. |
| verify | ☐ blocked | auto-run by hook, session none, commit 750e64ca8d9b5f082399e97f33ea6503966e884f, log .claude/verify-runs/T196-750e64ca8d9b.log — blocked (claude not found on PATH) |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | pass | Read the full diff (29 files). Traced `Index::scan`, `Families::new` (loop break), `counts/inside/ancestors`, `read_head`, `command` in core `families.rs`; `parent_of`/`turn_ended`/`state_version` in `live.rs`; `past_mains` and the moved cursor in `sessions.rs`; `Cache`, `add_to_snapshot`, `add_to_past`, `processes` in app `families.rs`; `LiveStream` and `SseBody` (BUSY retry) in `live_feed.rs`; the route in `api.rs`; the web consumers `fold`/`insideText`, `group`, `runningCount`, `Inside.jsx`, `PastSessions.jsx`. Skipped: tray, alerts, herdr, usage (out of scope in the guide). |
| Full smoke suite still green (no regression) | pass | Counts above. `git diff --stat main...b4345e89 -- rust/parity` is only `leak_rust.py` (+21): `rust/parity/golden-live/*` and the store schema are untouched. `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` rc 0. `cargo clippy ... -p easy-personal-core -p easy-personal-rs --all-targets`: rc 0, 0 warnings. |
| **Companion score (easy-verifier)** | N/A | not run in this review |
| **UI: Visual regression (diff or verdict pasted)** | pass | Rig `/tmp/t196-review` (own folder; Chrome debugging port 9496; app on a free port; `env -i PATH=/usr/bin:/bin HOME=... EASY_PERSONAL_HOME=... EASY_PERSONAL_AGENT_ROOT=... EASY_PERSONAL_HERDR=off`; one confirmed `agent_accounts` row in the temp store; no real Claude folder, no easy-brain). Screenshots: `/tmp/t196-review/live-tree-1280.png`, `live-375.png`, `past-tree-1280.png`, `past-375.png`, `live-child-1280.png`. Main row `5 inside · 3 running` with the pill `inside: waiting for you: question`; the tree below it lists `reviewer a1 sub-agent · running`, `reviewer a2 · done`, `wt-T009 sub-process · needs you`, `wt-T007 /verify sub-process · running`, and `wt-T008` one level further in, `done`. |
| **UI: Design-system compliance (tokens/colors/typography verified)** | pass | New CSS (`web/src/app.css` `.live-inside`, `.inside-*`) uses existing tokens only: `--space-*`, `--fs-small`, `--fs-label`, `--color-border`, `--color-text`, `--color-muted`, `--color-accent`, `--color-amber`, `--color-selected`, `--radius-sm`. |
| **UI: Responsiveness at target viewports** | pass | 1280 px and 375 px, Live (row open with tree) and Past (tree open): script printed `overflow 375 past: False`, `overflow 375 live: False`. |
| NFR-002 (no prompt text leaves the server) | pass | Canaries in the rig: `SECRET_PROMPT_CANARY` in first prompts, `SECRET_ARGS_CANARY` in the arguments of a `/verify`. `GET /api/live/sessions/{main}/processes`, `GET /api/sessions/past`, the first SSE snapshot of `/api/live`, `serve.out`, `serve.err`: all `CANARY in ...: False`. The tree and the rows in the page: `canary in tree: False | in rows: False` (the open panel shows the session's own conversation, as before T196: `in panel: True`, by design FR-123). The command shows as `/verify` only. |

## Acceptance criteria

| # | Criterion | Status | Evidence |
|---|-----------|--------|----------|
| 1 | Live: automatic child has no row of its own while its main is listed; `N inside` plus `M running`; no arrow when empty | pass | `Inside.test.jsx` "shows main sessions only...". Rig: rows `alpha` (arrow, `5 inside · 3 running`), `orphproj`, `typedproj`, `loopa`, `loopb`, `other`; `arrows: 1` (only the main with something inside); `other` has none. |
| 2 | A typed session is a main session, also when opened from inside another | pass | `live_parent::a_typed_session_has_no_parent`, `families::a_session_the_owner_typed_in_is_a_main_session`; rig: `typedproj` (derived-from MAIN, entrypoint `cli`) has its own row, no "started by". Mutations R1, R8 caught. |
| 3 | A click opens the conversation and unfolds the tree; kind, state, folder, slash command; child's child one level further in | pass | `Inside.test.jsx` "a click opens the conversation and unfolds...". Rig tree depths printed `0 reviewer a1`, `0 wt-T009`, `0 wt-T007 /verify`, `1 wt-T008`. |
| 4 | A click in the tree opens its own conversation, also when a sub-process left the live list; Back returns | pass | Rig: click K1 -> `panel: Session in wt-T007`, `back label: Back to alpha`; K2 (grandchild) -> its own panel; sub-agent -> `reviewer, sub-agent of alpha`; click on the main row -> `Session in alpha`, `tree open: True`. Past: `pastkid /verify, sub-process of pastproj`, Esc -> `Past session in pastproj`. Test "the open sub-process stays in the panel when it leaves the live list". |
| 5 | A closed main row shows when something inside waits or fails; place and *Needs me* follow it | pass | Rig: pill `inside: waiting for you: question`, MAIN is the first row, `Needs me (1)` leaves only MAIN. Mutations W2, W3 caught. |
| 6 | A child whose main is not listed keeps its own row and says who started it | pass | Rig: `orphproj` shows `started by 5e55c0de` (parent file gone); K3 listed alone when MAIN was idle; test "one whose main session is not listed, or is filtered out...". |
| 7 | A sub-process that ended its turn is `done` | pass | `live_parent::a_child_says_whether_it_finished` (end_turn -> true, user record -> false, end_turn -> true; `state_version` moves each time). Rig: `wt-T008 sub-process · done`. Mutations R14, W1, W7 caught. |
| 8 | Past: mains only, 50 a page, no repeat or loss; counts; a child that matches while its main does not keeps its row; tree as in Live | pass | Rig store with 60 mains + 60 kids + 2 more: page 1 = 50, page 2 = 12, `62 62` (rows, unique), expected 62 mains, `missing set() extra set()`; `project=bulkkid` -> 50 rows, each with `parent_session`; `before=garbage` -> 400 `before must be the next value of the last page`. In the page, Load more reached 62 unique rows. One gap: P2-1. |
| 9 | Only regular files in a confirmed account's folder, only heads; no prompt text out | pass | `families::a_symlink_and_a_file_in_another_place_are_not_read`; mutations R5, R6, R6b caught. Rig: a symlinked `.jsonl` (claims MAIN as parent), a symlinked project folder, a symlinked `subagents` folder: `processes` of MAIN stays 3, `OTHER` lists 0. Canary check above. |
| 10 | A loop in the parent data hides no session and hangs nothing | pass | `families::a_loop_hides_nothing`, `Inside.test.jsx` `fold` tests. Rig: self parent, a 3-cycle (C1 -> C2 -> C3 -> C1), and a 2-cycle: every one has its own row, `processes` returns in 0.01 s. |
| 11 | Existing Rust and web tests pass; Python parity goldens unchanged | pass | Counts above; `rust/parity/golden-live/*` not in the diff; the `live_feed` golden test removes `finished` and asserts it is null. T195's `Parents.test.jsx` and `attach_parents` test are replaced as the guide says. |

Edge Case Checklist from the guide: child whose parent left the live list while the grandparent is listed (app test `[DEEP, null, MUM, true]`, `R10` caught); loop and self parent (rig); held rows (`holding` in `parentOf`, not mutated); the address asks for a child (test, `W6` caught); a file with no user record yet is read again (`a_file_without_its_first_prompt...`); the scan does not block a worker (`spawn_blocking` in `processes`, `serve`, `refresh`; `Cache` has two locks); many open pages (`BUSY` 5 ms retry in `live_feed.rs`; not measured by me).

## Mutations (all restored)

| # | File: change | Caught by |
|---|--------------|-----------|
| R1 | `core/families.rs`: typed child keeps its parent | `families` 2 failed (`a_session_the_owner_typed_in...`, `a_file_without_its_first_prompt...`) |
| R3 | `core/sessions.rs`: remove `!inside.contains(id)` | `past_sessions::a_page_holds_main_sessions_only` |
| R4 | `core/sessions.rs`: cursor `id < c` -> `id > c` | `pages_of_50_with_a_cursor_and_no_session_twice_or_missed` |
| **R4b** | `core/sessions.rs`: `ancestors(id).iter().any(..)` -> `ancestors(id).first().is_some_and(..)` | **survived** (9 passed): P2-1 |
| R5 | `core/families.rs`: `is_dir` follows a symlink | `a_symlink_and_a_file_in_another_place_are_not_read` |
| R6 | `core/families.rs`: `subagents` check follows a symlink | same test |
| R6b | `core/families.rs`: file metadata follows a symlink | same test |
| R7 | `core/families.rs`: command name not checked with `safe_bytes` | `a_command_that_is_not_a_plain_name_is_not_shown` |
| R8 | `core/live.rs`: typed session keeps `parent_session` | `live_parent::a_typed_session_has_no_parent` |
| R12 | `core/families.rs`: no 30 min quiet limit for a sub-agent | `a_sub_agent_runs_until_it_says_finished_or_was_quiet_too_long` |
| R14 | `core/live.rs`: no `state_version` bump when the turn state of a child changes | `live_parent::a_child_says_whether_it_finished` |
| **R14b** | `core/live.rs`: no bump in the `Parsed::Turn` branch ("works again") | **survived** (6 passed): P3-3 |
| R10 | `app/families.rs`: take the nearest *unlisted* ancestor | `a_live_snapshot_says_what_is_inside...` |
| R15 | `app/families.rs`: version never moves | same test |
| R16 | `app/families.rs`: Past `parent_session` always null | `a_past_page_holds_main_sessions_with_what_is_inside_them` |
| W1 | `LiveView.jsx`: `runningCount` counts finished | `Inside.test.jsx` "a sub-process that is done is not counted..." |
| W2 | `LiveView.jsx`: `insideAsks` always null | "something inside that needs the owner shows..." |
| W3 | `LiveView.jsx`: family asks = main asks only | same test |
| **W4** | `Inside.jsx`: drop the "parent not in the answer stands at the top" rule | **survived** (208 passed): P3-3 |
| **W5** | `LiveView.jsx`: drop `e.app \|\| e.term` from `parentOf` | **survived** (208 passed): P3-3 |
| W6 | `LiveView.jsx`: the asked-for child opens its own row | "a session the app was asked to open that is inside another one..." |
| W7 | `LiveView.jsx`: a finished sub-process shows `running` | "shows main sessions only, each with how much is inside..." |

## Findings

### P0 / P1

None.

### P2

- **P2-1. "Any ancestor in the matched set" is not proven by a test.** `rust/crates/core/src/sessions.rs` (`past_mains`, the `under` closure, about line 421). I changed `.any(...)` to look at the nearest ancestor only (R4b): `past_sessions` still passed 9 of 9. The case no test builds is grandparent matched, parent filtered out, grandchild matched. With the nearest-only rule the grandchild would get its own Past row and also stand inside its main session's tree (the `processes` route lists the whole tree), so it appears twice and the page count is wrong. The product code is right; the guard is unprotected. Fix: in `a_page_holds_main_sessions_only` add a three-level chain where a filter (project) matches the first and the third but not the middle, and assert the third has no row.

### P3

- **P3-1. `runningCount` still counts a loop of busy sessions as 0 (T195 P3-1, still open, now more visible).** `web/src/LiveView.jsx` `runningCount`. Rig: a 3-cycle (C1 -> C2 -> C3 -> C1, all busy) plus a self-parent: Today and the top bar print `2 active` while the list has 5 rows (MAIN, SELF, and the three cycle members each have their own row, as AC10 wants). Earlier in the run: `4 active` with 6 rows (a 2-cycle). Claude Code has not been seen to write a cycle, so this is theoretical. Reuse `rootOf` from `parents.js` for the count.
- **P3-2. A sub-process line is named by its cwd folder, the row by the resolved project.** `rust/crates/core/src/families.rs` `read_head` (`project_name(cwd)`) against the live snapshot's `project`. Rig: a sub-process with cwd `<repo>/sub` (a git repo) is `gitrepo` in the live snapshot (`[('77','gitrepo','01'), ...]`) and `sub` in `processes` / the tree line and the panel title. Only cosmetic, but one session has two names depending on where you look. Subfolders of a repo are the usual place for `claude -p`.
- **P3-3. Three survivors that guard secondary behaviour.** R14b: a skipped main-thread record (`Parsed::Turn`) that wakes a finished sub-process; no test builds it. W4: a sub-process whose parent was cut by the 200 limit (`PROCESSES_MAX`) is drawn at the top of the tree; no test builds 201 processes. W5: the web's own `e.app || e.term` refusal in `parentOf`; the server already gives a typed session no parent, so this is defence in depth, but nothing proves it.
- **P3-4. `rust/parity/leak_rust.py:200-201`: `TRANSCRIPT_CHILD_ID` and `TRANSCRIPT_ALERTS_ID` are both `...0000000000c3`.** They are planted in different servers' folders today, so nothing collides, but a later edit that puts both into one `projects` folder would make one overwrite the other silently. Give the new one its own id (`c4`). I did not run the leak gate: it needs `rust/parity/.venv` and `rust/target/debug`, neither exists in this worktree (the target folder is redirected). I replaced it with my own canary scan (NFR-002 row above), which is narrower than the gate.
- **P3-5. Files outside the guide's "Files to Change" list, with no `Outside the list:` line in the commit.** `web/src/ChatFrame.jsx`, `web/src/SessionPanel.jsx` (both only add a `backLabel` prop), `web/src/appsession.css` (one selector), `rust/crates/core/src/transcript.rs` (`agent_meta` made `pub(crate)`). The reasons are plain and no criterion changed, but the rule asks for the line. `web/src/Parents.test.jsx` is deleted: allowed by AC11 ("T195's row tests are replaced").
- **P3-6. "M running" includes a sub-process that waits for the owner.** `web/src/LiveView.jsx` `wordsOf` counts every listed child whose `processState` is not `done`. Rig: `5 inside · 3 running` where one of the three is `needs you`. The row's pill also says it waits, so the owner is not misled; AC1 says "M running when some run". Note only.
- **P3-7. Past has no SQL `LIMIT` any more.** `rust/crates/core/src/sessions.rs` `past_query`: the whole window is materialised for every page and the cut is made in Rust (needed, since a child of a later page can sit inside an earlier one). The time-index plan test passes. I did not time it on a large store (the ignored `measure_the_default_window_on_a_700k_event_store` was not run). On my rig, 6000 extra session files: the first families scan took 0.56 s, later calls 0.07 s.
- **P3-8. The guide's Completion Checklist: only `Reviewer: T196 run` is open** (this file closes it). The guide's Demonstration block points here; screenshots are listed in the Evidence table.
- **P3-9. Review-process note.** The temp rig server printed its own per-launch URL (with its throwaway token) once into my console at start-up. It is the token of the server I started in `/tmp/t196-review` (stopped by pid), not the owner's dashboard token. Later output was filtered.

## Commands run

All from `/home/hungnguyenhuu/workspace/pets/hungnguyen111/wt-T196` unless noted.

- `python3 scripts/agent_ws.py run -- cargo test --manifest-path rust/Cargo.toml -j 4 -p easy-personal-core -p easy-personal-rs --no-fail-fast`: exit 0, 1740 passed, 0 failed (log `/tmp/t196-review/cargo-test.log`).
- `cd web && export PATH=$HOME/.local/bin:$PATH && npx vitest run --maxWorkers=6`: 72 files, 2578 tests passed. `npm run build`: rc 0.
- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check`: rc 0. `python3 scripts/agent_ws.py run -- cargo clippy --manifest-path rust/Cargo.toml -j 4 -p easy-personal-core -p easy-personal-rs --all-targets`: rc 0, 0 warnings.
- Mutations: `python3 /tmp/t196-review/mut.py ...` (Rust, one targeted `cargo test` each) and `python3 /tmp/t196-review/wmut.py ...` (web, 5 test files each); table above. Each restores with `git checkout -- <file>`; afterwards `git status --short` printed `?? .cargo/` only.
- Rig: `/tmp/t196-review/mk.py` (data: 1 main, 3 children, a typed child, an orphan, a 2-cycle, 60+60 past sessions), `/tmp/t196-review/start.sh` (`env -i ... easy-personal-rs serve --no-ingest --static-dir <worktree static>`), `api.py`/`cdp.py`/`run2.py`..`run4.py` (HTTP and Chrome DevTools driven page checks). Server stopped by its pid afterwards; Chrome closed by the scripts. Nothing under `/tmp/t196` or the owner's folders was read or touched.

## Review 2 (750e64ca)

> Reviewer: fresh context, delta `git diff b4345e89..750e64ca`, worktree `wt-T196`, own scratch folder `/tmp/t196-review2` (logs only).

### Verdict: PASS (P2-1 closed; no new P0 to P2 finding; two P3 notes)

### Delta holds no product code

`git diff b4345e89..750e64ca --name-only` lists five files: `rust/crates/core/tests/past_sessions.rs` (+1 test, +28), `web/src/Inside.test.jsx` (+2 tests, +16), `rust/parity/leak_rust.py` (one id, a test-rig script), `tasks/TASK_GUIDE_T196.md` (one checkbox: `Reviewer: T196 run`), `tasks/TASK_REVIEW_T196.md` (record). No file under `rust/crates/*/src` or `web/src` other than the test file. So product code is unchanged since review 1.

### Commands

| Command | Result |
|---------|--------|
| `python3 scripts/agent_ws.py run -- cargo test --manifest-path rust/Cargo.toml -j 4 -p easy-personal-core --test past_sessions --test families --test live_parent` | rc 0. `families` 8 passed; `live_parent` 6 passed; `past_sessions` 10 passed, 1 ignored (the 700k timing test), including `a_grandchild_is_inside_when_only_its_grandparent_matches ... ok` (log `/tmp/t196-review2/cargo1.log`) |
| `cd web && npx vitest run src/Inside.test.jsx` | `Tests 16 passed (16)` (the canvas `getContext` notice is the usual jsdom message) |
| `python3 scripts/agent_ws.py run -- cargo fmt --manifest-path rust/Cargo.toml --all -- --check` | rc 0, no output |
| `leak_rust.py` id change | `TRANSCRIPT_CHILD_ID` is now `...0000000000d3`; `grep -c '0000000000d3'` = 1 line; the ids in the file are `c1` (live), `c2` (past), `d3` (child), `c3` (alerts): all four differ. Uses of `TRANSCRIPT_CHILD_ID` (lines 1306-1312, 1760) are by name, so nothing else needs the old value. Gate not run (optional). |

### Mutations (all restored with `git checkout -- <file>`)

| # | File: change | Result |
|---|--------------|--------|
| R4b (again) | `core/src/sessions.rs:423` `ancestors(id).iter().any(..)` -> `ancestors(id).first().is_some_and(..)` | **Caught.** `a_grandchild_is_inside_when_only_its_grandparent_matches` FAILED: `left: ["deep", "mum"]`, `right: ["mum"]`; the other 9 passed (rc 101). In review 1 this mutation survived. |
| W4 | `web/src/Inside.jsx:108` drop `(id === sessionId && !ids.has(p.parent))` | **Caught.** "a sub-process whose parent the answer left out stands at the top of the tree": `expected [] to deeply equal [ Array(1) ]`; 15 passed, 1 failed. Survived in review 1. |
| W5 | `web/src/LiveView.jsx:855` drop `e.app \|\| e.term \|\|` | **Caught.** "a session the owner runs from the app is never put inside another one": `expected [ 'mum' ] to deeply equal [ 'mine', 'mum' ]`. |
| W5a | same line, drop only `e.term \|\|` | Caught (1 failed). |
| W5b | same line, drop only `e.app \|\|` | **Survived** (16 passed): P3-R2-1. |

After the last restore: `git status --short` = ` M tasks/TASK_REVIEW_T196.md` and `?? .cargo/`.

### P2-1: closed

The new Rust test builds the missing chain: `mum` (project `shop`), `kid` (project `wt-1`, parent `mum`), `deep` (project `shop`, parent `kid`), with a `project=shop` filter. `kid` is left out by the filter, `deep` and `mum` match, and the page must be `["mum"]`. It passes on the product code and fails with the nearest-only rule, so the guard "any ancestor in the matched set" is now proven. The test writes the `derived-from` heads itself in a temp `projects` folder and scans through `Index::default().scan`, the same path as the product.

### Findings

**P0 / P1 / P2:** none.

**P3**

- **P3-R2-1. `e.app ||` in `parentOf` is still not proven.** `web/src/LiveView.jsx:855`. The new web test uses a terminal session (`/api/term-sessions`), so it protects `e.term`; dropping only `e.app` leaves all 16 tests green. Same defence-in-depth class as review 1's P3-3; a second row in the stubbed fetch (an app session with a parent) would close it. Not blocking.
- **P3-R2-2. Review 1 P3-4 is fixed** (`d3` is unique, see above); review 1's other P3 notes (P3-1, 2, 3 for R14b, 5, 6, 7) are unchanged by the delta and stay open as notes. The `verify` row is left as it is (blocked: `claude` not on PATH for the hook; not caused by this delta).
- Note: the new web test stubs `fetch` with `vi.stubGlobal`; `Inside.test.jsx` line 34 calls `vi.unstubAllGlobals()` in `afterEach`, so the stub does not leak. No finding.
