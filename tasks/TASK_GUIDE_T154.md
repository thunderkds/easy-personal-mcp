# TASK_GUIDE — T154: Live — The brain chat has a place of its own
**Date**: 2026-12-03
**Complexity Level**: C1
**Risk Level**: Medium
**Priority**: P1
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`

> May run beside T152: no shared file. T153 comes after both, because it changes the same list.
> Risk Medium: the change is small, but this list is the only way to a session that waits for the owner. A row must never be lost, shown twice, or move under the pointer.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/frontend.md`, `docs/ddr/0012-brain-page-files-only.md`, `rust/README.md` "Open the brain chat (T145, FR-145)", and PRD FR-154, FR-145, FR-128, FR-072 and FR-136. Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-03: "the brain chat should be the another, don't group like another lives. It looks messy".

The brain chat read this as: on the Live page the brain chat is not a row among the other sessions of its account. It has a place of its own at the top of the list, with the heading "Brain chat", visually apart, with one row only. The row opens the same panel as today. The account groups show only the other sessions. With no brain chat the place is not there at all. The ticket sessions that easy-brain started stay normal sessions in their groups.

Everything else in this guide is the Supervisor's choice and may change for a good reason (say it in the review).

**Restated intent**:
> In Live the owner sees the brain chat first and apart, and the account groups hold only the work sessions.

**Out of scope**:
- What opening the row does: the panel, its message box, its cards and its requests
- Starting or stopping the brain chat (T150); showing more of easy-brain in Live
- The *Past* view, the top bar, the right rail, the tray and the notices
- The sessions that easy-brain started for tickets

**Requirement Refs**: FR-154, FR-145, FR-128, FR-072, US-043, US-046.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words (2026-12-03, PRD question 53)
- [x] Terms align with the glossary (*brain chat*, *app session*, *Terminal session*)
- [x] Every criterion traces to the requirement
- [x] Refs exist in `PRD.md`

---

## Dependencies & Reachability

**Depends on**: T145 — `chat` of `GET /api/brain`

**Entry point**: the list of `<LiveView>` in `web/src/LiveView.jsx`, drawn when the Live tab is opened

---

## How the brain chat is recognised

One source of truth, the one of T145: the field **`chat` of `GET /api/brain`**. The server works it out in `Brain::chat` (`rust/crates/app/src/brain_routes.rs`): the session that the live list shows now and whose transcript's first `cwd` is the whole path `~/.easy-brain/home`; with several, the one with the newest record. The Brain page's button opens the same id.

The Live stream cannot tell it today: a session of `/api/live` has the short project name (`home`) and no folder. Never match on that name, on the session's own name or on an account. The smallest addition is in the page alone: Live reads `GET /api/brain` and takes `chat` from it. No server change, no new route, no new field.

A row is the brain chat when `e.s.session_id` is that id. So it works the same for a plain terminal session, for a terminal session of the app (`term:<id>`) and for an app session (`app:<id>`).

Rules of the read:
- At once when Live opens, at once when the set of listed session ids changes, and every 5 s, as `useTerms` does; one read at a time. Only when the prop `appSessions` is true, as `useApps` and `useTerms`.
- Nothing waits for it. Until the first answer the list is drawn as today.
- Only a non-empty string is an id. From any other answer (`null`, a 404 of the Python server, an error, an odd shape) the page keeps the id it has. A session's start folder never changes, so an id that was right stays right; and the list in the page can hold a row a little longer than the server does.
- An id that is not in the list yet changes nothing until its row is there.
- Nothing else of the answer is kept, shown or logged. The id is in React state only.

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | When the list has the session that `chat` names, a section with the `h2` "Brain chat" stands first in the list, above the filters and the account groups, with exactly one row | owner's words, FR-154 |
| 2 | That session is in no account group. An account whose only session it was has no heading | "don't group like another lives", FR-154 |
| 3 | With no such session in the list there is no section, no heading and no empty space, and the page is as before this ticket | FR-154 |
| 4 | The row is the same `SessionRow`: id, name, stage, states, question, time, bars. Its account, which the group heading said before, stands beside the heading as small text | FR-072, FR-154 |
| 5 | A click, Enter or Space opens the same panel as today; Esc and Back close it and the focus goes back to the row. This is also so for a brain chat in a terminal session of the app (the terminal panel) and in an app session | FR-128, FR-136 |
| 6 | The filters never hide the brain chat. Their counts, the project list and the line "No sessions match these filters." are about the account groups only | FR-128, FR-154 |
| 7 | "N sessions need you", the *All sessions* numbers and the scale of the bars still count every session, the brain chat too | FR-128, FR-072 |
| 8 | A brain chat that needs the owner shows its state, its question and its border in its own place. It does not move, and no second row of it appears | FR-154 |
| 9 | While the pointer or the keyboard focus is on the rows of the groups, no row goes from a group to the place, or back. It happens when they leave | T121 (F7), FR-154 |
| 10 | The Brain page's button, an address with a session, and *Dock back* of a terminal window open the brain chat with its row marked and, as today, brought into view | FR-145, FR-128 |
| 11 | Ticket sessions of easy-brain, and any other session in a folder named `home`, stay in their account groups | owner's words, FR-145 |
| 12 | With two brain chats in the list, the one that `chat` names is in the place and the other is in its account group | "one row only", FR-145 |
| 13 | The panel of an open brain chat stays open, with the typed text, when its row goes to the place | FR-128 |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | three sessions in two accounts, `chat` names one of them | one "Brain chat" region with one row; the other two in their groups; three rows in all | page test |
| 2 | `chat` is `null`, `''`, `7`, missing; a 404; a 500; a body that is not an object | no region, the groups as before, no alert, no console error | page test |
| 3 | `chat` named a listed session, then the answer is `null`, then an error | the row stays in the place; when the session leaves the list the region goes | page test |
| 4 | a session of project `home` that `chat` does not name | in its group | page test |
| 5 | filter *Working*, and a brain chat at your turn | the region is there; the counts beside the filters leave it out; the head says "1 session needs you" | page test |
| 6 | a saved filter that matches nothing; only the brain chat in the list | the line "No sessions match these filters."; then the line "No other sessions." in its place, with or without a filter | page test |
| 7 | the pointer on the groups when the first answer comes, then it leaves | the row stays in its group, then it is in the place | page test |
| 8 | the same with the keyboard focus on the brain chat's own row | the row keeps the focus until the owner moves it; the focus is never on `body` | page test |
| 9 | `chat` goes from one listed session to another (the chat was started anew) | the new one is in the place, the old one in its group | page test |
| 10 | the brain chat as `term:<id>` and as `app:<id>` | the region has the row; it opens the terminal panel, and the app panel | page test |
| 11 | the panel is open with typed text when the first answer comes | the panel and the text stay | page test |
| 12 | a new session id comes in a snapshot | `GET /api/brain` is read at once, and never twice at the same time | page test |

### Verification Command

```bash
(cd web && npm test && npm run build) && python3 scripts/check_static.py
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T154.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T154.md`.

---

## UI / Design Acceptance Criteria

Tokens of `web/src/tokens.css` only, no new colour, dark only. Checked with `ux-evaluate` on screenshots of the real app, read one by one.

The place: the `h2` "Brain chat" in the look of an account heading, the account as muted small text beside it, the one row, and under it a thin line (`--color-divider`) with space, so that the filters and groups start anew below. No badge, no icon, no other frame: the row's border already tells its state.

### States

| State | What is seen |
|---|---|
| No answer yet, or no brain chat | the list as today, nothing in place of the region |
| Brain chat works or is idle | the region; the row says "active" or "idle" as today |
| Brain chat needs the owner | the region; the row has its pill, question and border |
| Brain chat is the only session | the region, the filters, and "No other sessions." |
| Brain chat left the list while its panel is open | no region; the panel says so, as for every session today |
| `GET /api/brain` fails | as the last good answer said; no message |

### 1. Visual Regression

| Screen / Component | Verification method | Expected result |
|---|---|---|
| Live with a brain chat and five more sessions in two accounts; the same with the chat open; the chat at your turn | screenshot | the place is first and apart; the groups have no brain chat |
| Live without a brain chat; *Past*; the terminal panel | screenshots on `main` and on the branch | no difference |

### 2. Design-System Compliance

| Criterion | Verification method | Expected result |
|---|---|---|
| Colours, sizes, spaces | `web/src/shell.test.js`, the CSS tests of `LiveView.test.jsx`, and a read of the CSS diff | tokens only; no colour, font family or font size literal |
| Fonts | screenshot | heading and account are Inter, as the account headings; the row is as today |

### 3. Layout / Responsiveness

| Viewport | Verification method | Expected result |
|---|---|---|
| Phone (375 px) | screenshot | heading and account wrap, never cut; the row has the full width; no sideways scroll; a chosen row gives way to the panel with Back, as today |
| Desktop (1280 px) | screenshot, nothing open and the chat open | the place is the top of the list column, beside the panel; it scrolls with the list |

### 4. UX Acceptance Criteria

| User story | User goal | Flow / state | Pass condition (observable) |
|---|---|---|---|
| US-046 | find the brain chat | Live opens with many sessions | it is the first row of the list, under its own heading |
| US-043 | see what my sessions do | the account groups | no row there is the brain chat |
| US-043 | use only the keyboard | Tab from the head | the order is brain chat, filters, groups; the focus is always seen |
| US-043 | know it with a screen reader | list of headings and regions | "Brain chat" is a heading and a region of its own |

## Approach

**Pattern reference**: `useTerms` and the account `section` of `web/src/LiveView.jsx`; the test server of `web/src/test/appSessions.js` (`routes: {'GET /api/brain': ...}`).

**Vital slice**: one small hook `useBrainChat(enabled, ids)`, one split of `entries`, one section.
**Cut list**:
- `chat` on the Live stream: it would end the short moment in which the row is still in its group after Live opens, but it needs file reads and a cache in the stream's loop, in files where T147 to T150 work. Take it up only if the owner sees the jump
- Folding the place away, hiding it, more than one row, a link to the Brain page
- A filter for the brain chat

Split `entries` once into the brain chat and the others. `facts` for `FilterBar` and for `passes`, `groups` and `shown` use the others only. `needing`, `all`, `maxTokens`, `maxCost`, `maxCalls`, `listedKeys`, `listed` and the wanted-session effects keep all `entries`. Draw the region inside `.live-sessions`, before `FilterBar`, outside `.live-rows`.

The choices, and why:
- **Filters**: the place is above them and they do not touch it. A filter that hid the brain chat would leave its heading with nothing, or make it look as if it had ended. A count says how many rows the filter would show, so it must leave out a row that is always shown.
- **Counts in the head**: "needs you" must not miss a question of the brain chat, and the top bar and the tray count it too.
- **Keyboard order**: the order on the screen. No `tabIndex`.
- **Held order**: the pointer on the brain chat's row holds nothing, because one row has no order. While the groups are held (`holding`), the id used for drawing stays the one from before; this covers also the first answer. The place going away with its session is not held, as a session that leaves its group is not held today.
- **A brain chat that needs the owner**: it is first already, so it needs no move.
- **Deep link and button**: they go by the session id over all `entries`; nothing changes.
- **T153's narrow list**: T153 hides the bars by CSS in the whole list. The place is a part of `.live-sessions`, so it is the first thing of the narrow column with its heading, without bars. Put no bars rule and no width of its own on it.

Facts checked on 2026-12-03 (`main` at `a4835385`):
- `App.jsx` gives `appSessions` always; tests that render `<LiveView />` without it make no new request.
- `rowId` is the React key. A row that changes its parent is a new element: the focus on it is lost, unless it is moved or held. A click does not hold the list, only the keyboard's focus does (`keyboardFocus`), and Back puts the focus on the row without a hold (`quietFocus`). Give the focus back in these cases without a new hold.
- The panel's key is `opened`, not the row, so the panel does not start anew when the row moves. Keep it so.
- `.live-sessions > section` and `.live-list` in `app.css` already lay out a section and its list.

**Untrusted text.** The name, project and question of a session are data. They are drawn as React text, as today. No `dangerouslySetInnerHTML`, no new `localStorage`, URL or console use.

## Edge Case Checklist

- [ ] `/clear` in the brain chat: a new session id, the old one is still listed for a while
- [ ] The brain chat is the only session, and then leaves the list
- [ ] The brain chat comes while the owner reads another session's panel: the panel and its scroll place stay
- [ ] A brain chat started as a terminal session of the app that has no Claude session id yet: in its group until the id is known
- [ ] An app-started terminal of the brain chat in its own window: the pill "in its own window" is in the place
- [ ] The owner renames the brain chat: the new name in the place at once; the heading stays "Brain chat"
- [ ] A very long name and a very long account label at 375 px
- [ ] The live stream drops and comes back: the place stays as it was
- [ ] Leaving Live while a read is open, and coming back: no update of a page that is gone, no double timer
- [ ] A slow or hanging `GET /api/brain`: the list works, and no reads pile up
- [ ] Pin-test pre-flight: the `Pre-existing pin tests` row below is filled before work starts
- [ ] Stale references: grep `README.md`, `rust/README.md`, `PRD.md` and comments for the old wording of what this ticket changes

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/LiveView.jsx` | the read of `chat`, the split, the section |
| `web/src/app.css` | one `.live-brain` block right after the rule `.live-sessions > section` |
| `web/src/LiveBrainChat.test.jsx` | new: all cases of this ticket |
| `rust/README.md` | one sentence in "Open the brain chat (T145, FR-145)": Live reads `chat` too, and what for |
| Pre-existing pin tests | `LiveView.test.jsx` (headings of the accounts, the CSS rules of `app.css`), `LiveDrop.test.jsx` (held order), `LiveFilters.test.jsx` (counts), `LiveTerm.test.jsx`, `LiveAppPanel.test.jsx`, `App.test.jsx` "T145: Open the brain chat on the Brain page": all must stay as they are. `App.test.jsx` finds the row by its id, wherever it stands. The test server answers an unknown route with 404, which is "no answer" here |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `web/src/SessionPanel.jsx`, `web/src/Transcript.jsx`, `web/src/SubAgents.jsx`, `web/src/steps.js`, `web/src/appsession.css`, and their tests (`LivePanel.test.jsx`, `LiveAppPanel.test.jsx`, `SubAgents.test.jsx`, `TranscriptContract.test.jsx`, `shell.test.js`) | T152 works in them at the same time |
| `web/src/BrainView.jsx`, `web/src/brain.css`, `web/src/BrainView.test.jsx`, `web/src/api.js`, `rust/crates/core/src/brain.rs`, `rust/crates/app/src/brain_routes.rs`, `rust/parity/leak_rust.py` | T147 to T150 work in them at the same time; `getJson` is enough |
| Everything else in `rust/` (but the one sentence of its README) and `src/` | No server change |
| `web/src/LiveFilters.jsx`, `web/src/PastSessions.jsx`, `web/src/TermPanel.jsx`, `web/src/App.jsx` | They get other data, or none; they do not change |
| `web/package.json`, `web/package-lock.json` | No new dependency |
| `~/.easy-brain/`, the `easy-brain` repo | Owned by easy-brain |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Kit-managed; standing owner rule |

## Test Plan

Page tests of `LiveBrainChat.test.jsx` first, red before the code: every row of Success Criteria, with `web/src/test/liveStream.js` and `web/src/test/appSessions.js`. Then the code. Then the old tests, unchanged.

Then the real app from this branch, with a temp `HOME` and `EASY_PERSONAL_HOME`, a made-up transcript folder (`EASY_PERSONAL_CLAUDE_PROJECTS`) and `PATH=/usr/bin:/bin`, at both widths. The made-up brain chat is a transcript whose first `cwd` is `<temp HOME>/.easy-brain/home`; a second one with the first `cwd` `<temp HOME>/home` must stay in its group. Open the chat from the Brain page's button too. Take the screenshots of the parts that must not change on `main` before the work starts. Plain `chrome --screenshot` hangs on the live stream: drive the page over the browser's debug port, as earlier web tickets did.

**Safety, also for the auto verify run**: type, send, queue, answer, interrupt or stop nothing in a real session of the owner, and open no real conversation, the real brain chat included. Use made-up transcripts, and the fake servers of `web/src/test/`. Never run the installed `easy-brain`. Leave the owner's running app and its port alone. Push nothing.

## Completion Checklist

- [ ] Implementation done, test first
- [ ] `code-review` and `security-review` run (Medium risk)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T154.md` (Hard-Stop Gate 5)
- [ ] The three UI Evidence rows are filled (Hard-Stop Gate 6)
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
