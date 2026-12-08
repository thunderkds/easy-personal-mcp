# TASK_GUIDE — T166: Workflow 1 — pick-or-type list control for the flow editor fields
**Date**: 2026-12-08
**Complexity Level**: C2
**Risk Level**: Low
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`

> Track: extended — a UI component, C2. Page only: no route, no `flows.json` change.
> Risk Low: one form of the Workflow tab; the server stays the validator of every save.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/frontend.md`, `memory/codebase-map.md` (C2), `web/src/FlowEditor.jsx`, `web/src/FlowEditor.test.jsx`, `web/src/WorkflowView.jsx` (`Workflow`), and `rust/crates/core/src/workflow.rs` (`validate`, the allowed characters). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-08, via the brain: "when create or clone the workflow, should give user the option and input both. currently, I dont know the way to setup the new one, it looks no direction now". Brain decisions: simple and consistent, keyboard and screen-reader friendly, no change to the `flows.json` format unless needed.

**Restated intent**:
> In New flow, Edit and Copy to my flows, each list field (Parts, Agents, and the signals Stages, Skills, Sub-agent types, Tools, Commands) is one control that offers known values to pick and still takes new values typed by hand. Picked and typed values show as removable chips.

**Out of scope**: names of installed agents/skills/commands read from disk (T167); the guided start, help texts and examples (T168); the tab's buttons and empty state (T169); the gate fields (a step select and a text already).

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [x] Every criterion traces to it

---

## UX scan findings (2026-12-08)

From the UI/UX scan of the whole app (owner request (b), 2026-12-08), assigned to this ticket because it changes the same screen. Screenshots under `/tmp/claude-1000/s/633179455875/scratchpad/uxscan/shots` (scratch, may be gone: re-shoot before fixing). Each is fixed here or marked "not reproduced" in the review file.

| ID | Screen | Width | What is wrong | Evidence (scratch) |
|---|---|---|---|---|
| UX-29 | Workflow editor, Copy | 1280 | Single-line inputs cut list values ("common-infrastructure, backend-devel…", "tdd, bugfix, diagnose, craft-spawn-pron…") | `S3/workflow-copy-1280.png` |

Acceptance: with chips (criterion 4) every value is shown whole; a long value wraps inside its chip.

---

## Dependencies & Reachability

**Depends on**: None

**Entry point**: Workflow tab → New flow / Edit / Copy to my flows (`FlowEditor`)

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | One shared component (e.g. `web/src/PickList.jsx`) replaces the comma text box of the seven list fields, the same in all three modes | intent |
| 2 | Known values per field: the union of that field's values in every flow of `GET /api/kit/workflow` (built-in and own), sorted, without values already chosen. No new request | intent |
| 3 | Typing filters the options; Enter or a comma adds the typed text (a known value or a new one); a pasted `a, b, c` adds three; a duplicate is not added twice | intent |
| 4 | Each chosen value is a chip with a remove button named "Remove <value>"; Backspace in an empty input removes the last chip | intent |
| 5 | ARIA combobox pattern: `role="combobox"`, `aria-expanded`, `aria-controls` a `listbox`, `aria-activedescendant`; Up/Down move, Enter picks, Escape closes the list (and does not close the form); the label stays tied to the input | brain: keyboard and screen reader |
| 6 | A value with characters the server refuses is shown with the server's one-line error on Save, as today; the form keeps everything | intent |
| 7 | The saved `flows.json` body is the same shape as today (`toFlow`): arrays of strings in the same order as the chips | brain: no format change |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | flows with agents `a`, `b` and own flow with `c` | the Agents options are `a b c`; after picking `a` they are `b c` | page test |
| 2 | type `ne`, Enter; type `x, y`, paste; type `a` twice | chips `ne`, `x`, `y`, `a` once | page test |
| 3 | keyboard only: Down, Down, Enter, Escape, Backspace | second option picked, list closed, form open, last chip gone | page test |
| 4 | Edit of an own flow, change nothing, Save | the PUT body equals today's | page test |
| 5 | the existing `FlowEditor.test.jsx` and `WorkflowView.test.jsx` | pass, with only the input-typing helpers changed on purpose (say which) | `npm test` |

### Verification Command

```bash
(cd web && npm test && npm run build)
```

### Evidence

> Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T166.md`.

---

## Demonstration

> See `tasks/TASK_REVIEW_T166.md`.

---

## UI / Design Acceptance Criteria

Existing tokens and form styles; no new colour. `ux-evaluate` at 375px and 1280px.

| User goal | Flow / state | Pass condition (observable) |
|---|---|---|
| pick a known value | focus Agents, open the list | the known agents are listed; a click adds a chip |
| add a new value | type `my-agent`, Enter | a chip `my-agent` |
| remove a value | click the chip's ×, or Backspace | the chip is gone |
| phone | 375px, many chips | chips wrap; no sideways scroll; targets ≥ 44px |

## Approach

**Pattern reference**: `FlowEditor.jsx` (`Field`, `items`, `joined`, `data-focus`), the WAI-ARIA combobox pattern; no new dependency.

**Vital slice**: one component and its use in the seven fields; known values from the flows already loaded (pass `flows` in, as today).
**Cut list**: values from disk (T167); free text help and examples (T168); drag to reorder chips.

## Edge Case Checklist

- [ ] Same component works for Stages (a stage name list) and Commands (`/x` style values, if allowed by `validate`)
- [ ] A value longer than the field width wraps inside its chip at 375px
- [ ] IME composition: Enter during composition adds nothing
- [ ] Focus stays in the field after add and remove
- [ ] Pin-test pre-flight: tests that type `a, b` into a text box in `FlowEditor.test.jsx`/`WorkflowView.test.jsx`

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/PickList.jsx`, `web/src/PickList.test.jsx` | new control |
| `web/src/FlowEditor.jsx`, `FlowEditor.test.jsx` | use it; known values from `flows` |
| `web/src/app.css` | chip and list styles from existing tokens |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `rust/`, `src/` | No server change |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Standing owner rule |

## Test Plan

Page tests first, red. Then the built page on a server with a temp `HOME`, an empty `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (the verify recipe), at both widths. Push nothing.

## Completion Checklist

- [ ] Implementation done, test first
- [ ] `code-review` run (Risk Low)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T166.md`
- [ ] UI Evidence rows filled
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
