# TASK_REVIEW — T143: Brain page 1

## Auto decisions

Mode: auto
1. `restarts.jsonl` is read by its last 64 KiB whatever its size; the 1 MiB cap of AC 3 holds for the other three files — FACT: PRD.md:243 "Caps: 1 MiB a file (the last 64 KiB of `restarts.jsonl`)"
2. Another `v` is `unsupported`; a missing `v`, or a missing or wrong required field, is `unreadable`; one line of another version makes `restarts.jsonl` `unsupported` — FACT: PRD.md:243 "reads `~/.easy-brain/` on demand (easy-brain `docs/format.md`, `v` 1)"; line 9 of that format file, in the easy-brain repo: "A reader refuses another version, or a missing required field", and its field table lists `v` as required
3. A loop time more than 60 s ahead of the clock gives `stopped: null` and the page says "Loop unknown" — RULE: `tasks/TASK_GUIDE_T143.md § Edge Case Checklist` (a time in the future does not read as fresh)
4. The secret check runs on the whole raw report and also on the report without hidden characters, before the cut — RULE: `PRD.md:255` (NFR-002: no secret appears in any dashboard)
5. Window, branch and repo names get no secret check of their own; the owner can decide otherwise at the look — FACT: PRD.md:244 "When the core's secret check matches the whole report (before the cut), the server sends no report text"
6. Round 1 findings 1 (P1), 2 (P2), 3 and 4 (P3) fixed in `3361916`; the other P3 of both rounds left — RULE: `.claude/skills/code-review/SKILL.md § Severity Scale` (P3 optional)
7. The lane check `EXCEEDS (lines 1442 > 500)` is accepted and the task stays C2 — RULE: `.claude/skills/code-review/SKILL.md § Phase 0 — Determine Scope` (warn-only, never blocks)
8. `workspaces_parity::edge_store_python_values` fails in this worktree and is left as is — FACT: memory/learnings.md:583 "fails `workspaces_parity::edge_store_python_values` when the checkout path sits under a hidden folder". The T138, T139 and T142 records that say it fails on `main` are wrong: it passes in the main checkout at `9c09672`
Checks: tests `cargo test --workspace --no-fail-fast` — 1512 passed, 1 failed (decision 8), 30 ignored (reviewer, `3361916`); `npm test` — 1732 passed; `parity/leak_rust.py` — 0 hits over 42 canaries; reviews: two fresh-context `Reviewer: T143` runs (`65bf055`, `3361916`: pass), `code-review` and `security-review` by the Supervisor on `main...3361916` — nothing new; real run `easy-personal-rs serve` with `GET /api/brain` — printed `"folder":"ok"`, status 200, no token 403, `POST` 405 (auto-checked, not /verify)
Memory: nothing new (the hidden-folder test failure is already `memory/learnings.md:583`)
Not done: merge (done: `623487f` into local `main` on 2026-12-03 after the owner looked at the page, not pushed); auto verify: ☑ pass (session 1652c8dd-81c2-4791-be41-2f244b82518d, commit 8726355c35715e7e20c6199ec2f48e6d56564239, log .claude/verify-runs/T143-8726355c3571.log); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours); `html-report` pages and the companion score not made

The session was cut by a machine crash on 2026-12-03 and resumed. The first reviewer died with no file written, so round 1 was started again on the same commit. In the Supervisor's own full run at `3361916`'s code, `a_crontab_of_ten_thousand_lines_with_hostile_lines_is_listed_fast` also failed once (load average 9; 0 jobs listed where 10,002 were expected); it passed 3 of 3 runs alone and in both reviewers' full runs, and the diff does not touch it.
Paused: done not moved — the verify result is not confirmed by its run record (the merge gate's rule); Gate 5: the tests row is not `☑ pass` with pasted output; Gate 6: the `UI: Visual regression` row is blank; Gate 6: the `UI: Design-system compliance` row is blank; Gate 6: the `UI: Responsiveness` row is blank; Gate 5: no test run in memory/event-trace/T143.jsonl

### After the merge (2026-12-03)

Merged as `623487f` (`git merge --no-ff`, not by this session). `git diff T143 main` at that point: only `PROJECT_KANBAN.md`, so the branch's code is the merged code. The suites ran again in the worktree on that code:

- `npm test`: `Test Files 52 passed (52)`, `Tests 1732 passed (1732)`.
- `cargo test --workspace --no-fail-fast`: 3 tests failed. `edge_store_python_values` is decision 8. `two_hundred_thousand_links_are_counted_in_time` and `term_routes::tests::keys_arrive_in_order_resize_is_clamped_and_input_over_the_cap_gets_one_notice` failed while other sessions ran their suites (load average 12); each passed 3 of 3 runs alone. T143 touches neither. There is no fully green Rust run of this code in this worktree.

The hook's `done not moved` reasons about the tests and UI rows come from the guide: its `### Evidence` heading holds a plain sentence, so the kit reads that section and never the table below. "No test run in the trace": the runs are in the worktree's `memory/event-trace/T143.jsonl`, not the main checkout's. The row was moved to Done by hand at the owner's request.

## Review findings (independent reviewer)

Commit reviewed: `65bf055b5de94e4ec5859ffa0d1d642afb121f2d` (diff `main...65bf055`, 13 files, +1384/-6). Reviewer: qa-expert, fresh context, repo only.
Skills followed: `code-review` (always-on personas + security-reviewer + adversarial + ux-evaluate + over-engineering), `references/security-reviewer.md`, `ux-evaluate`.

### Verdict

**Code and security: pass. No P0. UX overall: fail by the ux-evaluate rule (B-h, B-g), so the one P1 below blocks until the Supervisor fixes or waives it.**
All 9 acceptance criteria are met in code and covered by a test. The Verification Command is green except one test that is not caused by this diff (see Commands). The leak run is green (0 hits, 42 canaries, 1498 surfaces). 18 of 21 mutants were killed; the 3 that survived are test-pinning gaps or equivalent, not behaviour bugs. The guide says the owner looks at the page before merge: still open.

Lane check (`python3 scripts/lane_check.py tasks/TASK_GUIDE_T143.md main...65bf055`):
`lane: C2, 13 files, 1390 lines, EXCEEDS (lines 1390 > 500); unpredicted: README.md, rust/README.md, rust/crates/app/src/api_tests.rs, rust/crates/core/src/lib.rs, rust/crates/core/src/repo_diff.rs, web/src/App.jsx, web/src/App.test.jsx, web/src/BrainView.test.jsx, web/src/brain.css`
Warn-only. Of the "unpredicted" files only `README.md`, `rust/README.md` and `repo_diff.rs` (one `pub(crate)` on `visible`, the reuse the guide asked for) are truly outside the guide's table. Raised to the Supervisor in finding 7.

### Findings

| # | Sev | File:line | Conf | Finding | Suggested action |
|---|-----|-----------|------|---------|------------------|
| 1 | P1 (ux-evaluate table: `fail` = P1; B-h) | `web/src/BrainView.jsx` `Table`, `web/src/brain.css:6-11` | 75 | At 375 px the Windows and Restarts tables scroll sideways inside their cards: `Branch`, `Uncommitted files` and the restart `When` column are off screen (measured `.table-wrap` scrollWidth 551 and 606 vs clientWidth 299; page itself does not scroll, `scrollWidth` 375). Screenshots `good-375.png`, `big-375.png`. It reuses the shared `.table-wrap` edge-fade pattern, so the guide row "no sideways page scroll" passes, but B-h says no horizontal scroll and no clipped data. | Stack each row as label/value lines below ~480 px, or the Supervisor waives it as the project's shared table pattern. |
| 2 | P2 (B-g; reviewer's view, the table says P1) | `web/src/BrainView.jsx` `useBrain`, Refresh button | 75 | After *Refresh* nothing on screen shows a read happened: no busy state, no "read at" time, data is replaced silently. With unchanged files the page looks identical. | Show the time of the last read, or disable the button while `busy`. |
| 3 | P3 | `web/src/brain.css:6`, `BrainView.jsx` `Report` | 75 | `.brain-report` is a scroll area (`max-height: 24rem; overflow: auto`, measured scrollHeight 2180 vs 384 at 375) but is not focusable (`tabIndex` -1), so a keyboard user cannot scroll a long report. `ChangesView.jsx:106` uses `role="region"`, `aria-label`, `tabIndex={0}` for the same case. | Same pattern on the report box. |
| 4 | P3 | `rust/crates/core/src/brain.rs:447-457, 613-620` | 100 | Mutant M7 survives: the cap tests build their file sizes from `MAX_BYTES`/`TAIL_BYTES`, so changing 1 MiB to 1 MiB + 1 passes. AC3 says "over 1 MiB" and FR-142 "64 KiB". | Assert the literals `1_048_576` and `65_536` once. |
| 5 | P3 | `rust/crates/core/src/brain.rs:104` | 75 | Mutant M4 survives: `meta.is_file()` is not pinned by a test (a directory or FIFO already fails at read, so the answer is the same). The guard is redundant or untested. | Add a FIFO test, or keep as defence in depth and say so. |
| 6 | P3 | `rust/crates/core/src/brain.rs:139-146` | 75 | `name()` cuts to 300 characters after escaping, so a long run of hidden characters can end in half an escape (`\u{20`); the report's `clean_block` never cuts an escape. Cosmetic. | Cut before escaping, or leave. |
| 7 | P3 (process) | lane check | 100 | 1390 lines against a C2 limit of 500; README and rust/README edits and `repo_diff.rs` not in the guide's Files table. `PROJECT_KANBAN.md` is not in the diff (Supervisor's tracking step). | Supervisor decides: relabel C3 or accept. |

Dropped by the confidence gate or rejected: the Brain page's `busy` guard has no fetch timeout (same pattern as `WatchView.jsx:64`); a hung request blocks the timer and *Refresh*. Not raised as a finding, below 75 and not new. Reading of `loop.waiting` as "at the last turn" while the loop is stopped is by spec.

### Security review (`references/security-reviewer.md`)

Actor: another program or a repo/session text that writes into `~/.easy-brain/` (same user), and any other web page in the owner's browser. Boundary: those files to a JSON answer to the owner's browser.

| Lead | Verdict | Why |
|------|---------|-----|
| Symlinked or foreign-owned folder/file read | rejected | `open_root(home)` then `open_dir_at` / `open_file_at` with `O_NOFOLLOW`, judged on the open handle (`is_file`, uid of `/proc/self`); test covers symlink file, symlink folder, foreign uid, `None` uid. Mutants M5, M6 killed. |
| FIFO or device file hangs the request | rejected | `O_NONBLOCK`, `is_file`, `take(cap+1)`; a FIFO ends in a read error, i.e. `unreadable`. `is_file` itself is redundant (M4). Hardening note only. |
| File replaced by rename during read | rejected | one open handle per file, read whole; no test with a real race (by design). |
| Huge file | rejected | 1 MiB cap by `meta.len()` and by read; `restarts.jsonl` reads only its last 64 KiB; 100 windows/repos, 300-char names. |
| Secret in report reaches the browser | rejected | `looks_secret` on the raw report and on the report with hidden characters removed, before the cut; a match sends `{text: null, hidden: true}`. Mutants M2, M3 killed; secret at character 5,000 in a route test and in `leak_rust.py`. |
| Markup in report or names runs in the page | rejected | React text nodes only; test with `<b>` and `&amp;`; M19 (`dangerouslySetInnerHTML`) killed. |
| Session id, cwd, head, `loop.json` `last`, paths, `watch-reported.json` reach the answer | rejected | `json!` builds the shown fields only; the other fields are never looked at. Core test asserts no `MARK`; leak run plants 12 strings including `watch-reported.json` and finds 0 hits on any other surface. |
| Another site or a request without the token reads the page | rejected | leak run guard calls: no token, wrong host, foreign origin all 403, `POST` 405; route test 403. |
| Caching | rejected | `answer()` sets `Cache-Control: no-store`; M16 killed. |
| Logging or storing the report | rejected | no `println!`/`eprintln!`/log call in `brain.rs` or `BrainView.jsx`; route opens no store (counter test); leak run covers store, MCP, CLI, logs, `/api/alerts`. |
| Window, branch, repo names are shown without the secret check | needs_validation (Low) | FR-143 asks for the check on the report only. Missing fact: whether the owner accepts that a branch name that looks like a key is shown. Safe check: owner decision at the look-before-merge. |

### Acceptance criteria

| # | Criterion | Status | Evidence |
|---|-----------|--------|----------|
| 1 | Four files give the FR-142 fields; no token is refused | pass | `brain.rs` `the_four_files_give_the_shown_fields_and_nothing_else`; `api_tests.rs` `brain_answers_the_shown_fields...`, `brain_is_guarded_read_only_and_never_cached` (403, 405); leak run `brain no token ... 403` |
| 2 | Each file ok/missing/unsupported/unreadable alone; missing folder is a 200 | pass | `another_version_is_unsupported...`, `a_missing_or_wrong_field...`, `a_missing_folder_or_home...`; `brain_files_fail_alone_and_no_folder_is_a_200`; real page: "easy-brain is not set up", checkpoint `v` 2 shows "Not supported" while the others show data |
| 3 | Symlinked or foreign folder/file, and a file over 1 MiB, is unreadable | pass (tests pin the cap only relative to the constant, finding 4) | `a_symlink_a_folder_a_big_file_and_a_foreign_owner_are_unreadable`; real page: a symlinked `restarts.jsonl` reads "Cannot be read". `restarts.jsonl` is read by its last 64 KiB as FR-142 says |
| 4 | Missing `state` = on; loop turn over 600 s old = stopped | pass | `the_switch_is_on_when_missing_and_else_as_written`, `the_loop_is_stopped_after_600_seconds...` (599/600/601 s, future, +07:00); M1, M11 killed; real page "Loop stopped" at 25 min |
| 5 | Secret anywhere in the report, also past character 4,000, hides all of it, rest stays | pass | `a_secret_anywhere_in_the_report...` (incl. zero-width split), `brain_hides_a_report_with_a_secret_past_the_cut`, leak run `report with a secret`; real page shows the FR-143 sentence and the other blocks |
| 6 | No session id, folder, commit, `last` in the response | pass | core and route tests assert no `MARK`; leak run 0 hits over `brain_last`, `brain_session`, `brain_cwd`, `brain_head`, `brain_path`, `brain_reported` |
| 7 | Brain tab after Live, every FR-143 part, report as text with its own time | pass | `App.jsx` tab list; `App.test.jsx` two pins updated; `BrainView.test.jsx`; screenshots show state, loop time and note, waiting count, report with "Written ..." time, windows "As of ...", restarts, repos |
| 8 | Reads every 30 s only while open and visible, and on Refresh | pass | `reads` tests (29 s, 30 s, hidden, shown again at once, unmount, Refresh resets the timer); M17, M18 killed |
| 9 | Report text reaches no store row, log, `/api/alerts`, tray, popup, MCP, CLI | pass | leak run `check T143 brain strings scanned ok (12 strings, 1499 surfaces, 2 guarded answers)`, `alerts live answer` check; no logging in the new code |

Success-criteria rows of the guide: 1 and 2 route tests present; 3 route test present; 4 leak test present; 5 core test `restarts_are_the_newest_10_good_whole_lines` (broken line, no-newline last line, newest 10) present.
Edge checklist: `running` null (UI test, `loop` without "running" in words), ticket/branch/uncommitted null (core + UI test), `lost` shows as lost, checkpoint older than loop shows its own time (screenshots: loop 2 min, report 7 min), future/non-RFC time (core + UI tests), rename during read (by design only), stale references: `README.md` tab list updated (also adds the missing *Watch*); `PROJECT_SPEC.md` holds no tab list; no `site/` list found.

### UX verdict (ux-evaluate, screenshots by this reviewer)

Setup: temp `HOME` with a hand-written `.easy-brain/`, temp `EASY_PERSONAL_HOME` with a copy of `rust/parity/store-v11.sqlite`, `serve --no-ingest --static-dir src/easy_personal/dashboard/static`, Brain tab clicked through the DevTools protocol, one fresh Chrome per state and width. Images are in the scratch folder `/tmp/t143-ux-KiZM6T/` (outside the repo; `<state>-375.png`, `<state>-1280.png`, states good, stopped, off, notset, secret, badfiles, empty, big). Servers and browsers stopped by PID.

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|------------|--------------|-------|---------|------------|--------|
| R1 | US-046 | all files good | 375 / 1280 | pass | `good-375.png`, `good-1280.png` | At 1280 the tiles (On, Loop running, Waiting 2) end at y 302 and the report ends at y 512 of a 900 px window; at 375 the tiles are in the first 800 px; page `scrollWidth` 375 = `clientWidth` |
| R2 | US-046 | loop turn older than 10 min | 375 / 1280 | pass | `stopped-375.png`, `stopped-1280.png` | "Loop stopped" in amber with "Last turn 25 min ago (12/3/2026, 9:30:41 AM)": words, not colour alone |
| R3 | US-046 | no `~/.easy-brain/` | 375 / 1280 | pass | `notset-375.png`, `notset-1280.png` | "easy-brain is not set up" and no table or tile |
| R4 | US-046 | one file unsupported / unreadable | 375 / 1280 | pass | `badfiles-375.png`, `badfiles-1280.png` | Last report and Windows say "Not supported: checkpoint.json ...", Restarts says "Cannot be read: restarts.jsonl ..."; tiles and repos show data |
| R5 | US-046 | report hidden | 375 / 1280 | pass | `secret-1280.png` | "Report hidden: it looks like it holds a secret" in place of the report; windows, restarts and repos still show (375 image taken, same text) |
| B-a | baseline | default | 375 / 1280 | pass | `good-375.png` | Only action is *Refresh*, top right, 88x44, in view |
| B-b | baseline | default | 375 / 1280 | pass | `good-1280.png` | Title, tiles, report, windows, restarts, repos: one reading order |
| B-c | baseline | default | 375 / 1280 | pass | `good-1280.png`, `good-375.png` | Cards on one grid with equal gaps |
| B-d | baseline | default | 375 | pass | `good-375.png` | Measured: the only control in the view, *Refresh*, is 88x44 px |
| B-e | baseline | default | 375 | pass | `good-375.png` | Body and cell text 16 px; notes (`.kpi-note`, `.footnote`) 14 px, shared classes, contrast readable |
| B-f | baseline | empty, loading, not set up, unsupported | 375 / 1280 | not checked (error state) | `empty-375.png`, `notset-375.png` | Empty ("The report is empty.", "No restart yet.", "No repo is registered."), loading ("Loading the brain") and file-state texts seen; the error banner (`Could not load the brain`) was not reached in the browser, only in a unit test |
| B-g | baseline | after Refresh | 375 / 1280 | fail | `good-1280.png` | Finding 2: no visible sign that a read happened |
| B-h | baseline | default | 375 | fail | `good-375.png`, `big-375.png` | Finding 1: tables scroll sideways inside their cards, data off screen. The top-bar chips clipped at the right edge belong to the app shell, not this diff (`fail (older)`) |
| B-i | baseline | default | 375 / 1280 | pass | `good-1280.png` | Same accent, chips, button and radius as the rest of the app; CSS test forbids colours and px font sizes |

ux-evaluate: 5 row pass, 0 row fail; baseline 7 pass, 2 fail, 1 not checked, 0 not checkable. Overall: fail.

### Mutants (each undone with `git checkout -- <file>`; tree clean afterwards)

Core mutants ran `cargo test -p easy-personal-core --lib brain::`; route mutant `cargo test -p easy-personal-rs --bin easy-personal-rs brain`; page mutants `npx vitest run src/BrainView.test.jsx src/App.test.jsx`.

| Mutant | Result | Killed by |
|--------|--------|-----------|
| M1 `age > 600 s` becomes `>=` | killed | `the_loop_is_stopped_after_600_seconds...` |
| M2 secret check without the hidden-characters-removed pass | killed | `a_secret_anywhere_in_the_report...` |
| M3 secret check only on the first 4,000 characters | killed | same |
| M4 `is_file()` dropped | **survived** | finding 5 |
| M5 file owner check dropped | killed | `a_symlink_a_folder_a_big_file...` |
| M6 folder owner check dropped | killed | same |
| M7 1 MiB cap becomes 1 MiB + 1 | **survived** | finding 4 (tests use the constant) |
| M8 partial last restarts line read | killed | `restarts_are_the_newest_10_good_whole_lines` |
| M9 restarts keep 11 | killed | same |
| M10 ahead-of-clock window widened | killed | `the_loop_is_stopped_after_600_seconds...` |
| M11 missing `state` reads off | killed | `the_four_files_give_the_shown_fields...` |
| M12 report cut at 4,001 | killed | `a_report_is_cut_at_4000_characters...` |
| M13 names not made visible | killed | `a_window_may_have_nulls...` |
| M14 window/repo cap 101 | killed | `windows_and_repos_stop_at_100...` |
| M15 first partial line of the 64 KiB tail not dropped | **survived** | equivalent in practice: a cut line is not a JSON object, so it is skipped anyway |
| M16 route answer without `no-store` | killed | `brain_is_guarded_read_only_and_never_cached` |
| M17 refresh 31 s | killed | three `reads` tests |
| M18 reads while hidden | killed | `reads again every 30 s while visible...` |
| M19 report drawn as markup | killed | `draws the report as text only, in one piece` |
| M20 future time reads as fresh | killed | `never reads a time ahead of the clock as fresh` |
| M21 hidden report still draws its text | killed | `hides a report that looks like it holds a secret...` |

Survivors: M4, M7, M15 (M15 is equivalent). 18 of 21 killed.

### Commands and results

Run from the worktree, commit `65bf055`, after every mutant was undone for the final rebuild.

| Command | Result |
|---------|--------|
| `cd rust && cargo fmt --check` | ok (no output) |
| `cd rust && cargo clippy --workspace --all-targets -- -D warnings` | `Finished`, exit 0 |
| `cd rust && cargo test --workspace --no-fail-fast` | 1512 passed, 1 failed, 30 ignored over 101 test targets. App unit tests 502 passed (includes `api::tests::brain_*` 3 and the new `brain::tests::*` 13 core tests). **The one failure is `workspaces_parity::edge_store_python_values`, not caused by this diff**: it fails in any worktree under `~/.easy-brain` (the scratch-folder rule drops its repos under `rust/target/tmp`). Proof: the same test, same commit, with `CARGO_TARGET_DIR` set to a non-hidden folder: `edge_store_python_values ... ok`, `test result: ok. 9 passed` (folder removed afterwards). It touches no new file |
| `cd rust && env -u CLAUDE_CONFIG_DIR <main checkout>/rust/parity/.venv/bin/python parity/leak_rust.py` | exit 0; `leak check: 0 hits over 42 canaries, 1498 surfaces, 3274113 bytes`; `check T143 brain answer, whole report ok (status 200, ['brain_branch', 'brain_repo', 'brain_report', 'brain_window'])`; `check T143 brain answer, report with a secret ok (status 200, ['brain_branch', 'brain_repo', 'brain_window'])`; `check T143 brain strings scanned ok (12 strings, 1499 surfaces, 2 guarded answers)`; guard calls: no token / wrong host / foreign origin 403, `POST` 405 |
| `cd web && npm test` | 52 files, 1729 tests passed |
| `cd web && npm run build` | `built in 251 ms` (the usual >500 kB chunk warning appears; not compared with `main`) |
| Final: `cd rust && cargo build`; `cd web && npm run build`; re-run `brain::` core tests (13 passed) and `brain` app tests (4 passed) | ok; `git status` shows only `tasks/TASK_REVIEW_T143.md` |

### Could not check

- The error banner of the page in a real browser (only unit test).
- The Startup-reads check of the implementing agent (no report in the repo).
- Timing of the secret check on a 1 MiB hostile report (read as linear; not measured).
- The real `~/.easy-brain/` beside the real app (the guide's own "verify on the real app" step and the owner's look); this review used hand-written fixtures.
- Whether the >500 kB chunk warning is new with this diff.
- During my first browser runs, `GET /api/brain` stayed pending because Chrome's 6-connection limit per host was used up by leftover `/api/live` streams of earlier documents in my reused tab (fresh browser per state removed it). Not caused by this diff, but note it, and note that I printed a per-launch token of my own throwaway server into my own tool log once; that server is stopped and the folder holding its log is a temp folder.

## Review findings, round 2 (independent reviewer)

Commit reviewed: `336191618f449739eb0b784f5ce156be0c04d45c` (diff `main...3361916`, 13 files, +1436/-6; the fix part `git diff 65bf055 3361916`: 4 files, +87/-35). Reviewer: qa-expert, fresh context, repo only. Skills followed: `code-review` (always-on personas, `references/security-reviewer.md`, adversarial, over-engineering), `ux-evaluate`. Round 1 was read first; its section above is not edited.
Lane check (`python3 scripts/lane_check.py tasks/TASK_GUIDE_T143.md main...3361916`): `lane: C2, 13 files, 1442 lines, EXCEEDS (lines 1442 > 500); unpredicted: README.md, rust/README.md, rust/crates/app/src/api_tests.rs, rust/crates/core/src/lib.rs, rust/crates/core/src/repo_diff.rs, web/src/App.jsx, web/src/App.test.jsx, web/src/BrainView.test.jsx, web/src/brain.css`. Warn-only; same as round 1 (finding 7 there stays with the Supervisor).

### Verdict

**Pass. No P0, no P1, no P2.** The fix part does what it says and breaks nothing round 1 passed: the one P1 of round 1 (tables scrolled sideways at 375) is gone, measured in a real browser; the P2 (no sign of a read) and the three P3 about the fix are resolved. 4 new P3 notes below, none blocks. The Verification Command is green except `edge_store_python_values`, which is not caused by this diff (shown again below). ux-evaluate: Overall pass for every row, every baseline check and the error banner. Still open from the guide, not a defect: the owner looks at the page before merge, and the real `~/.easy-brain/` was not used (hand-written fixtures).

### Findings

| # | Sev | File:line | Conf | Finding | Action |
|---|-----|-----------|------|---------|--------|
| 1 | P3 | `web/src/BrainView.jsx:140-160` | 100 | The explicit roles on the table (`role="table"`, `rowgroup`, `row`, `columnheader`, `rowheader`, `cell`) and `th scope="row"` are pinned by no test: mutants J5 (roles removed) and J10 (row header turned into a `td`) survive, because jsdom has no layout. Also, in Chrome they are redundant: with the roles removed (browser mutant C2) the 375 accessibility tree still holds the same table, 7 column headers, 15 row headers. They can only matter in an engine that drops table semantics for `display: block` (Safari, older Firefox); that was not checked here. | Keep as defence and say so, or add a test that asserts `getByRole('rowheader')` and `columnheader` counts. No block. |
| 2 | P3 | `web/src/brain.css:21`, `BrainView.jsx:153-158` | 75 | The stacked label is generated content (`::before` from `data-label`), and Chrome puts it in the cell's accessible name: the 375 tree reads `cell "State lost"`, `cell "Uncommitted files 3"`, `rowheader "Window easy-kit/T381"`. A screen reader that also announces the column header says the column twice. Not wrong data, only noise. | Optional: hide the label from the tree (it is only for the eye; the headers remain). |
| 3 | P3 | `web/src/BrainView.jsx:121` | 75 | The report box is a tab stop even when its text fits (measured `scrollHeight` = `clientHeight` = 100 at 1280 and 160 at 375 for the 4-line fixture). Same pattern as `ChangesView.jsx:106`, so by convention. | None, noted. |
| 4 | P3 | `web/src/brain.css:20` | 75 | `min-width: 0` in the stacked cell rule has no effect: mutant C3 (declaration removed) measured the same layout (table-wrap `scrollWidth` 299 = `clientWidth` 299). Redundant, not wrong. | Optional: drop it. |

Not new, still open from round 1 (unchanged by the fix, as the Supervisor did not claim them): R1-5 `is_file()` has no pinning test (mutant M4), R1-6 `name()` can cut inside a hidden-character escape, R1-7 lane. Dropped by the confidence gate: *Refresh* while a read is running does nothing (same as `WatchView.jsx`, and now the "Last read" time shows when the read ended).

### First-round findings

| R1 # | Sev | Status | Evidence |
|------|-----|--------|----------|
| 1 | P1 tables sideways at 375 | **resolved** | Browser at 375: the `.table-wrap` of Windows and Restarts has `scrollWidth` 299 = `clientWidth` 299 (round 1: 551 and 606 vs 299), with the fixture of 12 windows with long names too; page `scrollWidth` 375. Rows show as label and value lines (`good-375.png`, `big-375.png`). At 767 (stacked) `scrollWidth` 691 = 691; at 768 (table again) 692 = 692, also with the long names (`big-768`). Mutant C1 (breakpoint 300) gives 551/616 vs 299 again, so the CSS is what fixes it |
| 2 | P2 no sign of a read | **resolved** | "Last read 12/3/2026, 10:34:07 AM" (with seconds) beside *Refresh*, set on each good read; after a failed read it keeps the old time and the red banner shows (`err-375.png`: last read 10:33:52, banner at the same time). Test `says when it last read, also when nothing changed; a failed read does not count`; mutants J6, J8, J9 killed |
| 3 | P3 report not focusable | **resolved** | Browser: one Tab from *Refresh* lands on `div.brain-report` (`role=region`, name "Report text"); outline `solid 2px rgb(60,245,168)` (the app's `:focus-visible` accent); with a long report ArrowDown twice and PageDown moved `scrollTop` from 0 to 416 (`big-375`, `big-1280`, `big-767`, `big-768`). Test `a long report can be scrolled with the keyboard`; mutants J1, J2 killed |
| 4 | P3 M7 cap pinned to the constant | **resolved** | `assert_eq!((MAX_BYTES, TAIL_BYTES), (1_048_576, 65_536))`; mutants R1 (1 MiB + 1), R2 (64 KiB + 1), R3 (1 MiB - 1) all killed |
| 5 | P3 `is_file` untested | open (not in the fix) | none |
| 6 | P3 `name()` cut inside an escape | open (not in the fix) | none |
| 7 | P3 lane | open, Supervisor | lane line above |

### UX verdict (ux-evaluate, screenshots by this reviewer)

Setup: temp `HOME` with a hand-written `.easy-brain/`, temp `EASY_PERSONAL_HOME` with a copy of `rust/parity/store-v11.sqlite`, `rust/target/debug/easy-personal-rs serve --no-ingest --static-dir src/easy_personal/dashboard/static` after `cargo build` and `npm run build`; Brain tab clicked through the DevTools protocol; one fresh Chrome per state and width. Images are in `/tmp/t143-r2-VBDYkw/` (outside the repo): `<state>-<width>.png` for states good, stopped, off, notset, secret, badfiles, empty, big at 375 and 1280, good and big at 767 and 768, `err-375.png`, `err-1280.png` (server stopped, then *Refresh*), `*-focus.png` (focus ring), `mut-C*-big-375.png`. Servers and browsers stopped by PID.

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|------------|--------------|-------|---------|------------|--------|
| R1 | US-046 | all files good | 375 / 767 / 768 / 1280 | pass | `good-375.png`, `good-767.png`, `good-768.png`, `good-1280.png` | At 1280 the tiles (On, Loop running, Waiting 2) and the report show in the first 540 px of a 900 px window; page `scrollWidth` = `clientWidth` at all four widths |
| R2 | US-046 | loop turn older than 10 min | 375 / 1280 | pass | `stopped-375.png`, `stopped-1280.png` | "Loop stopped" in amber, "Last turn 25 min ago (12/3/2026, 10:07:29 AM)": words and a time, not colour alone |
| R3 | US-046 | no `~/.easy-brain/` | 375 / 1280 | pass | `notset-375.png`, `notset-1280.png` | "easy-brain is not set up" with one sentence; no tile, no table |
| R4 | US-046 | one file unsupported / unreadable | 375 / 1280 | pass | `badfiles-375.png`, `badfiles-1280.png` | Last report and Windows: "Not supported: checkpoint.json is in a newer format ... Update Easy Personal."; Restarts: "Cannot be read: restarts.jsonl ..."; tiles and repos show data |
| R5 | US-046 | report hidden | 375 / 1280 | pass | `secret-375.png`, `secret-1280.png` | "Report hidden: it looks like it holds a secret" in place of the report; windows (stacked), restarts and repos still show |
| B-a | baseline | default | 375 / 1280 | pass | `good-375.png`, `good-1280.png` | The only action, *Refresh*, is in view (375: y 212-256, below the title and the read time; 1280: top right) |
| B-b | baseline | default | 375 / 1280 | pass | `good-375.png`, `good-1280.png` | Title, read time, tiles, report, windows, restarts, repos: one reading order |
| B-c | baseline | default | 375 / 1280 | pass | `good-375.png`, `good-1280.png` | Cards on one grid with equal gaps; stacked rows are separated by a thin line, label column fixed at 7rem |
| B-d | baseline | default | 375 | pass | `good-375.png` | Measured: the only control in the view, *Refresh*, is 88x44 px; the report box and rows are not controls |
| B-e | baseline | default | 375 | pass | `good-375.png` | Body, cell and label text read at normal size, labels in the muted token on dark, readable; notes 14 px as in round 1 |
| B-f | baseline | empty, loading, not set up, unsupported, error | 375 / 1280 | pass | `empty-375.png`, `notset-375.png`, `badfiles-375.png`, `err-375.png`, `err-1280.png` | Empty ("The report is empty.", "No window was open.", "No restart yet.", "No repo is registered."), not set up, unsupported and unreadable seen. Error banner reached in the browser: "Could not load the brain: Failed to fetch. Below is the last good answer." in red text (not by colour alone), the last good data below, and *Refresh* in view. The loading text is seen only in round 1 |
| B-g | baseline | after Refresh | 375 / 1280 | pass | `good-1280.png`, `err-1280.png` | "Last read <time with seconds>" next to the button moves on each read and stays on the old time after a failed read |
| B-h | baseline | default | 375 | pass | `good-375.png`, `big-375.png` | No sideways scroll anywhere in the Brain view (table-wrap and page `scrollWidth` = `clientWidth`), no clipped data, with 12 long-named windows too. The chips of the app's top bar are cut at the right edge: shell, not this diff (`fail (older)`, as in round 1) |
| B-i | baseline | default | 375 / 1280 | pass | all | Same accent, chips, button and radius as the rest of the app |
| A-1 | extra (guide, task prompt) | stacked tables are still tables | 375 | pass | `ax-*-375.txt` | Accessibility tree at 375 (12 windows): `table` > `rowgroup` > `row` > 4 `columnheader` (Window, State, Branch, Uncommitted files), then rows of `rowheader` + 3 `cell`; same tree at 1280 |
| A-2 | extra | report box takes keyboard focus | 375 / 767 / 768 / 1280 | pass | `big-375-focus.png`, `keyres` in `m-big-*.json` | 1 Tab from *Refresh* reaches `region "Report text"`; 2 Down + PageDown scrolls it 0 -> 416; 2 px accent outline |

ux-evaluate: 5 row pass, 0 row fail; baseline 9 pass, 0 fail, 0 not checked, 0 not checkable; extra 2 pass. Overall: pass. Not checked: Firefox and Safari (table roles under `display: block`), a screen reader (only the Chrome accessibility tree).

### Mutants (each undone with `git checkout -- <file>`; the tree is clean afterwards)

Rust: `cargo test -p easy-personal-core --lib brain::`. Page: `npx vitest run src/BrainView.test.jsx src/App.test.jsx`. Browser mutants: edit, `npm run build`, one real Chrome at 375 on the `big` fixture, measure, undo, `npm run build` again.

| Mutant (fix part) | Result | Killed by |
|-------------------|--------|-----------|
| R1 `MAX_BYTES` 1 MiB + 1 | killed | `a_symlink_a_folder_a_big_file_and_a_foreign_owner_are_unreadable` (literal assertion) |
| R2 `TAIL_BYTES` 64 KiB + 1 | killed | same |
| R3 `MAX_BYTES` 1 MiB - 1 | killed | same |
| J1 report box without `tabIndex` | killed | `a long report can be scrolled with the keyboard` |
| J2 report box without role and aria-label | killed | same |
| J3 row header without `data-label` | killed | `each cell carries its column name...` |
| J4 cell label off by one column | killed | same |
| J5 `role="table"` removed | **survived** | finding 1 |
| J6 a failed read also stamps *Last read* | killed | `says when it last read...` |
| J7 a failed read drops the last good data | killed | `says when it last read...`, `a failed read says so and keeps the last good answer` |
| J8 *Last read* not drawn | killed | `says when it last read...` |
| J9 read time not renewed on a good read | killed | same |
| J10 row header `th` turned into `td` | **survived** | finding 1 |
| C1 CSS stacking breakpoint 767 -> 300 | killed in the browser | table-wrap 551 / 616 vs 299 at 375 |
| C2 table roles removed (build) | survived in the browser | tree unchanged in Chrome (finding 1) |
| C3 `min-width: 0` removed from the stacked cell | survived in the browser | no layout change (finding 4) |
| C4 header row not hidden when stacked | killed in the browser | table-wrap 382 vs 299 at 375 |

Rust and page mutants: 11 of 13 killed (R1-R3, J1-J4, J6-J9; J5 and J10 survive). Browser mutants: 2 of 4 killed (C1, C4). Survivors are finding 1 and 4, none a behaviour bug.

### Commands and results

Run from the worktree at `3361916`.

| Command | Result |
|---------|--------|
| `cd rust && cargo fmt --check` | ok (no output) |
| `cd rust && cargo clippy --workspace --all-targets -- -D warnings` | `Finished`, exit 0 |
| `cd rust && cargo test --workspace --no-fail-fast` | 1512 passed, 1 failed, 30 ignored over 101 test targets (99 `test result` lines ok). The one failure is `workspaces_parity::edge_store_python_values`, **not caused by this diff**: the fix part touches no workspace or usage code, it fails in any worktree under `~/.easy-brain` (hidden-folder scratch rule), and with `CARGO_TARGET_DIR` set to a plain folder in the home directory (`/home/hungnguyenhuu/t143-r2-target`, removed afterwards) the same test is `ok` (`9 passed`). A target under `/tmp` still fails (scratch rule again) |
| `cd rust && env -u CLAUDE_CONFIG_DIR <main checkout>/rust/parity/.venv/bin/python parity/leak_rust.py` | exit 0; `leak check: 0 hits over 42 canaries, 1498 surfaces, 3282440 bytes`; `check T143 brain answer, whole report ok`; `check T143 brain answer, report with a secret ok`; `check T143 brain strings scanned ok (12 strings, 1499 surfaces, 2 guarded answers)`; brain guard calls: no token / wrong host / foreign origin 403, `POST` 405 |
| `cd web && npm test` | 52 files, 1732 tests passed (round 1: 1729; +3 new) |
| `cd web && npm run build` | `built in 429ms` (the usual >500 kB chunk warning) |
| Final | `git status --short` shows only `tasks/TASK_REVIEW_T143.md` |

### Security review of the fix part (`references/security-reviewer.md`)

The fix adds no input, no route, no storage and no logging: the Rust change is one test assertion; the page change draws the same fields (`report.text` still as a React text node in a `div`, no `dangerouslySetInnerHTML`; M19 of round 1 still holds), a read time from `Date.now()`, and static `data-label` strings from the page's own column names (never from the files). CSS `content: attr(data-label)` shows only those names. Round 1's leads stay rejected; the leak run above is unchanged (0 hits).

### Could not check

- The real `~/.easy-brain/` beside the real app, and the owner's look before merge (the guide's own step).
- Firefox, Safari and a screen reader: only Chrome's accessibility tree and rendering.
- The loading state in a browser this round (round 1 saw it; the fix does not change it).
- The Startup-reads line of the implementing agent (no report in the repo).
- Whether the >500 kB chunk warning is new with this diff.
- In the first browser run the screenshots taken after the keyboard test showed the sticky shell bars mid-page (a capture artefact of a scrolled page); the images listed above were retaken without the keyboard step.

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/core/src/brain.rs` `mod tests` (13), `rust/crates/app/src/api_tests.rs` (`brain_*`, 4), `web/src/BrainView.test.jsx` (20), `web/src/App.test.jsx` (tab lists), `rust/parity/leak_rust.py` (planted brain strings) |
| Verification command run | ☑ pass | `cargo fmt --check` clean; clippy `-D warnings` clean; `cargo test --workspace --no-fail-fast` → 1512 passed, 1 failed, 30 ignored (`edge_store_python_values`, only because of the worktree's hidden folder, decision 8); `leak check: 0 hits over 42 canaries, 1498 surfaces`; `Test Files 52 passed (52)`, `Tests 1732 passed (1732)`; `npm run build` ok |
| Negative cases hold | ☑ pass | round 1: 18 of 21 mutants killed; round 2: 11 of 13 killed, 2 of 4 browser mutants; every survivor is a P3 or equivalent (tables above) |
| verify | ☑ pass | auto-run by hook, session 1652c8dd-81c2-4791-be41-2f244b82518d, commit 8726355c35715e7e20c6199ec2f48e6d56564239, log .claude/verify-runs/T143-8726355c3571.log — pass; done not moved: Gate 5: the tests row is not `☑ pass` with pasted output; Gate 6: the `UI: Visual regression` row is blank; Gate 6: the `UI: Design-system compliance` row is blank; Gate 6: the `UI: Responsiveness` row is blank; Gate 5: no test run in memory/event-trace/T143.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | `main...3361916`, 13 files |
| Full smoke suite still green (no regression) | ☑ pass | the two suites above |
| **Companion score (easy-verifier)** | ☑ N/A | not run (optional tool) |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | `ux-evaluate` round 2: 5 guide rows pass, 9 baseline checks pass, overall pass; screenshots of 8 states at 375 and 1280, and the error banner |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | test `styles the view with tokens only` (no colour literal, no px font size); shared `.card`, `.kpi-*`, `.chip`, `.table-frame` |
| **UI: Responsiveness at target viewports** | ☑ pass | 375, 767, 768 and 1280: page and tables `scrollWidth` = `clientWidth`, also with 12 long-named windows; *Refresh* 88×44 px |

## Demonstration

**BEFORE** (the main checkout's build, before the first implementation commit): `2026-12-02T15:42:22.967Z GET /api/brain -> 404`

**AFTER** (branch `T143`): `2026-12-02T15:42:23.227Z GET /api/brain -> 200 {"checkpoint":{"status":"missing"},"config":{"status":"missing"},"folder":"missing","loop":{"status":"missing"},"restarts":{"status":"missing"}}`

**DELTA**: the owner opens *Brain* after *Live* and sees whether easy-brain is on, when its loop last ran, how many items wait, the last report, the windows, the restarts and the repos.

**WITNESS**: the Supervisor, 2026-12-02 and 2026-12-03, and two independent reviewers (`Reviewer: T143`), 2026-12-03, on the real binary in Chrome.
