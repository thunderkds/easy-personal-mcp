# TASK_GUIDE — T155: Live chat 4 — Small open points of the chat frame
**Date**: 2026-12-04
**Complexity Level**: C1
**Risk Level**: Low
**Priority**: P3
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`

> Track: extended, because it changes a UI component. One code file, two test files, one sentence of `PRD.md`, one measurement.
> Risk Low: no request, no stored data and no row order changes. The only new behaviour is where the page is scrolled after *Back*.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/frontend.md`, `tasks/TASK_REVIEW_T153.md` (§ Open after this ticket, § P2, § P3, and row B-e of Step 4), and PRD FR-131, FR-136 and FR-153. Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

Points 1 to 4 are what the review of T153 left for this ticket (`tasks/TASK_REVIEW_T153.md` § Open after this ticket). The owner added point 5 on 2026-12-04:

1. P2: no test says that an open terminal panel is not marked as a chat (`web/src/LiveView.jsx:864`; the mutant without `!selected.term` stayed green).
2. P2: `PRD.md:233`, FR-131 says in its note that the pickers are in the message box, and in its next sentence that they are in the panel header.
3. P2, not checked: the body text size of 16 px at 375 px (UX check B-e) was not measured.
4. P3: *Back* can scroll the list to an old place when the chat was opened from an address or by another page after an earlier open from the list (`web/src/LiveView.jsx:660,790,802`; by code read).
5. The same old place after *Dock back* of a popped-out terminal (`web/src/LiveView.jsx:681`; by code read). The owner's yes, 2026-12-04: "as you recommend", to the question whether T155 may fix it too.

**Restated intent**:
> The chat frame of T153 stays as it is. Its one unpinned rule gets a test, its requirement says one thing, its text size on a phone is known, and *Back* never uses a scroll place from an earlier visit to the list.

**Out of scope**:
- The points that T153 left open with no ticket: the one failure of `LiveTerm.test.jsx`, the page test of `ChatLog`, the 8 px conversation in a window 400 px high, the group name in `LiveAppPanel.test.jsx:67`
- Any change of a text size, a colour or the layout
- Anything else of *Pop out* and *Dock back*: the messages between the windows, the marks of the rows
- The scroll place of the *Past* view

**Requirement Refs**: FR-153, FR-131, FR-136, US-043, US-044.

### Requirement Fidelity Gate
- [x] Restated intent matches the four recorded points, the owner's yes to the fifth (2026-12-04) and the board row; nothing else is added
- [x] Terms align with the glossary (*app session*, *Terminal session*)
- [x] Every criterion traces to one of the five points
- [x] Refs exist in `PRD.md`

---

## Dependencies & Reachability

**Depends on**: T153 — the chat frame these points are about

**Entry point**: `<LiveView>` in `web/src/LiveView.jsx`, drawn when the Live tab is opened; the button *Back to sessions* of an open chat

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | A page test opens a terminal session and finds `data-term="true"` and no `data-chat` on `.live-split`. It fails when `!selected.term` is taken out of `framed` | point 1 |
| 2 | FR-131 in `PRD.md` says in one way only that **Model**, **Mode** and **Effort** are in the message box. The rest of the row does not change | point 2 |
| 3 | The computed font size of the message text and of the typed text at 375 px is measured in the real app and written in the review, with the verdict of B-e | point 3 |
| 4 | A chat that opens by itself (`wantedId`, `wantedApp`) with no session open before it: *Back* does not scroll the page to a place kept from an earlier open. The focus goes to the row, as today | point 4 |
| 5 | A chat opened by a click in the list: *Back* scrolls to where the list was, as today | point 4, FR-153 |
| 6 | A chat that opens by itself while another one is open: *Back* scrolls to where the list was before the first one, as today after a click on another row | point 4, FR-153 |
| 7 | A terminal that *Dock back* opens with no session open before it: *Back* does not scroll the page to a place kept from an earlier open, and the focus goes to its row. With another session open, criterion 6 holds for it too | point 5, FR-136 |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | a listed terminal session, its row clicked | `.live-split` has `data-term` and no `data-chat` | page test; the mutant `selected !== null && form === null` makes it red, its output is in the review |
| 2 | `PRD.md` FR-131 | "The message box of a running app session has **Model**, **Mode** and **Effort** pickers"; `grep -n 'panel header' PRD.md` finds nothing | grep |
| 3 | list scrolled to 500, row A clicked, *Back*; then `wantedApp` names a listed session; *Back* | the first *Back* calls `scrollTo(0, 500)`; the second calls `scrollTo` not at all; the focus is on the second row | page test, red before the code |
| 4 | the same with `wantedId` | the same | page test, red before the code |
| 5 | list scrolled to 500, row A clicked; `wantedApp` names B while A is open; *Back* | `scrollTo(0, 500)`, focus on B's row | page test |
| 6 | a chat opened by `wantedId` as the first thing of the page; *Back* | no `scrollTo` | page test |
| 7 | 375x812, an app session with a user message, a Claude answer with a paragraph and a list, a waiting card, and text typed in the box | `getComputedStyle(...).fontSize` of `.turn-user > .turn-text`, of a paragraph and a list item in `.md`, of the card's text (`.prompt-text` or `.prompt-summary`) and of the box's `textarea`, each written with its number | real app |
| 8 | list scrolled to 500, the row of a terminal clicked, *Back* (`scrollTo(0, 500)`); then the message `{t: 'dock', id}` of its window; *Back* | the second *Back* calls `scrollTo` not at all; the focus is on the terminal's row; `docked` is answered as today | page test in `LiveTerm.test.jsx`, red before the code |
| 9 | list scrolled to 500, row A clicked; the `dock` message of a terminal while A is open; *Back* | `scrollTo(0, 500)`, focus on the terminal's row | page test in `LiveTerm.test.jsx` |

### Verification Command

```bash
(cd web && npm test && npm run build) && python3 scripts/check_static.py
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T155.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T155.md`.

---

## UI / Design Acceptance Criteria

Nothing looks different after this ticket. No CSS file changes.

### 1. Visual Regression

| Screen / Component | Verification method | Expected result |
|---|---|---|
| Live with a chat open, and with a terminal open | screenshots on `main` and on the branch | no difference |

### 2. Design-System Compliance

| Criterion | Verification method | Expected result |
|---|---|---|
| Colours, sizes, spaces | `git diff --name-only` | no `.css` file in the diff |
| Body text size (B-e) | computed style at 375 px, as in Success Criterion 7 | 16 px or more for the message text and the typed text |

### 3. Layout / Responsiveness

| Viewport | Verification method | Expected result |
|---|---|---|
| Phone (375 px) | screenshot and the measured numbers | as `main`; after *Back* the list is there and the row with the focus is in view |
| Desktop (1280 px) | screenshot | as `main`; after *Back* the same |

### 4. UX Acceptance Criteria

| User story | User goal | Flow / state | Pass condition (observable) |
|---|---|---|---|
| US-044 | go back from a session I just started | a long list; open a row far down, *Back*; start a session with *New session*; *Back* | the row of the new session is in view and has the focus |
| US-043 | go back to where I was | a long list; open a row far down; *Back* | the list is where it was, the row has the focus |
| US-043 | read and type on a phone | a chat at 375 px | the message text and the typed text are 16 px or more, by the measured numbers |

## Approach

**Pattern reference**: `onToggle` in `web/src/LiveView.jsx` (`if (openRef.current === null) place.current = window.scrollY`); the case "marks an open chat…" in `web/src/ChatFrame.test.jsx`; the terminal session mocks of `web/src/LiveTerm.test.jsx` ("a terminal panel takes the whole width").

**Vital slice**: None — the whole surface is the slice; the ticket is five small points.
**Cut list**:
- A kept scroll place for each session, or for the *Past* view

In the two effects for `wantedId` and `wantedApp`, and where the `dock` message opens its terminal (`m.t === 'dock'`), set `place.current = 0` when no session is open (`openRef.current === null`). Zero means "no place": the effect on `backTo` then scrolls nowhere, and its `focus()` brings the row into view. Do not zero `place` on *Back* alone: a chat that ends with *Close* (`onClosed`) goes away without *Back* and would leave its place behind.

Point 1 is a rule that holds today, so its test is green at once. Show that it can be red with the mutant, then undo the mutant.

Facts checked on 2026-12-04 (`main` at `361c1968`), by code read:
- `App.jsx` draws one view at a time, so `LiveView` starts anew, with `place` 0, each time the owner comes from another page. An old place therefore needs a chat that opens by itself while Live stays open. Today that is a session started with *New session* in Live (`wantedApp`). For `wantedId` no such way was found: the start address is used once, and the Brain page's button comes from another page. Its effect gets the same rule all the same, because the recorded point names it and the test can give the prop to a mounted `LiveView`.
- `--fs-body` is `1rem`, and `.turn-text`, `.prompt-text` and the box's `textarea` use it; `.md` takes it from `body`. So 16 px is expected, unless the browser has another base size.
- `--fs-label` and `--fs-small` are `0.875rem` (14 px): the header's second line, field labels, code inside a message. The design pictures of `docs/design/live-chat/` use the same label size. They are not body text: write down the size of the header's second line, do not judge it.

If a body text is under 16 px, change nothing: write the number and the element in the review as a finding for the owner.

## Edge Case Checklist

- [ ] The wanted session is listed only some reads after the wish
- [ ] The app session that was opened from the list ends with *Close*, then a new one is started: no old place
- [ ] The wish comes while *Past* is shown
- [ ] The New session form is open and scrolled when the session starts
- [ ] Pin-test pre-flight: the `Pre-existing pin tests` row below is filled before work starts
- [ ] Stale references: grep `README.md`, `rust/README.md`, `PRD.md` and comments for "panel header" and for the comment beside `const place`

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/LiveView.jsx` | `place.current` in the effects for `wantedId` and `wantedApp` and in the `dock` message; the comment beside `place` |
| `web/src/ChatFrame.test.jsx` | new cases: the terminal panel has no chat mark; the place after *Back* |
| `web/src/LiveTerm.test.jsx` | new cases: the place after *Dock back* and *Back* (it has the fake channel) |
| `PRD.md` | FR-131: "The panel header of a running app session" becomes "The message box of a running app session" |
| Pre-existing pin tests | `LiveTerm.test.jsx` ("a terminal panel takes the whole width", "a Chat panel keeps the split", "Dock back …", "the page asked to open a started terminal session"), `LiveAppPanel.test.jsx` ("a session that was just started …"), `LiveBrainChat.test.jsx` (`wantedId`), `App.test.jsx` (the start address; it stubs `window.scrollTo`) and the Back cases of `LiveView.test.jsx` and `LivePanel.test.jsx`: all stay as they are |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `web/src/*.css` | No look changes; a text size is the owner's choice |
| `web/src/SessionPanel.jsx`, `web/src/ChatFrame.jsx`, `web/src/PastSessions.jsx`, `web/src/TermPanel.jsx`, `web/src/App.jsx` | Not needed for the five points |
| `web/src/BrainView.jsx`, `web/src/brain.css`, `web/src/BrainView.test.jsx`, `web/src/api.js`, `rust/` | T149 and T150 work in them |
| `src/`, `web/package.json`, `web/package-lock.json` | No server change, no new dependency |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Kit-managed; standing owner rule |

## Test Plan

Page tests first: Success Criteria 3, 4 and 8 red before the code; 1, 5, 6 and 9 pin what holds today. jsdom has no scrolling: stub `window.scrollTo`, set `window.scrollY`, and put both back after each case. Then the code, then the old tests, unchanged.

Then the real app from this branch, with a temp `HOME` and `EASY_PERSONAL_HOME`, a made-up transcript folder (`EASY_PERSONAL_CLAUDE_PROJECTS`) and `PATH=/usr/bin:/bin`, at 375 and 1280 px, with a list long enough to scroll. Plain `chrome --screenshot` hangs on the live stream: drive the page over the browser's debug port, as earlier web tickets did. Read the font sizes with `getComputedStyle` there, not from the CSS.

**Safety, also for the auto verify run**: type, send, queue, answer, interrupt or stop nothing in a real session of the owner, and open no real conversation. Use made-up transcripts, and the fake servers of `web/src/test/` for starting a session. Never run the installed `easy-brain`. Leave the owner's running app and its port alone. Push nothing.

## Completion Checklist

- [ ] Implementation done, test first
- [ ] `code-review` run (Risk Low: no `security-review`)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T155.md` (Hard-Stop Gate 5)
- [ ] The three UI Evidence rows are filled (Hard-Stop Gate 6)
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
