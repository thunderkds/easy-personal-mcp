# TASK_REVIEW — T183: Workflow drawing — room round the gates, short row-change edges, arrows

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158), `PATH=/usr/bin:/bin`. Never run the installed
> `easy-brain`. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T183.md`. "Supervisor's test-first steps", "Supervisor's real run", "Supervisor's UX check" and
> "Decisions made for the owner" are by the Supervisor (who wrote the code); "Independent review" is by the reviewer (fresh context).

---

## Supervisor's test-first steps

- Branch `T183` from `main` `e467d256` (worktree `../wt-T183`, made by agent-ws).
- `web/src/WorkflowView.test.jsx`, written before any change to the page code. Run against `main`'s `WorkflowView.jsx`:
  `Tests  8 failed | 50 passed (58)`. The eight, each for the cause it names:
  - "draws an edge in a row … and one to the next row from the bottom to the top through the gap" — `expected [[220,56],[286,56],…] to deeply equal [[220,56],[352,56]]` (a cubic, not a line)
  - "draws every edge of one column as one straight line down" — `expected [220,56] to deeply equal [120,88]` (the edge left the right port)
  - "gives a card a port only where an edge leaves it" — `expected ['left','right'] to deeply equal ['bottom']`
  - "ends every edge into a card in an arrowhead" — no marker
  - "wraps the row to the canvas width" — `columnsFor(1280)` `expected 4 to be 3` (changed on purpose, below)
  - "puts every node in one column on a narrow canvas" — `expected 2 to be 1` (the end mark was not under the cards' middle)
  - "keeps at least 16 px of room … at two columns" — `expected 8.94 to be greater than or equal to 16`
  - "keeps the room and centres the pills in one column" — `expected 8 to be greater than or equal to 16`
- Then one more red test after the first real-app look (the end mark that starts a row ran back to the left edge):
  "puts an end mark that starts a row under the last card" — `expected 120 to be 508`, `Tests  1 failed | 58 passed (59)`.
- Not red first (they pin what the change already did): "centres each gate pill on its edge, in a row and between two rows" (the old
  code centred the pill too) and "keeps the room and the edges in the gap at three columns" (added after the code, for the guide's edge case).
- `a7b0be76`: `web/src/WorkflowView.jsx`, `web/src/app.css`, `web/src/WorkflowView.test.jsx`, `PRD.md` (FR-118 "Drawing" sentence).
- Verification Command on `a7b0be76` (`(cd web && npm test && npm run build)`):

```
 Test Files  66 passed (66)
      Tests  2402 passed (2402)
   Duration  22.40s (tests 68%, environment 25%, setup 4%, import 2%, transform 1%)
✓ built in 191ms
```

Tests that pinned the old geometry, changed on purpose (guide: "Pin-test pre-flight"):
- the helper `expectPortToPort` (right port → left port for every edge) is now `expectEdges` (criteria 2–4);
- "draws every edge from the right port of its source to the left port of its target, a same-row and a next-row one alike" is now
  "draws an edge in a row from the right-middle to the left-middle, and one to the next row from the bottom to the top …";
- `columnsFor(1280)` 4 → 3: the gap between two columns is 188 px (pill 148 + 2 × 20), was 132;
- "never puts a gate pill on a card" (two tests, T180: 0 px overlap) are now "keeps at least 16 px of room …" (two tests): stricter, the T180 checks (pill inside the graph, no overlap) are kept inside them;
- "puts every node in one column on a narrow canvas" compares the middles, not the left edges: the end mark is narrower than a card and now sits under the cards' middle.

What changed in the code, for the reviewer to check:
- Constants: `PILL` 148×52 (was 124×52), `PILL_ROOM` 20 (was 8), `GAP` = `PILL.w + 2 * PILL_ROOM` = 188 (was 132), `ROW_GATE` = 160 (was 136), `END` 10×10 (was 8×8), `TURN` 12; `BEND` is gone.
- `curve(a, b)`: in a row `M … L …`; at a row change bottom-middle → gap → top-middle with two `Q` turns; one column `M … L …`.
- A node's `out` (`right` | `bottom` | none) is set from the next node; the card draws one port from it. No port on the side an edge enters: the arrowhead is there.
- Two `<marker>`s (`…-idle`, `…-active`) in the edges' `<svg>`, ids from `useId` with every non-alphanumeric character removed; `marker-end` on every edge whose target is a card. No `context-stroke` (the app window is WebKitGTK).
- The end mark at the start of a row takes the column of the last card and sits where a card's top would be.
- `app.css`: `.workflow-graph { margin: 0 auto }`, port sides `right` / `bottom`, `.workflow-arrow` fills, the end mark round, the pill a capsule with `--space-3` side padding and `text-wrap: balance` (a browser without it wraps as before).

## Supervisor's real run

Built page of the worktree (`src/easy_personal/dashboard/static`, git-ignored) served by the main checkout's release build of `c6763db3`
(`easy-personal-rs serve --no-ingest`; no server change in this task) under `env -i` with a temp `HOME`, an empty `EASY_PERSONAL_AGENT_ROOT`,
a temp `EASY_PERSONAL_HOME` holding a copy of `rust/parity/store-v11.sqlite`, `PATH=/usr/bin:/bin`; headless Chrome over CDP (ports 9611–9613).
The installed `easy-brain` was never run. Rig (not committed): scratchpad `/tmp/claude-1000/s/650196464614/scratchpad/wfrig/` — `serve.sh`,
`seed.mjs`, `shoot.mjs`, `run.sh`, `wide.sh`. The own flow "Rig flow" (5 steps, a 110-character gate, two gates on one edge, a gate after the last
step) was saved by `PUT /api/kit/flows/rig-flow` into the rig's temp home only. Boxes measured with `getBoundingClientRect`, edges sampled at 94
points with `getPointAtLength`.

| Check | before (`main` `c6763db3`) 1280 | before 375 | after (`a7b0be76`) 1280 | after 375 |
|---|---|---|---|---|
| smallest distance, a gate pill to a card (Easy kit) | 4 px | 8 px | 20 px | 20 px |
| the same, own flow "Rig flow" | 4 px | 8 px | 20 px | 20 px |
| edges that run behind a card, Easy kit (of 7) | 3 | 0 | 0 | 0 |
| the same, Plain prompts (of 5) / Rig flow (of 6) | 2 / 3 | 0 / 0 | 0 / 0 | 0 / 0 |
| length of the edges, Easy kit (px) | 132, 609, 132, 620, 132, 620, 132 | 307, 307, 307, 323, 323, 323, 323 | 188, 423, 188, 471, 188, 471, 188 | 46, 44, 44, 92, 92, 92, 92 |
| the end mark that starts a row (Rig flow) | back to the first column, 620 px | 323 px loop | under "Ship", 92 px | 92 px |
| room left / right of the graph in the canvas | 20 / 83 | 20 / 121 | 51 / 50 | 72 / 71 |
| arrowheads | none | none | one for each edge into a card | the same |
| targets under 44 px in the drawing | 0 | 0 | 0 | 0 |
| sideways scroll (`scrollWidth` / `innerWidth`) | 1265 / 1280 | 375 / 375 | 1265 / 1280 | 375 / 375 |
| a tap on "Stage 3 · Execute": the panel | — | — | 4 px under the card, inside the page | the same (left 88, right 288 of 375) |

Also at 1800 wide (canvas 860 px, still two columns): the same numbers as 1280, room 137 / 137.

Not seen on the real app: a step with a working agent (the rig's home has no live session). The working look was probed by setting, in the
shot only, the classes the page sets (`active` on one edge and its pill, `working` on its card, the `…-active` marker):
`after-rig-flow-probe-working-1280.png` shows the accent edge, arrowhead, pill and card. The page tests cover the real class logic
("ends every edge into a card in an arrowhead of the edge's own state", "takes the state of its edge").

Three columns need a canvas of 1016 px; the page's layout gives at most 860 px at 1800, so three columns were checked in the page test only.

## Supervisor's UX check (ux-evaluate, 375 and 1280)

Screenshots read (scratchpad `wfrig/shots/`, full paths start `/tmp/claude-1000/s/650196464614/scratchpad/wfrig/shots/`):
`before-easy-kit-{1280,375}.png`, `before-plain-prompts-no-kit--1280.png`, `after-easy-kit-{1280,375}.png`, `after-rig-flow-{1280,375}.png`,
`after-rig-flow-probe-working-1280.png`, `after-easy-kit-panel-gate-375.png`.

| # | User goal | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | follow the flow from start to end | Easy kit, two columns | 1280 | pass | `after-easy-kit-1280.png` | each line is short, ends in an arrowhead at the next card, and the row-change lines stay in the gap between the rows |
| 2 | follow the flow on a phone | Easy kit, one column | 375 | pass | `after-easy-kit-375.png` | one straight line down between cards; each gate sits on it with 20 px above and below |
| 3 | tell a gate from a step | both | 375 / 1280 | pass | `after-easy-kit-{375,1280}.png`, `after-rig-flow-{375,1280}.png` | a gate is a capsule with centred mono text on the line; cards are rectangles with a tile |
| 4 | see who works on a step | tap a step | 375 | pass | `after-easy-kit-panel-step-375.png` | the panel "No agent working now." opens 4 px under the step, inside the page |
| B-a | baseline | default | 375 / 1280 | pass | `after-easy-kit-*` | "New flow" is the one solid accent button, in view at both widths (unchanged) |
| B-b | baseline | default | 375 / 1280 | pass | same | title, hint, picker, actions, flow name, drawing: one order (unchanged) |
| B-c | baseline | default | 375 / 1280 | pass | same | cards on one grid, pills centred on their edges, 20 px room, graph centred |
| B-d | baseline | default | 375 | pass | measured | no card or pill under 44 px (cards 200×68, pills 148×52) |
| B-e | baseline | default | 375 | fail (older) | same | pill and sub-line text is 14 px, the page's mono label size, unchanged by this task; corrected after review 1 (P3-1), it was written "pass (older size)" |
| B-f | baseline | empty "My flows" | 375 / 1280 | pass | `before-easy-kit-*` | unchanged by this task |
| B-g | baseline | tap a gate | 375 | pass | `after-easy-kit-panel-gate-375.png` | the panel shows the gate text |
| B-h | baseline | default | 375 | pass | `after-easy-kit-375.png` | one column made for the phone, `scrollWidth` 375 |
| B-i | baseline | default | 375 / 1280 | pass | same | the page's accent only; tokens only |

ux-evaluate (Supervisor): 13 pass, 0 fail, 0 not checked, 0 not checkable.

Seen and left alone (cut list, a later ticket if the owner wants it): an open panel covers the card or pill under it (as before this task);
on *Plain prompts* two steps share the tile letter "C".

## Decisions made for the owner

No session tag: this is not an auto-mode run. The owner's message said to decide the design details as the owner would, so each one is listed.

| # | Decision | Why |
|---|---|---|
| D1 | 20 px of clear room round every gate pill (the criterion asks at least 16) | 4–9 px read as "stuck" |
| D2 | Left-to-right rows that wrap stay; a row change goes bottom → gap → top with rounded turns | reading order = Tab order; the old line was 609–620 px with hooks |
| D3 | No serpentine layout (every second row right to left) | shorter lines, but the reading order would flip on each row |
| D4 | Arrowhead where an edge enters a card; the square port only where an edge leaves | FR-118 says "joined by arrows"; a port under an arrowhead hides it |
| D5 | Capsule pills, 148 px wide, text balanced over up to 3 lines | a gate must not look like a small card |
| D6 | The graph in the middle of the canvas | the spare room was all on the right |
| D7 | The end mark is a round dot, under the last card when it starts a row | it was a lone square after a full-width loop |
| D8 | Three columns now need a 1016 px canvas (was 872) | the price of D1 and D5; the app's canvas is 687–860 px, two columns both before and after |
| D9 | The idle line stays dashed and muted, the working one solid accent | FR-118; state is not shown by colour alone |

---

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | Review 2, `79fac87f`: `web/src/WorkflowView.test.jsx`: AC 1-7 each have a test (table in review 2), red against `main`'s page code (10 tests fail there). AC 8 is covered again: the seven dropped tests are back unchanged; of 18 mutations of the page, 17 are killed (M1, M2, M3, M11 included), the one survivor is the gate `aria-expanded`, a gap `main` has too (P3-2). AC 9 has no jsdom test (real app only) |
| Verification command run | ☑ pass | Review 2: `(cd web && npm test && npm run build)` in `wt-T183` at `79fac87f`: `Test Files  66 passed (66)`, `Tests  2409 passed (2409)`, `Duration  19.96s`, `✓ built in 266ms` (only the usual chunk-size warning) |
| Negative cases hold | ☑ pass | Review 2: `main`'s `WorkflowView.jsx` checked out over the page: 10 tests fail (the new geometry, port, arrow, room and end-mark tests, plus `puts every node in one column ...` and `wraps the row ...`); restored by `git checkout 79fac87f -- web/src/WorkflowView.jsx`, tree clean. My mutations M1 to M20 (list in review 2): 17 of 18 real ones killed, M15 survives (older gap), M20 no-op control passes. Reverse: `main`'s whole test file against the new page: `Tests  5 failed \| 56 passed (61)`, the 5 old-geometry tests the Supervisor replaced on purpose |
| verify | ☑ pass | auto-run by hook, session 28dff2a4-91bd-401b-bd65-194a0df32917, commit e3da932730ec17ef4b618779700c79ceeb38d850, log .claude/verify-runs/T183-e3da932730ec.log — pass |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Review 2: `git diff main...79fac87f`: `web/src/WorkflowView.jsx`, `app.css`, `WorkflowView.test.jsx`, `PRD.md` (FR-118) plus this file; the page code is identical to `eb3bec59`; grep of `web/src` for `workflow-port`, `workflow-edge`, `columnsFor`, `expectPortToPort`: only the page and its test |
| Full smoke suite still green (no regression) | ☑ pass | the same run: 66 files, 2409 tests, all passed (2402 + the 7 restored) |
| **Companion score (easy-verifier)** | ☑ N/A | no easy-verifier tool was run by the reviewer (not offered in this spawn) |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | Review 2, own rig, built page of `79fac87f`, Chrome over CDP (9641 to 9649), 375 and 1280, flows Easy kit, Plain prompts, own Rig flow, Solo, Solo gate, Long gate (12 runs): smallest pill-to-card distance 20 px (Long gate 28.3 at 1280); 0 of 61 sampled points per edge inside a card; every edge starts and ends on its expected port point; an arrowhead on every edge into a card; pill centre 0 px from its edge; edge lengths Easy kit 1280 `188,423,188,471,188,471,188`, 375 `46,44,44,92,92,92,92`. Images read (not committed): `/tmp/claude-1000/s/650196464614/scratchpad/t183-review2/shots/*.png`. No before image taken by the reviewer: the before numbers are the Supervisor's |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | Review 2: the diff uses `var(--color-faint)`, `--color-accent`, `--color-muted`, `--color-bg`, `--space-3`, `--fs-label` only; no new colour or font; no `context-stroke` (0 hits in `app.css` and `WorkflowView.jsx`); `999px` and `50%` radii are literals with precedent in `app.css` |
| **UI: Responsiveness at target viewports** | ☑ pass | Review 2: 375: `scrollWidth` 375 / 375 on 6 flows, 0 targets under 44 px, graph 240 px centred 51.5 / 51.5 in the canvas, panel 4 px under a tapped step and gate, inside the page; 1280: `scrollWidth` 1265 / 1280 (no sideways scroll), two columns, graph centred 30.5 / 30.5 (Easy kit) and 38 / 38 (others) |

---

## Independent review

> Filled by the fresh-context reviewer (`Reviewer: T183`).

Reviewer: T183, fresh context, commit `eb3bec59` (code commit `a7b0be76`), range `main...eb3bec59`, worktree `wt-T183`. Risk Low: no security-review.
`lane_check`: `lane: C2, 4 files, 330 lines, FITS`. Entry point `WorkflowView` / `Line` found in the diff (reachability OK). Personas run: correctness, testing,
maintainability, standards, ux-evaluate (UI diff), over-engineering (one new constant `TURN`, one `<defs>`: no new abstraction with one caller).

### Findings

#### P0 - Must fix
None.

#### P1 - Should fix
| # | File:line | Finding | Confidence | Action |
|---|---|---|---|---|
| P1-1 | `web/src/WorkflowView.test.jsx` (the `describe('the drawing (owner reference)')` block, main lines 270-343) | The diff deletes 7 tests that have nothing to do with geometry and are not in the "Tests that pinned the old geometry, changed on purpose" list: `draws the start card with the count of live sessions placed on the flow, or "no live stream"`, `says "no live stream" on the start card outside a stream provider`, `gives the edge into a working node the active class and the edge into an idle node the idle class`, `draws one edge between neighbours, hidden from assistive tech, and the start edge active once any agent works on the flow`, `keeps the start edge idle while the only working agent has no step yet`, `lists only the steps in the Steps list: the start card and the end marker sit outside it`, `takes the state of its edge: a gate on the edge into a working node is accent, the others idle`. Guide AC 8 says classes `active` / `idle` / `working`, the Steps list and the accessible names must not change. Failure scenario: a later edit makes every edge or every gate pill `idle` (or the start edge never `active`) and `npm test` stays green. Shown by mutation, each in `WorkflowView.jsx`, then restored: (M1) start edge `active: i === 0 ? false : node.active` gives `Tests  60 passed (60)`; (M2) gate className fixed to `workflow-gate idle` gives `60 passed (60)`; (M4) edge className fixed to `workflow-edge idle` gives `60 passed (60)`; (M3) start-card text constant: only 1 test fails. Reverse check: `main`'s whole test file run against the new page: `Tests  5 failed \| 56 passed (61)`, the 5 failures are the old-geometry tests, so all 7 deleted tests still pass on the new code and can be put back unchanged. Count: 59 `it(` on `main`, 58 here; the new tests add 6, so 7 went. | 100 | Restore the 7 tests from `main` (`git show main:web/src/WorkflowView.test.jsx`, lines 270-343 minus the old port-to-port one) and list them nowhere as removed; if the Supervisor means some of them to go, say which and why in the pin-test list |

#### P2 - Recommended
None.

#### P3 - Optional
| # | File:line | Finding | Confidence | Action |
|---|---|---|---|---|
| P3-1 | `web/src/app.css` `.workflow-sub` / `.workflow-gate` (`--fs-label`) | ux-evaluate B-e `fail (older)`: at 375 the pill text and the card sub-line ("idle", "0 live") compute to 14 px (`getComputedStyle`), under the 16 px the baseline asks for body text; titles are 16 px. Not caused by this diff (font untouched), the Supervisor's table says "pass (older size)" | 100 | Leave; raise as debt if the owner wants it |
| P3-2 | `web/src/app.css:601` `.workflow-graph { margin: 0 auto }` | AC 9 "at 1280 the graph is centred" and "no sideways scroll at 375" have no jsdom test (no layout there); only the real-app measurement stands behind them | 75 | Accept: a unit test cannot see CSS; the measured numbers below are the evidence |

Stale-reference sweep (T259): grep for `curved edges`, `port to port`, `left port`, `right port`, `BEND`, `PILL_ROOM`, `workflow-port`, `workflow-edge`, `columnsFor`, `gate pill` outside the guide's files: only `app.css:599` (comment "joined by arrows", still true) and `PRD.md` FR-118's first sentences ("one horizontal line of nodes joined by arrows, gates as small markers"), which the guide leaves out of scope. No P2.

### Acceptance Criteria

| # | Criterion | Test (all in `web/src/WorkflowView.test.jsx`) | Real app (own rig) | Status |
|---|---|---|---|---|
| 1 | pill >= 16 px from every card, 2 columns and 1 column | `keeps at least 16 px of room between a gate pill and every card, at two columns (T183 W-1)`; `keeps the room and centres the pills in one column ... (T183 W-2)`; `keeps the room and the edges in the gap at three columns ...`; red on old code (`8.94`, `8`, `4`) | smallest pill-to-card distance 20 px: Easy kit 375 and 1280, Rig flow 375 and 1280 | pass |
| 2 | in-row edge right-middle to left-middle | `draws an edge in a row from the right-middle to the left-middle, and one to the next row ...` (`expectEdges`); red on old code (cubic) | edges `188` long in a row | pass |
| 3 | row-change edge bottom-middle to top-middle, only in the gap, between the two middles | same test and `expectEdges` (every coordinate incl. control points checked against the gap and the two middles); three-column test | 0 sampled points (60 per edge) inside any card, at all 6 runs | pass |
| 4 | one column: one straight line down the middle | `draws every edge of one column as one straight line down the middle of the cards (T183 W-4)`; red on old code (`[220,56]` vs `[120,88]`) | 375 edges `46,44,44,92,92,92,92`: straight, centred | pass |
| 5 | a port only where an edge leaves; none on a last card with no gate | `gives a card a port only where an edge leaves it ...`; red on old code | ports Easy kit 1280 `right/bottom/right/bottom/right/bottom/right`, 375 all `bottom` | pass |
| 6 | arrowhead (`marker-end`) on every edge into a card, state colour, none into the end mark | `ends every edge into a card in an arrowhead of the edge's own state, and the edge to the end mark in none (T183 W-5)`; red on old code | `marker-end` on 6 of 7 (Easy kit), 5 of 5 (Plain), 5 of 6 (Rig flow; none into the end dot) | pass. The active (accent) state of the edge itself is no longer tested, see P1-1 |
| 7 | pill centred on its edge (in a row, in the gap, in one column) | `centres each gate pill on its edge ...` (not red first, acknowledged), `puts an end mark that starts a row under the last card ...`, one-column test | pills sit on the line in all images | pass. A pill that counts N gates is not asserted for its centre (images show `2 gates` centred) |
| 8 | nothing else changes: Steps list, accessible names, `aria-expanded`, Tab order, panel, whole gate text, counts, classes `active`/`idle`/`working` | still covered: `ties the node to its panel with aria-expanded`, gate order in the DOM (`puts each gate as a focusable label ...`), whole gate text (`shows the whole gate text in its pill`), `working` class and counts (`highlights the node of a working agent ...`), panel tests. No longer covered: edge and gate `active`/`idle` classes, start-card text, Steps list holds only steps (the 7 deleted tests) | panels open 4 px under the tapped step and gate at 375 and 1280, `aria-expanded="true"` | FAIL on test coverage (P1-1); behaviour itself unchanged on the real app |
| 9 | 375: no sideways scroll, no target under 44 px; 1280: graph centred | none (jsdom has no layout) | 375 `scrollWidth` 375 / 375; 0 targets under 44 px (cards 200x68, pills 148x52); graph centred 51.5 / 51.5 at 375, 30.5 / 30.5 (Easy kit) and 38 / 38 (Plain, Rig flow) at 1280; `scrollWidth` 1265 < 1280 at 1280 | pass (measured; P3-2) |

### Edge cases (guide checklist)

| Edge case | Covered by | Result |
|---|---|---|
| one step, no gate | no dedicated test; the path (`out` unset, no gate) is the one `Ship` takes on Plain (`sides(node('Ship'))` is `[]`) | pass by code and that test |
| two or more gates on one edge, in a row and at a row change | existing `draws the gates of one edge as one pill ...` (count and panel); real app: Rig flow `2 gates` pill, in a row at 1280 and between two rows at 375, 20 px room | pass on the real app; centring of an N-gate pill not asserted in a test |
| a gate after the last step (end mark), in a row and at a row change | `puts an end mark that starts a row under the last card ...` (row change), Easy kit last pill test (in a row); real app both (Easy kit 1280 dot in a row, Rig flow 1280 dot under `Ship`, one straight line) | pass |
| a gate whose step the flow lacks | existing `follows the route: ... a gate whose step is unknown`; goes through the end-mark path above | pass |
| an extra stage node of easy-kit | existing `gives a stage id the route lacks its own node at the end of easy-kit`; no geometry assertion | pass (not geometry-tested) |
| three or more columns | `keeps the room and the edges in the gap at three columns ...` (`atWidth(1100)`), `columnsFor(1280)` is 3; not reachable in the real app (canvas 689 px) | pass in the page test only |
| pin-test pre-flight | grep of `workflow-port`, `workflow-edge`, `columnsFor`, `expectPortToPort` in `web/src/*.test.jsx`: only `WorkflowView.test.jsx` | pass |
| WebKitGTK: no Chrome-only feature | `context-stroke`: 0 hits; markers with `markerUnits="userSpaceOnUse"` and plain `Q`/`L` paths; `text-wrap: balance` degrades to the old wrap | pass by reading; not run in WebKitGTK |

### ux-evaluate (own rig, 375 and 1280, images read)

Rig: `/tmp/claude-1000/s/650196464614/scratchpad/t183-review/` (`serve.sh`, `shoot.mjs`, `panel.mjs`, `run.sh`, `run2.sh`); the app started only as the spawn prompt said (`env -i`, temp `HOME`, empty `EASY_PERSONAL_AGENT_ROOT`, temp `EASY_PERSONAL_HOME` with a copy of `rust/parity/store-v11.sqlite`, `PATH=/usr/bin:/bin`, `--no-ingest`); Chrome 9631, 9632; own flow saved into the temp home only; server stopped by its PID. Screenshots under `shots/` (not committed): `canvas-easy-kit-{375,1280}.png`, `canvas-rig-flow-{375,1280}.png`, `canvas-plain-{375,1280}.png`, `easy-kit-375.png`, `panel-{step,gate}-{375,1280}.png`.

| # | User goal | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | follow the flow from start to end | Easy kit, two columns | 1280 | pass | `canvas-easy-kit-1280.png` | each line is short (188 / 423 / 471 px), ends in an arrowhead at the next card; the row-change lines leave a bottom port, run in the gap and enter a top side; none runs behind or along a card (0 of 60 sampled points per edge inside a card) |
| 2 | follow the flow on a phone | Easy kit, one column | 375 | pass | `canvas-easy-kit-375.png`, `easy-kit-375.png` | one straight dashed line down the middle between cards; each gate capsule sits on it with 20 px above and below |
| 3 | tell a gate from a step | both | 375 / 1280 | pass | `canvas-easy-kit-*`, `canvas-rig-flow-*` | a gate is a capsule with mono text on the line; cards are rectangles with a tile; the end is a small round dot |
| 4 | see who works on a step | tap a step | 375 | pass | `panel-step-375.png` (also `panel-step-1280.png`) | "No agent working now." opens 4 px under the step, left 87.5, right 287.6 of 375, `aria-expanded="true"`, `scrollWidth` 375 |
| B-a | one primary action in view | default | 375 / 1280 | pass | `easy-kit-375.png`, `panel-step-1280.png` | "New flow" is the one solid accent button, in the first screen at both widths (unchanged) |
| B-b | hierarchy | default | 375 / 1280 | pass | same | title, hint, picker, actions, flow name, drawing: one order |
| B-c | spacing, one grid | default | 375 / 1280 | pass | `canvas-*` | cards on one grid, pills centred on their edges with 20 px room, graph centred |
| B-d | touch targets >= 44 px | default | 375 | pass | measured | 0 cards or pills under 44 px (`getBoundingClientRect`; `tap_probe.py` not used: the target is a live page) |
| B-e | text >= 16 px | default | 375 | fail (older) | `canvas-easy-kit-375.png` | pill text and sub-lines are 14 px, titles 16 px; font untouched by this diff (P3-1) |
| B-f | named states | empty "My flows" | 375 / 1280 | not checked: my rig always holds "Rig flow", and the diff does not touch the picker | - | - |
| B-g | feedback after an action | tap a gate | 375 / 1280 | pass | `panel-gate-375.png`, `panel-gate-1280.png` | the panel shows the gate text 4 px under the pill |
| B-h | phone layout | default | 375 | pass | `easy-kit-375.png` | one column made for the phone, no sideways scroll (`scrollWidth` 375), nothing clipped |
| B-i | one visual language | default | 375 / 1280 | pass | same | the page's accent only; existing tokens |

ux-evaluate (reviewer): 11 pass, 1 fail (older), 1 not checked, 0 not checkable. Overall: not all pass; the one fail is older debt (P3), the one not checked is outside the diff. No `fail` caused by the diff.

Seen and left alone (older, not this diff): an open panel covers the card or pill under it (375, `panel-gate-375.png`); the start card (64 px) and a step card (68 px) in one row are not the same height.

### What I could not check
- A step with a working agent on the real app (the rig's home has no live session): the accent edge, arrowhead and card look were not seen by me; only the page tests (`ends every edge into a card in an arrowhead of the edge's own state`, `highlights the node of a working agent`) cover the class logic. The edge and gate `active` class itself is unpinned (P1-1).
- WebKitGTK (the app window): only Chrome ran. No `context-stroke` is used; `text-wrap: balance` and SVG `marker` behaviour in WebKitGTK are read from the code, not seen.
- The empty "My flows" state (B-f) and a canvas wider than 860 px (three columns are tested in the page test only).
- The Supervisor's before images and its 1280 room numbers: it reports 51 / 50 px left and right of the graph; I measured 30.5 / 30.5 (Easy kit) at a canvas of 689 px. Both are centred; the difference is the canvas width of my window, not a defect.
- `verify` row and the merge gate: the Supervisor's.

Review verdict: FAIL
Counts: P0 0, P1 1, P2 0, P3 2. Reason: the page change and its geometry tests are sound (10 new or changed tests red on the old code, full suite `2402 passed`, no problem on the real app at 375 and 1280), but 7 tests that guard AC 8 were deleted without being listed, and three mutations of the edge and gate `active`/`idle` classes pass the suite. Putting the 7 tests back from `main` (they pass on the new code) clears it.

---

## After review 1 (Supervisor)

- **P1-1, fixed.** The seven tests are back in `web/src/WorkflowView.test.jsx`, copied unchanged from `main` (lines 270-343 there), in the same `describe`. I dropped them by mistake when I rewrote the geometry tests; nothing in the guide asked for it. No page code changed.
  - `npx vitest run src/WorkflowView.test.jsx`: `Tests  67 passed (67)` (60 + 7).
  - With the edge class and the gate class fixed to `idle` in `WorkflowView.jsx`: `Tests  3 failed | 64 passed (67)` — the three restored class tests fail. The page file was put back after the run.
  - Verification Command: `Test Files  66 passed (66)`, `Tests  2409 passed (2409)`, build fine (only the usual chunk-size warning).
- **P3-1, accepted, not changed.** The B-e row of my UX table now says `fail (older)`. The 14 px label size is used across the page and is not from this diff; changing it is outside this guide.
- **P3-2, accepted, not changed.** AC 9 stays measured on the real app only: jsdom has no layout, so a test of the centring would only test the mock.

## Independent review 2

> Filled by the second fresh-context reviewer (`Reviewer: T183`), on the commit that holds the fix above.

Reviewer: T183, review 2, fresh context, commit `79fac87f`, range `main...79fac87f`, worktree `wt-T183`. Risk Low: no security-review. The page code
(`WorkflowView.jsx`, `app.css`, `PRD.md`) is byte-identical to review 1's `eb3bec59` (`git diff eb3bec59 79fac87f` touches only this file and
`WorkflowView.test.jsx`), but I judged the whole diff again and did not reuse review 1's numbers. Personas: correctness, testing, maintainability,
standards, ux-evaluate (UI diff). `agents/qa-expert.md` is not in the repo: the file is `agents/qa.md` (it holds the same role), read instead.

### Findings

#### P0 - Must fix
None.

#### P1 - Should fix
None. Review 1's P1-1 is closed: the seven tests are back, unchanged from `main`, and they bite (mutations below).

#### P2 - Recommended
None.

#### P3 - Optional
| # | File:line | Finding | Confidence | Action |
|---|---|---|---|---|
| P3-1 | `web/src/app.css` `.workflow-sub`, `.workflow-gate` (`--fs-label`) | ux-evaluate B-e: pill and card sub-line text is 14 px at 375, under the 16 px of the baseline. Not from this diff (font untouched); the Supervisor's table says `fail (older)` since review 1 | 100 | Leave; debt for the owner to decide (as review 1) |
| P3-2 | `web/src/WorkflowView.jsx` gate `<button aria-expanded={panel.open === key}>`, no test | Mutation M15 (gate `aria-expanded` removed) leaves `Tests  67 passed (67)`: `ties the node to its panel with aria-expanded` pins the step card only. The same gap is on `main` (test line 606 there), and this diff did not touch that attribute, so it is not caused by T183 | 100 | Accept; a later test may pin it |
| P3-3 | `web/src/app.css` `.workflow-graph .workflow-gate` | A three-line gate text in the 148x52 capsule (own flow, 110-character gate: "Is the request / clear enough / to plan from,…") sits about 3 px from the capsule's curved top and bottom; read in `rig-1280-canvas.png` it is not clipped and stays legible. Cosmetic only | 60 | Leave; if the owner minds, give the pill 56 px (touches the gap constants) |
| P3-4 | `PRD.md` FR-118, first sentences | "one horizontal line of nodes joined by arrows, gates as small markers" is older than the "Drawing" sentence this diff rewrote; the rows wrap into a grid and gates are capsules. The guide scopes only the "Drawing" sentence | 75 | Leave; same note as review 1's sweep |

Mutation tests of `WorkflowView.jsx` (each: one string replaced, `npx vitest run src/WorkflowView.test.jsx` run, the file then restored by
`git checkout 79fac87f -- web/src/WorkflowView.jsx`; the tree was clean after the last run; script `t183-review2/mutate.mjs` in my scratch folder). Baseline `Tests  67 passed (67)`:

| # | Mutation | Result |
|---|---|---|
| M1 | edge class fixed `workflow-edge idle` | `Tests  2 failed \| 65 passed (67)` killed |
| M2 | gate class fixed `workflow-gate idle` | `Tests  1 failed \| 66 passed (67)` killed |
| M3 | start edge never active (`i === 0 ? false`) | `1 failed \| 66 passed` killed |
| M4 | a `workflow-port left` put back in every card | `1 failed \| 66 passed` killed |
| M5 | arrowhead removed (`markerEnd={undefined}`) | `1 failed \| 66 passed` killed |
| M6 | arrowhead also into the end mark | `1 failed \| 66 passed` killed |
| M7 | arrowhead marker always the idle one | `1 failed \| 66 passed` killed |
| M8 | `PILL_ROOM` 20 to 10 | `4 failed \| 63 passed` killed |
| M9 | row-change edge leaves the card middle, not its bottom | `7 failed \| 60 passed` killed |
| M10 | end mark that starts a row back in its own column | `1 failed \| 66 passed` killed |
| M11 | start card text fixed to "no live stream" | `2 failed \| 65 passed` killed |
| M12 | pill x in the gap off by a half-step | `4 failed \| 63 passed` killed |
| M13 | `ROW_GATE` room 20 to 8 | `3 failed \| 64 passed` killed |
| M14 | node `active` always false | `3 failed \| 64 passed` killed |
| M15 | gate `aria-expanded` removed | `67 passed` SURVIVED (P3-2, older gap) |
| M17 | one-column edge 5 px off the middle | `4 failed \| 63 passed` killed |
| M18 | start card port always on the bottom | `1 failed \| 66 passed` killed |
| M19 | a port on the last card too | `1 failed \| 66 passed` killed |
| M20 | no-op control (an extra constant) | `67 passed` as it must |

Review 1's survivors (edge class, gate class, start edge never active, start-card text) are all killed now (M1, M2, M3, M11).

Two more runs, both restored (`git status`: only the untracked `.cargo/`): `main`'s `WorkflowView.jsx` under the branch's tests: 10 tests fail (the geometry, port,
arrow, room and end-mark tests, plus `puts every node in one column ...` and `wraps the row ...`), so the new tests are red on the old drawing; `main`'s whole
test file under the branch's page: `Tests  5 failed | 56 passed (61)`, the 5 being the old-geometry tests the Supervisor replaced on purpose (listed above).

`it(` names, `main` against `79fac87f`: 59 on `main`, 65 here. Missing from the branch: `draws every edge from the right port of its source to the left port of its target ...`,
`never puts a gate pill on a card, at two columns (T180 UX-26)`, `never puts a gate pill on a card in one column ... (T180 UX-26)`: all three are in the Supervisor's
"changed on purpose" list and each has a stricter successor (`draws an edge in a row ...` and `draws every edge of one column ...`; the two `keeps ... room ...` tests).
`puts every node in one column on a narrow canvas` and `wraps the row to the canvas width ...` keep their names and changed their body (listed). 59 - 3 + 9 new = 65.
The seven tests review 1 found dropped are present with unchanged text (the diff shows no removed line for them). No `.only` or `.skip` was added (one `it.each`-like hit exists on both sides).

### Verification Command (`cd web && npm test && npm run build`, in `wt-T183` at `79fac87f`)

```
 Test Files  66 passed (66)
      Tests  2409 passed (2409)
   Duration  19.96s (tests 69%, environment 25%, setup 4%, import 2%, transform 1%)
✓ built in 266ms
```
(the build prints only the usual chunk-size warning; the first run printed the same counts before the build)

### Acceptance Criteria

Real app = my own rig (`/tmp/claude-1000/s/650196464614/scratchpad/t183-review2/`), the built page of `79fac87f`, Chrome over CDP (9641 to 9649), measured with
`getBoundingClientRect` and 61 sampled points per edge (`getPointAtLength`). Flows: Easy kit, Plain prompts, own `Rig flow` (5 steps, a 110-character gate, 2 gates on one
edge, a gate after the last step), `Solo` (one step, no gate), `Solo gate` (one step, one gate after it), `Long gate` (a 110-character gate, 3 steps).

| # | Criterion | Test (all in `web/src/WorkflowView.test.jsx`) | Real app | Status |
|---|---|---|---|---|
| 1 | pill >= 16 px from every card, 2 columns and 1 column | `keeps at least 16 px of room ... at two columns (T183 W-1)`, `keeps the room and centres the pills in one column ... (T183 W-2)`, three-column test; red on `main`'s page | smallest pill-to-card distance 20 px at 1280 and 375 on Easy kit, Rig flow and Solo gate; Long gate 28.3 (1280) and 20 (375) | pass |
| 2 | in-row edge: right-middle to left-middle | `draws an edge in a row from the right-middle ...` (`expectEdges`) | every in-row edge starts and ends on those points (0.6 px), length 188 | pass |
| 3 | row-change edge: bottom-middle to top-middle, only in the gap and between the two middles | same test; every coordinate incl. control points is checked | every row-change edge starts and ends on the bottom/top middles, `inGap` and `betweenMiddles` true, 0 of 61 sampled points inside any card, in all 12 flow-and-width runs; lengths Easy kit 1280 `188,423,188,471,188,471,188` | pass |
| 4 | one column: one straight line down the middle | `draws every edge of one column as one straight line down the middle ... (T183 W-4)` | 375: every edge is a bottom-to-top line, `46,44,44,92,92,92,92`, `startOK`/`endOK` true | pass |
| 5 | a port only where an edge leaves; none on a last card with no gate | `gives a card a port only where an edge leaves it ...` | Easy kit 1280 `right,bottom,right,bottom,right,bottom,right`; 375 all `bottom`; Plain and Solo last card `-` (no port) | pass |
| 6 | arrowhead (`marker-end`) on every edge into a card, state colour, none into the end mark | `ends every edge into a card in an arrowhead of the edge's own state ...` | `marker-end` on 6 of 7 (Easy kit), 5 of 5 (Plain), 5 of 6 (Rig flow), 1 of 1 (Solo), 1 of 2 (Solo gate); the edge to the end mark has none; idle marker fill = the idle edge stroke `rgb(110, 119, 114)`. Active state seen only in a class probe (see below) | pass |
| 7 | pill centred on its edge | `centres each gate pill on its edge ...`, `puts an end mark that starts a row ...`, one-column test | distance of each pill centre to the nearest point of an edge path: 0 px for all pills on Easy kit, Rig flow (incl. the `2 gates` pill, in a row at 1280 and between rows at 375), Solo gate, Long gate | pass |
| 8 | nothing else changes: Steps list, names, `aria-expanded`, Tab order, panel, whole gate text, counts, classes | the seven restored tests plus `ties the node to its panel with aria-expanded`, `shows the whole gate text in its pill`, panel tests; M1, M2, M3, M11, M14 kill the class and text mutations | panel under a tapped step and under a tapped gate: 4 px under it, inside the page, `aria-expanded="true"`, at 1280 (left 311, right 511 of 1280) and 375 (left 88, right 288 of 375) | pass (the only gap is P3-2, older) |
| 9 | 375: no sideways scroll, no target under 44 px; 1280: graph centred | none (jsdom has no layout) | 375: `scrollWidth` 375 of 375 on every flow, 0 cards or pills under 44 px (cards 200x68, start 200x64, pills 148x52), graph 240 px centred 51.5 / 51.5 in the canvas. 1280: `scrollWidth` 1265 (no sideways scroll; the page is narrower than the window by its scroll bar), graph 628 px centred 30.5 / 30.5 (Easy kit, canvas 689) and 38 / 38 (others, canvas 704) | pass (measured only; the same note as review 1's P3-2) |

### Edge cases (guide checklist)

| Edge case | Covered by | Result |
|---|---|---|
| one step, no gate | `Solo` on the real app (375 and 1280): start card, one card, one edge with an arrowhead, no port on the last card | pass |
| two or more gates on one edge, in a row and at a row change | Rig flow: the `2 gates` pill is in a row at 1280 and between two rows at 375; pill centre 0 px from the edge, 20 px of room; existing test `draws the gates of one edge as one pill ...` | pass |
| a gate after the last step (end mark), in a row and at a row change | Easy kit 1280: end dot in a row; Rig flow 1280 and Solo gate at both widths: the dot is under the last card, one straight line, no run back (`puts an end mark that starts a row ...` as test) | pass |
| a gate whose step the flow lacks | the real server refuses such an own flow (`flows.json is not valid: ... after must name a step of this flow`), so it cannot be drawn there; the page test `follows the route: ... a gate whose step is unknown` still passes | pass in the page test only |
| an extra stage node of easy-kit | existing `gives a stage id the route lacks its own node at the end of easy-kit`; no geometry assertion, and not seen on the real app (the rig has no such session) | pass in the page test only |
| three or more columns | `keeps the room and the edges in the gap at three columns ...` (width 1100); the app's canvas is at most 704 px in my window | pass in the page test only |
| a 110-character gate | Rig flow and Long gate at both widths: clamped to three lines, not clipped, room 20 px or more (P3-3) | pass |
| pin-test pre-flight | grep of `workflow-port`, `workflow-edge`, `columnsFor`, `expectPortToPort` in `web/src`: only `WorkflowView.test.jsx` and the page files | pass |
| WebKitGTK: no Chrome-only feature | grep `context-stroke` in `app.css` and `WorkflowView.jsx`: 0; plain `marker`, `Q`/`L` paths, `text-wrap: balance` degrades to the old wrap | pass by reading; not run in WebKitGTK |

### ux-evaluate (own rig, 375 and 1280, images read)

Images read (not committed), full paths start `/tmp/claude-1000/s/650196464614/scratchpad/t183-review2/shots/`: `easykit-{1280,375}-canvas.png`, `rig-{1280,375}-canvas.png`,
`rig-1280-probe.png`, `plain-1280-canvas.png`, `sologate-375-canvas.png`, `longgate-1280-canvas.png`, `easykitP-1280-panel-step.png`, `easykitP-375-panel-gate.png`.
The server ran only as the spawn prompt said (`env -i`, temp `HOME`, empty `EASY_PERSONAL_AGENT_ROOT`, temp `EASY_PERSONAL_HOME` with a copy of `rust/parity/store-v11.sqlite`
and my `flows.json`, `PATH=/usr/bin:/bin`, `--no-ingest`); the real easy-brain was never run, `POST /api/brain/state` never called, no token printed; my server was stopped by its PID, my Chrome processes ended (0 left).

| # | User goal | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | follow the flow from start to end | Easy kit, two columns | 1280 | pass | `easykit-1280-canvas.png` | each line is short (188 / 423 / 471 px) and ends in an arrowhead at the next card; row-change lines leave a bottom port, run in the gap and enter a top side; none runs behind or along a card (0 of 61 points per edge inside a card) |
| 2 | follow the flow on a phone | Easy kit, one column | 375 | pass | `easykit-375-canvas.png` | one straight dashed line down the middle between cards; each gate capsule sits on it with 20 px above and below |
| 3 | tell a gate from a step | both | 375 / 1280 | pass | `easykit-*`, `rig-*`, `longgate-1280-canvas.png` | a gate is a capsule with centred mono text on the line; cards are rectangles with a tile; the end is a small round dot on the line |
| 4 | see who works on a step | tap a step, tap a gate | 375 / 1280 | pass | `easykitP-1280-panel-step.png`, `easykitP-375-panel-gate.png` | the panel opens 4 px under the tapped step or gate, inside the page, `aria-expanded="true"`, `scrollWidth` 375 / 1265 |
| B-a | one primary action in view | default | 375 / 1280 | pass | `easykitP-1280-panel-step.png` | "New flow" stays the one solid button; unchanged by the diff |
| B-b | hierarchy | default | 375 / 1280 | pass | same | title, hint, picker, actions, flow name, drawing: one order |
| B-c | spacing, one grid | default | 375 / 1280 | pass | `easykit-*`, `rig-*` | cards on one grid, pills centred on their edges with 20 px room, graph centred |
| B-d | touch targets >= 44 px | default | 375 | pass | measured | 0 cards or pills under 44 px on 6 flows (cards 200x68, pills 148x52) |
| B-e | text >= 16 px | default | 375 | fail (older) | `easykit-375-canvas.png` | pill and sub-line text is 14 px (the page's mono label size), titles 16 px; not from this diff (P3-1) |
| B-f | named states | empty "My flows" | 375 / 1280 | not checked | - | my rig always holds own flows, and the diff does not touch the picker or its empty state |
| B-g | feedback after an action | tap a gate | 375 / 1280 | pass | `easykitP-375-panel-gate.png` | the panel shows the whole gate text under the pill |
| B-h | phone layout | default | 375 | pass | `easykit-375-canvas.png` | one column for the phone, `scrollWidth` 375, nothing clipped |
| B-i | one visual language | default | 375 / 1280 | pass | all | the page's accent, muted and faint tokens only; no new colour or font |

ux-evaluate (reviewer 2): 11 pass, 1 fail (older, B-e), 1 not checked (B-f), 0 not checkable. No fail is caused by this diff.

Working look: I could not make a live session in my temp home, so I did what the Supervisor did, in the screenshot only: set the classes the page sets
(`active` on an edge and its pill, `working` on its card, the `-active` marker) in `rig-1280-probe.png`. It shows the accent edge, an accent arrowhead, an accent pill and
card. This proves the CSS for those classes; the real class logic is covered by the page tests (M1, M2, M3, M7, M14 kill its mutations).

Seen and left alone (older): an open panel covers the card or pill under it (`easykitP-1280-panel-step.png`); on Plain prompts two steps share the tile letter "C" (the guide's cut list).

### What I could not check
- A step with a working agent on the real app (no live session in the rig): only the class probe and the page tests.
- WebKitGTK, the app window: only Chrome ran; markers, `text-wrap: balance` and the capsule radius are read from the code.
- Three columns or more on the real app (the canvas is at most 704 px at 1280); the page test covers them at width 1100.
- A gate whose step the flow lacks, and an extra stage node of easy-kit, on the real app (the server refuses the first in an own flow; the second needs a live session).
- The empty "My flows" state (B-f), and the Supervisor's before images (I took none; the before numbers are the Supervisor's).
- `verify`, the merge gate and the board row: the Supervisor's.

Review verdict: PASS
Counts: P0 0, P1 0, P2 0, P3 4. Verification Command: `Test Files  66 passed (66)`, `Tests  2409 passed (2409)`, build fine. Acceptance Criteria 1 to 9 pass (AC 9 measured on the real app only); ux-evaluate 11 pass, 1 fail (older), 1 not checked, 0 not checkable.

## After review 2 (Supervisor)

- Review 2 passed on `79fac87f` (P0 0, P1 0, P2 0, P3 4). No code or test line changed after that commit: the commits after it hold this record and `memory/` only.
- The four P3 findings are left as they are: the 14 px label size and the FR-118 first sentences are older and outside the guide; the gate `aria-expanded` test gap is also on `main`; the 3 px at the capsule ends is cosmetic. None is turned into a ticket without the owner.
- HTML report: `reports/code-review_T183_20261213T160642.html` (git-ignored): Risk 8, Quality 92, Effort 10.
- Hook warning at both reviewer spawns: `PROJECT_SPEC.md` has no `## Readiness` section (the owner's to fill or waive).
- **Memory**: `memory/learnings.md` and `memory/decisions.md`, one entry each (2026-12-13, T183).
- **Not done**: no push. Merged `69f9f701` on 2026-12-13 after the owner typed "merge T183 [admin]" (auto verify pass on `e3da9327`; the merge gate let it through from the main checkout); a working agent on the real app, WebKitGTK and three columns on the real app were not checked; the .deb built on 2026-12-13 is from `c6763db3` and does not hold this change.

## Demonstration

**BEFORE** (real app, `main` `c6763db3`, captured 2026-12-13 07:14 +0700, before the first implementation commit; `wfrig/shots/before-1280.json`, `before-375.json`):

```
1280 easy-kit  pill-card min 4 px | edge len 132,609,132,620,132,620,132 | edges behind a card 3 | arrowheads 0
 375 easy-kit  pill-card min 8 px | edge len 307,307,307,323,323,323,323 | edges behind a card 0 | arrowheads 0
```

**AFTER** (real app, `a7b0be76`, the same rig; `wfrig/shots/after-1280.json`, `after-375.json`):

```
1280 easy-kit  pill-card min 20 px | edge len 188,423,188,471,188,471,188 | edges behind a card 0 | arrowheads 6 of 7 edges (none into the end mark)
 375 easy-kit  pill-card min 20 px | edge len 46,44,44,92,92,92,92       | edges behind a card 0 | arrowheads 6 of 7 edges
```

**DELTA**: on the Workflow tab the owner can follow a flow from card to card along short lines with arrowheads, and each gate sits on its line with clear room, on a phone and on a desktop.

**WITNESS**: the Supervisor's runs are in `memory/event-trace/T183.jsonl` (session `2b3bcae8-9a90-4c13-a209-91ec0855364a`); the reviewer's own real run is under "Independent review".
