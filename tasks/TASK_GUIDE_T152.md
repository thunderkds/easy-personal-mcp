# TASK_GUIDE — T152: Live chat 2 — Steps in plain words
**Date**: 2026-12-03
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P1
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`

> Second of three (T151 look, T152 steps, T153 frame).
> Risk Medium: one component is shared by live sessions, past sessions and sub-agent logs, and a closed line must not show more of a command than today.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/frontend.md`, `docs/design/live-chat/README.md` and its pictures (the approved mock-up), `docs/ddr/0007-live-transcript-show-never-store.md`, `docs/ddr/0008-live-subagent-logs-and-steering.md`, and PRD FR-152, FR-123, FR-128 to FR-130, FR-133 and NFR-002. Read `memory/codebase-map.md` (C2). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-03: "hey, make the session to show the steps from live in personal like an chat screen, look like the claude will be the best". After the mock-up: "Q4 yes". Q4 was: build all three tickets as in the mock-up, with these choices: a closed step shows only the first word of a command; links in Claude's text are shown as text, not clickable, at first; a narrow session list stays beside the chat.

Those are the owner's decisions. Everything else in this guide is the Supervisor's choice and may change for a good reason (say it in the review).

**Restated intent**:
> The owner follows what Claude does from short lines in plain words, sees what runs now, and opens a step only when he wants its command and result.

**Out of scope**:
- The header, the height, the message box and the place of the sub-agents list (T153)
- The time and the length of a step: the route sends no times, so this would need a server change
- More than the first word of a command on a closed line (owner)

**Requirement Refs**: FR-152, FR-123, FR-128, FR-129, FR-130, FR-133, NFR-002, US-043, US-044.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words and the mock-up he approved (2026-12-03, PRD question 52)
- [x] Terms align with the glossary (*app session*, *Terminal session*, *stream*)
- [x] Every criterion traces to the requirement
- [x] Refs exist in `PRD.md`

---

## Dependencies & Reachability

**Depends on**: T151 — the chat look these lines stand in

**Entry point**: `<Transcript>` in `web/src/Transcript.jsx`, the tool entries of an open session

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | A single finished step is one closed line in words, from the table below. A click or Enter opens its tool name, input and result, as today | FR-152 |
| 2 | Two or more finished steps in a row are one closed line, such as "Read 3 files, ran 1 command". It opens to the single lines, and each of those opens by itself | "show the steps", mock-up, FR-152 |
| 3 | A closed line, a group, a label for a screen reader and a tooltip show of an input at most a file's name (last part of the path) and the first word of a command | owner decision 2, FR-152 |
| 4 | A failed step is never inside a closed group: it has its own line with the word "failed" | FR-152 |
| 5 | A step with no result says "Running ..." only while the session works. Otherwise it says "no result", also in a past session | FR-152 |
| 6 | While the session works, the last line of the conversation is "Claude is working". It is not there when the session waits for the owner, is idle, has ended or has left the list | FR-152 |
| 7 | An `Agent` or `Task` call is a card: "Sub-agent: <type>", its state in words (running, finished, state unknown) from the sub-agents list, and *Open log* when the log is known | mock-up, FR-130 |
| 8 | What the owner opened stays open on the 2 s refresh, when a step joins the group, when a result comes, and after *Load earlier* | FR-128 |
| 9 | A `TodoWrite` call stays a checklist that needs no click | FR-133 |
| 10 | Every entry can still be reached: each tool name, input, result, "other records" and cut note is at most two clicks away | FR-123 |
| 11 | Works the same in a live session, a past session and a sub-agent's log | FR-130 |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | Read `/a/b/cart.js`, Read `/a/c.js`, Read `/a/b/cart.js` again, Bash `git status`, all finished | one line "Read 2 files, ran 1 command"; opened: four lines | page test |
| 2 | a lone Bash `TOKEN=abc123 curl -H "x: secret" https://example.com`, finished, then one more finished step | neither `abc123` nor `secret` is anywhere in the page before the step is opened; the closed line has the server's `label` only | page test over the whole panel, attributes included |
| 3 | finished, failed, finished, finished | a line, a "failed" line, a group of two | page test |
| 4 | a step with no result in a session that works, waits for an answer, is idle, is a past one | "Running"; then "no result" three times | page test |
| 5 | a group that is open, then a refresh that adds a step to it, then *Load earlier* that puts older steps before it | still open, with the new steps in it | page test with fake timers |
| 6 | a result before its call, a result with no call (`orphan`), an entry with no name, a broken or cut input | no crash; "result of an earlier call" or the tool's name; counted as "used 1 tool" in a group | page test |
| 7 | a file name with HTML in it, of 5,000 characters, with a right-to-left code | text only, cut by the line, no wider page | page test |
| 8 | "other records" between two finished steps | they do not split the group, and show when it is open | page test |
| 9 | an Agent call whose sub-agent is listed as running, then finished; one not in the list | the card's words change; no *Open log*, "state unknown" | page test |
| 10 | the route's golden answers with every line opened | every tool name is found | `TranscriptContract.test.jsx` |

### Verification Command

```bash
(cd web && npm test && npm run build) && python3 scripts/check_static.py
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T152.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T152.md`.

---

## UI / Design Acceptance Criteria

The design is `docs/design/live-chat/`. Tokens of `web/src/tokens.css` only, no new colour, dark only. Where the mock-up and this guide differ, this guide wins. Checked with `ux-evaluate` on screenshots of the real app, read one by one.

### 1. Visual Regression

| Screen / Component | Verification method | Expected result |
|---|---|---|
| Steps of an open session: a group, an opened failed step, a running step, a sub-agent, "Claude is working" | screenshot beside `docs/design/live-chat/desktop-1280-whole-chat.png` and `phone-375-whole-chat.png` | as in the picture, below the header |
| A past session and a sub-agent's log | screenshot | the same lines, nothing says running in the past session |

### 2. Design-System Compliance

| Criterion | Verification method | Expected result |
|---|---|---|
| Colours, sizes, spaces | `web/src/shell.test.js` and a read of the CSS diff | tokens only; no colour, font family or font size literal outside `tokens.css` |
| Fonts | screenshot and `shell.test.js` | text is Inter; commands, code, ids and tool input or output are Plex Mono |
| Motion | page test or CSS read | no animation with `prefers-reduced-motion` |

### 3. Layout / Responsiveness

| Viewport | Verification method | Expected result |
|---|---|---|
| Phone (375 px) and touch screens | screenshot, measured height | each line, card button and group is at least 44 px high; no sideways scroll |
| Desktop (1280 px) | screenshot | one step is one line |

### 4. UX Acceptance Criteria

| User story | User goal | Flow / state | Pass condition (observable) |
|---|---|---|---|
| US-043 | see what Claude did | ten finished steps | one line that says it in words |
| US-043 | see a command and its result | open a group, then a step | the whole command and the result; long ones scroll inside themselves |
| US-043 | see what runs now | a running step | the line moves (or stands still with reduced motion) and says "Running" |
| US-043 | find what went wrong | one failed step among many | "failed" is seen without a click, and not only by its colour |
| US-044 | look into a sub-agent | its card | *Open log* leads there, and the way back works |
| US-043 | use the keyboard | Tab, Enter, Space on a group and on a step | both open and close, the focus stays on them, `aria-expanded` is right |

## Approach

**Pattern reference**: `Tool`, `readTodos` and `joinTool` in `web/src/Transcript.jsx`; `stateOf` in `web/src/SubAgents.jsx`.

**Vital slice**: the words, the groups and the running state.
**Cut list**:
- Coloured differences of an edit, and a picture of what was read
- The search word of a search step on its closed line
- Groups across a text of Claude or the owner

Keep the list of entries as it is. Make the groups from it when drawing, with a pure function and tests of its own (`web/src/steps.js`): it takes the entries and gives lines, groups and the rest. Key a group by the first entry that was in it when it was made, and keep the opened state by the entries' own keys (`k`), so that older steps in front do not close it.

| Tool | One step | In a group |
|---|---|---|
| `Read`, `NotebookRead` | Read `cart.js` | Read N files (different paths; calls when a path cannot be read) |
| `Edit`, `MultiEdit`, `Write`, `NotebookEdit` | Edited `cart.js` | edited N files |
| `Bash` | Ran `npm` (the server's `label`) | ran N commands |
| `Grep`, `Glob` | Searched | searched N times |
| `Skill` | Used the skill `name` | used N tools |
| an MCP call | Used `server · tool` | used N tools |
| any other | Used `Name` | used N tools |

Facts checked on 2026-12-03 (`main` at `6f87e82`):
- A tool entry is `{id, name, label, input, result, is_error, cut, offset, orphan?}`. `result` is null until it comes. `label` is the first word of a Bash command, the skill, the sub-agent's type, or `{server, tool}` (DDR-0004). For Bash `input` is the raw command; for others it is pretty JSON text, which may be cut and then is no JSON.
- "The session works" is: an app session whose `state` is `working`; a terminal session whose process says `busy` and that has no waiting prompt. With no process known, it does not work. In a sub-agent's log: that sub-agent is running in the list. Give it to `Conversation` as a property; a past session gives false.
- `skipped` entries are common between steps, so a group must go over them.

**Untrusted text.** Every text of a conversation can come from a web page, a file or another program. It is data: it never becomes HTML, a style, an address the page opens, or code. No `dangerouslySetInnerHTML`, `innerHTML` or `DOMParser` in this ticket. It stays in React state only: no `localStorage`, URL, console or request (DDR-0007).

## Edge Case Checklist

- [ ] The first page starts in the middle of a run of steps
- [ ] A step that was running and then fails while the group before it is open
- [ ] Parallel steps: two running at once, results in the other order
- [ ] A session that stops working with a step that never gets a result
- [ ] 2,000 entries, all steps: still one quick draw, and the 2 s refresh without news draws nothing
- [ ] The opened line is at the bottom: opening it does not throw the owner to another place
- [ ] A sub-agent in a sub-agent; a sub-agent log that cannot be read
- [ ] Pin-test pre-flight: the `Pre-existing pin tests` row below is filled before work starts
- [ ] Stale references: grep `README.md`, `rust/README.md`, `PRD.md` and comments for the old wording of what this ticket changes

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/steps.js`, `web/src/steps.test.js` | new: words and groups |
| `web/src/Transcript.jsx` | lines, groups, running state, working line |
| `web/src/SubAgents.jsx` | passes the working state and the sub-agents' states; no change of the list itself |
| `web/src/SessionPanel.jsx` | says whether the session works; the tool lines of `Turn` |
| `web/src/appsession.css` | lines, groups, cards |
| tests beside them | new cases |
| Pre-existing pin tests | `TranscriptContract.test.jsx` looks for each tool name in the closed log: it must first open every line, and then find the same names; nothing else of it gets weaker. `LivePanel.test.jsx` and `SubAgents.test.jsx` find a step by `/Bash/`, `/TodoWrite/` or "Bash · ls" and by "No result yet.": repoint to the new words. `LiveAppPanel.test.jsx` tool lines of `Turn`: repoint. `shell.test.js` fonts of `.turn-tool`: a command stays Plex Mono, the words are Inter. Sending, queueing, answering and stopping tests keep their asserts. |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `web/src/Composer.jsx`, `web/src/ReplyBox.jsx`, `web/src/PromptCard.jsx`, `web/src/LiveView.jsx` | Not part of the steps |
| `web/src/Markdown.jsx` | T151's; a step's text is never formatted |
| `web/src/BrainView.jsx`, `web/src/brain.css`, `web/src/BrainView.test.jsx`, `web/src/api.js`, `rust/crates/core/src/brain.rs`, `rust/crates/app/src/brain_routes.rs`, `rust/parity/leak_rust.py` | T147 to T150 work in them at the same time |
| Everything else in `rust/` and `src/` | No server change: the conversation route already gives all that is needed |
| `web/src/TermPanel.jsx`, `web/src/TermWindow.jsx`, `web/src/termChannel.js` | The terminal panel and its own window stay as they are |
| `web/package.json`, `web/package-lock.json` | No new dependency |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Kit-managed; standing owner rule |

## Test Plan

Tests of `steps.js` first, red before the code, then the page tests, then the code. The test of criterion 3 searches the whole HTML of the panel, not only the visible text.

Then the real app from this branch, with a temp `HOME` and `EASY_PERSONAL_HOME`, a made-up transcript folder (`EASY_PERSONAL_CLAUDE_PROJECTS`) and `PATH=/usr/bin:/bin`, at both widths. Plain `chrome --screenshot` hangs on the live stream: drive the page over the browser's debug port, as earlier web tickets did.

**Safety, also for the auto verify run**: type, send, queue, answer, interrupt or stop nothing in a real session of the owner, and open no real conversation. Use made-up transcripts, and the fake servers of `web/src/test/` for sending and answering. Never run the installed `easy-brain`. Leave the owner's running app and its port alone. Push nothing.

## Completion Checklist

- [ ] Implementation done, test first
- [ ] `code-review` and `security-review` run (Medium risk)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T152.md` (Hard-Stop Gate 5)
- [ ] The three UI Evidence rows are filled (Hard-Stop Gate 6)
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
