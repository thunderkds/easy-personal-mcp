# TASK_GUIDE — T156: Live chat 5 — Automatic messages fold
**Date**: 2026-12-04
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P1
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/backend.md`, `agents/frontend.md`

> Track: extended (C2, a UI component). First of two: T156 says who wrote a message, T157 changes the message box and the name.
> Risk Medium: the parser is shared by live sessions, past sessions and sub-agent logs, and it sends message text that it skipped before.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `docs/design/live-chat/README.md`, `docs/ddr/0007-live-transcript-show-never-store.md`, PRD FR-121, FR-123, FR-125, FR-151, FR-152 and NFR-002, and the head comment of `rust/crates/core/src/transcript.rs`. Read `memory/codebase-map.md` (C2). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-04: the brain chat "look messy and hard to control, I want it become like an chatbot like claude". Then "yes to both" to: "Make the brain chat look like Claude? This is a new ticket. It folds the automatic messages into one small line, gives the chat a message box like Claude's, and names it 'Brain chat'."

What was described to the owner for this part: only what the owner typed shows as "You"; automatic messages (loop ticks, command tags, helper and watch reports, hook lines) fold into one small grey line such as "12 automatic updates", which can be opened; hook lines are no longer called "Reply from the app".

**Restated intent**:
> In a conversation, a bubble on the right is something the owner wrote. What a program wrote is one small grey line that opens. A message whose writer is not certain stays in full view, and is not called the owner's.

**Out of scope**:
- The message box, the answer bridge line and the title (T157)
- Folding Claude's own answers and steps of an automatic turn (the owner has not decided it)
- What easy-brain or Claude Code writes; the live tail's counts and states (`live.rs`)

**Requirement Refs**: FR-155 (new), FR-123, FR-151, FR-152, FR-121, FR-125, NFR-002, US-043, US-046.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words and what was described (2026-12-04)
- [x] Terms align with the glossary (*brain chat*, *Terminal session*)
- [x] Every criterion traces to the requirement
- [x] FR-155 is in `PRD.md`

---

## Dependencies & Reachability

**Depends on**: T153 — the chat frame

**Entry point**: `GET /api/live/sessions/{id}/transcript`, drawn by `<Transcript>` in `web/src/Transcript.jsx`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | The server decides who wrote a record, from the record's own markers, by the table in *Approach*. The page never looks for tags in a text | "only what the owner typed" |
| 2 | A record with a program's marker is an entry of the new kind `auto` `{text, cut}`. One or more in a row (other records between them go along) are one closed grey line: "1 automatic update", "12 automatic updates". The number counts the `auto` entries only | owner's yes |
| 3 | A click, Enter or Space opens the line to each message, with its text as sent by the route, pre-wrapped, never as Markdown or HTML. It stays open through the 2 s refresh, when messages join it, and after *Load earlier* | "can be opened" |
| 4 | A message whose marker is missing, or is a value this table does not know, is never folded | "stays visible" |
| 5 | A message that the owner typed while Claude worked (a `queued_command` attachment with `origin.kind` `human`) is shown as the owner's bubble, once. Today it is shown nowhere | "nothing may be lost" |
| 6 | A typed slash command shows as it was typed, `/loop 10m …`, when the whole text is exactly Claude Code's command tags; any other text stays as written | "command tags" |
| 7 | A *Stop hook feedback* record is *Reply from the app* (bubble) only when this app knows that it sent that text to that session. It is `auto` only when the app has listened without a gap since before the record's time and did not send it. Else it is the new kind `note`: in full view, on the left, under Claude Code's own words "Stop hook feedback" | hook lines; "stays visible" |
| 8 | What the app keeps for criterion 7 is a hash and a length per sent text, in memory only, for at most 64 sessions and 200 texts each. No text is kept after it was delivered; a pushed-out or failed send can only lead to `note`, never to `auto` | NFR-002, DDR-0007 |
| 9 | The cuts (16,000 characters), the caps (500 entries, 2 MB), the paging, `skipped`, and the visible escapes hold for the new kinds | FR-123 |
| 10 | The same rules are used for past sessions and sub-agent logs. A sub-agent's first message keeps its label "Prompt" | FR-126, FR-130 |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | one record for each row of the table in *Approach*, with made-up text | the kind in that row | core unit tests and the golden files |
| 2 | a record with `<task-notification>` in its text and `origin.kind` `human`; one with no `origin`; one with `origin.kind` `something-new` | `user`; `user`; `note`. None is folded | core unit test |
| 3 | 12 `auto` entries with `skipped` entries between them, then Claude's text, then one `auto` | "12 automatic updates", the text, "1 automatic update" | page test |
| 4 | an open line; a refresh adds two; *Load earlier* puts three in front | still open, the number grows, the focus stays | page test |
| 5 | a reply and a queued text sent by the app, then read back; the same file after a new start of the app | `reply`, `reply`; then `note`, `note` | route test with a fake `hook ask` client |
| 6 | a hook's feedback with a time after the app began to listen; one from before; the app's send failed half way; 201 texts sent, the first read back | `auto`; `note`; `note` or `reply`, never `auto`; `note` | route test |
| 7 | a text of 20,000 characters and a hidden character in an `auto` message; HTML and Markdown in it | cut with the note, a visible escape, shown as written | core and page test |
| 8 | the golden answers | the contract test opens the lines too: every entry's exact text is in the page; no "cannot be shown" line | `TranscriptContract.test.jsx` |
| 9 | canaries in an `auto` message, a typed queued message, a `note` and a sent reply | on the guarded transcript answer only; in no log, store, `/api/live`, MCP or CLI answer | `leak_rust.py` |
| 10 | a made-up brain chat with ticks, reports, hook lines and three typed messages | exactly three "You" bubbles; no `<task-notification>` in sight until a line is opened | real app, 1280 and 375 px |

### Verification Command

```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py) && (cd web && npm test && npm run build) && python3 scripts/check_static.py
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T156.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T156.md`.

---

## UI / Design Acceptance Criteria

The design is `docs/design/live-chat/`. The new line looks like the closed steps line of T152 (`.turn-fold`), in the muted colour. Tokens of `web/src/tokens.css` only, no new colour, dark only. Checked with `ux-evaluate` screenshots, read one by one.

### 1. Visual Regression

| Screen / Component | Verification method | Expected result |
|---|---|---|
| A made-up brain chat | screenshots on `main` and on the branch | the raw tags are gone; typed messages and Claude's texts are the same |
| An app session, a past session, a sub-agent log without automatic messages | the same | no difference |

### 2. Design-System Compliance

| Criterion | Verification method | Expected result |
|---|---|---|
| Colours, sizes, spaces | read the diff | tokens only |
| Text | computed style | the opened text is body size; the closed line is not smaller than the steps line |

### 3. Layout / Responsiveness

| Viewport | Verification method | Expected result |
|---|---|---|
| Phone (375 px) | screenshot | the line is 44 px high to touch; a long path in an opened message wraps; no sideways scroll |
| Desktop (1280 px) | screenshot | one line, no box, inside the 46rem column |

### 4. UX Acceptance Criteria

| User story | User goal | Flow / state | Pass condition (observable) |
|---|---|---|---|
| US-046 | find what I wrote | open the brain chat, scroll up | each right-hand bubble is mine |
| US-046 | see what a helper reported | open a line | the whole report, in order |
| US-043 | keyboard and screen reader | Tab to the line | a button with its state open or closed, and its number in words |

## Approach

**Pattern reference**: `Group`, `useOpened` and `groupSteps` (T152) for a line that opens and keeps its key; `ops` in `transcript.rs` for the kinds; `take_queued` and the reply write in `answer_bridge.rs` for what was delivered.

**Vital slice**: one classifier in the core, one fact from the bridge, one line on the page.
**Cut list**:
- Own words for each sort of update ("Helper finished"), and a tidy view of a report's fields: the opened text is as written
- A filter "only my messages"; a jump from one typed message to the next
- Folding Claude's answers of automatic turns
- Opening the records that stay `skipped`: they were never messages of the conversation

Who wrote it. The first row that fits wins; records of a sub-agent's log go by the same rows:

| Record | Kind |
|---|---|
| `isMeta` and the text starts with `Stop hook feedback:` | `reply`, `auto` or `note`, by criterion 7 |
| `user`, `isCompactSummary` true | `auto` |
| `user`, `origin.kind` is `task-notification` (helper and watch reports) | `auto` |
| `user`, text content, `isMeta`, and `origin.kind` is `peer` (a message from a helper) or `promptSource` is `system` (a loop tick) | `auto` (today `skipped`: it could not be opened) |
| `user`, any other `isMeta` record (system reminders, skill texts, caveats) | `skipped`, as today |
| `attachment` of type `queued_command`: `origin.kind` `human` / `task-notification` or `peer` / else | `user` / `auto` / `note` |
| `user`, the whole text is `<command-message>`, `<command-name>`, `<command-args>` in the orders Claude Code writes | `user`, with the text `<name> <args>` |
| `user`, no `origin`, the whole text is one `<local-command-stdout>` or `<bash-stdout>` element | `note` |
| `user`, `origin.kind` is `human`, or there is no `origin` (an older Claude Code) | `user`, as today |
| `user`, any other `origin.kind` | `note` |

A `note` is drawn on the left, in full, with a small label: "Stop hook feedback" for a hook record, else "Not typed in this chat, or not known".

The core stays pure: `transcript::read` gets a small argument that answers `sent`, `not sent` or `unknown` for a session's feedback text and its time. The route builds it from the bridge. Past sessions and sub-agent logs give `unknown`.

Facts checked on 2026-12-04 (`main` at `d08818d0`). The record counts are from the 13 real brain chat files: only types, markers and tags were read and counted, no message text. The tests need made-up text in these shapes; **copy no real text into the repo**.
- 778 reports have `origin.kind` `task-notification`, `isMeta` not set, and the whole text is one `<task-notification>` element. The page draws each one as "You" today. About 157 messages were typed by the owner.
- 760 loop ticks are `isMeta`, with no `origin`, `promptSource` `system` and `wakeupSource` `schedule_wakeup`. 737 messages of helpers are `isMeta` with `origin.kind` `peer`. Today both are only a number in "N other records".
- 9 summaries have `isCompactSummary`. They are very long and are drawn as "You" today.
- Queued while Claude worked: `queued_command` with `humanTurn` true and `origin.kind` `human` (6), `task-notification` (101), `peer` (16). In the files looked at for it, the text of such a record is in no `user` record.
- **The runs are short.** Claude answers or runs a step between almost all automatic messages: 1,090 runs hold one message, 585 hold two, 7 hold more. So the line mostly says "1" or "2 automatic updates". Claude wrote 1,760 texts after automatic messages and 256 after typed ones; this ticket leaves them all in view. The owner has not decided whether they fold too; it is not part of this ticket.
- Checked in the program itself, Claude Code 2.1.336 (2026-12-04, with the owner's yes): a `queued_command` keeps `prompt`, `origin` and `source_uuid` on the attachment, not on the record around it. A summary can carry one over again with `carriedByCompaction`; what its `source_uuid` is then was not checked.
- No real *Stop hook feedback* record is in these files. The shape is from the T110 spike: `Stop hook feedback:\n<text>`, the same for the app's reply and for any other hook. **No field tells them apart**, so only the app's own knowledge can.
- `origin` and `promptSource` are not documented by Claude Code and may change. That is why a missing or unknown marker never folds.

### Overlap

| Ticket | Shared files | What to do |
|---|---|---|
| T150 (Start and Stop buttons) | `rust/parity/leak_rust.py`, `README.md`, `rust/README.md`; no shared code file of the page or of the brain routes | may run at the same time; the second to merge solves the small conflicts |
| T157 | `appsession.css`, `PRD.md` | T157 starts after this merge |

## Edge Case Checklist

- [ ] The first page starts in the middle of a run; *Load earlier* joins the two parts under one open or closed state
- [ ] Steps around an `auto` entry: a steps line ends there, no step is lost and none is counted twice
- [ ] 500 entries of one page are almost all `auto`: the chat looks short, *Load earlier* is there and works
- [ ] A queued typed message that later also comes as a `user` record: shown once (`source_uuid`)
- [ ] The same text was sent by the app twice; the app's text equals a hook's text
- [ ] Two copies of the app run: only the one that has the socket knows what was sent; the other says `unknown`
- [ ] The socket closed and opened again: "without a gap" begins anew
- [ ] A record without a time, or with a time in the future: `unknown`
- [ ] An `auto` message that is empty after cleaning: no line "0 automatic updates"
- [ ] An older page with the new server: it says "N entries cannot be shown", as for any unknown kind
- [ ] Pin-test pre-flight: the row below is filled before work starts
- [ ] Stale references: "the owner's typed text" and "what the app sent" in `transcript.rs`, `rust/README.md` (it also says `type` for `kind`), `README.md`, `PRD.md` FR-123

## Files to Change (Predicted)

| File | Change |
|---|---|
| `rust/crates/core/src/transcript.rs` | the classifier, the kinds `auto` and `note`, the argument for hook feedback, unit tests |
| `rust/crates/core/tests/transcript_golden.rs`, `transcript_golden/session.jsonl`, `session.golden.json` | made-up records of each row |
| `rust/crates/app/src/answer_bridge.rs` | the hashes of what was delivered, and since when it listens |
| `rust/crates/app/src/transcript_route.rs` | hands that to the parser; route tests |
| `rust/parity/leak_rust.py` | canaries of the new kinds |
| `web/src/steps.js`, `Transcript.jsx`, `appsession.css` | the run, the line, the `note` |
| `web/src/steps.test.js`, `Steps.test.jsx`, `TranscriptContract.test.jsx` | new cases |
| `README.md`, `rust/README.md` | the kinds and the line |
| `PRD.md`, `docs/ddr/0007-live-transcript-show-never-store.md` | FR-155 and the amendment are in; only a short note in FR-123 and FR-151 that FR-155 amends them |
| Pre-existing pin tests | `transcript.rs` "Stop hook feedback" and "other meta": narrowed to the new rows. The golden `reply` entry becomes `note` in the core (it has no bridge), so the contract test's text kinds get `auto` and `note`; it must not get weaker. `live_waiting.rs`: stays as it is |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `web/src/Composer.jsx`, `ReplyBox.jsx`, `SessionPanel.jsx`, `LiveView.jsx`, `App.jsx` | T157 |
| `web/src/BrainView.jsx`, `brain.css`, `api.js`, `rust/crates/core/src/brain.rs`, `rust/crates/app/src/brain_routes.rs` | T150 |
| `rust/crates/core/src/live.rs`, the store, the MCP tool list | the live list, the counts and the store do not change |
| `web/package.json`, `rust/Cargo.lock` | no new dependency |
| `~/.easy-brain/`, `.claude/settings*.json`, `.claude/hooks/`, `skills/` | owned by easy-brain; kit-managed, standing owner rule |

## Test Plan

Core tests for each row first, then the route tests, then the page tests, each red before its code. Then the real app from this branch with a temp `HOME` and `EASY_PERSONAL_HOME`, made-up transcripts and `PATH=/usr/bin:/bin`, at 1280 and 375 px, driven over the browser's debug port.

**Safety, also for the auto verify run**: open no real conversation, and send, queue or answer nothing in a real session. Never run the installed `easy-brain`. Leave the owner's running app and its port alone. Push nothing.

## Completion Checklist

- [ ] Implementation done, test first
- [ ] `code-review` and `security-review` run (Medium risk)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T156.md` (Hard-Stop Gate 5)
- [ ] The three UI Evidence rows are filled (Hard-Stop Gate 6)
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
