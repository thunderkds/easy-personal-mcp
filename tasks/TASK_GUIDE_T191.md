# TASK_GUIDE — T191: Limit-pace and runaway-session alerts (with parallel load)
**Date**: 2026-12-20
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P1 · **Model**: `claude-opus-5-5` (session model)
**Assigned agent**: Supervisor
**Agent guide**: `agents/implementer.md`

---

## Mandatory Startup (Do Not Skip)

Before writing any code:
1. Read `PROJECT_SPEC.md`
2. Read the memory slice in your spawn prompt (`<!-- memory-slice -->`). Read `memory/MEMORY.md` in full only if your work reaches a file, hook, skill or decision the slice does not cover
3. Read this file completely
4. Read `agents/implementer.md`
5. Note the **Complexity Level** above and apply the matching process from the Complexity matrix in `agents/implementer.md`
6. C2: `memory/codebase-map.md` for the `rust/crates/app` layout.

Read relevant files from `docs/legacy/` before making any code changes. (This repo has no `docs/legacy/`; `PROJECT_SPEC.md` stands in.)

---

## Requirement (Pillar 1 — Adapt the requirement)

Owner, 2026-12-20, verbatim: "let do all" and "do all and test in final", which approve the plan from the usability investigation that day. Step 2 of that plan: "Replace the generic rules with three that matter on a subscription. **Limit pace:** 'At this rate you'll hit the 7-day limit on Thursday.' **Runaway now:** a live session whose tool calls or context are growing much faster than usual. **Parallel load:** '4 agents working, 5h limit at 78%.'"

Facts: the alert engine (`rust/crates/app/src/alerts.rs`, T074) already raises *plan limit ≥ 90 %* once per account and window, every 60 s, from the plan-limit round (`limits_watch::Round`). In 30 days, 64 sessions passed 500 tool calls and 26 passed 1,000. The live snapshot gives `tool_calls` per session (replayed from up to 64 MiB of the file).

**Restated intent**:
> The app warns *before* a plan limit is hit, not at 90 %. When a window's use is climbing fast enough to be full before it resets, one alert says when, and how many sessions are working. It also warns once per 1,000 tool calls of a live session ("runaway"). Both go through the existing alert list, popups and pause.

**Out of scope**:
- The weekly `rules.yaml` warnings and the Python app (these are live alerts, Rust app only, like the other alert kinds).
- A context-size measure for runaway (not in the live snapshot; tool calls are). Cut list.
- Sending alerts to herdr (T192).

**Requirement Refs**: FR-096 (plan-limit watch), FR-097 (alert engine), extended by this task. A new FR line is added to `PRD.md`: FR-163.

### Requirement Fidelity Gate (sign off BEFORE implementation)

- [x] Restated intent confirmed to match the user's request (Supervisor, 2026-12-20)
- [x] Domain terms align with `PROJECT_SPEC.md` glossary (*alert*, *plan-limit round*, *live snapshot*)
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] Requirement Refs exist in `PRD.md` (FR-163 added by this task)

---

### Amendments (Supervisor, 2026-12-20, after review 1)

- **AC3 wording ratified.** Commit `501a7158` changed AC3 from "a record in the last 2 min … (3 sessions working)" to "the live snapshot: a record in the last 5 min … (account 1, 3 sessions active)". Reason: the live snapshot lists sessions active in the last 300 s (`ACTIVE_WINDOW_S`), and the Requirement names that snapshot. A 2-min count would need a second clock on `last_ts`. The account is named because the owner has several Claude accounts.
- **AC2 gains a minimum rise.** Review P2-2: the status line writes whole percents (checked in the owner's limits file on 2026-12-20, e.g. `"used_percentage":10`), so a single 1-point step projected a climb. Pace now also needs a rise of at least 3 points over its readings (`PACE_MIN_RISE`).
- **AC5: the first look is silent.** T192 review P2-1: at app start every session already past 1,000 calls raised its own alert (and herdr toast), again at each restart. The engine's first live look now records those sessions without an alert. The next thousand is told.
- **Success Criterion 5 cut (HTTP-level test).** `GET /api/alerts` only lists what `Shared` holds, and that route is covered by the existing alert route tests. A server test would need a fake account in a store plus a fake limits file and transcript, which is a large rig for no new path. The new kinds are covered at `Engine::tick` level (pause included: `pause_keeps_the_new_kinds_in_the_list_only`). The owner's final run checks the running app.

## Dependencies & Reachability

**Depends on**: None
**Entry point**: `limit_pace`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | `LimitPercents` carries each window's reset time (`five_h_resets`, `seven_d_resets`, epoch seconds, `None` when unknown) from the same reader | "before its reset" |
| 2 | Pace: per account and window, the engine keeps the readings of the last 30 min. With ≥ 10 min of readings, use ≥ 50 % and < 90 %, and a rising line whose projection reaches 100 % before the reset (or, reset unknown, within 1 h for 5-hour and 24 h for 7-day), it raises one `limit_pace` alert | "Limit pace" |
| 3 | The pace text names the window, the use, the time to full and the reset, the account, and the number of live sessions (the live snapshot: a record in the last 5 min): `5-hour limit at 60 %: full in about 40 min at this pace, resets in 3 h 2 min (account 1, 3 sessions active)` | "Parallel load" |
| 4 | A pace alert re-arms only when the projection no longer reaches 100 % before the reset, or use drops below 50 %. A missing reading changes nothing | raise once, no flap |
| 5 | Runaway: a live session raises one `session_runaway` alert at 1,000 tool calls, and one more at each next 1,000: `Session ab12cd34 in orderly: 2,000 tool calls`. The popup opens that session (as the other session alerts) | "Runaway now" |
| 6 | Texts follow NFR-002: only fixed words, numbers, the project folder name and the short session id, each free piece through `is_secret` | metadata only |
| 7 | Popups group the new kinds ("2 pace alerts", "1 runaway session"); pause stops their popups but not the list | the existing engine |
| 8 | All Rust tests and clippy pass | no regression |

---

## Evaluation & Acceptance (How we know the agent worked correctly)

### Success Criteria (observable, pass/fail)

| # | Given (input/state) | Expect (output/behavior) | How it's checked |
|---|---------------------|--------------------------|------------------|
| 1 | 5h readings 50→62 % over 12 min, reset in 3 h | one `limit_pace`, text as AC3 | unit test |
| 2 | same climb, reset in 10 min | no alert | unit test |
| 3 | flat 70 % | no alert | unit test |
| 4 | session goes 999 → 1,001 → 1,500 → 2,000 calls | alerts at 1,001 and 2,000 only | unit test |
| 5 | `GET /api/alerts` on a server with a fake limits file and a fake transcript | lists the new kinds | integration test |

### Verification Command (exact, runnable)

```bash
python3 scripts/agent_ws.py run -- cargo test --manifest-path rust/Cargo.toml -p easy-personal-core -p easy-personal-rs alerts
python3 scripts/agent_ws.py run -- cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings
```

### Evidence (filled by reviewer at Stage 4/5)

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T191.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T191.md`.

---

## Approach

**Pattern reference**: `Engine::limits` and `cross()` in `rust/crates/app/src/alerts.rs`: raise once, re-arm by a second condition. `Engine::sessions` for the session id, project name and `open`.
**Vital slice**: two new checks in `Engine::tick`, a 30-min reading buffer per account and window, and the reset times on `LimitPercents`.
**Cut list**: context-size runaway (no data in the snapshot); a configurable threshold (constants first); a per-account "which one is active" choice (every account is watched, as `plan_limit` does).

Pace is a least-squares slope over the buffered readings (percent per second). Time to full = (100 − use) / slope. A reading after a reset (use drops by ≥ 20 points) clears the buffer. Test first, with a fake clock (the engine already takes `now`).

---

## Edge Case Checklist

- [ ] Slope ≤ 0, or fewer than 10 min of readings: no alert
- [ ] Stale window (`None`): buffer kept, nothing raised
- [ ] Reset passed during the buffer: buffer cleared
- [ ] A session that leaves the snapshot and comes back: its tier is not raised twice (keep the highest tier seen while the engine runs, bounded by dropping sessions gone for 1 h)
- [ ] `HashSet`/`HashMap` growth bounded
- [ ] Pin-test pre-flight: tests that list every alert kind or the popup group order (`popup` counts test at `alerts.rs` ~1427)
- [ ] Stale references: README "Recent alerts" text, PRD FR-097 kinds list

---

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/core/src/accounts.rs` | `LimitPercents` reset times |
| `rust/crates/app/src/alerts.rs` | pace and runaway checks, kinds, popup groups, tests |
| `PRD.md` | FR-163 |
| `README.md` | the alert list names the two new kinds |
| Pre-existing pin tests | `LimitPercents { … }` literals in tests; popup group test |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `web/` | T193 |
| `src/easy_personal/sources/claude_code.py`, `rust/crates/core/src/ingest/` | T190 |

---

## Test Plan

Unit tests on `Engine` (fake `now`, fake `Instant`), then the full Rust workspace tests and clippy at the end (owner: "test in final").

---

## Completion Checklist

- [ ] Implementation done
- [ ] Self-review: `Skill({ skill: "code-review" })` run
- [ ] Security review: `Skill({ skill: "security-review" })` run
- [ ] Lint passes
- [ ] Tests written AND pass, output pasted into `tasks/TASK_REVIEW_T191.md`
- [ ] `Skill({ skill: "verify" })` run
- [ ] Supervisor notified: task ready for Stage 4 review
