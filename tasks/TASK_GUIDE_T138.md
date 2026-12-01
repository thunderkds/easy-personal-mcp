# TASK_GUIDE — T138: Workflow tab: "time on this step" starts only when the step shown changes
**Date**: 2026-12-01
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P2
**Assigned agent**: Supervisor
**Agent guide**: `agents/backend.md`

> Read relevant files from `docs/legacy/` before making any code changes. (This repo has no `docs/legacy/`; its sources of truth are `PROJECT_SPEC.md`, `rust/PROJECT_SPEC.md`, `PRD.md` and `docs/ddr/`.)

## Mandatory Startup (Do Not Skip)
1. `PRD.md` FR-118 ("the time it has taken: from the first call of that agent at that node")
2. `tasks/TASK_REVIEW_T113.md` § Fourth review (R1 with its three exact inputs, R2-R5) and § Auto decisions item 17
3. `memory/decisions.md` 2026-11-27 "T113 merged ... time at a node is a known gap (T138)"
4. `rust/crates/core/src/live.rs`: `Stay`, `at_node_since`, `stage_stay`, the `Why` causes and the `first_ts` of an agent row (around lines 870-960 and 1717-1830 on `main` `4ba2d6d`)
5. `rust/crates/core/tests/live_placement.rs`, `rust/crates/core/tests/live_parity.rs`

## Requirement (Pillar 1 — Adapt the requirement)
Owner 2026-11-27, at the T113 merge: "Merge, fix timing later". T113 fourth review R1 (P1, waived for that merge): the time at a node restarts when the thing that places the row changes but the node does not.

**Restated intent**:
> An agent row's "time on this step" starts at the first call of that agent at the node shown, and restarts only when the node shown changes, whichever cause (type, session stage, own stage) places the row. Live tail and a warm restart give the same time.

**Out of scope**: placement on the owner's own flows (T139); which step an agent is placed on (FR-118's rule stays); a stored history of stage changes (PRD § Not in scope); the page drawing.

**Requirement Refs**: FR-118

### Requirement Fidelity Gate (sign off BEFORE implementation)
- [x] Restated intent confirmed to match the user's request — auto (Supervisor), from the owner's waiver and R1
- [x] Domain terms align with `PROJECT_SPEC.md` glossary
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] All Requirement Refs exist in `PRD.md` and are covered

## Dependencies & Reachability
**Depends on**: T113
**Entry point**: `GET /api/live` snapshot, `agents[].first_ts`

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | The three R1 inputs keep their first start: Stage 3 row `first_ts` 00:01 after the `tdd` Skill at 10:00; Stage 4 row 00:05 after the `code-review` Skill at 08:00; main-session Stage 4 row 00:05 after `security-review` at 08:00. Tests in `live_placement.rs`, live and restart | "restarts only when the node shown changes" |
| 2 | A change of node still restarts the time (the existing T113 cases stay green) | "restarts only when the node shown changes" |
| 3 | R2: a sub-agent whose `agentType` meta file arrives after its first call gives the same time live and after restart (input in R2), or the case is recorded in FR-118 as an accepted limit with the owner's yes | "Live tail and a warm restart give the same time" |
| 4 | R3: one test each for the time of the `Why::SessionStage` and `Why::SessionCall` fallbacks, one of them on easy-kit; each fails on the R3 mutant | "whichever cause places the row" |
| 5 | Unchanged: a row's step, the 5-minute working filter, one `state_version` move per row or step change and none without one | "Out of scope" |

R4 and R5 (P3) need no change; record them in the review record as known limits unless the fix closes them anyway.

## Approach
Keep the start per (stream, node) in stream state, not per cause: when the newly chosen cause gives the same node the row already stood on, keep the earlier start. Stream state, so a warm replay builds the same value. Write the R1 tests first (red on `main`), then the fix, then R2 and R3.

## Files to change (predicted)
| File | Change |
|------|--------|
| `rust/crates/core/src/live.rs` | start per node kept across a change of cause |
| `rust/crates/core/tests/live_placement.rs` | R1 cases, R3 cases, live and restart |
| `rust/crates/core/tests/live_parity.rs` | R2 case, if fixed |
| `PRD.md` | FR-118 only if R2 becomes an accepted limit |

## Files must NOT touch
| File | Reason |
|------|--------|
| any real `~/.claude*` file, `.claude/settings*.json`, `.claude/hooks/` | DDR-0001; kernel-owned |
| `rust/crates/core/src/workflow.rs` placement rule (`place`) | which step is chosen stays as FR-118 says |
| `web/src/WorkflowView.jsx` | the page shows `first_ts` as sent |

## Evaluation & Acceptance
### Success Criteria
| # | Given | Expect | How it's checked |
|---|-------|--------|------------------|
| 1 | each R1 input | `first_ts` unchanged at the last record | automated test, red on `main` first |
| 2 | each case, live then restart | equal rows | automated test |

### Verification Command
```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py)
```

## Completion checklist
- [ ] Implementation done
- [ ] Lint passes
- [ ] Tests pass
- [ ] Smoke test confirmed
- [ ] `docs/` updated (PRD only if needed)
- [ ] `memory/` updated (Supervisor)
- [ ] TASK_GUIDE marked complete

## Questions Log
