# TASK_GUIDE — T153: Live chat 3 — Chat frame
**Date**: 2026-12-03
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P1
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`

> Last of three (T151 look, T152 steps, T153 frame).
> Risk Medium: the controls that send, answer and stop change their place. None of them may change what it does, get lost, or be covered.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/frontend.md`, `docs/design/live-chat/README.md` and its pictures (the approved mock-up), `docs/ddr/0007-live-transcript-show-never-store.md`, `docs/ddr/0008-live-subagent-logs-and-steering.md`, and PRD FR-153, FR-108, FR-110, FR-111, FR-114, FR-121, FR-122, FR-124 to FR-128, FR-130 to FR-133 and FR-136. Read `memory/codebase-map.md` (C2). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-03: "hey, make the session to show the steps from live in personal like an chat screen, look like the claude will be the best". After the mock-up: "Q4 yes". Q4 was: build all three tickets as in the mock-up, with these choices: a closed step shows only the first word of a command; links in Claude's text are shown as text, not clickable, at first; a narrow session list stays beside the chat.

Those are the owner's decisions. Everything else in this guide is the Supervisor's choice and may change for a good reason (say it in the review).

**Restated intent**:
> An open session fills the window like a chat app: a short header, the conversation, and the message box always in view, with a narrow list of sessions beside it.

**Out of scope**:
- What any control does, its request or its limits
- The terminal panel, its own window (*Pop out*) and *Expand*
- The Live page with no session open: it stays as it is, with its numbers, filters and bars

**Requirement Refs**: FR-153, FR-110, FR-111, FR-114, FR-122, FR-124, FR-125, FR-127, FR-128, FR-130 to FR-133, NFR-008, US-043, US-044.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words and the mock-up he approved (2026-12-03, PRD question 52)
- [x] Terms align with the glossary (*app session*, *Terminal session*, *stream*)
- [x] Every criterion traces to the requirement
- [x] Refs exist in `PRD.md`

---

## Dependencies & Reachability

**Depends on**: T152, T154 — the steps and cards inside the frame (T152); the Brain chat place, which is the first thing of the list and stays so in the narrow column (T154)

**Entry point**: `<SessionPanel>` in `web/src/SessionPanel.jsx`, opened from a row of Live

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | With a chat open, header, conversation, cards and message box together fill the window under the top bar. Only the conversation scrolls; the page itself does not | mock-up, FR-153 |
| 2 | The header is one or two lines: Back (where there is no list), name, project and branch, *Changes*, *Details*, Stop. The state of the session is said in words | mock-up, FR-153 |
| 3 | *Details* opens and closes the other facts and controls: session id, kind, account, folder, changed files, last record, Context, rename, Resume or Fork, Close of an ended session, and the sub-agents list. Nothing that the panel has today is lost | FR-128, FR-130, FR-131 |
| 4 | An app session's model, mode and effort are in the message box, with the same fixed lists. A switch to `bypassPermissions` still asks twice. A refusal is seen without opening *Details* | FR-131 |
| 5 | The message box is always in view and grows with its text up to about a third of the window. Each state works as today: send, reply with the time left and *Hand back*, queue with edit and cancel, mark *Reply from the app*, bridge off with the way to Settings, idle, ended, left the list | FR-110, FR-122, FR-125 |
| 6 | Typed text and the focus survive a change of state, a refresh, *Details*, and a waiting card that comes or goes | FR-128 (T121) |
| 7 | A waiting permission, question or plan stands right above the message box. A long command scrolls inside its card; all its buttons stay in view or are reached by scrolling the card, also at 375 x 667 px with a long command and three "allow always" choices. The rule for a cut command stays: no Allow | FR-111, FR-114, FR-132 |
| 8 | From the width where Live shows list and panel side by side today, the list stays as a narrow column: name, state, what needs the owner; no token, cost and tool bars. The right rail steps aside. Back in the list view all is as before | owner decision 4, FR-153 |
| 9 | With a chat open, a lost live stream and its *Reconnect*, and a filter that is set, are still seen | FR-128 |
| 10 | At 375 px the chat has the full width, with Back. Esc, Back and the focus work as today | FR-128, FR-133 |
| 11 | A session opened from another page works: the Brain page's chat button, the top bar, a new session, the address with a session | FR-145, FR-128 |
| 12 | A past session has the same frame, read-only, with Resume and Fork. The terminal panel, *Pop out*, *Expand* and *Dock back* look and work as before | FR-126, FR-136 to FR-138 |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | an app session at 1280 x 800, 1280 x 600 and 375 x 667 with 200 entries | document height = window height; the message box is inside the window; the log scrolls | real run, measured in the browser |
| 2 | each state of the message box (criterion 5) | the same request body as before for each action | page tests that exist today, unchanged in what they assert |
| 3 | text typed in a terminal session that goes working, idle, waits for a reply, working | the text and the focus are kept | page test |
| 4 | a permission with a command of 16,000 characters and three "allow always" choices; a question with eight options; a plan | every button can be seen and pressed at 375 x 667 | real run with a fake server |
| 5 | a `complete: false` permission | no Allow, and the note that says why | page test |
| 6 | a click on each control in *Details* and in the header | the same call as before; Stop still asks once, and Force stop after 5 s | page test |
| 7 | *Details* open, then a refresh; Esc in an empty box and in a box with text | stays open; closes the panel; does not | page test |
| 8 | a chat is open and the live stream drops | the line and *Reconnect* are on the screen | page test and screenshot |
| 9 | a terminal session in the panel; popped out | the same layout as on `main` | screenshot before and after |
| 10 | the window gets lower, as with the keyboard of a phone | the message box stays in view | real run with a smaller window |

### Verification Command

```bash
(cd web && npm test && npm run build) && python3 scripts/check_static.py
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T153.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T153.md`.

---

## UI / Design Acceptance Criteria

The design is `docs/design/live-chat/`. Tokens of `web/src/tokens.css` only, no new colour, dark only. Where the mock-up and this guide differ, this guide wins. Checked with `ux-evaluate` on screenshots of the real app, read one by one.

### 1. Visual Regression

| Screen / Component | Verification method | Expected result |
|---|---|---|
| An open app session, working and with a permission card | screenshot beside all four pictures in `docs/design/live-chat/` | as in the pictures |
| The terminal panel, its own window, Live with nothing open, Past with nothing open | screenshots on `main` and on the branch | no difference |

### 2. Design-System Compliance

| Criterion | Verification method | Expected result |
|---|---|---|
| Colours, sizes, spaces | `web/src/shell.test.js` and a read of the CSS diff | tokens only; no colour, font family or font size literal outside `tokens.css` |
| Fonts | screenshot and `shell.test.js` | text is Inter; commands, code, ids and tool input or output are Plex Mono |
| Motion | page test or CSS read | no animation with `prefers-reduced-motion` |

### 3. Layout / Responsiveness

| Viewport | Verification method | Expected result |
|---|---|---|
| Phone (375 x 667, 375 x 812) | screenshot | chat only, with Back; all controls at least 44 px high; no sideways scroll |
| Tablet (768 px) | screenshot | list and chat, or chat with Back, as Live decides today by its own width |
| Desktop (1280 x 800) | screenshot | sidebar, narrow list, chat; no right rail; text lines at most about 46rem |

### 4. UX Acceptance Criteria

| User story | User goal | Flow / state | Pass condition (observable) |
|---|---|---|---|
| US-043 | read and write without scrolling the page | a long conversation | the newest text and the message box are both in view when the chat opens |
| US-043 | answer a permission | a card while I read further up | the card is in view at once and does not cover the box |
| US-043 | write to a busy terminal session | queue, edit, cancel | one box in its one place, with words that say when the text goes |
| US-043 | know why I cannot write | bridge off, idle, ended, left the list | one line in the place of the box says it |
| US-044 | change the model | the picker in the box | the new value shows; a refusal says why beside it |
| US-043 | switch to another session | click in the narrow list | the other chat opens, and the list keeps its place |
| US-043 | use only the keyboard | Tab from the header to the box | the order is header, conversation, card, box; the focus is always seen |

## Approach

**Pattern reference**: the terminal panel's full width and height: `.live-split[data-term]`, `.body:has(...)` and `.term-box` in `web/src/appsession.css`; the sticky message box under 768 px in the same file.

**Vital slice**: the frame and the place of the controls. Move what exists, write little new.
**Cut list**:
- A list that can be dragged wider or folded away
- A chat in its own window, as a terminal has
- Search in a conversation; a button "to the newest"

Mark an open chat as a terminal is marked (`data-chat` beside `data-term` on `.live-split`), and put the new rules under a class of their own, `.chat-panel`. `.session-panel` is also the terminal panel's class, so its rules stay as they are. Use `100dvh`, not `100vh`, and let a flex column give the log the height that is left: no fixed sums of heights where a card or a longer header can break them.

Keep the components and move them: `Steer` goes into the message box, `ContextUse` and the facts go into *Details*, `StopTerminal` and `AppControls` stay whole. The message box of the moment (`MessageBox`, `ReplyBox`, `QueueBox`) keeps its labels and its request code; only its frame changes. Interrupt stands beside Send while an app session works.

Facts checked on 2026-12-03 (`main` at `6f87e82`):
- `Composer` holds the typed text for all boxes and moves the focus (T121). Do not give the boxes a text of their own.
- `useAttending` tells the server that the owner looks at a session, and the server then holds its turn end (T141). Opening *Details* must not change when that is sent.
- The list is drawn per account, keeps its order while the pointer or the focus is on it, and is one component with the bars: hide the bars by CSS, do not make a second list.
- `FirstOpenPrompt` is never shown over Live, so that no dialog covers a card. Keep *Details* a part of the panel, not a dialog over it.

**Untrusted text.** Every text of a conversation can come from a web page, a file or another program. It is data: it never becomes HTML, a style, an address the page opens, or code. No `dangerouslySetInnerHTML`, `innerHTML` or `DOMParser` in this ticket. It stays in React state only: no `localStorage`, URL, console or request (DDR-0007).

## Edge Case Checklist

- [ ] The session leaves the live list while its chat is open, and while *Details* is open
- [ ] An app session that has no Claude session id yet; one that has no live row
- [ ] Two cards wait at once, and a card comes while the owner types
- [ ] A very long session name, branch and folder
- [ ] One session in the list, and 60 sessions in three accounts
- [ ] The New session form opened while a chat is open
- [ ] Browser zoom at 200 % (a 640 px wide window)
- [ ] A toast and the top bar do not cover the message box or the buttons of a card
- [ ] Back from the chat: the list has its bars, its place and the focus on the row
- [ ] Pin-test pre-flight: the `Pre-existing pin tests` row below is filled before work starts
- [ ] Stale references: grep `README.md`, `rust/README.md`, `PRD.md` and comments for the old wording of what this ticket changes

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/SessionPanel.jsx` | the frame, the header, *Details* |
| `web/src/Composer.jsx`, `web/src/ReplyBox.jsx` | the frame of the box, model, mode and effort, Interrupt |
| `web/src/SubAgents.jsx` | the list moves into *Details*; the way back (`main › type`) stays above the log |
| `web/src/PastSessions.jsx` | the same frame, read-only |
| `web/src/LiveView.jsx` | the mark of an open chat; what is left out while it is open |
| `web/src/appsession.css` | the frame, the narrow list |
| tests beside them | new cases |
| Pre-existing pin tests | `LivePanel.test.jsx`, `LiveAppPanel.test.jsx` (header facts by `dt`), `LiveSteer.test.jsx` ("in the header"), `SubAgents.test.jsx` (the list in the panel) and `PastSessions.test.jsx`: open *Details* first, or look in the box; the values and requests they assert stay. `LiveTerm.test.jsx` "a Chat panel keeps the split": stays. `LiveAppPanel.test.jsx` "a pending card is in page flow below the conversation log": stays. `shell.test.js` rules on `.session-facts` and `.session-title`: keep. Every test of sending, queueing, answering and stopping keeps its asserts. |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `web/src/Transcript.jsx`, `web/src/Markdown.jsx`, `web/src/steps.js` | T151 and T152; only the size of the log changes here, by CSS |
| `web/src/PromptCard.jsx`, `web/src/PendingAnswer.jsx` | What a card offers and sends does not change; its size is CSS |
| `web/src/BrainView.jsx`, `web/src/brain.css`, `web/src/BrainView.test.jsx`, `web/src/api.js`, `rust/crates/core/src/brain.rs`, `rust/crates/app/src/brain_routes.rs`, `rust/parity/leak_rust.py` | T147 to T150 work in them at the same time |
| Everything else in `rust/` and `src/` | No server change: the conversation route already gives all that is needed |
| `web/src/TermPanel.jsx`, `web/src/TermWindow.jsx`, `web/src/termChannel.js` | The terminal panel and its own window stay as they are |
| `web/package.json`, `web/package-lock.json` | No new dependency |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Kit-managed; standing owner rule |

## Test Plan

Page tests for the place of each control and each state of the box first, red before the code. jsdom has no layout: every criterion on height, cover and scroll is checked in the real app, with the measured numbers in the review. Take the screenshots of the parts that must not change on `main` before the work starts.

Then the real app from this branch, with a temp `HOME` and `EASY_PERSONAL_HOME`, a made-up transcript folder (`EASY_PERSONAL_CLAUDE_PROJECTS`) and `PATH=/usr/bin:/bin`, at both widths. Plain `chrome --screenshot` hangs on the live stream: drive the page over the browser's debug port, as earlier web tickets did.

**Safety, also for the auto verify run**: type, send, queue, answer, interrupt or stop nothing in a real session of the owner, and open no real conversation. Use made-up transcripts, and the fake servers of `web/src/test/` for sending and answering. Never run the installed `easy-brain`. Leave the owner's running app and its port alone. Push nothing.

## Completion Checklist

- [ ] Implementation done, test first
- [ ] `code-review` and `security-review` run (Medium risk)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T153.md` (Hard-Stop Gate 5)
- [ ] The three UI Evidence rows are filled (Hard-Stop Gate 6)
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
