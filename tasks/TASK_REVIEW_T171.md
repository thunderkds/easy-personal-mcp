# TASK_REVIEW — T171: Brain page as a chat — type to the brain and read its replies in the Live chat look

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158), `env -i`, `PATH=<fake bin>:/usr/bin:/bin`, a fake
> `easy-brain` in that fake bin. Never run the installed `easy-brain`. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T171.md`. "Supervisor's test-first steps", "Supervisor's real run" and "Supervisor's UX check" are by the
> Supervisor (who wrote the code); the rest is filled by the reviewer (fresh context).

---

## Supervisor's test-first steps

- Owner decision D1 = **A, requests as chat** (2026-12-09), recorded in the guide in `fd0d5c9e`. No change in `rust/`, no new route, no store.
- `819808f0` (tests only): new `web/src/BrainChat.test.jsx`, one test per criterion 1–6 and per UX row (UX-07, 21, 22, 25), the box's
  lines before a send. Run before any code: `Tests  17 failed | 1 passed (18)` (the one pass: criterion 5, a guard the old page met too).
- `933884e3` (code): `BrainView.jsx`, `brain.css`; `ReplyBox.jsx` (`BoxField` takes an optional `label`, default "Message to Claude") and
  `Transcript.jsx` (`Message` takes an optional `label`): Live's own calls pass neither, so Live is unchanged.
- `e7f9d707` (fixes from the rig, each test first and red: the scroll test `expected +0 to be 900`; the CSS and button tests `2 failed`):
  the log opens at its end and follows it unless the owner scrolled up; **no sticky box** (on the rig it covered the newest text and
  pushed the question card under the fold whenever the chat's bottom was below the window); a *Write to the brain* button in the header
  brings the whole chat into view and focuses the box; the phone height (the top bar has two lines) and padding.
- `3e1343c6`: *Write to the brain* is `primary` (ux-evaluate B-a). **Not red first**: the code line was written before its assertion.
- Verification Command on `e7f9d707` (web part also on `3e1343c6`): `npm test` `Test Files 61 passed (61)`, `Tests 2294 passed (2294)`;
  `npm run build` ok; `cargo fmt --check`, `clippy -D warnings` clean; `cargo test --workspace`: 1 failed, `edge_store_python_values`,
  the known hidden-folder-worktree failure (same test `ok` with `--manifest-path` of the main checkout; no Rust file changed);
  `leak_rust.py` (run with `CLAUDE_CONFIG_DIR` unset, its own guard refuses a real config folder, and the main checkout's `.venv` for
  `mcp`): `leak check: 0 hits over 42 canaries, 1569 surfaces`.

Tests of the old file changed on purpose (names and places this ticket changes; no safety assertion removed or weakened):
- The On/Off tile → the header card (region "Brain") says `Brain: ON` / `Brain: OFF` (5 + 6 assertions, the T144 `it.each` values).
- The Loop tile → `.brain-loop` line in the header ("last turn" now lower case); "Waiting for you" tile → the header's `Needs me: N`
  button; "the tiles say it too" renamed "the header says it too".
- "Last read <localTime>" → "Read at <toLocaleTimeString>" (UX-25, Changes' words; T177 owns the shared helper, not merged yet).
- Region "Requests" → "Chat with the brain"; rows are oldest first (indexes reversed); the busy text is in the box's status line, the
  round Send shows an arrow only; "a long text can be scrolled with the keyboard" → the log is the one keyboard stop (no inner box).
- "Needs you N" → "Questions N" (UX-21: one name, Needs me, for the waiting list); the Needs me list is the second section, under the
  header card.

Choices the reviewer should check:
- **Header count** `Needs me: N` reuses `waitingItems`; with anything not known (the lines Needs me already says) it is `N+`, or
  `not known` when nothing is listed, never `0`. This was found when the tile went: a plain count said 0 for an unreadable `questions/`.
- **Criterion 6, "message box always visible"**: read as "in view whenever the chat is": the chat is the window's height under the top
  bar and only its log scrolls, so the box is never under the fold of the chat itself; at page load the header and Needs me stand above
  it, and *Write to the brain* (the primary button, in view at load) brings it in. A sticky box was built and dropped (above). The full
  Live layout (chat = the whole page, the rest behind a Details) is on the cut list.
- The question cards (`NeedsYou`) are unchanged inside; they stand in `.session-prompts` (max 50 % of the chat, scrolls).
- The brain's answer is drawn by `Markdown.jsx` (criterion 1); the owner's text stays the characters as typed.

## Supervisor's real run (2026-12-09, built page of `3e1343c6`)

Rust `serve --no-ingest` (`rust/target/debug/easy-personal-rs`) with `--static-dir src/easy_personal/dashboard/static`, started through
`env -i PATH=<rig>/fakebin:/usr/bin:/bin HOME=<rig>/fake-home EASY_PERSONAL_HOME=<rig>/home EASY_PERSONAL_AGENT_ROOT=<rig>/agents`
(no `easy-brain` in `/usr/bin` or `/bin`). `fake-home/.easy-brain`: `config.json` (2 repos, on), `loop.json`, `checkpoint.json` (a
waiting line, 2 windows), `restarts.jsonl`, `requests/R1-R3.json` (done with a long Markdown answer, taken, sent), `questions/Q1.json`
(easy-brain's own example, its hash). Fake `easy-brain`: only `request add -`, writes `requests/R<n>.json` as easy-brain does.
Driver: headless Google Chrome via `playwright-core` 1.49.1. Scripts: `/tmp/claude-1000/s/468204840835/scratchpad/rig/` (`setup.py`,
`start.sh`, `drive.mjs`, `send.mjs`, `tall.mjs`). Server stopped after.

| Check | 1280x900 | 375x812 |
|---|---|---|
| sideways scroll (`scrollWidth - clientWidth`) | 0 | 0 |
| after *Write to the brain*: chat top / box bottom / window | 56 / 851 / 900 | 136 / 783 / 812 |
| focus after *Write to the brain* | the box | the box |
| text size of a bubble | 16px | 16px |
| controls under 44 px | Send 36x32 (desktop, as Live) | none |
| a typed request, Enter | bubble at the log's end, "Sent as R4", box empty | same, "Sent as R5" |
| the log at open | at its end (R3) | at its end |

## Supervisor's UX check (`ux-evaluate`, every image opened with Read)

Images: `/tmp/claude-1000/s/468204840835/scratchpad/rig/shots6/` (`brain-<w>-top.png`, `-chat.png`, `-full.png`) and `shots5/sent-<w>.png`.

| # | User goal | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | talk to the brain | type, Enter | 375 / 1280 | pass | shots5/sent-375.png, sent-1280.png | the bubble on the right at the log's end, "Sent as R5/R4" under the box; R1's reply drawn as text with heading, list, code |
| 2 | answer a question | a card in the chat | 375 / 1280 | not checked: confirm and sent not driven on the rig | shots6/brain-1280-chat.png | options, recommended mark, Other answer shown; the confirm step and "Sent" rest on the unchanged T149 page tests |
| 3 | see brain state | header | 375 / 1280 | pass | shots6/brain-375-top.png, brain-1280-top.png | Brain: ON + Pause, Chat: not running + Start chat, the loop line, Needs me: 1+ in one card |
| 4 | nothing yet | empty chat | 375 / 1280 | not checked: no empty home on the rig | — | page test "an empty chat says what to type, with one example" |
| B-a | baseline | default | 375 / 1280 | pass | brain-375-top.png, brain-1280-top.png | *Write to the brain*, the one primary button, in view at load at both widths |
| B-b | baseline | default | both | pass | brain-1280-top.png | title, header card, Needs me, chat, then report and tables |
| B-c | baseline | default | both | pass | brain-375-full.png | cards on one column and spacing |
| B-d | baseline | default | 375 | pass | measured | no button or field under 44 px at 375 |
| B-e | baseline | default | 375 | pass | brain-375-chat.png | 16 px bubble text, readable contrast |
| B-f | baseline | empty, error, not set up | both | not checked | — | page tests only (empty chat, failed read, UX-07) |
| B-g | baseline | send | both | pass | sent-375.png | "Sent as R5" and the bubble |
| B-h | baseline | default | 375 | pass | brain-375-full.png | 0 px sideways, the tables stacked |
| B-i | baseline | default | both | pass | brain-1280-top.png | one accent, one button style |

ux-evaluate: 9 pass, 0 fail, 4 not checked, 0 not checkable. Overall: not done (4 not checked, reported to the reviewer).

### Cut list (seen, not done here)

- The full Live layout: the chat as the whole page with the header facts behind a Details, so the box is in view at load.
- At 375 with a question open the log has about 100 px; the card area scrolls.
- Thinking, streaming, images, light mode (guide).

## Evidence

> Filled by the reviewer.

## Demonstration

> Filled by the reviewer.

## Findings

> Filled by the reviewer.
