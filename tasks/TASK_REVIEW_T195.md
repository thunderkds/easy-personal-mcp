# TASK_REVIEW — T195: A session started by another session is shown under it

> Sibling of `tasks/TASK_GUIDE_T195.md`. Reviewer: fresh context, commit `2b29a2e76d73c8dbbfe8872865858abd17dd58e3`, diff `main...2b29a2e7`, worktree `wt-T195`.
> Note: `agents/reviewer.md` is not in this worktree (the branch predates it); I read it from the main checkout.

## Verdict: PASS (with P2/P3 findings, none blocking)

All 8 Acceptance Criteria hold. Rust (core 703 tests, app 1023), web (2572), build, fmt and clippy are green. The page was run in an isolated rig and shows the expected rows at 1280 and 375 px. One negative-case gap (the `via` check is not proven by any test) and a few edge notes are below.

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/core/tests/live_parent.rs` (4 tests: AC1, 2, 3); `rust/crates/app/src/transcript_route.rs` `a_past_page_names_the_session_that_started_each_one` (AC6); `web/src/Parents.test.jsx` (AC4, 5, 6); `web/src/TodayView.test.jsx`, `web/src/StatusChips.test.jsx` (AC7). See P2-1 for one uncovered branch. |
| Verification command run | ☑ pass | `cargo test -p easy-personal-core --no-fail-fast`: exit 0, 703 passed, 0 failed (live_parent: `running 4 tests ... 4 passed`). `cargo test -p easy-personal-rs --no-fail-fast`: exit 0, 1023 passed, 0 failed (`transcript_route::tests::a_past_page_names_the_session_that_started_each_one ... ok`). `npx vitest run`: `Test Files 72 passed (72)`, `Tests 2572 passed (2572)`. `npm run build`: `✓ built in 266ms` (chunk-size warning only, pre-existing). A first core run without `--no-fail-fast` stopped at `jobs_parity::every_jobs_case_equals_python...` (systemd source "no data" under load, 9 s test, unrelated to this diff, passed on the next run). |
| Negative cases hold | ☑ pass | Mutation 1 (`LiveView.jsx` `runningCount` filter replaced by `true`): `× T195: a session that a running session started is part of it...` (StatusChips) and `× T195: ... not one more running session` (TodayView), `2 failed \| 35 passed`. Mutation 2 (`live.rs` `parent_of`: the `via == "subprocess"` condition removed): `live_parent` still `4 passed`, so the mutation SURVIVED (P2-1). Both restored with `git checkout`; `git status --short` shows only `?? .cargo/` (untracked, present before). |
| verify | ☐ pass / ☐ fail / ☐ N/A | left for the auto verify hook |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Read the whole diff (16 files). Traced `parse_line` / `publish` / `warm` / `snapshot` in `live.rs`, `SESSION_KEYS` in `live_feed.rs`, `past()`/`attach_parents` and its root check in `transcript_route.rs`, the past query in `sessions.rs`, and the web consumers of `isIdle` (`StatusChips`, `TodayView`, `LiveView`). Skipped: unrelated views, usage figures, tray/alerts (out of scope in the guide). |
| Full smoke suite still green (no regression) | ☑ pass | Counts above; the Python parity goldens (`rust/parity/*`) are unchanged: `git diff --stat main...HEAD -- rust/parity` is empty, and the `live_feed` golden test removes `agents` and asserts `parent_session == null` before comparing. `cargo fmt --all -- --check` rc 0; `cargo clippy -p easy-personal-core -p easy-personal-rs --all-targets` finished with no warnings. |
| **Companion score (easy-verifier)** | ☑ N/A | not run in this review |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | Rig `/tmp/t195-review` (own folder, port 9487, temp HOME / EASY_PERSONAL_HOME / EASY_PERSONAL_AGENT_ROOT, `PATH=/usr/bin:/bin`, `EASY_PERSONAL_HERDR=off`, no real easy-brain). Screenshots `/tmp/t195-review/Live-1280.png`, `Live-375.png`, `Past-1280.png`, `Past-375.png`. Children are indented under the parent with a "started by <name>" line; the unlisted parent shows `started by de9e66a7`. |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | New CSS uses existing tokens only: `var(--space-4)`, `var(--fs-label)`, `var(--color-muted)` (`web/src/app.css:755-756`). |
| **UI: Responsiveness at target viewports** | ☑ pass | 1280 and 375 px, Live and Past: script printed `overflow: false` for all four. |

## Acceptance criteria

| # | Criterion | Status | Evidence |
|---|-----------|--------|----------|
| 1 | `subprocess` record with `started` = own id gives `parent_session`; a snapshot is sent when the session first appears | ☑ pass | `live_parent::a_child_process_session_names_the_session_that_started_it` (asserts `state_version` moves; record read before the session exists, "late" case). `live.rs` `set_parent` and the new-session bump in `publish`. Rig: live rows show "started by coupdeharbor". |
| 2 | compact, clear, unknown/null id, other `started`, self id, malformed give none; last valid wins | ☑ pass, one gap | `only_a_subprocess_entry_about_the_session_itself_is_a_parent` (12 refused shapes, plus the "last" case giving `two`). The `via` test is not independently proven: P2-1. |
| 3 | After restart (warm replay) parent is known, also with the window past the head | ☑ pass | `a_restart_keeps_the_parent_also_when_the_replay_starts_after_the_head` (sparse hole larger than `WARM_MAX_BYTES`); `live.rs:1505-1508` reads the head first. |
| 4 | Live: child straight after parent, indented, "started by", grandchild in the family, family ordered by most urgent then newest | ☑ pass | `Parents.test.jsx` (`a child that needs the owner brings its family to the top`, nest tests). Rig Live 1280/375: `45e23e4c` then `> 29651d1b`, `> 77aa77aa`, `> 4a49f238`. |
| 5 | Child whose parent is not listed is a normal row saying who started it (name, else short id) | ☑ pass | Test `a child whose parent is not listed, or is in the group of another account...`; rig: `ee55ff66 wt-T191 started by de9e66a7`. |
| 6 | `GET /api/sessions/past` gives `parent_session`/null, read only from a file under a confirmed account's folder; drawn under its parent when both loaded | ☑ pass | `a_past_page_names_the_session_that_started_each_one` (kid, sub-agent path, stray file outside root = null, missing file = null, unknown id = null). Rig: the API printed `29651d1b 45e23e4c-...`, `aa11bb22 None`; Past list indents the same rows. The root check (`is_inside`: absolute, `.jsonl`, canonical dir under a confirmed root; file opened `O_NOFOLLOW` by `open_regular`) is the same rule as `past()`. |
| 7 | "N running" and "N active" skip a child while its parent runs; a child of a quiet parent counts | ☑ pass | `TodayView.test.jsx` (3 running), `StatusChips.test.jsx` (2 active); both fail under mutation 1. Rig: 9 busy sessions, top bar "4 active" (see P3-1 for the 2-loop case). |
| 8 | Existing Rust and web tests pass; Python parity goldens unchanged | ☑ pass | Counts above; `rust/parity` not in the diff. |

Edge Case Checklist from the guide: record before the first creating record, no `timestamp`: covered ("late"). Cycle must not hang: `Parents.test.jsx` loop cases and rig cycA/cycB render as normal rows. Held rows keep their place: `nest(..., keep=true)` test. Child needing the owner not buried: covered. Row pointing outside account folders not opened: covered (`stray`).

## Findings

### P0 / P1

None.

### P2

- **P2-1. The `via == "subprocess"` condition is not proven by any test.** `rust/crates/core/src/live.rs:555-562` (`parent_of`). I removed that condition: `live_parent` still passed (4 of 4). Every refused `compact` / `clear` fixture in `rust/crates/core/tests/live_parent.rs` (`only_a_subprocess_entry_about_the_session_itself_is_a_parent`) has no `started`, so the `started == own id` check refuses it first. AC2 names compact and clear as separate refusals. If Claude Code ever writes `started` on a `clear` entry (id = the session before), the app would draw the session under a session that only preceded it, and no test would notice. Fix: add fixtures `{"type":"claude_code_session","id":"old","via":"clear","started":"s"}` and the same with `compact`, `id: "x"`.

### P3

- **P3-1. `runningCount` counts a loop of running sessions as 0.** `web/src/LiveView.jsx:93-96`. For sessions A and B that each name the other as parent, both are busy and both have a busy parent, so neither counts. Rig: 9 busy sessions, "4 active" (expected 6 with the 3 real children removed; the two loop sessions are lost). Their rows are drawn as normal rows, so the count disagrees with the list. Claude Code wrote no cycle in 510 transcripts, so this is a theoretical case; the guide's "a cycle must not hang" is met. A cheap fix is to reuse `rootOf` from `parents.js`.
- **P3-2. A grandchild stands flat in the family, before its direct parent in the rig.** Rig order: `45e23e4c`, `> 29651d1b`, `> 77aa77aa grand` ("started by wt-T007"), `> 4a49f238 wt-T007`. Allowed by AC4 ("same family"), but the label can name a row that stands below it, and two sessions with the same project name make it ambiguous. Not a defect against the guide.
- **P3-3. `LiveTail.parents` is never pruned.** `rust/crates/core/src/live.rs:1158`, set in `set_parent`. `sessions` is pruned in `evaluate` (`:1798`), `parents` is not. It holds one short pair per child session for the life of the process, so growth is slow and small. A session returning after a prune also gets one extra snapshot bump (`:1642`), which is harmless.
- **P3-4. Past `parent_session` costs one SQL lookup and one file open per row (up to 50) on each page request.** `transcript_route.rs` `attach_parents`. The query uses `events_ts_message (ts_utc, ...)`, and only 16 lines are read per file, so it is bounded; I did not time it on a large store. Noted only because the guide's cut list does not mention the cost.
- **P3-5. The guide's Completion Checklist boxes are still unticked** (`tasks/TASK_GUIDE_T195.md`), and the guide's Demonstration block points at this file with no BEFORE/AFTER pair. The UI look was done by the implementer (`/tmp/t195/*.png`) and repeated here. The implementer's tick marks and the Supervisor's Demonstration need filling before close-out.

No `Outside the list:` line in the commit: the only commit is `2b29a2e7`, which touches 16 files, all from the guide's predicted list plus `web/src/StatusChips.jsx` and `StatusChips.test.jsx` (the "N active" count, required by AC7). No acceptance criterion was changed (the guide is added by this commit, not edited).

## Commands run

All from `/home/hungnguyenhuu/workspace/pets/hungnguyen111/wt-T195`.

- `python3 scripts/agent_ws.py run -- cargo test --manifest-path rust/Cargo.toml -j 4 -p easy-personal-core --no-fail-fast`: exit 0, 703 passed, 0 failed.
- `python3 scripts/agent_ws.py run -- cargo test --manifest-path rust/Cargo.toml -j 4 -p easy-personal-rs --no-fail-fast`: exit 0, 1023 passed, 0 failed.
- `cd web && npx vitest run`: 72 files, 2572 tests passed. `npm run build`: built.
- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check`: rc 0. `cargo clippy ... -p easy-personal-core -p easy-personal-rs --all-targets`: no warnings.
- Mutations (restored; `git status --short` afterwards: `?? .cargo/` only): see Evidence, "Negative cases hold".
- Rig `bash /tmp/t195-review/run.sh` (own server and Chrome, both stopped by the script): output quoted in the rows above.

## Review 2 (delta `2b29a2e7..787000f2`)

Verdict: **pass**. P2-1 is closed. No new finding.

- `git diff --stat 2b29a2e7..787000f2 -- . ':!tasks'`: one file, `rust/crates/core/tests/live_parent.rs | 2 ++`. Product code (`rust/crates/core/src/live.rs`, `web/`) is unchanged. The other change is this review file.
- The two added fixtures, in `only_a_subprocess_entry_about_the_session_itself_is_a_parent`: `{"id":"x","via":"compact","started":"s"}` and `{"id":"x","via":"clear","started":"s"}`. Both carry `started` equal to the session, so only the `via` check can refuse them.
- Mutation: deleted the line `&& e.get("via").as_str() == Some(b"subprocess")` in `parent_of` (`live.rs`), ran the test:
  ```
  thread 'only_a_subprocess_entry_about_the_session_itself_is_a_parent' panicked at crates/core/tests/live_parent.rs:172:9:
  assertion `left == right` failed: [{"id":"x","started":"s","type":"claude_code_session","via":"compact"}]
    left: String("x")
   right: Null
  test result: FAILED. 3 passed; 1 failed
  ```
- Restore: `git checkout -- rust/crates/core/src/live.rs`; `git status --short` shows `?? .cargo/` only. Rerun: `test result: ok. 4 passed; 0 failed`.
- Command: `python3 scripts/agent_ws.py run -- cargo test --manifest-path rust/Cargo.toml -j 4 -p easy-personal-core --test live_parent`. The full suites were not rerun, as asked.
- P3-1 to P3-5 from review 1 stay open as written.
