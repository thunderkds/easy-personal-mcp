# TASK_GUIDE — T183: Workflow drawing — room round the gates, short row-change edges, arrows
**Date**: 2026-12-13
**Complexity Level**: C2
**Risk Level**: Low
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`

> Track: extended — a UI component, C2 (3 files and a design choice). Page only: no route, no server change.
> Risk Low: the layout and styles of one existing drawing; no write, no data change, no new text from a file or a session.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/frontend.md`, `memory/codebase-map.md`, `.claude/skills/ux-evaluate/SKILL.md` (baseline checks B-a..B-i), `PRD.md` FR-118 (the "Drawing" sentence) and the files below. Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-13: "for the ez personal, let make the workflow drawing more better, currently it stick and looks not good". The owner is busy: the Supervisor decides the design details as the owner would, after a look at the real drawing.

**Restated intent**:
> On the Workflow tab, the flow drawing has clear room between its parts (nothing looks glued together), its lines are short and easy to follow, and it reads well on a phone and on a desktop.

**Requirement Refs**: FR-118 (the "Drawing" sentence; amended by this task).

**Out of scope**: the flow picker, the action bar, the editor (`FlowEditor.jsx`), the panel's content, placement of agents, any route.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words ("stick" = parts glued together; "looks not good" = the findings below, seen on the real app)
- [x] Every criterion traces to a finding

---

## Findings (real app, `main` `c6763db3`, 2026-12-13)

Rust `serve --no-ingest` (release build of `c6763db3`) with the built page, under `env -i` with a temp `HOME`, an empty `EASY_PERSONAL_AGENT_ROOT`, a temp `EASY_PERSONAL_HOME` (copy of `rust/parity/store-v11.sqlite`), `PATH=/usr/bin:/bin`; headless Chrome over CDP at 1280x900 and 375x812; flows *Easy kit* and *Plain prompts*. Screenshots and measured boxes in the session scratchpad `wfrig/shots/before-*` (scratch: re-shoot at Stage 3).

| ID | Width | Measured | What is wrong |
|---|---|---|---|
| W-1 | 1280 | a gate pill is 4 px from the cards left and right of it, 9 px from the cards above and below | "stick": pill and cards read as one glued block; the edge under the pill is not seen at all |
| W-2 | 375 | every pill is 8 px from the card above and the card below | "stick": the column is one stack of boxes |
| W-3 | 1280 | a row-change edge is 609–620 px long: out of the right port, a hook, a long slanted line under the whole row, a hook into the left port | the eye cannot follow it; the hooks touch the card corners; the line runs behind pills |
| W-4 | 375 | every edge is a 307–323 px S-loop for a 44 px step down | a column needs a straight line down, not a loop round both sides of each card |
| W-5 | both | no arrowhead; the last card has a port with no edge | the direction is only guessed from the order; FR-118 says "joined by arrows" |
| W-6 | both | a pill has the corner radius, border and fill of a card | a gate reads as a small card, not as a check on the edge |
| W-7 | 1280 | the graph is 624 px in a 687 px canvas, all the spare room on the right | looks off-centre |
| W-8 | 375 | the end mark after the last gate is a lone 8 px square at the left edge, after one more loop | reads as a leftover |

---

## Design decisions (the Supervisor's, for the owner — listed in the final report)

| # | Decision | Why |
|---|---|---|
| D1 | At least 16 px of clear room between a gate pill and every card, at every column count (built: 20 px) | W-1, W-2 |
| D2 | An edge in a row: straight from the right port of its source to the left side of its target | as today, now seen left and right of the pill |
| D3 | An edge to the next row: out of the **bottom** port of its source, through the gap between the two rows, into the **top** side of its target, with rounded turns; in one column it is one straight line down | W-3, W-4 |
| D4 | Every edge into a card ends in an arrowhead at the card; the square port stays where an edge **leaves** a card, and only there | W-5 |
| D5 | A gate pill is a capsule (round ends), wider (148 px), same 3-line whole text as T180 | W-6 |
| D6 | The graph sits in the middle of the canvas when the canvas is wider | W-7 |
| D7 | The end mark is a small round dot, in line with the edge that reaches it | W-8 |

Kept on purpose: left-to-right rows that wrap (reading order = DOM order = Tab order), the dotted canvas, cards, tiles, accent = working and muted dashed = idle, the panel, every text.

---

## Dependencies & Reachability

**Depends on**: None

**Notes**: T180 (merged) set the pill text and the row gap for a gate; this task replaces its `PILL_ROOM` and `curve`.

**Entry point**: `WorkflowView` (`web/src/App.jsx` tab `workflow`), function `Line` in `web/src/WorkflowView.jsx`

---

## Acceptance Criteria

| # | Criterion (testable) | Findings |
|---|---|---|
| 1 | Every gate pill is at least 16 px from every card (start card and step cards), at two columns and at one column | W-1, W-2 |
| 2 | An edge between two cards of one row starts at the right-middle of its source and ends at the left-middle of its target | D2 |
| 3 | An edge to the next row starts at the bottom-middle of its source and ends at the top-middle of its target; every point of its path lies between the bottom of the source and the top of the target, and between the two middles sideways: it never runs behind or beside a card | W-3 |
| 4 | In one column every edge is one straight line down the middle of the cards | W-4 |
| 5 | A card has a port only on the side where an edge leaves it (right, or bottom at a row change); the last card of a flow with no gate after it has no port | W-5 |
| 6 | Every edge into a card has an arrowhead (`marker-end`), accent when the edge is active, muted when idle; the edge to the end mark has none | W-5 |
| 7 | A gate pill is centred on its edge: on the middle of an in-row edge, on the middle of the run between two rows, on the line in one column | W-1, W-6 |
| 8 | Nothing else changes: the Steps list, the accessible names, `aria-expanded`, Tab order (a gate right after its step), the panel, the whole gate text (T180), counts, classes `active` / `idle` / `working` | regression |
| 9 | At 375 the page has no sideways scroll (`scrollWidth` 375) and no target under 44 px in the drawing; at 1280 the graph is centred in the canvas | W-7, B-d, B-h |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | criteria 1–8 | a page test for each, red on `main`'s `WorkflowView.jsx` first | `npx vitest run src/WorkflowView.test.jsx` |
| 2 | each finding W-1..W-8 | gone on the real app at 375 and 1280, before and after images and measured boxes | the rig of `## Findings`, `ux-evaluate` |
| 3 | existing page tests | pass; tests that pinned the old geometry are changed on purpose and listed in the review file | `npm test` |
| 4 | an own flow with a 110-character gate, and with two gates on one edge | criteria 1 and 7 hold | real app, flow saved in the rig's temp home only |

### Verification Command

```bash
(cd web && npm test && npm run build)
```

### Evidence

> Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T183.md`.

---

## Demonstration

> See `tasks/TASK_REVIEW_T183.md`.

---

## UI / Design Acceptance Criteria

Existing tokens only; no new colour, no new font. `ux-evaluate` at 375px and 1280px; one before/after pair per flow and width.

| User goal | Flow / state | Pass condition (observable) |
|---|---|---|
| follow the flow from start to end | Easy kit, 1280 (two columns) | each line is short, ends in an arrowhead, and none runs behind or along a card |
| follow the flow on a phone | Easy kit, 375 (one column) | one straight line down between cards; a gate sits on it with room above and below |
| tell a gate from a step | both widths | a gate is a capsule on the line, clearly apart from the cards round it |
| see who works on a step | tap a step at 375 | the panel opens under the step, as before |

## Approach

**Pattern reference**: `Line`, `curve` and the layout constants in `web/src/WorkflowView.jsx`; `.workflow-*` rules in `web/src/app.css`.

- Layout constants: `PILL` 148x52, the room round a pill 20 px, the column gap = pill width + 2 x room, the row gap with a gate = pill height + 2 x room; a row gap with no gate stays 44 px.
- `curve(a, b)`: in a row `M right-middle L left-middle`; at a row change `M bottom-middle … Q … L … Q … L top-middle` with a 12 px turn; in one column `M bottom-middle L top-middle`.
- Each node gets `out` (`right` | `bottom` | none) from the edge that leaves it; the port is drawn from it.
- One `<defs>` with two markers (idle, active), ids from `useId`; `marker-end` on every edge whose target is a card.
- The end mark: a dot; at a row change it sits where the top of a card would be, so its edge is as long as the others.
- CSS: capsule pill, port sides, arrow fills, `.workflow-graph { margin: 0 auto }`.
- `PRD.md` FR-118: the "Drawing" sentence says ports where an edge leaves, arrowheads, bottom-to-top at a row change.

**Vital slice**: D1–D7.
**Cut list**: a letter tile that two steps share ("C" for Change and Check on *Plain prompts*); motion on an active edge; zoom, pan or a mini-map; a serpentine layout (rows that run right to left); edges that branch.

## Edge Case Checklist

- [ ] A flow with one step, and with no gate
- [ ] Two or more gates on one edge ("N gates" pill), on an in-row edge and on a row-change edge
- [ ] A gate after the last step (the end mark), in a row and at a row change
- [ ] A gate whose step the flow lacks (drawn after the last step)
- [ ] An extra stage node of easy-kit (a stage id the route lacks)
- [ ] Three or more columns (a wide canvas): the row-change edge runs under the whole row, in the gap
- [ ] Pin-test pre-flight: grep `workflow-port`, `workflow-edge`, `columnsFor`, `expectPortToPort` in `web/src/*.test.jsx`
- [ ] The app window is WebKitGTK: no CSS or SVG feature that only Chrome has (`context-stroke` is not used)

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/WorkflowView.jsx` | layout constants, `curve`, ports by side, arrow markers, end mark |
| `web/src/app.css` | `.workflow-*`: capsule pill, port sides, arrow fills, centred graph, end dot |
| `web/src/WorkflowView.test.jsx` | new tests for criteria 1–7; the old port-to-port helper and `columnsFor(1280)` change on purpose |
| `PRD.md` | FR-118 "Drawing" sentence |
| `src/easy_personal/dashboard/static/**` | only if the build's files are tracked: the output of `npm run build`, never by hand |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `rust/` | No server change |
| `web/src/FlowEditor.jsx`, `web/src/LiveView.jsx` | Out of scope |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Standing owner rule |

## Test Plan

Test first: add the tests for criteria 1–7 and run them against `main`'s `WorkflowView.jsx` to see them fail. Then the change, then `npm test` and `npm run build`. Then the real app with the rig of `## Findings` (throwaway home; **never run the real `easy-brain`**, never start the server with the owner's real `HOME`), the after images and boxes, and `ux-evaluate` at 375 and 1280. Push nothing.

## Completion Checklist

- [ ] Each finding W-1..W-8 gone on the real app, or marked "not reproduced"
- [ ] Implementation done, test first
- [ ] `code-review` run by a fresh reviewer on the last code commit (Risk Low: no `security-review`)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T183.md`
- [ ] UI Evidence rows filled
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
