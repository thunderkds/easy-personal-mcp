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
