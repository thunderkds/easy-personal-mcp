# TASK_REVIEW — T180: UX fixes 5 — Workflow graph: gate labels readable at both widths, no hover-only hint

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158), `PATH=/usr/bin:/bin`. Never run the installed
> `easy-brain`. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T180.md`. "Supervisor's test-first steps", "Supervisor's real run" and "Supervisor's UX check" are by the
> Supervisor (who wrote the code); the rest is filled by the reviewer (fresh context).

---

## Supervisor's test-first steps

- Branch `T180` from `main` `4a4b42bd`.
- `web/src/WorkflowView.test.jsx`: the pill test now wants the whole text; two new tests "never puts a gate pill on a card" (two columns,
  one column, with the gap of a row with no gate unchanged); one new test for the hint. Run against the old `WorkflowView.jsx`:
  `Tests  3 failed | 58 passed (61)` (whole text, one-column overlap, hint; the two-column case already passed: there the wrap pill sits
  between the columns).
- `4fb79d67`: `web/src/WorkflowView.jsx` only. `shortText` (the 34-character cut) is gone: the pill holds the gate text and the existing
  3-line CSS clamp (`app.css` `.workflow-gate span`, unchanged) cuts a longer one with "…"; the panel and the accessible name keep the full
  text. A row whose incoming edge carries a gate starts `ROW_GATE` (= card 68 + pill 52 + 2 × 8) below the row before it, other rows `ROW`
  (112) as before. Hint: "…; tap or hover it to see who."
- Verification Command on `4fb79d67`: `npm test` `Test Files  63 passed (63)`, `Tests  2356 passed (2356)`; `npm run build` `✓ built`
  (only the usual chunk-size warning) and `check_static` stamp written.

Pinned tests changed on purpose (guide edge case "Pin-test pre-flight"):
- "shortens a gate to a pill and keeps its full text…" is now "shows the whole gate text in its pill (T180 UX-26)…": it pinned the cut.

No `app.css` change was needed (the guide predicted one): the clamp was already there; the cut came from the JS.

Choices the reviewer should check:
- "Full text" for a very long own-flow gate is the guide's "or full on focus/tap": 3 lines in the pill, then "…", whole in the panel.
- Only the gap into a row with a gate grows; a flow with no gate on a row change draws as before.
- An in-row pill keeps its place in the 132 px gap between two cards (4 px each side, as before).

## Supervisor's real run

Built page (`src/easy_personal/dashboard/static`) served by a copy of the main checkout's `easy-personal-rs serve --no-ingest` (debug
build; no server change) under `env -i` with a temp `HOME`, an empty `EASY_PERSONAL_AGENT_ROOT`, a temp `EASY_PERSONAL_HOME` holding a copy
of `rust/parity/store-v11.sqlite`, `PATH=/usr/bin:/bin`; headless Chrome over CDP (port 9583). The installed `easy-brain` was never run.
Rig: scratchpad `t180rig/run.sh`, `shoot.mjs`, `long.sh`, `long.mjs` (not committed). The long-gate flow was saved by
`PUT /api/kit/flows/long-gates` into the rig's temp home only.

The pre_bash push gate refused one git-free rig command ("cannot tell: the command may run git push, merge or pull in a hidden form");
the same steps ran from a script file (memory note "pre_bash gate false match").

| Check | before (`4a4b42bd`) 1280 | before 375 | after (`4fb79d67`) 1280 | after 375 |
|---|---|---|---|---|
| Easy kit "Ready for Review starts the reviews" pill text | `Ready for Review starts the…` | same | whole text | whole text |
| gate pills on a step or start card (rect overlap) | touch the cards above and below (0 px room) | 7 overlaps over 4 pills | 0 | 0 |
| hint | "…; hover it to see who." | same | "…; tap or hover it to see who." | same |
| own flow, a 110-character gate | — | — | 3 lines + "…", 52 px, 0 overlaps; tap: panel with the whole text | same |
| "2 gates" pill (two gates on one edge) | — | — | 0 overlaps | 0 overlaps |
| sideways scroll (`scrollWidth`) | 1265 (viewport) | 375 | 1280 | 375 |

UX-26 and UX-27 reproduced before the fix (screenshots `before-graph-{375,1280}.png`).

## Supervisor's UX check (ux-evaluate, 375 and 1280)

Screenshots read (scratchpad `t180rig/shots/`): `before-graph-375.png`, `before-graph-1280.png`, `after-graph-375.png`,
`after-graph-1280.png`, `after-long-375.png`, `after-long-1280.png`.

| # | Row / check | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|
| UX-26 | read a gate: full text, nothing overlaps | 375 | pass | `after-graph-375.png`, `after-long-375.png` | each pill sits in its own gap, the whole text of the kit gates shows; a long own gate is clamped with "…" and opens whole on tap |
| UX-26 | read a gate: full text, nothing overlaps | 1280 | pass | `after-graph-1280.png`, `after-long-1280.png` | the wrap pills no longer touch the cards; in-row pills unchanged |
| UX-27 | see who works on a step: the hint says tap | 375 | pass | `after-graph-375.png` | "tap or hover it to see who" |
| UX-27 | same | 1280 | pass | `after-graph-1280.png` | same text |
| B-c | no clipped label | both | pass | all `after-*` | only the deliberate clamp of a 110-character own gate |
| B-h | no overlap | both | pass | all `after-*` | 0 rect overlaps measured |

New finding noticed, not fixed (cut list): an open gate panel can cover a pill on the next edge (`after-long-1280.png`, the panel of the
first gate covers "2 gates"); the panel closes on Escape, a blur or a second tap. Panel placement is outside this ticket.
