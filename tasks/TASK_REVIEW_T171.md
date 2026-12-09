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

## Supervisor's fix round after the review of `e1dd51eb` (FAIL, P1 criterion 6)

`d80dc685`, test first: the new tests (first-screen order, first-screen CSS, the phone's card share) ran `Tests  4 failed | 18 passed (22)`
before the code. The P1 is accepted as written: the cut "box in view at load" narrowed criterion 6 and is withdrawn from the cut list.
- The first screen (`.brain-first`) is the title row, the header and the chat, exactly the window under the top bar; the chat takes what the
  header leaves and only its log scrolls. Needs me comes right after it (T165's "first" now means first after the first screen); the loop
  line moved to the Windows card. *Write to the brain* is gone: the box is in view, so the box is the primary action (B-a).
- The header is one wrapping row (`main .brain-status`: `app.css` loads after `brain.css`, so a plain `.brain-status` lost to `.card`). On a
  phone it has no frame, the title row stays one line and *Windows and last report* is hidden (those parts start right after the first screen).
- `.chat-log` has the log's floor (6rem), so the question cards shrink first; on a phone the cards take a third of the chat at most (P2).
- README's Brain sentence (P2); the P3s: `NeedsMe`'s doc in its place, dead `.brain-requests`/`.brain-request-text` and the `.kpi-*` mention
  gone, `Length` replaced by the shared `Count`, the `Message` label doc, `Transcript.jsx` and `README.md` in the guide's Files to change.
- Old tests changed again, places only: the loop line is read from region "Windows"; Needs me is the element right after `.brain-first`.
- `npm test`: `Test Files 61 passed (61)`, `Tests 2295 passed (2295)`; `npm run build` ok. No Rust change since the first review.

Real run (same rig, built page of `d80dc685`), the box at load, no scroll (`scrollY` 0, sideways 0 at every size):

| Window | header | log | cards | box (top-bottom) | in view |
|---|---|---|---|---|---|
| 1280x900 | 144-266 | 336-432 | 444-716 | 728-851 | yes |
| 1280x720 | 144-266 | 336-432 | 444-536 | 548-671 | yes |
| 1920x1080 | 144-214 | 284-519 | 531-896 | 908-1031 | yes |
| 375x812 | 217-365 | 390-496 | 504-642 | 650-808 | yes |
| 375x667 | 217-365 | 390-486 | 494-497 | 505-663 | yes |

Images (read): `/tmp/claude-1000/s/468204840835/scratchpad/rig/shots9/load-<w>x<h>.png`. Still seen: with a question open at 375x812 the
log is about 106 px (the reviewer saw 102 with cards of 317; now the cards are 138 and scroll). A taller log on a phone needs the header
facts behind a Details, as Live does: on the cut list.

## Evidence

Reviewer: fresh context, commit `e1dd51eb74f5d7aaf88a165659ae6198e484ae0d` (branch T171, tree clean at start). Scratch: `/tmp/claude-1000/s/468204840835/scratchpad/qa/`
(`red.py`, `setup.py`, `start.sh`, `drive.mjs`, `send.mjs`, `ans.mjs`, `state.mjs`, `ux.mjs`, `long.mjs`, `shots/`). `skills/code-review/SKILL.md` and
`ux-evaluate/SKILL.md` were followed by hand: the reviewer has no `Skill` tool, and `skills/security-review` does not exist in the repo.

| Check | Command | Real result |
|---|---|---|
| Lane | `python3 scripts/lane_check.py tasks/TASK_GUIDE_T171.md main...e1dd51eb` | `lane: C3, 7 files, 725 lines, FITS; unpredicted: tasks/TASK_GUIDE_T171.md, web/src/BrainChat.test.jsx, web/src/BrainView.test.jsx, web/src/Transcript.jsx, web/src/brain.css` |
| No Rust change | `git diff --stat main...e1dd51eb` | 8 files, all under `web/` and `tasks/`; none in `rust/` |
| Web tests | `cd web && npm test` | `Test Files  61 passed (61)`, `Tests  2294 passed (2294)` |
| Web build | `cd web && npm run build` | `built in 585ms`, chunk-size warning only; `git status` clean after (the output folder is ignored) |
| fmt | `cargo fmt --check` (in `rust/`) | exit 0 |
| clippy | `cargo clippy --workspace --all-targets -- -D warnings` | `Finished dev profile`, no warning |
| Rust tests | `cargo test --workspace --no-fail-fast` | 100 `test result: ok`; 1 `FAILED`: `edge_store_python_values` (`workspaces_parity.rs:795`), the known `~/.easy-brain` worktree failure |
| Same test, main checkout | `cargo test --manifest-path <main checkout>/rust/Cargo.toml --test workspaces_parity edge_store_python_values` | `test edge_store_python_values ... ok`, `1 passed` |
| Leak check | `env -u CLAUDE_CONFIG_DIR PATH=<main>/.venv/bin:$PATH python3 parity/leak_rust.py` (in `rust/`) | `leak check: 0 hits over 42 canaries, 1569 surfaces, 3307705 bytes` |
| Test-first record | `git show --stat 819808f0` | only `web/src/BrainChat.test.jsx` (202 lines): the tests came in their own commit before the code (`933884e3`). Not re-run red: the old code is not checked out here |

### Red checks (one change reverted at a time, then `git checkout -- <file>`; `npx vitest run src/BrainChat.test.jsx src/BrainView.test.jsx`)

Baseline of the two files: green (193 tests). After each run the file was restored; `git status` is clean.

| # | Change made | Tests that went red |
|---|---|---|
| R1 | `BoxField` ignores `label` (always "Message to Claude") | 15 failed (criteria 1, 5, 6 and the box tests) |
| R2 | header count is the plain number (never `N+` / `not known`) | 6 failed, incl. "the count never says 0 when the questions cannot be read" |
| R3 | card heading back to "Needs you" | 11 failed, incl. UX-21 |
| R4 | `ahead()` says nothing for a paused brain | 1 failed ("the brain is paused") |
| R5 | `.brain-restarts tbody th` nowrap removed | 1 failed (UX-22) |
| R6 | the answer drawn as the owner's bubble, not by `Markdown.jsx` | 1 failed (criterion 1) |
| R7 | no scroll to the log's end | 1 failed (criterion 1, opens at its end) |
| R8 | a hidden request text drawn as a bubble | 1 failed (T148 hidden-text test) |
| R9 | **safety**: `owner_only` question gets buttons (`!byHand` dropped) | 2 failed, one in the new file and the old T149 test "one for the owner to do by hand has no button" |
| R10 | question cards removed from the chat | 50 failed |
| R11 | *Write to the brain* not `primary` | 1 failed (B-a; the assertion added in `3e1343c6` does bite) |
| R12 | install step text removed | 1 failed (UX-07) (a first try, which removed other words, was not red: a bad mutation, redone) |
| R13 | "Read at" back to "Last read" | 2 failed (UX-25 and the T170 read-time test) |
| R14 | composer sticky | 1 failed (criterion 6 CSS) |
| R15 | the header's Needs me button removed | 9 failed |

### Changed old tests (no safety assertion removed or weakened)

Read in `git diff main...e1dd51eb -- web/src/BrainView.test.jsx`: every change is in the Supervisor's list above: region names (`Brain: ON/OFF`, `Chat with the brain`), the
Loop and Waiting tiles moved to the header (assertions kept, with the count now `N+`/`not known`), "Needs you" to "Questions", "Last read" to "Read at", rows oldest first
(indexes reversed, same regexes), busy text in the status line (the button still asserted disabled), the keyboard-stop test for a long text (the log is the one stop). All
T144/T148/T149/T150/T165 safety tests are untouched: switch and confirm, one click one item, TOO_SOON, `owner_only` without a button (R9 shows it bites), refusals, hidden
names and secrets, no merge button other than the easy-brain option (new test asserts the one `merge` button is the option's own words).

## Demonstration

Real run of the built page of `e1dd51eb` (the Rust `serve --no-ingest`, `--static-dir src/easy_personal/dashboard/static`) at 1280x900 and 375x812, headless Chrome through
`playwright-core`. Started only as `env -i PATH=<rig>/fakebin:/usr/bin:/bin HOME=<rig>/fake-home EASY_PERSONAL_HOME=<rig>/home EASY_PERSONAL_AGENT_ROOT=<rig>/agents`; the fake
`easy-brain` (a Python script) handles only `request add -` and `answer`, and logs its argv to `fake-home/fake-calls.log`. The installed `easy-brain` was never run, no real
HOME was used. Each server was stopped by its own pid afterwards. Four rigs: full, empty, paused, long reply.

| Check | 1280x900 | 375x812 |
|---|---|---|
| sideways scroll (`scrollWidth - clientWidth`), all rigs | 0 | 0 |
| **message box in view at page load** (composer top / viewport height) | **1273 / 900: below the fold** | **1382 / 812: below the fold** |
| after *Write to the brain*: composer bottom / viewport, focus | 851 / 900, in the box | 783 / 812, in the box |
| text size of a bubble; controls under 44 px | 16px; Send 36x32 (the round Send, as in Live) | 16px; none |
| log height with one question open | 229 px (cards 365 px) | **102 px** (cards 317 px) |
| a typed 2-line request with `$(id)` and backticks, Enter | bubble at the end, box emptied, "Sent as R6"; fake argv `["request","add","-"]` only | same, "Sent as R7" |
| question: option click | confirm step "Send this answer to Q1? / Send: ... / Cancel"; Cancel gives the 3 options back and the fake log has no `answer` call | same |
| question: option, wait 1.5 s, "Send: Drop T400" | one call `["answer","Q1","--hash","221d663b33be9e86","--option","2"]`; card says "Sent, the brain acts on it. Your answer: Drop T400" (a first try clicked both within milliseconds and sent nothing: the too-soon guard works) | not driven |
| a reply that holds `sk-abc123` | "Answer hidden: it looks like it holds a secret"; the page text does not hold the string | same |
| 3,000-character bubble and a long-token reply | hidden whole by the secret check (long tokens look like keys) | same |
| a 6,970-character reply (heading, long table, code, list, 600 words) | no element overflows, no sideways scroll | same; box in view after the button |
| empty chat | one line and one example, Send disabled, "The brain chat is not running: a request waits until it starts." | same |
| brain paused | "The brain is paused: a request waits until you press Resume." | same |
| restarts table (UX-22) | Window "demo-app/T002" on one line; the How column ("session resumed") wraps | stacked rows |

Images read with `Read`: `shots/load-1280.png`, `chat-1280.png`, `load-375.png`, `chat-375.png`, `sent-375.png`, `long-375.png`, `restarts-1280.png`.

### ux-evaluate (reviewer's own pass)

| # | User goal | State | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | talk to the brain | type, Enter | both | pass | sent-375.png | my bubble on the right, "Sent as R7", brain reply drawn as text |
| 2 | answer a question | card, confirm, sent | both | pass | chat-1280.png, confirm text | options with "recommended", confirm and Cancel, then "Sent, the brain acts on it" |
| 3 | see brain state | header | both | pass | load-1280.png, load-375.png | Brain: ON + Pause, Chat: not running + Start chat, loop line, Needs me: 1+, in one card |
| 4 | nothing yet | empty chat | both | pass | state run, text | one line and one example |
| B-a | one primary action in view | default | both | pass | load-1280.png, load-375.png | *Write to the brain* is the one green button, in view at load. But it is not the message box (see P1) |
| B-b | hierarchy | default | both | pass | load-1280.png | title, header, Needs me, chat |
| B-c | spacing | default | both | pass | load-375.png | one column, even gaps |
| B-d | 44 px targets at 375 | default | 375 | pass | measured | no button or field under 44 px |
| B-e | readable | default | 375 | pass | chat-375.png | 16 px, clear contrast |
| B-f | states | empty, paused, hidden | both | pass | state run | each says what happens; not-set-up and failed-read on page tests only |
| B-g | feedback | send | both | pass | sent-375.png | "Sent as R7" under the box |
| B-h | phone layout | default | 375 | **fail** | chat-375.png, long-375.png | with one question open the log is 102 px high: replies are read through a slit (P2-2) |
| B-i | one visual language | default | both | pass | load-1280.png | one accent, one button style |

ux-evaluate: 12 pass, 1 fail, 0 not checked, 0 not checkable. Overall: fail (B-h).

## Findings

Scope: `web/src/BrainView.jsx`, `brain.css`, `ReplyBox.jsx` (`BoxField`), `Transcript.jsx` (`Message`), `BrainChat.test.jsx`, `BrainView.test.jsx`; callers of
`BoxField`/`Message` (Live panel, `TranscriptContract`) run green in the 61 test files. Personas: correctness, testing, maintainability, standards, security, ux-evaluate,
over-engineering. No performance, migration or api persona (no query, schema or route change).

### P0 — Must fix
None.

### P1 — Should fix
| File | Finding | Confidence | Action |
|---|---|---|---|
| `web/src/brain.css` (`.brain-chat`), guide criterion 6 | Criterion 6 says "message box always visible" at 375 and 1280. At page load the box is below the fold at both widths (composer top 1273 of 900, and 1382 of 812; measured in the real run). It is in view only after the owner scrolls or presses *Write to the brain*. The Supervisor's review reads the criterion as "in view whenever the chat is" and puts the full Live layout on the cut list: a cut that reaches an Acceptance Criterion. The page tests (criterion 6) assert only the CSS height rules and the button, never the box's position. | 100 | Either (a) make the box visible at load (the chat as the page's main area with the header facts shorter or behind a Details, as in Live), or (b) the owner changes criterion 6's words to the "whenever the chat is" reading in the guide, and the Supervisor records that decision. Until one is done, criterion 6 is not met as written |

### P2 — Recommended
| File | Finding | Confidence | Action |
|---|---|---|---|
| `web/src/brain.css` (`.brain-chat .session-prompts`, phone rule) | At 375 with one open question the log is 102 px high and the card area 317 px (real run). The owner sees about 5 lines of a reply; the Supervisor lists it on the cut list. It is the same screen state that criterion 1 (a chat) and B-h care about, and a second open question makes it worse (the cards scroll in their own box) | 100 | Lower the cards' `max-height` on the phone (e.g. a third of the chat) or fold a card to its title with a button; add a test on the CSS rule |
| `README.md` line 167 | Stale text, found by the stale-reference sweep: it still says the page shows "on or off, the last loop turn, how many questions wait for you", names the cards *Needs you*, and says *Send* gives the brain a request. Now: one header, *Questions*, a chat, a round Send in "Request to the brain". Not in the guide's Files to Change | 100 | Update that sentence (README is the only hit in `README.md`, `PRD.md`, `docs/`) |
| `tasks/TASK_REVIEW_T171.md` (Supervisor's UX check) | It reports "Overall: not done (4 not checked)". Two of the four (confirm and sent, empty chat) I drove here and both pass; B-f's not-set-up and failed-read states stay page-test only | 100 | Nothing more is needed once the P1 is decided; keep my table as the second look |

### P3 — Optional
| File | Finding | Confidence | Action |
|---|---|---|---|
| `web/src/BrainView.jsx` ~826-829 | The JSDoc of `NeedsMe` ("answers stay in *Needs you*") now sits above `notKnown`, two doc blocks in a row, and `NeedsMe` has none; "Needs you" is the old name | 100 | Move it to `NeedsMe` and say *Questions* |
| `web/src/brain.css` | Dead rules: `.brain-requests`, `.brain-request-text` have no user left (grep of `*.jsx`: 0); the file's first comment still lists `.kpi-*` | 100 | Delete them |
| `web/src/BrainView.jsx` 287-311 | `Length` and the imported `Count` (ReplyBox) now do the same job twice in one file (same 7,000 start, same limit and text) | 75 | Use `Count` in the answer box too |
| `web/src/Transcript.jsx` 327 | The doc says `label` is "The brain" in the Brain chat; the code passes "Answer:" (read by screen readers only) | 100 | Fix the sentence (or the word) |
| `tasks/TASK_GUIDE_T171.md` | `Transcript.jsx` was edited but is not in Files to Change; lane check says unpredicted. Default is unchanged for Live (61 files green) | 100 | List it |
| `web/src/BrainView.jsx` `Write`/`Status` | *Windows and last report* focuses the Last report heading; the Windows card is the next one. Fine as it is, but the name says both | 50 | None needed |
| `web/src/BrainView.jsx` 1340 | UX-25 asked for the T177 helper; none exists yet, so the same template string as `ChangesView.jsx:253` is repeated. T177 must fold both | 100 | Note in T177 |

### Needs validation
None.

### Security review
Bounded to the same diff. No finding.
- No change in `rust/`: no new route, command or argument. A request still goes to `easy-brain request add -` on standard input: the real run's fake log shows only `["request","add","-"]` for a text with `$(id)` and backticks; an answer is `["answer","Q1","--hash",<hash>,"--option","2"]`.
- One click, one item: the confirm step, the TOO_SOON guard and Cancel (no call) were driven on the rig; `owner_only` has no button (R9); a hidden question gives no button.
- The secret check stays server-side: a reply holding `sk-abc123` and a long-token reply were hidden whole, in the page text too.
- The brain's answer now passes through `Markdown.jsx`. It builds only fixed React elements; `Markdown.jsx` has no `href`, `src`, `dangerouslySetInnerHTML` or `innerHTML`; the owner's own text stays characters as typed (test and R6). No remote asset, no storage: `BrainView.jsx` has no `localStorage`, `sessionStorage` or `console`.
- `jump`/`write` use fixed ids and class names, never page data; the token in the address stays (tested).
- No new dependency. DDR-0012 rules (files only, no terminal typing, no gate lifted) hold: no merge button other than easy-brain's own option words.

## Verdict

**FAIL** on commit `e1dd51eb74f5d7aaf88a165659ae6198e484ae0d`: one P1, acceptance criterion 6 (the message box is below the fold at page load at 375 and 1280; it needs a scroll or the *Write to the brain* button), to be fixed or re-worded by the owner. Everything else holds: Verification Command green apart from the known hidden-folder `edge_store_python_values` (ok on the main checkout), 15 red checks bite, the T144-T150/T165 safety rules hold in tests and on the rig, and no code or test was changed by this review. Two P2 (phone log height with a question open, stale README) and six P3 are open; none blocks alone.
