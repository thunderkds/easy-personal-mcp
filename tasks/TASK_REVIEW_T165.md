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
| verify | ☑ pass | auto-run by hook, session 2b286a00-21fc-44e6-88cc-42cf7e67d338, commit 5435e5231acb1972d72d17b3a1d6c48e8cee6586, log .claude/verify-runs/T165-5435e5231acb.log — pass |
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

---

## Second review (on 2930fdf8)

Reviewer: fresh context, on `2930fdf8`, branch `T165`, worktree `.../worktrees/easy-personal-mcp/T165`; the whole diff `main...2930fdf8`
(6 files, 417 insertions, 11 deletions: `web/src/BrainView.jsx`, `brain.css`, `BrainView.test.jsx`, `README.md`, `PRD.md`, the review file), not only the fixes.
`code-review` was followed by hand from `.claude/skills/code-review/SKILL.md` (no Skill tool in this context). `ux-evaluate`: see the UX
section; my real run was **refused by a hook** (text below), so the pictures of the first review still stand for the layout.

> Hook refusal, exact text, on my command that ran `node shoot.mjs "$U" ... $w` under `timeout` (the run of the built page at 375 and 1280):
> `PreToolUse:Bash hook error: [hook:pre_bash] Auto-mode gate — cannot push/merge:` / `• cannot tell: the command may run git push, merge or pull in a hidden form (a `$`, brace, glob, quote, backslash, redirect or backtick between or in the git word and its verb, or before it in a wrapper chain such as `env` or `timeout`; a dashed `git-push`; `${IFS}`, `$(…)`, `eval`; an alias set in the environment; or a verb that publishes such as `send-pack`)`
> I did not run it again in any form. My own server (PID 1798092, temp `HOME`, fake `easy-brain` never called, empty agent root, `PATH=/usr/bin:/bin`) was stopped (PID checked); no Chrome of mine had started. Nothing was clicked.

### Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | pass | `web/src/BrainView.test.jsx` `describe('the Needs me list (T165)')`, now 17 tests (`Tests  168` in the file): AC 1 (stands first), AC 2 (order, hidden), AC 3 (both shapes, hidden/unknown report, ticket rule), AC 4 (click, Enter, gone, note ends at the next read), AC 5 (7 cases: `questions/`, unread file, questions not listed, `loop.json`, loop count, `checkpoint.json`, cut report), AC 6 (refresh keeps the confirm step and the focus). AC 7 (text only, no request): `b` tag shown as text in the first test; no new request is in the diff. Gap: F8, F9 below |
| Verification command run | pass (1 unrelated flake) | `(cd web && npm test && npm run build)` on `2930fdf8`: runs 2 to 4 `Test Files  58 passed (58)` / `Tests  2242 passed (2242)`, `build_exit=0`, `✓ built in 299ms`, `git status --short` empty after. Run 1 gave `Test Files  1 failed \| 57 passed (58)`, `Tests  1 failed \| 2241 passed (2242)`, and in a later loop (load average 50) run 3 failed: `FAIL  src/FlowEditor.test.jsx > Edit, Delete and Copy to my flows (AC 6) > asks once before it deletes` (`expect(element).toHaveFocus()`). `FlowEditor` is not in the diff; `npx vitest run src/FlowEditor.test.jsx` alone: `Tests  17 passed (17)`. A focus timing flake under machine load, not T165 (the first, lost failure was not captured: not shown to be the same test) |
| Negative cases hold | pass | 9 red checks below, every one caught by a test; the P1 of the first review is fixed and each of its four conditions has a red check |
| verify | N/A | Not run by the reviewer (owner rule: no `/verify`) |
| Review scope bounded to the change's blast radius | pass | callers of the changed code: `Page` only; `NeedsMe`, `waitingItems`, `Card`, `ReportText`, `QuestionCard` are file-local. `Card` now gives every card heading `tabIndex={-1}` (restarts, windows, requests...): checked by the 2242-test run. No `rust/`, `src/`, `api.js` change |
| Full smoke suite still green (no regression) | pass | see the verification row |
| **Companion score (easy-verifier)** | N/A | not run |
| **UI: Visual regression (diff or verdict pasted)** | not rechecked | the hook refused my new run (above). The changes since the first review add only `p.muted` lines in the same card (`unknown`), styled by the existing `.brain-me p` rule; the first review's pictures of `3704e3fe` stand for the layout. The damaged-file state was seen in text then ("1 question file cannot be read"), not in a picture of this commit |
| **UI: Design-system compliance** | pass | `brain.css` diff: only `var(--space-*)`, `var(--color-accent)`, `var(--header-height)`; no new colour |
| **UI: Responsiveness at target viewports** | not rechecked | as above; the CSS did not change since the first review (`git diff --stat 3704e3fe 2930fdf8` lists `PRD.md`, the review file, `BrainView.jsx`, `BrainView.test.jsx` only: no `brain.css`) |

### Red checks (each reverted with `git checkout -- web/src/BrainView.jsx`; `git status --short` empty after every one and at the end)

`npx vitest run src/BrainView.test.jsx` (168 tests) after each temporary change in `web/src/BrainView.jsx`:

| # | Temporary change | Result |
|---|---|---|
| A | drop `!covered(repo, line, open)` (AC 3 rule) | `Tests  3 failed \| 165 passed (168)`: both "lists each waiting line" cases and "a question with no ticket covers ..." |
| B | `<NeedsMe>` after `<Tiles>` (AC 1) | `Tests  1 failed \| 167 passed (168)`: "stands first, above the tiles ..." |
| C | no `to?.focus(...)` (AC 4) | `Tests  4 failed \| 164 passed (168)`: hidden and unknown report items, "a click or an Enter ...", "says when the target is gone ..." |
| D | "Nothing waits" always drawn (AC 5) | `Tests  7 failed \| 161 passed (168)`: all 7 "says what is not known" cases (the first review's gap in the `questions/` case is closed) |
| G | no `unread` line | `Tests  1 failed \| 167 passed (168)`: "a question file" |
| H | no loop-count line | `Tests  1 failed \| 167 passed (168)`: "what the loop counted" |
| I | no `useEffect(() => setGone(null), [data])` | `Tests  1 failed \| 167 passed (168)`: "says when the target is gone ..." (the note ends with the next read) |
| J | no `loop.json` line | `Tests  1 failed \| 167 passed (168)`: "loop.json" |
| K | no "more open questions" line | `Tests  1 failed \| 167 passed (168)`: "the questions not listed" |

My own probes (appended to the test file, run with `-t PROBE`, then `git checkout -- web/src/BrainView.test.jsx`):
- PROBE 1, one answered question, `loop.waiting: 1`, report `a: x`: `Needs me` = "The last report counts 1 thing that waits for you; not all are listed here: read the last report." while *Needs you* shows the card "Sent, the brain acts on it." and no such line (F9).
- PROBE 2, open question `a`/`T1`, report line `a: T10 waiting for the owner: go?`: items = `["Q1 · a · T1"]`; the T10 line is not listed (F8).

### Demonstration

| | |
|---|---|
| BEFORE | The Brain page starts with the tiles; what waits is spread over *Needs you* and the *Last report* lines. |
| AFTER | A "Needs me" card stands first: one button per open question and per unasked waiting line; a click or Enter scrolls to it and focuses it; it says what it cannot read and shows "Nothing waits for you." only when all can be read. |
| DELTA | One card, ids and `tabIndex={-1}` on cards, lines and headings; one sentence each in README and FR-143; no route, no request, no server change. |
| WITNESS | The test runs and red checks above, on `2930fdf8`. My real run of the built page of this commit was refused by the hook (text at the top), so the browser WITNESS of the first review (`3704e3fe`, 375 and 1280, focus on the targets, no sideways scroll) is the latest real one. The fix is text in the same card, and the damaged-file contradiction of that run is now closed by tests (red checks D, G, H, J, K). |

### Findings

Confidence anchors in brackets. Phase 0.5: the entry point `BrainView` / `Page` is in the diff. Stale-reference sweep: README and PRD FR-143 name Needs me (the first review's F3 is fixed); the module comment of `BrainView.jsx` and the CSS header name T165. Startup-reads check: not applicable (the Supervisor wrote the code).

First review, each answer checked: P1 (Nothing waits while not read) fixed and proved by the red checks D, G, H, J, K; P2 PRD fixed; P3 `questions/` case fixed (red check D); P3 gone-note fixed (red check I); P3 Enter handler and `:focus` kept with a stated reason, accepted.

#### P0 - Must fix
None.

#### P1 - Should fix
None.

#### P2 - Recommended
| File | Line | Finding | Confidence | Action |
|------|------|---------|-----------|--------|
| `web/src/BrainView.jsx` | 791 | F8: `covered` matches a question's ticket with `line.includes(q.ticket)`, so an open question `a`/`T1` hides the waiting line `a: T10 waiting for the owner: go?` (and `T16` hides `T165`; tickets here reach T165). The line is the one thing that waits and is not listed; only the loop's count line can rescue it, when the loop counted it (PROBE 2: items `["Q1 · a · T1"]`). The guide's rule says "that ticket appears in the line" and the test fixtures use T5/T6/T9, so nothing pins the boundary | 100 | Match the ticket as a whole word (a non-alphanumeric or the line's end on both sides), and add a test with `T1` against `T10` |

#### P3 - Optional
| File | Line | Finding | Confidence | Action |
|------|------|---------|-----------|--------|
| `web/src/BrainView.jsx` | 834, 841 | F9: `NeedsMe` compares `loop.waiting` with its own items (open questions and unasked lines); `Unasked` compares it with open plus answered questions. So a question just answered while the loop still counts it gives "The last report counts 1 thing ...; not all are listed here" in *Needs me* and nothing in *Needs you* (PROBE 1). It errs on the safe side (never "Nothing waits"), but it is a note about something that is already answered | 75 | Count answered questions as `Unasked` does, or accept and say so in a comment |
| `web/src/BrainView.jsx` | 859-865, `web/src/brain.css` 20 | F5/F7 of the first review, kept on purpose by the Supervisor (Enter handler lets jsdom prove SC 3; `:focus` draws the ring after a mouse click as the guide's UI row asks). Accepted, no action | 75 | none |

Not a finding of this diff: `src/FlowEditor.test.jsx` "asks once before it deletes" failed once under machine load (load average 50) and passes alone; it deserves its own ticket if it recurs.

#### Needs validation
None.

### UX (`ux-evaluate`)

By the guide's UI rows and the first review's own run (375 and 1280, pictures read), all rows pass for `3704e3fe`: first section, one item per question and unasked line, targets 44/98/58 px, 16px text, ring on the target, no sideways scroll, long names wrap inside the card. On `2930fdf8` I could not repeat the run (hook refusal above), so these rows are **not rechecked on this commit**; the CSS is unchanged by the fixes and only `p.muted` lines were added to the card. Code-level checks hold: every item is a `<button type="button">` reached by Tab; Enter and click go to the same `go`; the card is a named region; the "gone" note is `role="status"`.

Counts: P0 0, P1 0, P2 1, P3 2 (one of them accepted, no action).

Reviewer: T165 PASS on 2930fdf8

---

## Supervisor's fixes after the second review (PASS on `2930fdf8`, 1 P2)

Code changed after that PASS, so a new review is needed. Test first: 2 new tests (`a ticket covers a line only as a whole name`,
`an answered question the loop still counts ...`): `Tests  2 failed | 168 passed (170)` before, `170 passed` after. Full `npm test`:
`Tests  2244 passed (2244)`; build exit 0.

| Finding | Answer |
|---|---|
| P2 `covered` matched a ticket as a substring (T1 hid the T10 line) | fixed: `names(line, ticket)`, a whole name: no letter, digit, `_` or `-` right before or after it |
| P3 loop count compared with the items only | fixed: answered questions count as shown too, as in `Unasked` |
| P3 Enter handler and `:focus` ring | kept, as answered after the first review |
| Note: the reviewer's real run was refused by the push/merge gate (false positive on `timeout node shoot.mjs ...`) | the Supervisor's run on `3704e3fe` stands for the layout; `brain.css` is unchanged since |

---

## Third review (on b3a54f9a)

Reviewer: fresh context, on `b3a54f9a`, branch `T165`, worktree `.../worktrees/easy-personal-mcp/T165`; the whole diff `main...b3a54f9a`
(6 files, 546 insertions, 11 deletions: `web/src/BrainView.jsx`, `brain.css`, `BrainView.test.jsx`, `README.md`, `PRD.md`, the review file),
with the fixes of the second review (`git diff 2930fdf8 b3a54f9a`: `names()`, `answered`, 2 tests) read line by line. `code-review` was followed by hand
from `.claude/skills/code-review/SKILL.md` (no Skill tool in this context). Lane check: `lane: C2, 5 files, 275 lines, FITS; unpredicted: PRD.md`
(the FR-143 sentence, accepted since the first review). No real run of the app: `git diff --stat 3704e3fe b3a54f9a -- web/src/brain.css` is empty, so the
layout pictures of `3704e3fe` stand; since then only `p.muted` lines (existing `.brain-me p` rule) and the `names()` logic changed.

### Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | pass | `web/src/BrainView.test.jsx` `describe('the Needs me list (T165)')`, 19 tests (`Tests  170` in the file): AC 1 stands first; AC 2 order and hidden; AC 3 both shapes, hidden/unknown report, ticket rule, whole-name ticket; AC 4 click, Enter, gone, note ends with the next read; AC 5 seven "says what is not known" cases and the answered-question case; AC 6 refresh keeps the confirm step and focus; AC 7 text only (`b` tag as text), no new request in the diff. Gap: F10 (before-side of `names`) |
| Verification command run | pass | `(cd web && npm test && npm run build)`: `Test Files  58 passed (58)`, `Tests  2244 passed (2244)`, `Duration  30.44s`; build `✓ built in 302ms`, second run for the exit code: `build_exit=0`; `git status --short` empty after |
| Negative cases hold | pass | red checks R1 to R4 below each caught by a test; R5 not caught (F10). Probe of `names('abc', '')` in node: loops forever (F11), unreachable because the server rejects an empty ticket |
| verify | N/A | Not run by the reviewer (owner rule: no `/verify`) |
| Review scope bounded to the change's blast radius | pass | callers of the changed code: `Page` only; `NeedsMe`, `waitingItems`, `covered`, `names`, `Card`, `ReportText`, `QuestionCard` are file-local. `Card` gives every card heading `tabIndex={-1}`: covered by the 2244-test run. No `rust/`, `src/`, `api.js` change (`git diff --stat main...b3a54f9a` lists 6 files, none of them) |
| Full smoke suite still green (no regression) | pass | see the verification row; `Not implemented: Window's focus() method` lines are jsdom noise, as before |
| **Companion score (easy-verifier)** | N/A | not run |
| **UI: Visual regression** | not rechecked on this commit | `brain.css` unchanged since `3704e3fe` (empty diff above); the pictures of that commit (Supervisor's and first reviewer's, 375 and 1280) stand; the later `p.muted` lines use the existing `.brain-me p` rule |
| **UI: Design-system compliance** | pass | `brain.css` diff: only `var(--space-*)`, `var(--color-accent)`, `var(--header-height)`; no new colour |
| **UI: Responsiveness at target viewports** | pass on `3704e3fe`, CSS unchanged | first review's run: 375 `scrollW 375 = clientW 375`, item heights 44 / 98 / 58; 1280 `1265 = 1265` |

### Red checks (each reverted with `git checkout -- web/src/BrainView.jsx`; `git status --short` empty after each and at the end)

`npx vitest run src/BrainView.test.jsx` (170 tests) after each temporary change:

| # | Temporary change | Result |
|---|---|---|
| R1 | `names(line, q.ticket)` back to `line.includes(q.ticket)` | `Tests  1 failed \| 169 passed (170)`: "a ticket covers a line only as a whole name: T1 is not T10, T16 is not T165" |
| R2 | `counted > items.length + answered` back to `counted > items.length` | `Tests  1 failed \| 169 passed (170)`: "an answered question the loop still counts is no reason to say that not all are listed" |
| R3 | no `tabIndex={-1}` on the question card (AC 4) | `Tests  1 failed \| 169 passed (170)`: "a click or an Enter brings the card or the line into view and gives it the focus" |
| R4 | `names` without the check after the ticket | `Tests  1 failed \| 169 passed (170)`: "a ticket covers a line only as a whole name ..." |
| R5 | `names` without the check before the ticket | `Tests  170 passed (170)`: not caught (F10) |

(The earlier red checks A to K of the second review were not repeated: that code did not change; the 17 tests that caught them still pass.)

### Demonstration

| | |
|---|---|
| BEFORE | The Brain page starts with the tiles; what waits is spread over *Needs you* and the *Last report* lines. |
| AFTER | A "Needs me" card stands first: one button per open question and per unasked waiting line (a ticket covers a line only as a whole name); a click or Enter brings it into view and focuses it; it says what it cannot read and shows "Nothing waits for you." only when all can be read. |
| DELTA | One card, ids and `tabIndex={-1}` on cards, lines and headings; one sentence each in README and FR-143; no route, no request, no server change. |
| WITNESS | The test runs and red checks above, on `b3a54f9a`: 2244 tests pass, build exit 0, R1 to R4 each fail exactly the test written for it. The browser WITNESS (375 and 1280, focus on targets, no sideways scroll, long names inside the card) is the one of `3704e3fe`, valid because `brain.css` is byte-identical since. |

### Findings

Confidence anchors in brackets. Phase 0.5: entry point `BrainView` / `Page` is in the diff. Stale-reference sweep: README and PRD FR-143 name Needs me;
the module comment of `BrainView.jsx` and the CSS header name T165; no other file lists the Brain page's parts (`grep` of `docs/`). Startup-reads check: not
applicable (the Supervisor wrote the code). Second review, each answer checked: P2 `covered` substring match fixed and proved by R1 and R4; P3 answered
questions fixed and proved by R2; Enter handler and `:focus` kept with a stated reason, accepted.

#### P0 - Must fix
None.

#### P1 - Should fix
None.

#### P2 - Recommended
None.

#### P3 - Optional
| File | Line | Finding | Confidence | Action |
|------|------|---------|-----------|--------|
| `web/src/BrainView.test.jsx` | 1206-1210 | F10: the new whole-name test pins only the after-side (T10, T165); a line with a name part before the ticket (`a: XT1 waiting ...`) is not tested, and R5 (drop the before-side check) passes all 170 tests | 100 | Add one line such as `a: ZT1 waiting for the owner: x` to the expected items |
| `web/src/BrainView.jsx` | 795-801 | F11: `names()` never ends for an empty ticket on a line with no two non-name characters side by side (`indexOf('', n)` clamps to the length; node probe `names('abc', '')` looped past 50 turns). The old `includes('')` did not loop. Not reachable today: `rust/crates/core/src/brain.rs:566` rejects `ticket: ""` (`filled(v)`; test at line 1786) | 75 | Optional guard: `if (!ticket) return false`, or stop the loop when `at >= line.length` |

#### Needs validation
None.

### UX (`ux-evaluate`)

Rows of the guide's UI table by code and by the earlier real runs (CSS unchanged): first block under the title; every item a `<button type="button">` of at least 44px,
reached by Tab; click and Enter go through the same `go`; focus ring on the target (`:focus`, kept on purpose); long names wrap (`overflow-wrap: anywhere`);
empty state one line; "gone" note is `role="status"`; no motion set (`scrollIntoView({ block: 'start' })` without `behavior`). All pass; nothing is newly `not checked`
except the fresh picture of this commit, which the CSS identity makes unnecessary.

Counts: P0 0, P1 0, P2 0, P3 2.

Reviewer: T165 PASS on b3a54f9a
