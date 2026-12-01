# TASK_GUIDE — T139: Workflow tab: place agents on the owner's own flows in the live service
**Date**: 2026-12-01
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P2
**Assigned agent**: Supervisor
**Agent guide**: `agents/backend.md`

> Read relevant files from `docs/legacy/` before making any code changes. (This repo has no `docs/legacy/`; its sources of truth are `PROJECT_SPEC.md`, `rust/PROJECT_SPEC.md`, `PRD.md` and `docs/ddr/`.)

## Mandatory Startup (Do Not Skip)
1. `PRD.md` FR-117 (step `signals`), FR-118 (placement, time at a step), FR-119 (own flows, `projects` map)
2. `tasks/TASK_REVIEW_T109.md` § Auto decisions item 2 and the step B notes ("Editor now, placement later")
3. `memory/decisions.md` 2026-11-27 "T109: the flow editor ships now; agent placement on the owner's own flows is later (T139)"
4. `rust/crates/core/src/live.rs` (agent rows placed "on every built-in flow"), `rust/crates/core/src/workflow.rs` (`place`, the built-in table), `rust/crates/app/src/flows.rs` (reads `flows.json`), `web/src/WorkflowView.jsx` (`BUILT_IN_ONLY`)
5. `tasks/TASK_GUIDE_T138.md` (both tasks change how `live.rs` dates a row; see Dependencies)

## Requirement (Pillar 1 — Adapt the requirement)
Owner 2026-11-27, on T109: "Editor now, placement later". Board row: "place agents on the owner's own flows in the live service, and use the repo's flow for the time at a step".

**Restated intent**:
> A live session whose repo is assigned to an own flow (FR-119) has its agents placed on that flow's steps by the live service, from the step `signals`, as the built-ins are; the time at a step counts from the first call at that step of the repo's flow. The page drops "Agent positions are shown on the built-in flows only" and highlights own-flow nodes as it does built-in ones.

**Out of scope**: the flow editor (T109, done); reading any workflow from a repo (NFR-003); the time-restart fix on the built-ins (T138); a stored history of placements.

**Requirement Refs**: FR-118, FR-119

### Requirement Fidelity Gate (sign off BEFORE implementation)
- [x] Restated intent confirmed to match the user's request — auto (Supervisor), from the owner's "placement later" and the board row
- [x] Domain terms align with `PROJECT_SPEC.md` glossary
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] All Requirement Refs exist in `PRD.md` and are covered

## Dependencies & Reachability
**Depends on**: T109
**Entry point**: `GET /api/live` snapshot `agents`, Workflow tab

Not a hard dependency, but T138 changes the same dating code in `live.rs`: if both are open, do T138 first or rebase onto it, and run T138's tests on this branch.

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | A session of a repo assigned to an own flow gets, in the snapshot `agents`, a step of that flow, matched from the step `signals` (`stages`, `skills`, `agents`, `tools`, `commands`) with the same precedence FR-118 gives the built-ins | "placed on that flow's steps ... as the built-ins are" |
| 2 | Its `first_ts` is the first call at that step of the repo's flow, not of a built-in flow | "time at a step counts from the first call at that step of the repo's flow" |
| 3 | A change to `flows.json` (save, delete, re-assign a repo) is used by the live service without an app restart; a deleted or invalid own flow falls back to FR-118's built-in choice | "assigned to an own flow (FR-119)" |
| 4 | The live service reads own flows only from the app's `flows.json` (FR-119); nothing from a repo; only step names, project names and sub-agent types reach the page (NFR-002, NFR-003; leak gate 0 hits) | "Out of scope: reading any workflow from a repo" |
| 5 | The Workflow tab on an own flow highlights the working node and lists its agents with project, agent and time; the `BUILT_IN_ONLY` line is gone; 375 px and 1280 px | "The page drops ... and highlights own-flow nodes" |
| 6 | Unchanged: built-in placement and times (existing `live_placement` / `live_parity` tests green); one `state_version` move per row or step change | "as the built-ins are" |

## Approach
To decide in Stage 2 (Medium: run `brainstorming` first). Starting point: the app hands the live service the own flows and the `projects` map when it starts and after each FR-119 write (core never reads the file itself); `place` takes a flow instead of the built-in table; the session's row is placed on its assigned flow only.

## Files to change (predicted)
| File | Change |
|------|--------|
| `rust/crates/core/src/workflow.rs` | `place` for any flow |
| `rust/crates/core/src/live.rs` | own flows and repo map in the live service; place and date on the repo's flow |
| `rust/crates/app/src/flows.rs` | hand flows to the live service after a write |
| `rust/crates/core/tests/live_placement.rs` | own-flow cases, live and restart |
| `web/src/WorkflowView.jsx`, `web/src/WorkflowView.test.jsx` | own-flow highlight; drop `BUILT_IN_ONLY` |
| `PRD.md` | FR-118 placement line |

## Files must NOT touch
| File | Reason |
|------|--------|
| any real `~/.claude*` file, `.claude/settings*.json`, `.claude/hooks/` | DDR-0001; kernel-owned |
| `web/src/FlowEditor.jsx` | the editor is done (T109) |
| the built-in flow table in `workflow.rs` | also feeds the FR-083 stage map |

## Evaluation & Acceptance
### Success Criteria
| # | Given | Expect | How it's checked |
|---|-------|--------|------------------|
| 1 | repo `repo-a` on own flow with a step signalled by `Edit` | an `Edit` call puts the agent on that step | automated test |
| 2 | flow deleted while the session runs | the row goes back to easy-kit or plain | automated test |
| 3 | own flow open in the Workflow tab | node highlighted, panel lists the agent | web test + screenshot at 375 and 1280 |

### Verification Command
```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py) && (cd web && npm test && npm run build)
```

## UI / Design Acceptance Criteria

### 4. UX Acceptance Criteria
| Story / state | Pass condition |
|---|---|
| US-033, own flow with a working agent | its node is drawn in the accent colour; the panel lists project, agent, time, at 375 px and 1280 px |
| US-033, own flow with no working agent | no node highlighted, no "built-in flows only" text |

## Completion checklist
- [x] Implementation done
- [x] Lint passes
- [x] Tests pass
- [x] Smoke test confirmed
- [x] `docs/` updated (PRD FR-118)
- [x] `memory/` updated (Supervisor)
- [ ] TASK_GUIDE marked complete

## Questions Log
