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
| B-e | baseline | default | 375 | pass (older size) | same | pill and sub-line text is the page's mono label size, unchanged by this task |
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
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☐ pass / ☐ fail | [reviewer] |
| Verification command run | ☐ pass / ☐ fail | [reviewer] |
| Negative cases hold | ☐ pass / ☐ fail | [reviewer] |
| verify | ☐ pass / ☐ fail / ☐ N/A | [leave it: the auto verify hook writes this row] |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☐ pass / ☐ fail | [reviewer] |
| Full smoke suite still green (no regression) | ☐ pass / ☐ fail | [reviewer] |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☐ N/A | [reviewer or Supervisor] |
| **UI: Visual regression (diff or verdict pasted)** | ☐ pass / ☐ fail / ☐ N/A | [reviewer] |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☐ pass / ☐ fail / ☐ N/A | [reviewer] |
| **UI: Responsiveness at target viewports** | ☐ pass / ☐ fail / ☐ N/A | [reviewer] |

---

## Independent review

> Filled by the fresh-context reviewer (`Reviewer: T183`).

---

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
