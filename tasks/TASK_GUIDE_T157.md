# TASK_GUIDE — T157: Live chat 6 — Message box of a terminal session, and the name "Brain chat"
**Date**: 2026-12-04
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P1
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`

> Track: extended (C2, a UI component). Second of two, after T156. Page only, no server change.
> Risk Medium: the controls that send text to a real session move, and one state gets a box that had none.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `docs/design/live-chat/README.md` and its pictures, `tasks/TASK_GUIDE_T153.md` (the states of the message box), and PRD FR-113, FR-121, FR-122, FR-125, FR-127, FR-128, FR-145, FR-153 and FR-154. Read `memory/codebase-map.md` (C2). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-04: "it look messy and hard to control, I want it become like an chatbot like claude", then "yes to both" to a ticket that "folds the automatic messages into one small line, gives the chat a message box like Claude's, and names it 'Brain chat'". Described for this part: the message box looks like Claude's, with one round send button; the title is "Brain chat".

**Restated intent**:
> The box of a terminal session looks and works like the box of an app session: one field, one round Send button, always at the same place. It says in a few words when the text goes in. What a terminal session cannot do is not there. The brain chat is called "Brain chat".

**Out of scope**:
- Who wrote a message and the folded line (T156)
- Model, mode, effort and Interrupt for a terminal session: the app cannot do them there, so they are left out and not faked
- Any change of the answer bridge: what it writes, its confirm step, its holds, its limits, its default (off)
- Starting the brain chat from here (T150)

**Requirement Refs**: FR-156 (new), FR-113, FR-121, FR-122, FR-125, FR-127, FR-128, FR-153, FR-154, US-043, US-046.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words and what was described (2026-12-04)
- [x] Terms align with the glossary (*brain chat*, *Terminal session*, *answer bridge*)
- [x] Every criterion traces to the requirement
- [x] FR-156 is in `PRD.md`

---

## Dependencies & Reachability

**Depends on**: T156 — the same style sheet and conversation

**Entry point**: `<Composer>` in `web/src/Composer.jsx`, drawn in the panel of an open session

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | With the bridge on, a terminal session has one box in each of its states (works, waits for a reply, idle): the field with the placeholder "Message to Claude", and the same round Send button as an app session. Enter sends, Shift+Enter makes a new line | "a message box like Claude's" |
| 2 | One short line under the field says when the text goes in. Works: "Sent when Claude finishes this turn". Waits: "Claude waits for you: 1m 20s more". Idle: "Claude is idle: sent at the end of its next turn". No state says "sent" before the server took the text | honest controls |
| 3 | The same routes are called as today: a waiting session `POST /api/reply`, a working one `POST /api/reply/queue`. An idle one uses the queue route too; the server takes it today | FR-121, FR-125 |
| 4 | A queued text stands above the box with *Edit* and *Cancel queued text*, and says that it is in memory only. While one is queued the box is closed, as today, so a second text never replaces it by accident | FR-125 |
| 5 | *Hand back to terminal* (only while the session waits) and the toggle *Reply from the app* are small controls on the left of the Send button's row, with the words and effects of today | FR-122 |
| 6 | Claude's last text is not repeated in the box when the conversation is shown above it. When the conversation cannot be read, it is there as today | "messy" |
| 7 | With the bridge off there is no field. In the box's place stand one sentence, "To write to this session from here, turn on answering for its account.", and the button *Turn on in Settings*. It opens Settings with the block *Answer terminal sessions from the app* in view and its heading focused. Nothing is turned on by this click; the confirm step with the exact entries stays | "a clear way to turn it on" |
| 8 | The same place says that a session that runs already must be started again after that. For the brain chat it gives the commands `easy-brain chat --stop` and `easy-brain chat` to copy, or after T150 the words "Stop chat and Start chat on the Brain page" | FR-113 |
| 9 | The session that `chat` of `GET /api/brain` names is called "Brain chat" in its row, in the panel's title and in the names of its controls. An owner's own name (FR-127) wins over it; Claude's name, the folder and the short id do not. *Details* still has project and session id | "names it Brain chat" |
| 10 | In the list "Brain chat" is seen once: the section's heading stays for screen readers, the account's name stays in sight | FR-154 |
| 11 | No message box, label or confirm shows a session id to the eye, except the Stop confirm, which must name project and short id | "messy", FR-124 |
| 12 | Typed text and focus survive each change of state; the limit of 8,000 characters, the count from 7,000, the errors and the 409 text stay | FR-122, T121 |
| 13 | An app session's box does not change, nor the terminal panel (TermPanel) | FR-131, FR-136 |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | a session that works, waits, is idle; bridge on | the same field and one button named "Send"; the line of criterion 2 | page test and screenshots |
| 2 | a text sent in each state, with a fake server | exactly the request of criterion 3, with `confirmed: true`; the field is empty only after the answer | page test |
| 3 | the server refuses (400, 404, 409) or the network fails | its words or the fallback; the text stays | page test |
| 4 | a half-typed text while the state goes works, idle, waits, works | same text, focus in the field | page test |
| 5 | bridge off; a click on *Turn on in Settings* | Settings is open, the heading of the block has the focus; no request that changes anything was sent | page test over `App` |
| 6 | `chat` names a session with no name; with Claude's name; with the owner's name; `chat` is null | "Brain chat"; "Brain chat"; the owner's name; today's title | page test |
| 7 | the panel of the brain chat is open and `GET /api/brain` fails later | the title stays | page test |
| 8 | the idle box; the app's queue is delivered by a fake `Stop` | the queued text leaves the box's place and the text is in the conversation | real app with a fake hook client |
| 9 | 375 x 667 with 3 lines typed, a waiting permission card, and *Hand back* | the card's buttons and Send are all reachable; no sideways scroll | real app |

### Verification Command

```bash
(cd web && npm test && npm run build) && python3 scripts/check_static.py
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T157.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T157.md`.

---

## UI / Design Acceptance Criteria

The design is `docs/design/live-chat/` (the box of an app session); it does not draw the other states, so this guide does. Tokens of `web/src/tokens.css` only, no new colour, dark only. Checked with `ux-evaluate` screenshots, read one by one.

### 1. Visual Regression

| Screen / Component | Verification method | Expected result |
|---|---|---|
| The three states beside `desktop-1280-whole-chat.png` and `phone-375-whole-chat.png` (T162: the two names before were of pictures that are not in `docs/design/live-chat/`; the review compared with these two) | screenshot | the same box: frame, field, round button at the right; no model, mode, effort or Interrupt |
| App session, terminal panel, Past | screenshots on `main` and on the branch | no difference |

### 2. Design-System Compliance

| Criterion | Verification method | Expected result |
|---|---|---|
| Send | read the diff | the `box-send` button of `MessageBox`, one component for both |
| Colours, sizes, spaces | read the diff | tokens only |

### 3. Layout / Responsiveness

| Viewport | Verification method | Expected result |
|---|---|---|
| Phone (375 x 667, 375 x 812) | screenshot | all controls at least 44 px high; the field is not pushed out of view |
| Desktop (1280 x 800) | screenshot | the box is one line high when empty, as for an app session |

### 4. UX Acceptance Criteria

| User story | User goal | Flow / state | Pass condition (observable) |
|---|---|---|---|
| US-046 | write to the brain | open "Brain chat", type, Enter | one box, one button; a line says when it goes in |
| US-046 | write when it is not possible yet | bridge off | one sentence and one button that leads to the switch |
| US-043 | take back what I queued | a queued text | *Edit* and *Cancel queued text* in sight |

## Approach

**Pattern reference**: `MessageBox` in `web/src/Composer.jsx`; `useBrainChat` and `placedId` in `LiveView.jsx`; `onOpenSettings` in `App.jsx`; `titleOf` in `SessionName.jsx`.

**Vital slice**: one field-and-button part that the three boxes share, one title rule, one target in Settings.
**Cut list**:
- The confirm step of the bridge inside the chat: it writes a settings file, so it stays in one place
- Sending to an idle brain chat as an easy-brain request (FR-148): the Brain page has that box
- More than one queued text; a "Send now" that interrupts

Take the field and the round button out of `MessageBox` as one part; `ReplyBox` and `QueueBox` use it and keep their own requests. Do not merge the three request paths.

Facts checked on 2026-12-04 (`main` at `d08818d0`), by code read:
- `queue_target` in `answer_bridge.rs` asks only that the session is listed and its account's bridge is on. It does not ask that the session is busy, so an idle one needs no server change. The text is dropped when the session leaves the live list or the app ends: the line above the box must say so.
- The panel holds a session that the owner looks at (FR-121), so "waits" is the usual state after a turn; "idle" comes when a hold ended or the panel was opened after the turn.
- `reply_bridge` says that the account's entries are on, not that this session has loaded them. That is why criterion 8 is there.

### Overlap

| Ticket | Shared files | What to do |
|---|---|---|
| T150 | `README.md`; the words of criterion 8. T150 changes `BrainView.jsx`, `brain.css` and `api.js`, which this ticket does not | any order; the second one sets the words |
| T156 | `appsession.css`, `PRD.md` | start after its merge |

## Edge Case Checklist

- [ ] The session starts to work between typing and Enter: the request that fits the state at the click; a 409 keeps the text
- [ ] A hold ends while a text is typed: the same field, the text stays
- [ ] The session left the live list: no box, as today
- [ ] The brain chat runs as an app session or in the terminal panel: the name is right, the box is theirs
- [ ] *Back* after the panel opened by itself still scrolls nowhere (T155): the new name and heading do not change `place`
- [ ] Two brain chats in the list: only the one that `chat` names has the name
- [ ] A project folder named `home` that is not the brain's: its title does not change
- [ ] The Python server has no bridge block: *Turn on in Settings* still opens Settings
- [ ] An input method composition: Enter does not send
- [ ] Pin-test pre-flight: the row below is filled before work starts
- [ ] Stale references: "Queue a message for session", "Reply to session", "needs the answer bridge", "mark it below" in `web/src`, `README.md`, `rust/README.md`, `PRD.md`

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/Composer.jsx`, `ReplyBox.jsx`, `appsession.css` | the shared part, the states, the bridge-off place |
| `web/src/SessionPanel.jsx` | the title; hands the conversation's state to the box |
| `web/src/LiveView.jsx`, `SessionName.jsx` | the name of the brain chat in row and panel, the heading |
| `web/src/App.jsx`, `SettingsView.jsx`, `AnswerBridge.jsx` | open Settings at the block; only the place and the focus |
| `web/src/*.test.jsx` of these | new cases |
| `PRD.md`, `README.md` | FR-156 is in; short notes in FR-122, FR-125, FR-128 and FR-154 that it amends them |
| Pre-existing pin tests | `ReplyBox.test.jsx`, `LivePanel.test.jsx`, `LiveView.test.jsx`, `ChatFrame.test.jsx`, `LiveDrop.test.jsx`: labels and the place of a control are repointed, each request they check stays. `LiveBrainChat.test.jsx`: the heading and the row's name. `LiveRename.test.jsx`, `LiveSteer.test.jsx`, `AnswerBridge.test.jsx`: stay as they are |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `rust/`, `src/` | no server change; the bridge's safety checks stay |
| `web/src/Transcript.jsx`, `steps.js` | T156 |
| `web/src/BrainView.jsx`, `brain.css`, `api.js` | T150 |
| `web/src/TermPanel.jsx`, `web/package.json`, `web/package-lock.json` | not needed; no new dependency |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Kit-managed; standing owner rule |

## Test Plan

Page tests for each state, request and name first, red before the code. jsdom has no layout: criteria on height, cover and scroll are checked in the real app, with the measured numbers in the review. The real app runs from this branch with a temp `HOME` and `EASY_PERSONAL_HOME`, made-up transcripts and `PATH=/usr/bin:/bin`, driven over the browser's debug port. Take the screenshots of the parts that must not change on `main` first.

**Safety, also for the auto verify run**: send, queue, answer or stop nothing in a real session, open no real conversation, and turn the bridge on for no real account (a temp `HOME` only). Never run the installed `easy-brain`. Leave the owner's running app and its port alone. Push nothing.

## Completion Checklist

- [x] Implementation done, test first
- [x] `code-review` and `security-review` run (Medium risk)
- [x] Verification Command passes, output in `tasks/TASK_REVIEW_T157.md` (Hard-Stop Gate 5)
- [x] The three UI Evidence rows are filled (Hard-Stop Gate 6)
- [x] Auto verify run passed
- [x] New learnings flagged to the Supervisor
