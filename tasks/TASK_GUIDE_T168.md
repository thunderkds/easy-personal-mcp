# TASK_GUIDE — T168: Workflow 3 — guided New flow and Copy: start choice, direction, help and examples
**Date**: 2026-12-08
**Complexity Level**: C2
**Risk Level**: Low
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`

> Track: extended — C2, a UI component. Page only.
> Risk Low: the editor form only; the server still validates every save.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/frontend.md`, `memory/codebase-map.md` (C2), `tasks/TASK_GUIDE_T166.md`, `web/src/FlowEditor.jsx`, `web/src/WorkflowView.jsx`, `rust/crates/core/src/workflow.rs` (`validate`: the server's error texts). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-08, via the brain: "currently, I dont know the way to setup the new one, it looks no direction now". The brain: a guided setup — a start choice (blank, or from a built-in flow / one of my flows), clear step-by-step direction, short help text and an example on each field, a useful empty state when the user has no own flows, plain error text.

**Restated intent**:
> New flow first asks how to start: blank, or from a built-in or own flow. The form then reads top to bottom as numbered sections (1 Name, 2 Steps, 3 Gates, 4 Repositories, Save), each field has one line of help and an example, and errors say in plain words what to fix and where.

**Out of scope**: the list control (T166) and its names (T167); the tab's action buttons and its empty state (T169); a multi-page wizard.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [x] Every criterion traces to it

---

## UX scan findings (2026-12-08)

From the UI/UX scan of the whole app (owner request (b), 2026-12-08), assigned to this ticket because it changes the same screen. Screenshots under `/tmp/claude-1000/s/633179455875/scratchpad/uxscan/shots` (scratch, may be gone: re-shoot before fixing). Each is fixed here or marked "not reproduced" in the review file.

| ID | Screen | Width | What is wrong | Evidence (scratch) |
|---|---|---|---|---|
| UX-28 | Workflow editors (New, Edit, Copy) | 375 | Buttons say "Move left / Move right" but steps are a vertical list | `S3/workflow-new-375.png, S3/workflow-edit-375.png` |
| UX-30 | Workflow editors | both | Every step always shows all 9 fields (5 Signals); a 3-step Edit is 3792px tall at 375, the easy-kit Copy about 4600px at 1280; the sticky Save/Cancel bar covers fields | `S3/workflow-edit-375.png, S3/workflow-copy-1280.png` |

Acceptance: (UX-28) the move buttons are named for the list's direction ("Move up"/"Move down") or follow the layout at each width; (UX-30) Signals fold under a "Signals (optional)" disclosure that is open when a signal is set, and the save bar never covers a focused field (scroll padding).

---

## Dependencies & Reachability

**Depends on**: T166

**Entry point**: Workflow tab → New flow (and Copy to my flows, which is the "start from this flow" path)

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | New flow opens on a start choice: "Blank" or "Start from" a list of the built-in and own flows (radio group). Choosing a flow fills the form as Copy does today (`firstDraft('copy', …)`); Copy to my flows skips the choice | owner: start choice |
| 2 | The form shows a one-paragraph "How a flow works" intro (a flow = ordered steps; a live session is drawn on the step whose parts/agents/signals match; gates = owner checks between steps) and numbered section headings | owner: direction |
| 3 | Every field has a hint with an example, tied by `aria-describedby` (e.g. Step name "Build"; Parts "backend, api"; Skills "tdd, code-review"; Tools "Edit, Bash"; Gate text "Owner reviews the plan") | owner: help and example |
| 4 | Errors: an empty flow name, a step without a name, or a gate without an After step is caught before Save, shown next to its field and in one summary at the top that links to the field; the server's one-line refusal is shown at the top as today | owner: plain error text |
| 5 | Keyboard and screen reader: the start choice is a radio group with a legend; focus moves to the first field after Continue and to the error summary after a failed Save | brain |
| 6 | The saved body is the same shape as today | brain: no format change |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | New flow, choose the built-in easy-kit flow, Continue | the form holds its steps; name "<name> copy" | page test |
| 2 | New flow, Blank, Continue | one empty step, focus in Flow name | page test |
| 3 | Save with no name and a nameless step | two field errors, a summary with two links, no PUT | page test |
| 4 | every field | has a hint that holds "e.g." and is in its `aria-describedby` | page test |
| 5 | existing tests | pass; changes to pinned texts listed | `npm test` |

### Verification Command

```bash
(cd web && npm test && npm run build)
```

### Evidence

> Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T168.md`.

---

## Demonstration

> See `tasks/TASK_REVIEW_T168.md`.

---

## UI / Design Acceptance Criteria

`ux-evaluate` at 375px and 1280px; existing tokens.

| User goal | Flow / state | Pass condition (observable) |
|---|---|---|
| know how to start | New flow | the start choice with "Blank" and the flows, one primary Continue |
| know what a field wants | any field | a short hint with an example under it |
| fix a mistake | Save with gaps | a summary at the top and the message by each field |
| phone | 375px | no sideways scroll; one column |

## Approach

**Pattern reference**: `firstDraft`, `copyName` in `FlowEditor.jsx`; the confirm and focus pattern of `WorkflowView.jsx`.

**Vital slice**: the start choice, the intro, hints and the client-side checks.
**Cut list**: a multi-page wizard; a preview of the flow line while editing; templates beyond existing flows.

## Edge Case Checklist

- [ ] The own file is refused (`own_error`): New flow stays off as today
- [ ] Start from an own flow with gates whose steps are missing
- [ ] Long flow names in the start list at 375px
- [ ] Pin-test pre-flight: `FlowEditor.test.jsx` "sends the typed flow…" (flaky per T163) and texts of `WorkflowView.test.jsx`

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/FlowEditor.jsx`, `FlowEditor.test.jsx` | start choice, intro, hints, checks |
| `web/src/WorkflowView.jsx`, `WorkflowView.test.jsx` | pass the flows list for the start choice |
| `web/src/app.css` | small layout rules |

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
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T168.md`
- [ ] UI Evidence rows filled
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
