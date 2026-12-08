# TASK_GUIDE — T169: Workflow 4 — clear, consistent flow actions and an empty state for own flows
**Date**: 2026-12-08
**Complexity Level**: C1
**Risk Level**: Low
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`

> Track: extended — a UI component. Page only.
> Risk Low: buttons and texts of the Workflow tab; the same three write routes as today.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/frontend.md`, `tasks/TASK_GUIDE_T168.md`, `web/src/WorkflowView.jsx` (`Workflow`), `web/src/FlowEditor.jsx` (Repositories). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-08, via the brain: "it looks no direction now". The brain: update the workflow actions (New flow, Edit, Copy, Delete, assign to projects) so they are easy to find and consistent; a useful empty state when the user has no own flows yet.

**Restated intent**:
> The Workflow tab shows the flows in two labelled groups (Built-in, My flows), and one action bar for the chosen flow with the same buttons in the same order everywhere: New flow (primary), then Copy, Edit, Assign to repositories, Delete (danger, confirmed). A built-in flow shows Edit and Delete as disabled with the reason ("Built-in: copy it to change it"). With no own flows, My flows says in one or two lines what an own flow is for, with a "New flow" button.

**Out of scope**: the editor form (T166, T168); a change of the routes or `flows.json`.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [x] Every criterion traces to it

---

## Dependencies & Reachability

**Depends on**: T168

**Entry point**: Workflow tab

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | The flow picker has two groups with headings "Built-in" and "My flows" | intent |
| 2 | One action bar, fixed order: New flow, Copy, Edit, Assign to repositories, Delete; the same for every flow; disabled buttons carry their reason via `aria-describedby` | brain: consistent |
| 3 | "Assign to repositories" opens the editor at its Repositories section (own flow) | brain: assign |
| 4 | Copy works for own flows too (today only built-in) | brain: Copy |
| 5 | Empty "My flows": one or two lines and a New flow button | brain: empty state |
| 6 | Delete keeps today's confirm; focus rules of today stay | brain: keyboard |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | built-in chosen | Edit/Delete disabled with the reason; Copy enabled | page test |
| 2 | own flow chosen | all enabled, same order | page test |
| 3 | no own flows | the empty text and New flow | page test |
| 4 | Assign to repositories | editor open, focus in Repositories | page test |

### Verification Command

```bash
(cd web && npm test && npm run build)
```

### Evidence

> Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T169.md`.

---

## Demonstration

> See `tasks/TASK_REVIEW_T169.md`.

---

## UI / Design Acceptance Criteria

| User goal | Flow / state | Pass condition (observable) |
|---|---|---|
| find the actions | any flow | one bar, same order, New flow most prominent |
| start my first flow | no own flows | short text and New flow |
| phone | 375px | the bar wraps; targets ≥ 44px |

## Approach

**Pattern reference**: `Workflow` in `WorkflowView.jsx` (`edit`, `ask`, `off`).
**Vital slice**: grouping, one action bar, the empty state, Assign jump.
**Cut list**: rename in place; drag to reorder flows.

## Edge Case Checklist

- [ ] `own_error`: all write buttons off with the one reason
- [ ] Pin-test pre-flight: button texts in `WorkflowView.test.jsx`
- [ ] Merge with UX-scan fix tickets that touch the Workflow tab: they depend on this one

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/WorkflowView.jsx`, `WorkflowView.test.jsx` | groups, bar, empty state |
| `web/src/FlowEditor.jsx` | open at a section |
| `web/src/app.css` | group headings |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `rust/`, `src/` | No server change |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Standing owner rule |

## Test Plan

Page tests first, red. Real run per the verify recipe at both widths. Push nothing.

## Completion Checklist

- [ ] Implementation done, test first
- [ ] `code-review` run (Risk Low)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T169.md`
- [ ] UI Evidence rows filled
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
