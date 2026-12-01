# TASK_GUIDE — T142: Stop hold follow-up (T141 review): missing tests and stale comments
**Date**: 2026-12-01
**Complexity Level**: C1
**Risk Level**: Low
**Priority**: P3
**Assigned agent**: Supervisor
**Agent guide**: `agents/backend.md`

> Read relevant files from `docs/legacy/` before making any code changes. (This repo has no `docs/legacy/`; its sources of truth are `PROJECT_SPEC.md`, `rust/PROJECT_SPEC.md`, `PRD.md` and `docs/ddr/`.)

## Mandatory Startup (Do Not Skip)
1. `tasks/TASK_REVIEW_T141.md` `## Reviewer findings` (P2 1-3, P3 5-6: the exact cases and mutants)
2. `tasks/TASK_GUIDE_T141.md` (AC 5, AC 6: the rule these tests hold)
3. `PRD.md` FR-121, FR-122
4. `rust/crates/app/src/answer_bridge.rs` (`wanted`, `watch`, `end`, the watch table), `web/src/Composer.jsx` (`holdable`), `web/src/ReplyBox.jsx` (the watch interval), `web/src/ReplyBox.test.jsx`

## Requirement (Pillar 1 — Adapt the requirement)
Board row (added by the T141 close-out, 2026-11-29): "tests for the waiting-prompt case, the one-interval guard, the per-tick focus check and three server asserts; stale comments in `web/src/api.js` and `answer_bridge.rs`".

**Restated intent**:
> The T141 hold rule is already correct on `main`. Add the tests the T141 reviewer showed are missing (each one fails on the mutant the review names), and fix three stale comments. No behaviour changes.

**Out of scope**: any change to the hold rule, the watch interval or the toggle; `ux-evaluate` of T141 (reviewer P2 4, a separate decision); the `hooks.Stop` settings entry.

**Requirement Refs**: FR-121, FR-122 (unchanged; this task only tests them)

### Requirement Fidelity Gate (sign off BEFORE implementation)
- [x] Restated intent confirmed to match the user's request — auto (Supervisor), from the board row and the T141 findings
- [x] Domain terms align with `PROJECT_SPEC.md` glossary
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] All Requirement Refs exist in `PRD.md` and are covered

## Dependencies & Reachability
**Depends on**: T141
**Entry point**: `web/src/ReplyBox.test.jsx`, `rust/crates/app/src/answer_bridge.rs` `mod tests`

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | A web test: a bridged terminal session with a waiting prompt (`pending_answer`) sends no watch call and shows no *Reply from the app* toggle. It fails with `!s.pending` removed from `holdable` in `Composer.jsx` (T141 P2 1) | "the waiting-prompt case" |
| 2 | A web test: while attended, `focus` and `visibilitychange` events give one watch call per 20 s, and none after the panel closes. It fails with the one-interval guard removed (T141 P2 2) | "the one-interval guard" |
| 3 | A web test: focus lost with no event (`document.hasFocus()` false) stops the calls at the next tick. It fails with the per-tick re-check removed (T141 P2 2) | "the per-tick focus check" |
| 4 | Three Rust asserts (T141 P3 5): an expired watch record on an unlisted session returns without the grace; a watch of a held session moves the version; with 64 records a known session is still extended. Each fails on its named mutant | "three server asserts" |
| 5 | Comments fixed: `web/src/api.js` (watch call: "sent while the session's panel is open and the page is visible and focused"), the `answer_bridge.rs` test helper (no "90 s"), the module doc's missing "and" (T141 P2 3, P3 6) | "stale comments" |
| 6 | No code path changes: `git diff` touches only tests and comments; every existing test still passes | "No behaviour changes" |

## Approach
Write each test first and prove it red by applying the reviewer's mutant by hand (then undo the mutant). Comments last. Use the fake timers the existing `ReplyBox.test.jsx` watch tests use.

## Files to change (predicted)
| File | Change |
|------|--------|
| `web/src/ReplyBox.test.jsx` | AC 1-3 tests |
| `rust/crates/app/src/answer_bridge.rs` | AC 4 asserts in `mod tests`; AC 5 comments |
| `web/src/api.js` | AC 5 comment only |

## Files must NOT touch
| File | Reason |
|------|--------|
| any real `~/.claude*` file, `.claude/settings*.json`, `.claude/hooks/` | DDR-0001; kernel-owned |
| `web/src/Composer.jsx`, `web/src/ReplyBox.jsx` logic | behaviour is correct; mutants are applied by hand and undone |
| `rust/crates/app/src/hooks_cmd.rs` | the installed entry stays |

## Evaluation & Acceptance
### Success Criteria
| # | Given | Expect | How it's checked |
|---|-------|--------|------------------|
| 1 | each named mutant applied | its new test fails | by hand, output pasted in the review record |
| 2 | mutants undone | all tests pass | Verification Command |

### Verification Command
```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace) && (cd web && npm test)
```

## Completion checklist
- [x] Implementation done
- [x] Lint passes
- [x] Tests pass
- [ ] Smoke test confirmed
- [x] `docs/` updated (none expected)
- [x] `memory/` updated (Supervisor): nothing new
- [ ] TASK_GUIDE marked complete

## Questions Log
