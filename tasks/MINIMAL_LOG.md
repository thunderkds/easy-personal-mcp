# Minimal-track Decision records

> One Decision record per minimal-track task (`docs/claude-md/tracks.md`), **newest first**: insert each
> new record directly under this note. The same block is the Supervisor's final chat message.

## T082 — Load-flaky web tests: 20 s test timeout, 10 s Testing Library wait · minimal
Mode: auto
**Asked:** "continue" (second supervisor session, `[admin]`; task offered by the other supervisor `rust-57`: "web/src/App.test.jsx 'opens on Usage and switches in-page between the views without changing the URL fragment' times out at 5 s under load ... same kind, test code only")
**Decisions:**
- Track minimal — C1, Risk Low: test configuration only (`web/vitest.config.js`, `web/src/test/setup.js`), no app code, no UI change
- Fixed suite-wide, not in the one test: under 32 busy loops (load avg ~46) the full suite failed in 3 of 3 runs, and the failures were spread over several files — the named App test (4606-5897 ms), `the Usage period is app-wide…`, `global scope selector… AC4`, `Timeline… AC1: 60 sessions` (7196 ms), two `UsageView` tests (5689-5715 ms). A per-test timeout would leave the others
- `testTimeout` 5 s → 20 s (vitest config) and `asyncUtilTimeout` 3 s → 10 s (setup.js; same reason HUN-121 raised it from 1 s). A real failure still fails: it only takes longer to report
- Assumed: no test waits for the full Testing Library timeout on purpose (grep: no `rejects` on a `findBy`, no `waitForElementToBeRemoved`), so the unloaded suite is not slower: 18.19 s
**Checked:**
- Before (old config): the named test alone, unloaded: 403-525 ms. Alone, 6 runs under 24 busy loops: all passed. Full suite under 32 busy loops: failed 3 of 3 runs (`Tests  1 failed | 913 passed (914)` and two runs with 4 failures)
- After: full suite under the same 32 busy loops: `Tests  914 passed (914)` in 3 of 3 runs (87-89 s); unloaded: `Test Files  27 passed (27)`, `Tests  914 passed (914)`, 18.19 s (2026-11-15 09:00Z)
- Mutant: the named test looking for a heading `Totals-mutant` fails (`Unable to find role="heading" and name "Totals-mutant"`, 10043 ms); restored afterwards
- Build: `npm --prefix web run build` — `✓ built`
- Real run: test-only change; the runs above are the run
**Files:** `web/vitest.config.js`, `web/src/test/setup.js`, `tasks/MINIMAL_LOG.md`
**Not done:** merge (the other supervisor / the owner decides); the board row (the other supervisor owns the board)
**Memory:** nothing new — the "flake vs base under load" lesson is already in `memory/learnings.md` (Rust P3 wave 3 learnings). Lines `Mode: auto` and `Memory:` added 2026-11-16 by a later session; T082 itself was merged 2026-11-15 (`bea87cd`).
Paused: auto-mode check failed — no test run in memory/event-trace/T082.jsonl — write /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T138/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID with the task ID (minimal-track step 1): `mkdir -p /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T138/.claude/hooks/.state/active_task.d && printf '%s\n%s\n' "T082" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T138/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID`, then rerun the task's tests so the trace records them under the task, then stop [report b499304ed893]

## T081 — Load-flaky `live_feed` panic test: wait for the third step, not a fixed 550 ms sleep · minimal
**Asked:** "continue" (second supervisor session, `[admin]`; task agreed with the other supervisor `rust-57`: "take the live_feed `a_step_that_panics_is_skipped_and_the_thread_goes_on` load flake as a T079-style minimal fix (test code only, next free T-number, own branch)")
**Decisions:**
- Track minimal — C1, Risk Low: test code only, one test, no production code, no UI
- `live_feed::tests::a_step_that_panics_is_skipped_and_the_thread_goes_on` (bin target) failed once in the T062 `/verify` full run (2026-11-15 ~08:20Z, `cargo test --workspace`; 954 passed, 1 failed). It slept a fixed 550 ms and then required ≥3 steps (POLL is 100 ms). It now waits until 3 steps ran, polling every 20 ms, with a 10 s deadline, then checks the lock, `stop()` and the count (the count assert prints the number of steps)
- Not changed: `the_thread_polls_every_tenth_of_a_second_with_the_injected_clock` (same 550 ms sleep, `3..=6` steps). It checks the poll rate, so a wait would remove what it tests, and no failure of it has been seen
- Assumed: the failure was the `≥3` count under load. The failure text was not kept, but the other asserts cannot fail under load alone: the lock is held outside `catch_unwind`, so it is never poisoned, and `stop()` waits 10 s
**Checked:**
- Not reproduced on purpose: 20 runs under 16 busy loops (load avg ~38) all passed with the old test, so the fix rests on the one full-run failure
- Mutant: `catch_unwind` removed (a panic ends the thread) → the new test fails (`panicked at crates/app/src/live_feed.rs:891:9`, `assert!(feed.stop())`, after the 10 s deadline); restored afterwards
- Fixed test alone: 20 of 20 ok
- Suite: `cargo test --workspace --no-fail-fast` — passed=976 failed=0 (2026-11-15 ~08:50Z); `cargo clippy --workspace --all-targets -- -D warnings` exit 0; `cargo fmt --check` ok
- Real run: test-only change; the runs above are the run
**Files:** `rust/crates/app/src/live_feed.rs` (test module only), `tasks/MINIMAL_LOG.md`
**Not done:** merge (the other supervisor / the owner decides); the board row (the other supervisor owns `rust/PROJECT_KANBAN.md`)

## T080 — Load-flaky Rust tests 2: an empty store after an early kill is whole; the 95,000-key route test as a ratio · minimal
**Asked:** "continue" (second supervisor session, `[admin]`); failure text and task from the other supervisor `rust-57` (its T072 full run, load average ~20)
**Decisions:**
- Track minimal — C1, Risk Low: test code only, no production code, one session, no UI
- `ingest_coexist` `a_killed_rust_ingest_leaves_whole_files_and_a_rust_rerun_equals_a_clean_run` panicked at `ingest_coexist_common/mod.rs:438:10`. Cause confirmed, not "database is locked": the killer's process group is checked gone (`assert_group_gone`) before the check, and a real `easy-personal-rs ingest` SIGKILLed 2-6 ms after its start leaves `store.sqlite` with `integrity_check` `ok`, 0 `sqlite_master` rows, `user_version` 0, and `no such table: events` (20 of 80 early-kill runs; under load the fixed 30 ms kill point lands there). `assert_intact` now accepts a store with no `events` table only when its schema is empty (0 rows, `user_version` 0); a half-made schema still fails
- `writes.rs` (integration) `a_hostile_link_chain_and_a_body_of_95000_keys_are_answered_in_under_a_second`: the 95,000-key PATCH's 1 s wall-clock limit becomes a ratio to a 9,500-key body, best of 3, fails at 30x (measured 10.0x twice); the two link-chain limits (1 s each) are unchanged
- Assumed: the Rust ingest's schema commits in one transaction (every measured early-kill store had 0 schema rows) — the new `a_half_made_schema_without_events_is_not_whole` test fails on any other shape
**Checked:**
- New tests `an_empty_store_left_by_an_early_kill_is_whole` and `a_half_made_schema_without_events_is_not_whole` — against the old `assert_intact` both fail at `ingest_coexist_common/mod.rs:438:10` with `no such table: events` (the peer's panic), after the change both pass (2026-11-15 04:56Z)
- Suite: `cargo test --workspace --no-fail-fast` — passed=928 failed=0 (2026-11-15 04:59Z); `cargo clippy --workspace --all-targets -- -D warnings` exit 0; `cargo fmt --check` ok
- Real run: test-only change; the early-kill measurement above ran the real binary (`python3 -I t080_early_kill.py`, 80 kills at 0-60 ms)
**Files:** `rust/crates/app/tests/ingest_coexist_common/mod.rs`, `rust/crates/app/tests/ingest_coexist.rs`, `rust/crates/app/tests/writes.rs`, `tasks/MINIMAL_LOG.md`
**Not done:** merge (the other supervisor / the owner decides)

## T079 — Load-flaky Rust tests: retry the timed-out fake, linear time as a ratio, ignore SQLite's -wal/-shm · minimal
**Asked:** "continue" (second supervisor session, `[admin]`; task agreed with the other supervisor `rust-57`, who owns `main` and the board row)
**Decisions:**
- Track minimal — C1, Risk Low: test code only, no production code, one session, no UI
- `claude_cli.rs` `a_timeout_kills_claudes_whole_process_group` and `a_slow_claude_is_killed_at_the_timeout_and_answers_127`: the fake `claude` can be killed at the timeout before it writes its pid file (seen 2026-11-15 03:19Z in the T078 full run: `panicked at crates/app/src/claude_cli.rs:297:80`, load avg 5.5). New helper `Fake::run_until_written` re-runs with a doubled timeout (4 tries) until the files exist; the kill checks are unchanged
- `writes.rs` `ninety_five_thousand_keys_are_scanned_in_linear_time`: the 1 s wall-clock limit (debug build) becomes a ratio, 95 000 keys against 9 500, best of 3, fails at 30x (linear ~10x, quadratic ~100x; measured 3x, 6x, 13x on the loaded machine)
- `store_health_route.rs` `the_route_does_not_migrate_a_store_one_migration_behind`: failed once in this task's own full run (`left: ["store.sqlite-shm", "store.sqlite-wal", "store.sqlite"]`, `right: ["store.sqlite"]`); the listing now ignores only SQLite's `-wal`/`-shm` (an open connection of `serve`), so any backup file still fails it
- Not changed: `live.rs` `ten_streams_get_the_events_while_one_client_never_reads` and `ingest_coexist` `the_race_oracle_sees_two_writers_when_the_lock_is_bypassed` — 4 rounds each under 12 busy loops on 8 cores all passed, and no recent failure text exists; a fix would be a guess
- Assumed: the `-wal`/`-shm` files come from `serve`'s normal read connection, not from a write — the route test's `user_version` check (one behind, unchanged) still guards against a migration
**Checked:**
- New test `claude_cli::tests::a_fake_killed_before_it_wrote_its_pid_is_run_again_with_a_longer_timeout` — makes the flake on purpose (a fake that writes its pid after 0.7 s, killed at 300 ms: no pid file, the old tests' panic), then passes through the retry
- Under CPU load (12 busy loops, load avg 14-19): changed `claude_cli` tests 8/8 and the ratio test 1/1 in each of 6 rounds
- Suite: `cargo test --workspace --no-fail-fast` — passed=897 failed=0 (2026-11-15 04:24Z); `cargo clippy --workspace --all-targets -- -D warnings` exit 0; `cargo fmt --check` ok
- Real run: test-only change; the tests above are the run
**Files:** `rust/crates/app/src/claude_cli.rs`, `rust/crates/app/src/writes.rs`, `rust/crates/app/tests/store_health_route.rs`, `tasks/MINIMAL_LOG.md`
**Not done:** merge (the other supervisor / the owner decides); `live.rs` and `ingest_coexist` (not reproduced)

## T065 — Debug-only fake keychain: owner-only file, written by rename · minimal
**Asked:** "let start all parallel" (after the owner call on T050's open item, with the recommendation "yes: about five lines, removes the plaintext-0644 risk")
**Decisions:**
- Track: minimal — C1, Risk Low (the fake exists only in debug builds and tests, `cfg(any(debug_assertions, test))`; no release code, no user data), one file, no Gate-2 word
- Assumed: "start all parallel" accepts my recommendation for this item (yes) and my recommendation to skip the D-Bus timeout (it changes behaviour) — if the owner meant otherwise, the D-Bus item stays open and this change is one revert
- The file is created with mode 0600 in a temporary file next to it and renamed over the keychain file, so a stale 0644 file from an older build is replaced, and a second writer or a crash never leaves a half-written file — the reason: T050 Stage 4 P2 (plaintext, default mode, truncated in place)
**Checked:**
- New test `keychain::tests::the_file_fake_is_owner_only_and_written_by_rename` — failed before (`round 0: mode 664`), passes after
- Suite: `cargo test --workspace --offline --no-fail-fast` — 84 suites ok, 884 passed, 0 failed; clippy x2 and fmt clean
- Real run: `env -u CLAUDE_CONFIG_DIR parity/.venv/bin/python parity/leak_rust.py` — printed `leak check: 0 hits over 42 canaries, 778 surfaces, 1759800 bytes`
**Files:** `rust/crates/app/src/keychain.rs`
**Not done:** the D-Bus call timeout under the write lock (behaviour change, owner's call); push (the owner)

## T064 — The lock-bypass race control retries on SQLite's own busy refusal · minimal
**Asked:** "let start all parallel" (after "the `ingest_coexist` race test needs a deadline-based rewrite", failed in 3 of the last 5 full runs)
**Decisions:**
- Track: minimal — C1, Risk Low, one test file, no Gate-2 word
- Found by reproducing it: under CPU load one of the two bypassed ingests ends with SQLite's own busy line (`the store is busy (another process is writing)...`, exit 1) and the test asserted exit 0 for both. That is the contention the control provokes, so that attempt is inconclusive and the loop goes on; any other non-zero exit or stderr still fails — the test keeps its meaning
**Checked:**
- Reproduction before the change: 8 busy loops, 3 runs — 1 failed with `bypass attempt 0: stderr "" / "easy-personal-rs: the store is busy ..."`. After: 6 runs under the same load, 0 failed (attempts 1 and 3 show the retry used)
- Suite: `cargo test -p easy-personal-rs --test ingest_coexist` — `14 passed; 0 failed; 10 ignored`; clippy and fmt clean
**Files:** `rust/crates/app/tests/ingest_coexist.rs`
**Not done:** push (the owner)

## DRAFT-mtime-500 — a file with an out-of-range mtime made the report routes answer 500 · minimal
**Asked:** "fix the mtime bug then merge HUN-242"
**Decisions:**
- Minimal track — C1, Risk Low, one session, no UI component. The one worry was that `newest_utc` becoming null would break the page, and it cannot: `kit.py:333` already returned null for an empty folder, `web/src/WorkspaceKit.jsx:53` guards it with `if (f.newest_utc)`, and `web/src/WorkspaceKit.test.jsx:200` already tests the null case.
- Fixed on a branch off `HUN-242`, not off `main` — the flaw has two call sites and only one of them (`_report_stats`) is on `main`; the other (`report_files`) exists only on HUN-242's branch. Branching off HUN-242 fixes both at once, so no merge ever puts the bug into a new route on `main`.
- One helper `_file_utc(mtime)` used by both call sites, rather than two local try/excepts — the module had the same formatting twice and would have grown a third copy.
- It catches `OSError` as well as `OverflowError` and `ValueError`: the real failure was `OSError: [Errno 75] Value too large for defined data type`, which is what the C library returns, not the `ValueError` the reviews predicted.
- `_report_stats` now tracks the newest *readable* time and keeps its formatted stamp, instead of taking `max()` over every mtime and formatting at the end. Taking the max first would let one absurd time hide every real one, so the folder would report no time at all.
- Assumed: a null `mtime_utc` is right for FR-090's own page, which is not built yet — its guide (`tasks/TASK_GUIDE_HUN-243.md`) now says to render a dash for it, so HUN-243 cannot be written against a non-null assumption.
- Known and left alone: a file with an absurd mtime still sorts first in `report_files`, because the sort uses the raw mtime. It is listed with a null time, so the page shows a dash. Sorting unreadable times last would be a second behaviour change for no real gain.
**Checked:**
- New tests, all red before the change and green after: `test_unreadable_mtime_is_listed_with_a_null_time`, `test_unreadable_mtime_does_not_break_the_sort_or_the_other_files`, `test_unreadable_mtime_keeps_the_folder_listed_with_the_newest_readable_time`, `test_newest_utc_is_null_when_no_file_has_a_readable_time`, `test_an_unreadable_mtime_does_not_make_either_route_answer_500`. Before: `OSError: [Errno 75] Value too large for defined data type` at `kit.py:440`. Three more tests passed before and after (`test_zero_and_negative_mtime_are_either_a_time_or_null`, `test_unreadable_mtime_does_not_break_reading_a_file`, and the read path).
- Suite: `uv run pytest -q` — `1756 passed, 2 skipped, 6 deselected, 1 xfailed in 187.52s` (1749 before, plus the 7 new tests).
- Real run: a temp `EASY_PERSONAL_HOME`, a fixture workspace, `easy-personal dashboard`, then `touch`ing one report file to `st_mtime` 1e17. Before the fix both routes printed `500 Internal Server Error` with a 48-line traceback on the dashboard log. After: `/api/kit/reports` -> `200`, `/api/kit/report-files` -> `200` with `{"path":"sub/b.md","size":4,"openable":true,"mtime_utc":null}` beside `{"path":"a.html",...,"mtime_utc":"2026-11-08T00:08:44Z"}`, the folder's `newest_utc` still a real time, reading an unaffected file still `200`, and `0` new lines on the dashboard log, so no traceback.
**Files:** `src/easy_personal/core/kit.py`, `tests/core/test_kit_report_files.py`, `tests/core/test_kit_reports.py`, `tests/surfaces/test_api_kit_report_files.py`, `tasks/TASK_GUIDE_HUN-243.md`
**Not done:** nothing — the user asked for the merge in the same request, so this branch merges to `main` together with HUN-242.

## HUN-217 — Warnings page "new" cause chip shows amber, not grey · minimal
**Asked:** "fix small"
**Decisions:**
- Selector `.chip-new` → `.chip.chip-new` — `.chip` is declared later in `app.css` with equal specificity, so it overrode the amber colours; raising specificity is a one-word change and does not move rules around.
- Assumed: amber is the intended colour (the HUN-216 rule already named `--color-amber-soft` / `--color-amber`) — the fix only makes that rule apply.
**Checked:**
- New test `WarningsPlanView.test.jsx` › `HUN-217: the "new" cause chip` › `wins over the base .chip colours (selector .chip.chip-new, amber)` — failed before the change (`1 failed | 26 passed (27)`), passes after.
- Suite: `cd web && npx vitest run` — `Test Files 21 passed (21) / Tests 600 passed (600)`; `npm run build` — `✓ built in 184ms`
- Real run: headless Chrome on the built CSS bundle with `<span class="chip">` and `<span class="chip chip-new">` — printed `plain rgb(140, 149, 144) | new rgb(227, 182, 107) bg rgba(227, 182, 107, 0.12)` (`--color-amber:#e3b66b`).
**Files:** `web/src/app.css`, `web/src/WarningsPlanView.test.jsx`
**Not done:** merge (the user decides)

## HUN-205 — Commit the Easy Kit update 75040d9 → 04b019a (kit files only) · minimal
**Asked:** "yes" — answer to: "Should I start with option 1?" (commit the kit update on its own branch, check the 3 `.bak-75040d9` backups against the new versions, delete the backups, run the tests; merge waits for the owner).
**Decisions:**
- Re-applied one project edit the update dropped: Stage 4 "easy-verifier MCP `score` (`scope="changes"`, advisory) always" in `AGENTS.md`, and step 4b in `docs/claude-md/pipeline-stages.md` — the backups are labelled "your edits"; memory says never skip the score.
- Step 4b now points at the kit's new TASK_REVIEW row "Companion score (easy-verifier)" and its shape, and says the merge gate blocks on a ☑ fail row — the new kit's `pre_bash_block_unsafe_merge.py` reads that row; the old "never blocks merge" is no longer true.
- Every other line in the 3 backups is old upstream text that the update reworded (CLAUDE.md → `@AGENTS.md` import, auto-mode notes, `templates/general-agent-template.md` path) — nothing else lost; backups deleted.
- Left out of the commit: `.claude/verify-runs/*.log` (old `/verify` runtime output, HUN-113..121) and `tasks/TASK_GUIDE_HUN-198.md` / `HUN-201.md` (board-pull cache changes) — not part of the kit update.
- Assumed: the working-tree kit files are exactly the 04b019a update (`.claude/harness-lock.json` `kit_commit` and `.claude/update-log.md` say so) — safe because the full suite and the hooks run clean.
**Checked:**
- New test `tests/test_kit_local_edits.py::test_stage4_always_runs_the_easy_verifier_score` — failed before the re-applied edit (`AssertionError` at line 17), passes after (`1 passed in 0.10s`).
- Suite: `uv run pytest -q` — `1334 passed, 6 deselected, 1 xfailed, 1 warning in 282.19s (0:04:42)`
- Real run: the 3 Stop hooks wired in `.claude/settings.json` (`stop_review_reminder.py`, `stop_auto_mode_check.py`, `stop_auto_verify.py`) and `pre_bash_block_unsafe_merge.py`, each fed a sample hook event — all printed nothing and exited 0.
**Files:** 37 modified kit files + new `.claude/hooks/lib/auto_mode.py`, `.claude/hooks/lib/verify_record.py`, `.claude/hooks/stop_auto_mode_check.py`, `.claude/hooks/stop_auto_verify.py`, `.claude/update-log.md`, `docs/claude-md/tracks.md`, `skills/resolve-question/`, `templates/MINIMAL_LOG_template.md`, `templates/general-agent-template.md`; deleted `agents/general-agent-template.md`; `tests/test_kit_local_edits.py`, `tasks/TASK_GUIDE_HUN-205.md`, `tasks/MINIMAL_LOG.md`
**Not done:** merge and `/verify` (the user decides); `.claude/verify-runs/` is not gitignored (left as is)

## HUN-195 — kit_findings: a finding needs a gap of at least 5% to carry a habit · minimal
**Asked:** "Yes, at least 5% (Recommended)" — answer to: "The first real findings show small gaps (3.6% to 9.4%) on 12 to 24 kit sessions. Should a finding need a minimum gap before it carries a habit?"
**Decisions:**
- Fixed constant `kitperf.MIN_GAP_PCT = 5.0`, not a config key — the owner set one number; no speculative setting.
- The gap is checked on the rounded `delta_pct` (the number the text shows) — what the reader sees decides.
- A better comparison under 5 % goes to `other` with `habit` null — keeps every comparison visible, as FR-063 requires.
- PRD FR-063, `PROJECT_SPEC.md` (Habit, Kit performance) and the MCP tool description name the 5 % rule.
**Checked:**
- New test `test_a_better_gap_under_5_percent_goes_to_other_without_a_habit` (gaps −4.0 / −4.5 / −5.0 %) — failed before the change (`Left contains one more item: {... 'delta_pct': -4.0 ...}`), passes after.
- Suite: `uv run pytest -q` — `1239 passed, 2 skipped, 6 deselected, 1 xfailed, 1 warning in 165.23s`
- Real run: `EASY_PERSONAL_HOME=<v8 store copy> uv run easy-personal kit-findings` (2026-11-03 03:47 UTC) — printed 1 finding with a habit (easy-ui +9.4 % good results, 12 vs 21), then 7 `other` lines; easy-context −4.4 %, easy-ui −3.6 % and easy-memory −1.2 % moved to `other`.
**Files:** `src/easy_personal/core/kitperf.py`, `src/easy_personal/surfaces/mcp.py`, `tests/core/test_kitperf.py`, `PRD.md`, `PROJECT_SPEC.md`
**Not done:** merge (the user decides)
