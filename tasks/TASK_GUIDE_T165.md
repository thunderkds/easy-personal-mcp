# TASK_GUIDE — T165: Brain page: a "Needs me" list at the top, each item a link to its card or report line
**Date**: 2026-12-08
**Complexity Level**: C2
**Risk Level**: Low
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`

> Track: extended, because a guide exists. Page only: no route, no server change, no new data.
> Risk Low: one view and its styles; it reads data the page already has and writes nothing.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/frontend.md`, `memory/codebase-map.md` (C2), and in `web/src/BrainView.jsx`: `Page`, `Tiles`, `NeedsYou`, `QuestionCard`, `Unasked`, `WAITS`, `split`, `byName`, `toBlocks`, `ReportText`, `Report`. Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-08, via the brain: "from brain in the personal, let adding the block in the top that list out every Need me that user can review in anytime and click on that".

**Restated intent**:
> At the very top of the Brain page, above the tiles, a block lists every item that waits for the owner: each open question of easy-brain, and each line of the last report that says "waiting for the owner" and has no question. A click on an item takes the owner to it (its card in *Needs you*, or its line in *Last report*), where they review or answer it. The block is there whenever the page is open; with nothing waiting it shows one short line.

**Out of scope**:
- A new route, a new field of `GET /api/brain`, a second data source, or any server change
- Answering from the block: answers stay in *Needs you* (T149's confirm rules)
- Changing *Needs you*, *Unasked*, *Last report* or the tiles beyond the anchors the links need
- A badge or count outside the Brain page

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words (2026-12-08)
- [x] Every criterion traces to it

---

## Dependencies & Reachability

**Depends on**: None

**Notes**: builds on the merged Brain page (T143, T146, T149); reads only `data.questions` and `data.checkpoint` of `GET /api/brain`

**Entry point**: the Brain view of the dashboard (`web/src/BrainView.jsx`, `Page`)

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|----------------------|-----------|
| 1 | A block "Needs me" stands first in `Page`, above `Tiles`, whenever the folder is `ok` | intent |
| 2 | It lists one item per open question of `questions.list` (`state === 'open'`), in the order *Needs you* shows them: id, repo and ticket. A question hidden as a secret is listed by id with "hidden", never its text | intent |
| 3 | It lists one item per report line that contains `waiting for the owner` and has no open question (rule below). Lines come from the same split *Last report* uses (`toBlocks`), so the block and the report never disagree. A hidden report or one whose shape is unknown gives one item "the last report names something that waits for you" that leads to the *Last report* card | intent |
| 4 | Each item is a link or button. A click (or Enter) scrolls its target into view and moves the focus to it: the question card in *Needs you*, or that line in *Last report*. When the target is gone at click time (a read under it), the block says so and focus goes to the section's heading | intent |
| 5 | With nothing waiting, one short line ("Nothing waits for you."). When `questions` or the report cannot be read, the line says what is not known, with the words of `why()`; never "Nothing waits" then | intent |
| 6 | The 30 s refresh updates the list without moving the focus, the scroll or a confirm step that is open in *Needs you* | intent |
| 7 | Texts are drawn as text only, as in the rest of the page; no new request is made | intent |

**Rule "has no question"** (Supervisor's choice; easy-brain gives no link between a report line and a question): a waiting line is left out when an open question has the line's repo (the block's `repo` from `toBlocks`) and, when the question has a ticket, that ticket appears in the line. Every other waiting line is listed. Record the rule in a comment beside the code.

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|-------|--------|------------------|
| 1 | two open questions, one answered, one hidden | three items in the *Needs you* order; the hidden one with no text; the block before the tiles in the DOM | page test |
| 2 | report lines with "waiting for the owner" for repo `a` T5 (a question `a`/T5 is open) and for repo `c` (no question); the same as `text` only, no `lines` | only the `c` line is listed, in both shapes | page test |
| 3 | a click and an Enter on each kind of item | `scrollIntoView` called and `document.activeElement` is that card or line | page test |
| 4 | nothing open, no waiting line; `questions.status` not `ok`; report hidden | "Nothing waits for you."; the `why()` line; the report item | page test |
| 5 | a refresh while a confirm step is open and the focus is in its text box | same focus, same step, list updated | page test |
| 6 | the existing `BrainView.test.jsx` | all pass unchanged | `npm test` |

### Verification Command

```bash
(cd web && npm test && npm run build)
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T165.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T165.md`.

---

## UI / Design Acceptance Criteria

Existing tokens and `brain.css` styles only; no new colour. Checked with `ux-evaluate` screenshots at 375px and 1280px: no sideways scroll, every item reached by keyboard, targets at least 44px high, a visible focus ring on the target after a click.

| User goal | Flow / state | Pass condition (observable) |
|-----------|--------------|-----------------------------|
| see all that waits | open the page | the block is the first thing, with one item per question and per unasked report line |
| go to one | click an item | the page scrolls to that card or line and it has the focus |
| nothing waits | empty | one short line, no empty list |
| long texts | a long repo or ticket name at 375px | stays inside the block |

## Approach

**Pattern reference**: `Unasked` (what counts as waiting), `toBlocks` (the report lines), `QuestionCard` (the card to focus), `Ask` (`ref` plus `tabIndex={-1}` to focus a heading).

**Vital slice**: one `NeedsMe` component in `BrainView.jsx` (or its own file if `BrainView.jsx` gets too long), anchors on the question cards and the report lines, a few lines of `brain.css`.
**Cut list**: answering from the block; a count in the top bar or tab; a link from a report line to a question that easy-brain does not give.

Facts by code read on 2026-12-08 (`main` at `89f3d2a3`), not by a run:
- `Page` renders `Tiles`, `Switch`, `Chat`, `Requests`, `NeedsYou`, then the *Last report* card (`brain-report`) and `Windows`.
- `NeedsYou` orders its `cards` itself (a new card stays below while a confirm step is open). Take the order from the same list, or accept the list order and say so in the Evidence.
- `QuestionCard` is an `li` with no id or `tabIndex`; `ReportText` lines are `li` with no id. Both need a stable target (an id from the question id, and the block repo plus line index) and `tabIndex={-1}`.
- The report has two shapes: `report.lines` (easy-brain's `report_lines`) or free `text` cut by `byName`/`split`; `WHOLE` sentences and an unknown shape show no lines.

## Edge Case Checklist

- [ ] The same text in two report lines: two items, each to its own line
- [ ] A question answered between the read and the click: the block says it is gone
- [ ] The report line is inside "Show full text" only (unknown shape): the item leads to the card heading
- [ ] `prefers-reduced-motion`: scroll without smooth motion
- [ ] Many items (20 questions + lines): the block stays readable; no cut needed, but check the 375px screenshot
- [ ] Pin-test pre-flight: tests that count the page's sections or headings in `BrainView.test.jsx`
- [ ] Stale references: the module comment of `BrainView.jsx` and `README.md` lists of the Brain page's parts

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `web/src/BrainView.jsx` | the block; ids and `tabIndex` on cards and report lines |
| `web/src/brain.css` | the block's styles |
| `web/src/BrainView.test.jsx` | the page tests above |
| `README.md` | the Brain page's parts, if listed there |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `rust/`, `src/`, `web/src/api.js` | No route, no server change, no new data |
| `~/.easy-brain/`, the `easy-brain` repo | Owned by easy-brain |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Standing owner rule |
| `tasks/TASK_GUIDE_T164.md` and T164's files | Another ticket |

## Test Plan

Page tests first, red before the code, with mocked `GET /api/brain` data. Then the built page on a server with a temp `HOME` and a fake `~/.easy-brain` (questions and a checkpoint with waiting lines), at both widths. **Never run the real `easy-brain`** and never start the server with the owner's real `HOME`. Push nothing.

## Completion Checklist

- [x] Implementation done, test first (red `d54fbb30`, code `d020caaa`, fixes `2930fdf8`, `b3a54f9a`)
- [x] `code-review` run (Risk Low: no `security-review`): third fresh review PASS on `b3a54f9a` (`5435e523`)
- [x] Verification Command passes, output in `tasks/TASK_REVIEW_T165.md`
- [x] The UI Evidence rows are filled
- [x] Auto verify run passed (`5435e523`, row `21cb2117`)
- [x] New learnings flagged to the Supervisor (`memory/learnings.md`, `aa2baa5a`)
