# TASK_GUIDE — T144: Brain page 2 — on/off switch
**Date**: 2026-12-02
**Complexity Level**: C1
**Risk Level**: Medium
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/backend.md`, `agents/frontend.md`

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `docs/ddr/0012-brain-page-files-only.md`, PRD FR-144, and the file format in the sibling repo: `easy-brain/docs/format.md`. Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

"Owner go-ahead 2026-12-02 for the proposed Brain page" and the owner's answers of the same day (PRD question 50).

**Restated intent**:
> On the Brain page the owner turns easy-brain on or off with one confirmed click, and the page then shows the state that easy-brain itself wrote.

**Out of scope**: any other easy-brain command; writing `config.json`; stopping running sessions; installing easy-brain.

**Requirement Refs**: FR-144, US-046.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's answers (AskUserQuestion, 2026-12-02)
- [x] Terms align with the glossary (*brain chat*, *loop turn*, *brain window*)
- [x] Every criterion traces to the requirement
- [x] Refs exist in `PRD.md`

---

## Dependencies & Reachability

**Depends on**: T143 — `GET /api/brain` and the Brain page
**Entry point**: `POST /api/brain/state`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|----------------------|-----------|
| 1 | The route needs the token, a matching `Host` / `Origin` and `confirmed: true`; `on` must be a boolean and no other field reaches the program | FR-144, FR-116 |
| 2 | It runs exactly `easy-brain on` or `easy-brain off`, with no shell | FR-144 |
| 3 | The program is found on `PATH`, then `~/.cargo/bin`, then `~/.local/bin`; none found is a clear error and a disabled switch | FR-144 |
| 4 | After 10 s the run is killed and is an error; a second call during a run answers 409 | FR-144 |
| 5 | The answer is the state read again from `config.json`; an unchanged state is an error | FR-144 |
| 6 | The program's output is in no response or log | NFR-002 |
| 7 | The page asks once first and says that running sessions keep running | FR-144 |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|-------|--------|------------------|
| 1 | a fake `easy-brain` that records its arguments and writes the state | one argument, `off`; the answer says off | route test |
| 2 | a fake that exits 0 and changes nothing | error, the page keeps the old state | route test |
| 3 | a fake that sleeps | error after the limit, no process left | route test with a short limit |
| 4 | no `confirmed`, or no token | refused, the fake never ran | route test |

### Verification Command

```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py) && (cd web && npm test && npm run build)
```

### Evidence (filled by reviewer at Stage 4/5)

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T144.md`.

## UI / Design Acceptance Criteria

Existing tokens and work-view styles only; no new colour. Checked with `ux-evaluate` screenshots at 375px and 1280px.

| User story | User goal | Flow / state | Pass condition (observable) |
|------------|-----------|--------------|-----------------------------|
| US-046 | turn the brain off | click the switch | one confirm that names the effect; Cancel changes nothing; fits at 375px and 1280px |
| US-046 | see a failure | the program fails | an error in words; the switch shows the real state |
| US-046 | no program | easy-brain not found | disabled switch with the reason beside it |

## Approach

**Pattern reference**: `rust/crates/app/src/claude_cli.rs` (`find_claude`, argument-list run, time limit, tests with a fake program).
**Vital slice**: one route, one fixed command pair, one confirm.
**Cut list**: showing the program's own error text (it would need its own text rules).

Give the program search the home and the `PATH` as inputs, as `find_claude` does: an app started from the menu has GNOME's `PATH` without `~/.cargo/bin` (T114). T143's route gains one field that says whether the program was found.

## Edge Case Checklist

- [x] The switch is already in the wanted state (easy-brain changed elsewhere): success, not "unchanged" — compare with the wanted state
- [x] An empty `PATH` entry or an empty `HOME` never finds a program in the current folder
- [x] `config.json` is missing or not supported: the switch is disabled
- [x] Stale references: README and `PROJECT_SPEC.md` tab or route lists

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/app/src/brain_routes.rs`, `api.rs`, `main.rs` | the run and the route |
| `web/src/BrainView.jsx`, `BrainView.test.jsx`, `api.js` | switch and confirm |
| Pre-existing pin tests | write-route guard lists in `api_tests.rs` / `writes.rs`: add the route |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `~/.easy-brain/`, the `easy-brain` repo | Owned by easy-brain; tests use a temp home |
| `.claude/`, `skills/` | Kit-managed |
| `schema_v11.sql`, the MCP tool list | Nothing is stored; no new tool |

## Test Plan

Route tests with a fake program in a temp home, page tests. On the real machine, turning the brain off stops its loop from starting work: ask the owner before that check, and turn it on again.

## Completion Checklist

- [x] Implementation done, test first
- [x] `code-review` run; `security-review` run (Medium risk)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T144.md` — every part was run; `cargo test` is not fully green in the worktree: the known hidden-folder failure, and one "Text file busy" failure that passed alone
- [x] `verify` run on the real app (auto verify, with a fake `easy-brain`; the check on the real brain is the owner's)
- [x] New learnings flagged to the Supervisor
