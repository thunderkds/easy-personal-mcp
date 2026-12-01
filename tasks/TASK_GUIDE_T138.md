# TASK_GUIDE — T138: Workflow tab: "time on this step" starts only when the step shown changes
**Date**: 2026-12-01
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P2
**Assigned agent**: Supervisor
**Agent guide**: `agents/backend.md`

> Read relevant files from `docs/legacy/` before making any code changes. (This repo has no `docs/legacy/`; its sources of truth are `PROJECT_SPEC.md`, `rust/PROJECT_SPEC.md`, `PRD.md` and `docs/ddr/`.)

## Mandatory Startup (Do Not Skip)
1. `PRD.md` FR-118 (line 218)
2. `tasks/TASK_REVIEW_T113.md` § Fourth review (R1-R5) and § Auto decisions 13-17
3. `rust/crates/core/src/live.rs` (`Stay`, `at_node_since`, `agent_of`, `keep_call`, `agent_rows`), `rust/crates/core/src/workflow.rs` (`place_why`)

## Requirement (Pillar 1 — Adapt the requirement)
Follow-up of T113, waived by the owner 2026-11-27 ("Merge, fix timing later"): fix R1 (P1) and R2-R5 of the fourth review.

**Restated intent**:
> An agent's time at a step on the Workflow tab starts when its row reaches that step and does not restart while the row stays there, even when what places the row changes (its type or the session's stage or call, then its own call). A live tail and a warm replay say the same.

**Out of scope**: F6, F7, older `ux-evaluate` B-c, B-f, B-h; any page change; the owner's own flows.

**Requirement Refs**: FR-118 ("from the first call of that agent at that node seen by the live service")

### Requirement Fidelity Gate (sign off BEFORE implementation)
- [x] Restated intent confirmed to match the user's request — auto (Supervisor)
- [x] Domain terms align with `PROJECT_SPEC.md` glossary
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] All Requirement Refs exist in `PRD.md` and are covered

## Dependencies & Reachability
**Depends on**: T113 (Done)
**Entry point**: `/api/live` snapshot `agents[].first_ts`

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | R1: the three cases of the fourth review (type then own stage, session stage then own stage, main session after a sub-agent's stage then its own) and a plain case (session call then own call) keep the first start; live and warm replay agree | "does not restart while the row stays there" |
| 2 | R2: a sub-agent whose type (`Explore`) arrives after its first call gives the same start live and after a warm replay | "A live tail and a warm replay say the same" |
| 3 | R3: a test covers the time of `SessionStage` (since the stage reached the step) and `SessionCall` (since another agent's call reached the node) | FR-118 |
| 4 | R4, R5 and the limits of the chosen fix are recorded in `TASK_REVIEW_T138.md`; all earlier `live_placement` tests still pass | "Out of scope" |

## Approach
Debated (2 Advocates, both A): stateless. In `agent_rows`, when the row's home step comes from its own cause (`OwnStage`/`OwnCall`), its streams never stood on another own node, and placing it without the own cause gives the same step, the start is the earlier of the two causes' starts. R2: when `agent_of` learns a type from the meta file, the stream's `call_stay` node is recomputed for its kept call under the new name (cleared if the call no longer matters).

## Files to change (predicted)
| File | Change |
|------|--------|
| `rust/crates/core/src/live.rs` | fallback start in `agent_rows`; re-map in `agent_of` |
| `rust/crates/core/tests/live_placement.rs` | R1, R2, R3 tests |

## Files must NOT touch
| File | Reason |
|------|--------|
| `web/**` | no page change |
| `src/easy_personal/**` | being removed by T063 |
| any real `~/.claude*` file | DDR-0001 |

## Evaluation & Acceptance
### Success Criteria
| # | Given | Expect | How it's checked |
|---|-------|--------|------------------|
| 1 | R1 cases | `first_ts` of the first record / session arrival | `live_placement` test |
| 2 | late `Explore` meta | live = restart | `live_placement` test |

### Verification Command
```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py)
```

## Completion checklist
- [ ] Implementation done
- [ ] Lint passes
- [ ] Tests pass
- [ ] Smoke test confirmed
- [ ] `docs/` updated (none expected)
- [ ] `memory/` updated (Supervisor)
- [ ] TASK_GUIDE marked complete

## Questions Log
- 2026-12-01 DEBATE R1 fix → A stateless fallback (Advocate 1: A; Advocate 2: A); R2 → A re-map on type (Advocate 1: A; Advocate 2: A)
