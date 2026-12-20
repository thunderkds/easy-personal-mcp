# TASK_REVIEW — T191: Limit-pace and runaway-session alerts

> Sibling of `tasks/TASK_GUIDE_T191.md`. Reviewer: T191, fresh context, commit `501a715880d36b48ceaf94c5cb7f62fd2f662b9d`, diff against `7767b51e`. Date 2026-12-20.

**Verdict: FAIL (conditional).** The code is correct on every edge the review was asked to attack, and all tests and clippy are green. It fails on one process finding (P1: an Acceptance Criterion was edited in the implementation commit with no `Outside the list:` line) and on one missing required check (P2: Success Criterion 5, the `GET /api/alerts` integration test, does not exist). Both are cheap to close. A third finding (P2) is a noise problem in the pace math.

---

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☐ fail (partial) | `rust/crates/app/src/alerts.rs` (10 new tests: `a_fast_climb_raises_one_pace_alert`, `a_climb_that_ends_after_the_reset_raises_nothing`, `flat_low_short_or_high_raises_no_pace_alert`, `no_reset_time_means_within_one_hour`, `pace_rearms_after_a_reset_and_counts_a_round_once`, `a_missing_reading_changes_nothing`, `a_runaway_session_alerts_at_each_thousand`, `a_runaway_is_told_once_per_thousand`, `a_runaway_text_drops_a_secret_project`, `popup_groups_the_new_kinds`); `rust/crates/core/src/limits_watch.rs` (`a_round_carries_the_reset_times`). Missing: Success Criterion 5 (integration test of `GET /api/alerts`), and a pause test for the new kinds (AC 7, second half). See P2-1. |
| Verification command run | ☑ pass | `cd rust && CARGO_TARGET_DIR=$PWD/target-review cargo test -p easy-personal-core -p easy-personal-rs` -> exit 0, 1,707 `test ... ok` lines, no `FAILED`, no non-zero `failed;` count. Includes all 11 new tests, the 41 `tray::tests` (tray.rs compiles under `cfg(test)`, so the new `LimitPercents` fields and the `..Default::default()` literal compile) and every pre-existing alerts pin test. `cargo clippy --workspace --all-targets -- -D warnings` -> `Finished dev profile`, no warning, exit 0. (Run with an own on-disk target folder: the tmpfs quota is exhausted; the agent-ws wrapper was not used.) |
| Negative cases hold | ☑ pass | Read, not mutated: flat 70 %, climb under 50 %, 8 min of readings, a climb through 90 % (plan_limit speaks, pace silent), reset 10 min away, 999->1,001->1,500->2,000 calls, secret project name, stale reading, same round x12 are each asserted by a test above. No code was edited by the reviewer, so there is no mutation diff. A Python re-implementation of `full_in` (scratchpad, not committed) reproduced the P2-2 noise case. |
| verify | ☐ pass / ☐ fail / ☐ N/A | left for the auto verify hook |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Read: the whole diff (alerts.rs, accounts.rs, limits_watch.rs, tray.rs, PRD.md, README.md, three guides), `cross`, `clean`, `safe`, `short_id`, `tick`, `sessions`, `Round`, `LimitPercents`, `live.rs` `snapshot`, `limits()`. Not reviewed: web/ (T193's), herdr sink (T192), Python app. Only `tray.rs` test code builds `LimitPercents` outside alerts.rs (grep of `LimitPercents {`). |
| Full smoke suite still green (no regression) | ☑ pass | Same run as above: `easy-personal-core` and `easy-personal-rs` crates, all test binaries. Other workspace crates were not run (not touched). `window` feature not built (needs WebKit packages); `tray.rs` is `#[cfg(any(feature = "window", test))]` and no non-test code in it builds `LimitPercents`. |
| **Companion score (easy-verifier)** | ☑ N/A | not run |
| **UI rows** | ☑ N/A | no UI change (the web page is T193) |

## Acceptance Criteria

| # | Verdict | Evidence |
|---|---------|----------|
| 1 | pass | `accounts.rs:341-348` adds `five_h_resets`, `seven_d_resets` (epoch seconds, `None` for a stale window or no time), read from the same file; `limits_watch.rs` test `a_round_carries_the_reset_times` covers fresh, stale, no-time. |
| 2 | pass | `alerts.rs:397-445` (`pace`) and `486-505` (`full_in`): 30 min buffer, 10 min minimum span, 50 <= use < 90, projection before reset, fallback 1 h / 24 h. Tests 1-3 of the guide table all present and green. |
| 3 | pass, with P1-1 | Text matches `5-hour limit at 60 %: full in about 40 min at this pace, resets in 3 h 2 min (account 1, 3 sessions active)` exactly (test). The AC text was changed by the implementation commit: see P1-1. |
| 4 | pass | `cross(.., trigger, !before \|\| v < PACE_FROM)` (`:429`); a stale (None) window hits `continue` before touching buffer or key; test `a_missing_reading_changes_nothing`. |
| 5 | pass | `alerts.rs:283-305`; test `a_runaway_session_alerts_at_each_thousand` (1,001 and 2,000 only, `open` carries the full id). Once per tier survives leave/return within 1 h (`a_runaway_is_told_once_per_thousand`). |
| 6 | pass | Pace text holds only fixed words, numbers and the account id. Runaway text: `id` through `short_id`/`safe`/`is_secret`, project through `clean` (`is_secret` on both the cut and the raw text), calls through `thousands`; secret project dropped (test). |
| 7 | pass (pause untested) | `popup` groups 4 and 5 with the right words (test). Pause is the engine-wide `paused` branch in `tick`, which is kind-blind, so it holds by construction; no test names the new kinds. |
| 8 | pass | tests and clippy above. |

## Attack points the requester named

| Point | Result |
|-------|--------|
| `den = 0` | Safe. `full_in` returns `None` first when the span is under 10 min, which excludes one reading and equal times; the final `(den > 0.0 && slope > 0.0).then(..)` also guards a NaN slope (the division happens before the guard, but the result is never used when `den == 0`). Equal times cannot enter: `readings.back().is_none_or(\|&(t,_)\| at > t)` admits strictly increasing times only. |
| Reset drop | A reading 20 or more points under the previous one clears the buffer (`:417`), then the new reading is pushed; tested by `pace_rearms_after_a_reset_and_counts_a_round_once` (60 -> 3). Gaps: P3-1. |
| Dedupe of the same round | Safe: strictly newer `round.t` only (`:416`); the 12-looks-of-one-round test shows one reading. Sub-case: a backwards clock step: P3-2. |
| Hysteresis (`cross`) | Re-arms only on `!before \|\| v < 50`. At use >= 90 with a rising line the key stays tripped (plan_limit speaks, no double alert); the key is re-armed by the next reset. No margin, so a line sitting on the reset boundary can flap: P2-2. |
| Unbounded growth | `runaway`: pruned each `sessions()` call for entries unseen > 1 h (`:357`); sessions seen in the same call are refreshed first, so a clock jump cannot drop live ones. `pace`: one deque per account and window, each pruned to 30 min on push (about 30 entries at one round a minute); keys of a removed account stay (P3-3). `tripped` gains at most 2 keys per account. |
| NFR-002 | Pass, see AC 6. The runaway `session` field is `None` and the text says `A session` when the id is not a safe label. |
| Popup grouping | Pass (`popup_groups_the_new_kinds`); a single waiting alert opens its session (`open`), a pace alert has `open: None`. |
| `tray.rs` with the new fields | Compiles and its 41 tests pass; the literal uses `..Default::default()` and `LimitPercents` now derives `Default`. |

## Findings

### P1
- **P1-1: an Acceptance Criterion was changed in the implementation commit, with no `Outside the list:` line.** `tasks/TASK_GUIDE_T191.md` AC 3 (diff against `7767b51e`): "live sessions with a record in the last 2 min ... `5-hour limit at 62 %: ... resets in 2 h 10 min (3 sessions working)`" became "the account, and the number of live sessions (the live snapshot: a record in the last 5 min) ... `(account 1, 3 sessions active)`". The commit message `501a7158` has no `Outside the list:` line and no reason. The new wording is the one that matches the code (`alerts.rs:245` counts `live["sessions"]`, whose window is `ACTIVE_WINDOW_S = 300`, `live.rs:57`), and the requirement text itself says "the live snapshot", so the change is defensible; but the reviewer rule is that the reason must be stated, and the Supervisor, not the implementer, owns the criterion. Action: the Supervisor ratifies the AC 3 wording on the record (or reverts it and says what 2 min needs), and says so in the merge note. Not a code defect.

### P2
- **P2-1: Success Criterion 5 has no test.** The guide's table row 5 requires an integration test: `GET /api/alerts` on a server with a fake limits file and a fake transcript lists the new kinds. The diff has no change under `rust/crates/app/tests/` or in any route test. Everything is proved at `Engine::tick` level only, so the path sampler -> `LimitPercents` reset read -> engine -> `/api/alerts` JSON (including the `session` field of a runaway alert) is not exercised end to end. Also no test that pause stops the new kinds' popups but not the list (AC 7). Action: add the test, or have the Supervisor cut it on the record.
- **P2-2: pace is noisy on whole-number readings, and can alert again about every 30 min.** `full_in` (`alerts.rs:486-505`) fits a line to at most 30 min of readings, and the 7-day window moves in whole points. Simulated (Python re-implementation of `full_in`, one reading a minute, 7-day use 60 % flat for 20 min, then one step to 61 %, reset in 72 h): it returns about 14.7 h to full, which is before the reset, so the alert reads "7-day limit at 61 %: full in about 14 h 39 min at this pace, resets in 3 d 0 h". Thirty minutes later the step has left the buffer, the slope is 0, `before` is false, the key re-arms (`:429`), and the next single step raises it again. This is as the guide defines the rule (AC 2 and 4), so it is not a deviation, but the user-visible result is a stream of alarmist 7-day alerts on ordinary use. Whether `used_percentage` is whole in the real snapshot was not checked (the test fixture uses `42.5`). Suggested, not required: for the pace, require the span of readings to be longer for the 7-day window, or a minimum rise (for example 2 points) in the buffer, or a re-arm margin. Supervisor's call; it is a taste decision about alert volume.

### P3
- **P3-1: reset detection is only the 20-point drop.** The guide's edge case says "Reset passed during the buffer: buffer cleared". A reset from a low value (for example 15 -> 0) is not a 20-point drop, so the old readings stay and under-estimate the slope of the next climb for up to 30 min. The reset time moving forward (`five_h_resets` of the new reading later than the old by more than a few minutes) would catch every reset. Low impact: use is under 50 % then.
- **P3-2: a backwards wall-clock step blinds pace.** `readings.back().is_none_or(|&(t,_)| at > t)` (`:416`) ignores every round older than the newest buffered one, so after a clock step back by N minutes no reading is added for N minutes. `round.t` is wall-clock (`limits_watch.rs:34`). Clearing the buffer when `at < back.t` would fix it. Rare.
- **P3-3: pace and `tripped` keys of a deleted account stay for the life of the process.** Bounded by accounts ever seen x 2 windows; a deque of a removed account is never pruned because it is pruned only on push. Negligible.
- **P3-4: at app start every live session already past 1,000 calls raises one runaway alert.** `self.runaway` is empty at start, so the first look tells the current tier of each (the test `a_runaway_is_told_once_per_thousand` pins one alert for 3,666, not three). With 64 sessions over 500 calls a month this can be several popups on each start (they are summed into one popup by the existing 10 s rule). The guide says "keep the highest tier seen while the engine runs", so this is as specified; mention it so the owner is not surprised.
- **P3-5: "sessions active" counts every listed session.** `live["sessions"]` also lists sessions with an open call or in your turn that wrote nothing for 5 min (`live.rs:1268-1272`), so the count can exceed "a record in the last 5 min". Wording of the text ("active") is slightly generous. Informational.

## Demonstration

Not captured: the change is Rust engine code driven by the sampler and a live transcript; the unit tests above are the observable. The guide's `Moved` note defers it to this file; the Supervisor's `verify` step owns the real-run capture (a fake-HOME server, never the real easy-brain).

**BEFORE**: `Engine::tick` in `7767b51e` raised `plan_limit` at >= 90 % only; no `limit_pace` or `session_runaway` kind existed (`alerts.rs` doc line: "`session_waiting`, `session_failing`, `session_your_turn`, `plan_limit`, `disk`, `ram` or `battery`").

**AFTER**: `501a7158`: test `a_fast_climb_raises_one_pace_alert` asserts `5-hour limit at 60 %: full in about 40 min at this pace, resets in 3 h 2 min (account 1, 3 sessions active)`; `a_runaway_session_alerts_at_each_thousand` asserts `Session ab12cd34 in orderly: 1,001 tool calls` and `... 2,000 tool calls`.

**DELTA**: the alert list warns before a plan limit is hit and when a live session passes each 1,000 tool calls.

**WITNESS**: Reviewer T191, 2026-12-20, `cargo test` and `cargo clippy` runs above.

---

# Review 2

> Reviewer: T191 (fresh context), commit `c930d0420c6a1ee3d1ced6c85d2c8f6e8f32b4ae`, diff `git diff 09e7403b c930d042` (PRD.md, `alerts.rs`, the guide's Amendments). Date 2026-12-20.

**Verdict: PASS.** All three findings of review 1 are closed (P1-1 on the record, P2-1 by a recorded cut plus an engine pause test, P2-2 by `PACE_MIN_RISE`), and T192's P2-1 (burst at app start) is fixed. Tests and clippy are green. Four P3 notes remain; none blocks the merge.

## Evidence (review 2)

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| New/changed tests | ☑ pass | `rust/crates/app/src/alerts.rs`: new `a_single_whole_point_step_is_not_a_pace`, `pause_keeps_the_new_kinds_in_the_list_only`; adjusted `a_runaway_is_told_once_per_thousand`, `a_runaway_text_drops_a_secret_project`. |
| Verification command run | ☑ pass | Own folder `rust/target-review2`, `RUSTC_WRAPPER=`, `-j 2` (memory). `cargo test -p easy-personal-core --lib` -> `test result: ok. 203 passed; 0 failed`. `easy-personal-rs` bin test binary run with `--skip term_session` -> `test result: ok. 606 passed; 0 failed; 14 filtered out; finished in 49.53s` (alerts: 49 ok, as the commit message says). `cargo clippy -p easy-personal-rs -p easy-personal-core --all-targets -- -D warnings` -> `Finished dev profile`, no warning. **Not run:** the 14 `term_session::tests` (pty tests): started detached with no controlling terminal they hang (7 sat past 60 s, `has been running for over 60 seconds`) and I killed my own run; the file is not in the diff, and review 1 ran the same tests green (1,707 `ok`, no `FAILED`). Integration tests under `crates/*/tests/` and the other workspace crates were not rerun (diff touches `alerts.rs` test and code only). |
| Negative cases hold (mutation) | ☑ pass | Temporary edit of `alerts.rs` (`PACE_MIN_RISE = 0.0` and `if step >= 1` without `live_seen`; `git diff --stat`: 1 file, 2 insertions, 2 deletions), `cargo test alerts::` -> `a_runaway_is_told_once_per_thousand ... FAILED`, `a_single_whole_point_step_is_not_a_pace ... FAILED: one step of 1 point`, `47 passed; 2 failed`. Reverted with `git checkout`; tree clean. So both new guards are pinned. `pause_keeps_the_new_kinds_in_the_list_only` and the secret test do not depend on either guard (see P3-4). |
| verify | ☐ pass / ☐ fail / ☑ N/A | left for the auto verify hook |
| Blast radius | ☑ pass | Read: whole diff, `Engine::tick`, `sessions`, `pace`, `full_in`, `cross`, `start_every`, `live_feed::LiveFeed::start`, `Sampler::start`, `LiveTail::poll_store/scan`, `Alert::json`. Not reviewed: web/, herdr sink (T192), Python app. |

## Attack points

| Point | Result |
|-------|--------|
| `PACE_MIN_RISE`: first vs last, dip-then-rise | Sound. `full_in` (`alerts.rs:494-497`) compares the last reading with the front of the 30 min buffer. Plan-limit use only rises inside a window, and a reset drop of 20 points or more clears the buffer, so first-vs-last is the net rise. A dip then a rise (60 -> 58 -> 61) has net rise 1 and stays silent (the safe side); a rise then a small fall can only under-count. It also needs a positive least-squares slope, so a net rise cannot hide a falling line. A dip smaller than 20 points that is NOT a reset (another account's status line, a stale file) is the one way to lose a real climb for up to 30 min; it only costs a missed alert. Boundary: the 3-point test uses a rise of exactly 3 (60 -> 63) and passes (`>= 3`); 2 points is not tested (P3-1). |
| Silent first look (`live_seen`) | Correct for the normal start, with gaps. It is set at the end of the first `sessions()` call, and `sessions()` runs only when `live` is `Some`, so a missing tail (no feed) keeps it false until a snapshot exists (good). In the app the first sampler call is skipped (`first` in `start_every`), the first tick is 5 s after start, and the poll thread polls every 100 ms and holds the tail's lock for a whole step, so the first snapshot already holds the warm replay. Gaps: P3-2 (first snapshot empty or partial), P3-3 (idle session resumed later). A session first seen at 999 on the first look stays armed: told at 1,001 (the guide's table row 4 test passes). |
| Adjusted tests: any assertion weakened? | No. `a_runaway_is_told_once_per_thousand`: the old assertion (one alert at 3,666, none on return) became (nothing at the first look, nothing on return at 3,700, one alert at 4,000); it follows the changed AC and still pins "not told twice for one thousand". `a_runaway_text_drops_a_secret_project`: only a first look at 900 was added; the 1,000 look and its assertions are unchanged. The `session_runaway` 999 -> 1,001 -> 1,500 -> 2,000 test is unchanged. |
| Amendments: cutting the HTTP-level Success Criterion | Acceptable. The template's cut rule (CLAUDE.md, Karpathy table): a cut never narrows an Acceptance Criterion, a pipeline stage or a Hard-Stop Gate. SC 5 is a Success Criterion (a check), not AC 1-8, and AC 7 (pause, list stays) is now covered at engine level. The reason holds: `Alert::json` (`alerts.rs:84`) is kind-blind and `/api/alerts` only returns what `Shared` holds, so no new path exists for the new kinds; the `LimitPercents` reset read is covered in core (`a_round_carries_the_reset_times`). The cut is on the record in the guide with its reason, as review 1 asked. What is left unproved end to end is only "the real sampler hands a `Round` to the engine", which `start_every` shares with `plan_limit`. |
| Amendments: AC3 ratified | Closes P1-1: the reason is stated (live snapshot window `ACTIVE_WINDOW_S` = 300 s; the requirement names the snapshot; a 2 min count needs a second clock) and it is the Supervisor's act. The commit that did the rewording (`501a7158`) still has no `Outside the list:` line, but the amendment, not a commit trailer, is where the guide wants the reason. |
| PRD FR-163 text | Content is right (3-point rise, silent first look). Wording flaw: the sentence "the engine's first look records sessions already past a thousand without an alert, naming the short session id, the project folder and the count" now hangs the "naming ..." clause on the silent first look instead of on the alert (P3-5). |

## Findings

### P1, P2
None.

### P3
- **P3-1: a single 3-point step still raises a pace alert.** Rise is measured over the buffer, not as a rate over time, so one jump of 3 whole points (one big 5-hour or 7-day turn) with the line projecting full before the reset alerts; 30 min later the step leaves the buffer, the key re-arms, and the next jump alerts again. Review 1's exact case (one 1-point step) is fixed; this is the same noise class at a higher size. Also no test at a rise of 2 (the boundary below the minimum). Taste decision on alert volume; the owner's final run will show it.
- **P3-2: `live_seen` is spent by any first snapshot, even an empty one.** `live_seen = true` runs at the end of the first `sessions()` call regardless of how many sessions it listed. If the first snapshot is empty or partial (store not openable or `account_roots` failing for more than the 5 s before the first tick; `poll_store` then does not prime the tail, so the warm replay lands on a later poll), the sessions past 1,000 calls arrive on a later tick with `told == 0` and each alert: the burst T192 P2-1 describes. Narrow (the poll retries every 100 ms), no test. A fix would set `live_seen` only after a snapshot that lists at least one session, or after the tail reports it is primed.
- **P3-3: an idle old session resumed later still alerts at its whole count.** The first look lists only sessions active in the last 300 s, and entries not seen for 1 h are forgotten (`RUNAWAY_FORGET_S`). A session at 3,666 calls that was idle at app start (or gone more than 1 h) and is resumed shows as new with `told == 0` and alerts "3,666 tool calls". It is as specified in review 1's P3-4 (told once per thousand while the engine runs), but the silent first look does not cover it. One alert per resumed old session, not a burst.
- **P3-4: the pause test cannot catch the silent-first-look guard.** `pause_keeps_the_new_kinds_in_the_list_only` looks first at 900, which is silent with or without `live_seen`; the mutation above left it green. Fine for its purpose (pause), noted so nobody reads it as a first-look test.
- **P3-5: FR-163 sentence order** (see the table). Docs only; suggested: "...one alert at each 1,000 tool calls of a live session (the snapshot's `tool_calls`), naming the short session id, the project folder and the count; the engine's first look records sessions already past a thousand without an alert; a click on its popup opens the session (FR-107)."

## Demonstration (review 2)

**BEFORE** (`09e7403b`): `a_runaway_is_told_once_per_thousand` expected `["Session s1 in a: 3,666 tool calls"]` at the first look; a 60 -> 61 % step over 30 min with reset in 72 h was projected as a climb (review 1, P2-2).

**AFTER** (`c930d042`): the same test expects no alert at the first look and one at 4,000; `a_single_whole_point_step_is_not_a_pace` asserts no alert for one 1-point step and `["limit_pace"]` for 3 points in 30 min. Mutation run above: both fail when the guards are removed.

**DELTA**: starting the app no longer pops one runaway alert per old long session, and a one-point move of a whole-percent reading is no longer called a pace.

**WITNESS**: Reviewer T191, 2026-12-20, the test, clippy and mutation runs above.
