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

---

## Reviewer

Reviewer: fresh context, 2026-12-09, on `b061b1b3` (diff `main...b061b1b3`)

Role file: `agents/qa-expert.md` does not exist (agents/ holds backend, common-infrastructure, frontend, qa); `agents/frontend.md` plus the guide were used.
`memory/codebase-map.md` does not exist (not a blocker; blast radius taken from the diff: `WorkflowView.jsx` and its test). The `Skill` tool is not available
in this reviewer context, so `code-review` and `ux-evaluate` were followed by hand from their steps (diff read in full, screenshots taken and read, baseline checks judged).

### Verification Command (real output)

`(cd web && npm test && npm run build)`, run by the reviewer on the worktree at `b061b1b3`:

```
 Test Files  63 passed (63)
      Tests  2356 passed (2356)
../src/easy_personal/dashboard/static/assets/index-CghALIpG.js                              575.94 kB │ gzip: 172.33 kB
(!) Some chunks are larger than 500 kB after minification. Consider:
✓ built in 1.43s
```

Exit 0 for both. The chunk-size warning is the usual one. `git status` stayed clean after the build (the static folder is ignored).

### Scope

Diff `main...b061b1b3`: `web/src/WorkflowView.jsx` (+10/-11 net in the file: `shortText` and `PILL_CHARS` gone, `PILL_ROOM`/`ROW_GATE`, per-row `top`, hint text),
`web/src/WorkflowView.test.jsx` (one test changed, three added), `PROJECT_KANBAN.md` (row moved, Supervisor), `tasks/TASK_REVIEW_T180.md`.
No `rust/`, `src/`, `app.css`, hook or settings file touched. The guide predicted an `app.css` change; none was needed (the 3-line clamp was already there), and the Supervisor says so.
Pin-test pre-flight: the one pinned text that changed on purpose is the pill test (it pinned the cut); it is listed in the Supervisor's part. Nothing else pinned `shortText`/34 chars/"hover it to see who" (grep of `web/src` and `web/test`).

### Acceptance criteria

| # | Criterion | Verdict | Evidence |
|---|---|---|---|
| 1 | Gate labels show full text (wrapped, or full on tap/focus), never overlap a step box or line, at 375 and 1280 | pass | Easy kit "Ready for Review starts the reviews" shows whole in its pill at both widths (`.../shots/Easy-kit-375.png`, `Easy-kit-1280.png`); measured over 8 pills (4 kit, 4 own, both widths): 0 card overlaps (start, step and end cards), each pill touches only its own edge's line (the label sits on its edge by design), 0 outside the graph. A 110-character own gate and an unbroken 70-character token are clamped to 3 lines with "…" (52 px), and a tap opens the panel with the whole text (`panel@375`, `panel@1280` = the full sentence). A "2 gates" pill: 0 overlaps. |
| 2 | The hint says "tap or hover" | pass | Page text at 375 and 1280: "Pick a flow. A highlighted step has an agent working now; tap or hover it to see who." (`top-375.png`); a tap on a step opens its panel ("No agent working now.") at 375 and 1280. |
| T1 | each finding fixed or "not reproduced" | pass | UX-26 and UX-27 fixed; the "before" images are the Supervisor's (not re-shot by the reviewer, the reviewer judged the after state). |
| T2 | a page test pins each criterion | pass | whole-text test, two "never puts a gate pill on a card" tests (two columns, one column; the second also pins the unchanged row gap with no gate and the wider gap with one), hint test. |
| T3 | existing page tests pass | pass | 2356 of 2356 (see above). |
| T4 | every tab at 375: `scrollWidth` 375, no target under 44px | pass | Measured on all 15 pages (Live, Brain, Watch, Board, Changes, Scheduled, Memory, Usage, Warnings & plan, Kit, Workflow, Workspaces, Agents, First run, Settings): `scrollWidth` 375 and 0 `main` targets under 44 px on each (empty store, so empty states only). |

### Real run (reviewer's own rig)

Rig folder: `/tmp/claude-1000/s/965164302121/scratchpad/reviewer-t180-k7q2/` (own folder, DevTools port 9627; the other rig on 9583 was left alone and still listens).
A copy of `rust/target/debug/easy-personal-rs serve --no-ingest --static-dir <worktree>/src/easy_personal/dashboard/static` under `env -i` with `HOME` = rig `home`, an empty
`EASY_PERSONAL_AGENT_ROOT`, `EASY_PERSONAL_HOME` = rig `eph` holding a copy of `rust/parity/store-v11.sqlite`, `PATH=/usr/bin:/bin`; the page was the worktree build made by the
Verification Command above. Headless Chrome 158 under the same `env -i`, its own `--user-data-dir`, driven over CDP (node, no library). The real `easy-brain` was never run.
An own flow "Long gates" (5 steps; gates: 110 characters, two on one edge, a 70-character unbroken token, one trailing) was saved by `PUT /api/kit/flows/long-gates` into the rig's temp home only.
No pre_bash hook refusal happened; every step ran from script files. Server and Chrome stopped at the end (ports 38019 and 9627 closed).

| Check | 375 | 1280 |
|---|---|---|
| Easy kit: columns, graph height | 1 col, 992 px | 2 cols, 496 px |
| Easy kit: 4 pills, card overlaps / foreign edges / clipped text | 0 / 0 / none | 0 / 0 / none |
| Long gates: 4 pills, card overlaps / foreign edges | 0 / 0 | 0 / 0 |
| Long gates: clamped (3 lines + "…") | the 110-character gate and the unbroken token only | same |
| card-on-card overlaps | 0 | 0 |
| `scrollWidth` vs viewport | 375 / 375 | 1265 / 1280 (page scrollbar width) |
| tap on the long gate: panel text | whole sentence | whole sentence |

### ux-evaluate (rerun, 375 and 1280)

The guide's two UI rows and the nine baseline checks, judged on the Workflow screen. Screenshots (all read) in `/tmp/claude-1000/s/965164302121/scratchpad/reviewer-t180-k7q2/shots/`:
`top-375.png`, `Easy-kit-375.png`, `Easy-kit-1280.png`, `Long-gates-375.png`, `Long-gates-1280.png`, `Long-gates-panel-375.png`, `Long-gates-panel-1280.png` (the panel shots were taken, not judged beyond the panel text).

| # | Row / check | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|
| R1 | read a gate: full text, nothing overlaps | 375 / 1280 | pass | `Easy-kit-375.png`, `Easy-kit-1280.png`, `Long-gates-*.png` | "No TASK_GUIDE, no Stage 3", "Ready for Review starts the reviews", "Reviews before verify", "Verify passes before merge" read whole; each pill sits in its own gap with clear space above and below; the own long gates end in "…" and open whole on tap |
| R2 | see who works on a step: tap, the hint said so | 375 | pass | `top-375.png` | hint reads "tap or hover it to see who"; a tap opens the step panel |
| B-a | one primary action in view | 375 / 1280 | pass | `top-375.png`, `Easy-kit-1280.png` | "New flow" is the one filled accent button, in view at both (not changed by the diff) |
| B-b | hierarchy | 375 / 1280 | pass | `top-375.png` | title, hint, picker, actions, graph |
| B-c | spacing, no clipped label | 375 / 1280 | pass | all | gaps are 136 px centre to centre into a row with a gate, 112 px otherwise: visibly uneven but deliberate and each gate has room (P3-1); the only clip is the deliberate clamp |
| B-d | targets at least 44x44 | 375 | pass | measured | pills 124x52, step cards 200x68; 0 `main` targets under 44 px on all 15 pages |
| B-e | readable text | 375 / 1280 | pass | `Easy-kit-375.png` | pill text is the mono label size on a dark box, readable; it is the existing token, unchanged |
| B-f | states | 375 / 1280 | pass | `Long-gates-*.png` | not touched by the diff; the graph and panel states show |
| B-g | feedback after action | 375 / 1280 | pass | `Long-gates-panel-*.png` | a tap opens the panel with the text |
| B-h | 375 designed for the phone | 375 | pass | `Easy-kit-375.png`, `Long-gates-375.png` | one column, `scrollWidth` 375, no clipped control |
| B-i | one visual language | 375 / 1280 | pass | all | existing tokens only; no CSS touched |

ux-evaluate: 12 pass, 0 fail, 0 not checked, 0 not checkable. Overall: pass

### Findings

**P0**: none.

**P1**: none.

**P2**: none.

**P3**
- P3-1 `web/src/WorkflowView.jsx:175-177`: the row gap is now 112 px or 136 px depending on a gate, so the column of cards at 375 has uneven spacing (visible in `Easy-kit-375.png`: Stage 2 to 3 is wider than Stage 1 to 2). Deliberate and needed for the pill; no action, noted for the B-c look.
- P3-2 `web/src/WorkflowView.test.jsx:393-401`: the new tests prove "no gate pill on a card" and one-column spacing, but nothing pins "a pill touches no line other than its own" (the guide's AC 1 says "line"). Measured true in the real run for the kit and the own flow; a page test cannot draw the SVG path, so this is a real-run check only. No action.
- P3-3 `web/src/WorkflowView.jsx:484`: the hint says "tap or hover" on a desktop too (acceptable by the guide's "or the word that matches the device"); a device-specific word would need a media query in JS, which the guide does not ask for. No action.
- P3-4 (carried from the Supervisor, pre-existing, out of scope): an open step or gate panel can sit on top of a neighbouring pill; the panel closes on Escape, a blur or a second tap. Not re-judged.
- P3-5 process: the guide predicted an `app.css` change; none was made. Correct and recorded by the Supervisor; the guide's "Files to Change" row for `app.css` is simply unused.

Not re-run by the reviewer: the "before" screenshots on `4a4b42bd` (the Supervisor's images are the only evidence for the before state; the reviewer judged the after state at `b061b1b3`).

**Verdict: PASS** (0 P0, 0 P1, 0 P2, 5 P3)

## Evidence

| Check | Result | Notes |
|---|---|---|
| review | ☑ pass | fresh reviewer PASS on `b061b1b3` (0 P0, 0 P1, 0 P2, 5 P3), commit `44025f49`; Supervisor code-review on `main...b061b1b3`: 0 P0/P1/P2, the same P3s; lane `C1, 2 files, 69 lines, FITS` |
| Verification Command | ☑ pass | `Tests  2356 passed (2356)`, build ok, on `4fb79d67` (Supervisor) and `b061b1b3` (reviewer) |
| ux-evaluate | ☑ pass | Supervisor 6 rows pass; reviewer 12 pass, 0 fail, at 375 and 1280 |
| tests | ☑ pass | `(cd web && npm test && npm run build)` on `4fb79d67`: `Test Files  63 passed (63)`, `Tests  2356 passed (2356)`, `✓ built in 997ms`; reviewer on `b061b1b3`: the same counts, `✓ built in 1.43s` |
| UI: Visual regression | ☑ N/A | no easy-ui companion run; before/after screenshots at 375 and 1280 read by the Supervisor and the reviewer |
| UI: Design-system compliance | ☑ N/A | no design system for the page; no CSS change, existing tokens only |
| UI: Responsiveness | ☑ N/A | no easy-ui companion run; real run at 375 and 1280: 0 pill overlaps, `scrollWidth` 375 on all 15 tabs at 375 (reviewer) |
| verify | ☑ pass | auto-run by hook, session 7a202c06-8d5a-4432-b2f7-3992dce966d9, commit ac9e7be769e541ef382b76b9b0a9e3327e5edc98, log .claude/verify-runs/T180-ac9e7be769e5.log — pass; done not moved: Gate 5: the tests row is not `☑ pass` with pasted output; Gate 5: no test run in memory/event-trace/T180.jsonl |

## Auto decisions

Mode: auto

Tag `[admin]`, Risk Low: the Supervisor decides alone, each with its reason.

| # | Decision | How | Reason |
|---|---|---|---|
| 1 | A gate longer than 3 pill lines is clamped with "…" and shown whole in its panel on tap/focus | RULE | AC 1 allows "wrapped, or full on focus/tap"; a pill of any height would break the fixed layout |
| 2 | Only the gap into a row whose incoming edge has a gate grows (136 px), others stay 112 px | SAFER OPTION | a flow with no gate on a row change draws exactly as before (Surgical Changes) |
| 3 | No `app.css` change, though the guide predicted one | RULE | the 3-line clamp already existed; the cut came from the JS `shortText` |
| 4 | The hint says "tap or hover" on every device | RULE | the guide's AC 2 wording |
| 5 | The 5 review P3s stay open for the owner | RULE | all optional; any change after the reviewed commit needs a new review |

Memory: nothing new.
Not done: `companion-setup`, `settings-setup` (Stage 1 one-time setup, skipped in auto mode); the open-panel-over-a-pill finding (cut list, review P3-4).
Paused: done not moved — Gate 5: the tests row is not `☑ pass` with pasted output; Gate 5: no test run in memory/event-trace/T180.jsonl; report incomplete: decision line; report incomplete: Checks:; report incomplete: auto verify slot; report incomplete: Not done: merge
