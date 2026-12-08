# TASK_REVIEW — T165: Brain page: a "Needs me" list at the top, each item a link to its card or report line

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158), `PATH=/usr/bin:/bin`, a fake `easy-brain` and a fake
> `~/.easy-brain` in the temp `HOME`. Never run the installed `easy-brain`. Click no Send, Pause, Start or Stop. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T165.md`. "Supervisor's test-first steps", "Supervisor's real run" and "Supervisor's UX check" are by the
> Supervisor (who wrote the code); the rest is filled by the reviewer (fresh context).

---

## Supervisor's test-first steps

- `d54fbb30` (tests only, on `main` `42c015f2`): `describe('the Needs me list (T165)')` in `web/src/BrainView.test.jsx`, 13 tests.
  `npx vitest run src/BrainView.test.jsx`: `Tests  13 failed | 151 passed (164)`, every failure one of the 13 new tests.
- `d020caaa` (code): `NeedsMe` and `waitingItems` in `web/src/BrainView.jsx`, ids and `tabIndex={-1}` on the question cards, the report
  lines and the card headings, styles in `web/src/brain.css`, the Brain sentence of `README.md`. Two test fixes on the way, both in the
  tests: the default `REPORT` has a waiting line of its own (`easy-personal-mcp: waiting for the owner: ...`), now expected as an item;
  the "gone" test's `getElementById` mock now hides only the target id (a full mock also hid the region's name).
  `Tests  164 passed (164)`.
- Verification Command on `d020caaa`: `npm test`: `Test Files  58 passed (58)`, `Tests  2238 passed (2238)`. `npm run build`: exit 0
  (with `check_static.py --write-stamp`). `git status --short` empty after it.

Choices the reviewer should check:
- **Order** (AC 2): the server's list order, which is what *Needs you* shows except while a confirm step is open (then *Needs you*
  holds its own order for a moment). The block does not copy that short reorder.
- **Enter** (AC 4): the items are `<button>`s; `onKeyDown` Enter calls the same `go` and `preventDefault`s, so no second click follows.
  No `#` links: the token is in the URL fragment.
- **Gone** (AC 4): the target is looked up by id at the click; a missing one, or a report line whose text is not the item's line, gives
  `"<item> is gone from the page."` (`role="status"`) and the focus goes to the section heading.
- **Reduced motion**: `scrollIntoView({ block: 'start' })` with no `behavior`; the app has no `scroll-behavior: smooth`, so it never moves smoothly.
- **Hidden report or unknown shape**: the hidden report always gives the one item; an unknown shape gives it only when its text holds
  `waiting for the owner` (else every free-text report would name something). A cut report adds the line
  "Only the first 4,000 characters of the last report were read." and never "Nothing waits".

## Supervisor's real run (2026-12-08, built page of `d020caaa`)

Rust `serve` (`target/debug/easy-personal-rs`, default build) with `--static-dir src/easy_personal/dashboard/static`, through a wrapper:
`HOME=<tmp>/fake-home`, `EASY_PERSONAL_HOME=<tmp>/home` (a copy of `rust/parity/store-v11.sqlite`), `EASY_PERSONAL_AGENT_ROOT=<tmp>/agents`
(empty), `PATH=/usr/bin:/bin`, a fake `easy-brain` in `fake-home/.local/bin` (prints a line and exits 1; never called: nothing clicked).
`fake-home/.easy-brain`: 3 repos (one with a long name), Q1 `easy-kit`/T41 and Q2 long repo/long ticket (open), a checkpoint with 4
`report_lines`: a waiting line for `easy-kit` T41, a waiting line for the long repo with the long ticket, `notes: waiting for the owner: ...`,
`notes: no change`. Driver: headless Chrome over its debug port (`shoot.mjs` in the session scratchpad), with focus emulation on (a
headless page has no window focus, so `:focus` would never match). Server stopped after (PID checked).

| Check | 375 | 1280 |
|---|---|---|
| first section of `main.brain` | `brain-me` | `brain-me` |
| items | `Q1 · easy-kit · T41`, `Q2 · <long repo> · <long ticket>`, `notes: waiting for the owner: pick a name for the new folder` (the two lines named by Q1 and Q2 left out) | same |
| item height / right edge | 44 / 211, 98 / 338, 58 / 338 (window 375) | 44, 58, 44 |
| sideways scroll | `scrollWidth 375 = clientWidth 375` | `1265 = 1265` |
| click item 1, 2, 3 | focus `brain-q-Q1`, `brain-q-Q2`, `brain-line-2-0`; target top 136 px (under the top bar); outline `solid 2px` | same ids; top 76, 76, 241 (the page ends) |
| Enter on item 1 | focus `brain-q-Q1` | same |
| empty (no question, report `notes: no change`) | "Nothing waits for you." | same |

## Supervisor's UX check (`ux-evaluate`, pictures read with Read)

Pictures: `/tmp/claude-1000/s/650064951294/scratchpad/ux.dpcZ/shots/` (`top`, `full`, `click0..2`, `enter` at 375 and 1280) and
`.../ux.dpcZ/empty/` (`top`, `full`). Not in the repo.

| # | Goal | Flow / state | Width | Verdict | Reason |
|---|------|--------------|-------|---------|--------|
| 1 | see all that waits | open the page | 375 / 1280 | pass | "Needs me" is the first card under the title, above the tiles; 3 items, one per question and one per unasked line |
| 2 | go to one | click an item | 375 / 1280 | pass | `click0`: Q1 card at the top under the bar with an accent ring; `click2`: the `notes` line ringed |
| 3 | nothing waits | empty | 375 / 1280 | pass | `empty/top`: one line "Nothing waits for you.", no list |
| 4 | long texts | long repo and ticket at 375 | 375 | pass | `top-375`: the Q2 item wraps in 3 lines inside the card; no sideways scroll |
| B-a | primary action in view | default | 375 / 1280 | pass | the Needs me items are the first actions under the title at both widths |
| B-b | hierarchy | default | 375 / 1280 | pass | title, then Needs me, then tiles and the rest |
| B-c | spacing | default | 375 / 1280 | pass | items on one left edge, the card padding of the other cards |
| B-d | touch targets | default | 375 | pass | item heights 44, 98, 58 px (measured), full width taps |
| B-e | readable text | default | 375 | pass | item font 16px (computed); light text on the dark card |
| B-f | named states | empty, list | 375 / 1280 | pass | list and empty shown; the not-readable lines are covered by page tests only (no picture) |
| B-g | feedback | click | 375 / 1280 | pass | the page scrolls and the target is ringed |
| B-h | phone layout | default | 375 | pass | one column, no sideways scroll, nothing clipped |
| B-i | one visual language | default | 375 / 1280 | pass | the app's button style and radius; ring in `--color-accent` |

ux-evaluate: 13 pass, 0 fail, 0 not checked, 0 not checkable. Overall: pass

---

## Evidence

Reviewer: fresh context, on `3704e3fe`, branch `T165`, worktree `.../worktrees/easy-personal-mcp/T165`. `code-review` was followed by hand
from `.claude/skills/code-review/SKILL.md` (no Skill tool in this context); `ux-evaluate` by the guide's UI rows plus a run of my own.
Lane check: `lane: C2, 4 files, 235 lines, FITS`.

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | pass with a gap | `web/src/BrainView.test.jsx` `describe('the Needs me list (T165)')`, 13 tests: AC 1, 2, 3, 4 and 6 covered; AC 5 covered for `questions.status`, `checkpoint.status` and a cut report only. The `questions/` case never proves the negative (its fixture still has a waiting report line, so the list is not empty); see F4. Not covered, and broken: unread question files, `questions.open` above the listed count, `loop.waiting` above the items, an unreadable loop (F1) |
| Verification command run | pass | `(cd web && npm test && npm run build)`: `Test Files  58 passed (58)`, `Tests  2238 passed (2238)`, `Duration  24.85s`; build `✓ built in 422ms`, `build_exit=0`; `git status --short` empty after |
| Negative cases hold | **fail** | Red checks below hold for 5 of 6 mutations. Probe of AC 5 fails: with `questions.unread: 2`, `questions.open: 3` with `list: []`, an unreadable `loop`, or `loop.waiting: 3` and a report of `a: x`, the block says "Nothing waits for you." (4 probe tests, 4 failed; same in the built app, see WITNESS) |
| verify | N/A | Not run by the reviewer (owner rule: no `/verify`) |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | pass | `BrainView.jsx`, `brain.css`, `BrainView.test.jsx`, `README.md`; callers: `Page` only (`NeedsMe`, `Card`, `ReportText`, `QuestionCard` are file-local). No `rust/`, `src/`, `api.js` change (`git diff --stat main...3704e3fe`: 5 files, 334 insertions, 10 deletions) |
| Full smoke suite still green (no regression) | pass | `npm test`: 58 files, 2238 tests, all passed (see the verification row) |
| **Companion score (easy-verifier)** | N/A | not run |
| **UI: Visual regression (diff or verdict pasted)** | pass | `top-375.png`, `click1-1280.png` read: card first under the title, accent ring on the target, nothing clipped |
| **UI: Design-system compliance (tokens/colors/typography verified)** | pass | `brain.css` adds only `var(--space-*)`, `var(--color-accent)`, `var(--header-height)`; no new colour |
| **UI: Responsiveness at target viewports** | pass | my run: 375: `scrollW 375 = clientW 375`, item heights 44 / 98 / 58, right edges 211 / 338 / 338; 1280: `1265 = 1265`, heights 44 / 58 / 44 |

### Red checks (each change was reverted with `git checkout -- <file>`; `git status --short` empty after each and at the end)

| # | Temporary change in `web/src/BrainView.jsx` | `npx vitest run src/BrainView.test.jsx` |
|---|---|---|
| A | drop `!covered(repo, line, open)` (AC 3 rule) | `Tests  3 failed \| 161 passed (164)`: "lists each waiting line ... (report_lines)", "(free text)", "a question with no ticket covers every waiting line of its repo" |
| B | `<NeedsMe>` moved after `<Tiles>` (AC 1) | `Tests  1 failed \| 163 passed (164)`: "stands first, above the tiles ..." |
| C | no `to?.focus(...)` (AC 4) | `Tests  4 failed \| 160 passed (164)`: both report-item tests, "a click or an Enter ...", "says when the target is gone ..." |
| D | always draw "Nothing waits for you." (AC 5) | `Tests  2 failed \| 162 passed (164)`: checkpoint.json and cut-report cases only; the `questions/` case still passes (F4) |
| E | `waitsForMe` without hidden questions (AC 2) | `Tests  1 failed \| 163 passed (164)`: "stands first ... one item per open or hidden question" |
| F | no `e.preventDefault()` in the Enter handler | `Tests  164 passed (164)`: not caught (F5) |

My own probe (appended to the test file, then `git checkout -- web/src/BrainView.test.jsx`): `Tests  4 failed | 164 skipped (168)`; each printed
`Needs me` = "Nothing waits for you." while *Needs you* said "The last report names 4 things that wait for you ...", "No open question." or "3 more open questions are not shown."

## Demonstration

| | |
|---|---|
| BEFORE | The Brain page starts with the tiles; what waits is spread over *Needs you* and the *Last report* lines. |
| AFTER | A "Needs me" card stands first: one button per open question and per unasked waiting line; a click or Enter scrolls to it and focuses it. |
| DELTA | One card, ids and `tabIndex={-1}` on cards, lines and headings; no route, no request, no server change. |
| WITNESS | My own run of the built page of `3704e3fe` (Rust `serve` of the worktree's debug binary; `env -i`, temp `HOME` with a fake `~/.easy-brain` and a fake `easy-brain` that was never called, temp `EASY_PERSONAL_HOME` with a copy of `rust/parity/store-v11.sqlite`, empty `EASY_PERSONAL_AGENT_ROOT`, `PATH=/usr/bin:/bin`; headless Chrome with focus emulation; nothing clicked but the Needs me items; server stopped, PID checked, no Chrome left). Seed: 2 open questions, 4 report lines. 375: first section `brain-me`, 3 items, click 1/2/3 focus `brain-q-Q1`, `brain-q-Q2`, `brain-line-2-0` with `outline solid 2px`, Enter on item 1 focus `brain-q-Q1`, no sideways scroll. 1280: same ids, no sideways scroll. Then the same server with the questions removed, one damaged `questions/Q9.json` and a report of `notes: no change`: the page says `"Needs me\n\nNothing waits for you. // Needs you\n0\n\n1 question file cannot be read: damaged, too big, a link, not your file, or in a newer format."` (the contradiction of F1). Pictures: `/tmp/claude-1000/s/650064951294/scratchpad/qa.RA3s/shots/`. |

## Findings

Confidence anchors in brackets. Phase 0.5: entry point `BrainView` / `Page` found in the diff, no finding. Stale-reference sweep: see F3.
Startup-reads check: not applicable (the Supervisor wrote the code, no implementer report).

### P0 - Must fix
None.

### P1 - Should fix
| File | Line | Finding | Confidence | Action |
|------|------|---------|-----------|--------|
| `web/src/BrainView.jsx` | 831-835, 872 | AC 5 broken: `unknown` covers only `questions.status`, `checkpoint.status` and a cut report, so the block says "Nothing waits for you." when `questions.unread > 0`, when `questions.open` is above the listed cards ("N more open questions are not shown"), when `loop.waiting` is above what the page lists (`Unasked`: "The last report names N things that wait for you"), and when `loop.status` is not `ok` (`Unasked`: "No open question."). In each case *Needs you*, lower on the same page, says the opposite. Seen in the built app (damaged `Q9.json`: "Nothing waits for you." beside "1 question file cannot be read") and in 4 probe tests. `Unasked` (lines 765-779) already holds the full rule | 100 | Fold the same conditions into `unknown` (a line for `unread`, for `open > listed`, for `waiting > items` and for a loop that is not `ok`), or show "Nothing waits" only when `Unasked` would; add a test for each |

### P2 - Recommended
| File | Line | Finding | Confidence | Action |
|------|------|---------|-----------|--------|
| `PRD.md` | 245 | F3: FR-143 lists the parts of the Brain page ("on or off; the last loop turn ...; the registered repos") and does not name the Needs me block; the `README.md` sentence was updated, the requirement was not (T165 has no FR of its own) | 75 | Add a Needs me sentence to FR-143 or a new FR row, as T146-T150 did; or have the Supervisor waive it |

### P3 - Optional
| File | Line | Finding | Confidence | Action |
|------|------|---------|-----------|--------|
| `web/src/BrainView.test.jsx` | 1248-1252 | F4: the `questions/` case of "says what is not known" cannot fail on a "Nothing waits" regression: its fixture keeps the default report line, so the list is not empty and the line is never drawn (red check D: only 2 of the 3 cases fail) | 100 | Give that case a report with no waiting line |
| `web/src/BrainView.jsx` | 859-865 | F5: the `onKeyDown` Enter handler (and its `preventDefault`) repeats what a `<button>` does with Enter by itself (a click); no test can tell it from a plain button (red check F passes: `fireEvent.keyDown` does not make a click). Over-engineering by a small margin; harmless | 75 | Drop the handler and test Enter with `userEvent.keyboard` / the click, or keep it and say why |
| `web/src/BrainView.jsx` | 829, 839 | F6: `gone` is state set at a click and cleared only by the next click; after the 30 s refresh puts the card back, "Q1 ... is gone from the page." stays on screen | 75 | Clear it when `items` changes, or keep it as a note that ends with the next read |
| `web/src/brain.css` | 20 | F7: `:focus` (not `:focus-visible`) on `.brain-question`, `.brain-block li` and every `.brain h2[tabindex]` also draws the ring when the owner clicks plain text in a card, a report line or a heading with the mouse. Chosen on purpose ("also after a mouse click"), so only a note | 75 | Accept, or use a class set by `go` for the ring |

### Needs validation
None.

### UX (`ux-evaluate`, own run at 375 and 1280, pictures read)
The Supervisor's 13 rows hold on my run (first section, one item per question and unasked line, targets 44/98/58 px, 16px text, ring on the target, no sideways scroll, long names wrap inside the card). One row I do not accept as pass: B-f "named states" says the not-readable lines are "covered by page tests only"; the `unread` / `open` count / loop states are not covered at all and are wrong (F1). Rating of that row: fail (P1, merged into F1). Other rows: pass.

Counts: P0 0, P1 1, P2 1, P3 4.

Reviewer: T165 FAIL on 3704e3fe

---

## Supervisor's fixes after the first review (FAIL on `3704e3fe`)

Test first: 4 new cases in "says what is not known" (a question file that cannot be read, open questions not listed, `loop.json`
not readable, the loop's count above the items), the `questions/` case now on a report that names nothing, and the "gone" test ends with a
read: `Tests  5 failed | 163 passed (168)` before the change, `168 passed` after. Full `npm test`: `Tests  2242 passed (2242)`; build exit 0.

| Finding | Answer |
|---|---|
| P1 `NeedsMe` says "Nothing waits" while *Needs you* does not | fixed: `unknown` now also says unread question files, open questions not listed, a `loop.json` that cannot be read, and the loop's count when it is above the items |
| P2 `PRD.md` FR-143 does not name Needs me | fixed: one sentence in FR-143 |
| P3 the `questions/` case could not fail | fixed: its fixture is a report that names nothing |
| P3 Enter `onKeyDown` repeats the button | kept: it lets the guide's SC 3 (Enter, page test) be checked in jsdom; `preventDefault` stops the second activation in a browser |
| P3 the "gone" note stays after a read | fixed: the next read ends it |
| P3 `:focus`, not `:focus-visible` | kept: the guide's UI row asks for a visible ring on the target after a click |
