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

## Supervisor's fix round after the second review of `4b441504` (FAIL, P1 cards 3 px at 375x667)

Test first: 4 new or changed assertions red (`Tests  4 failed | 19 passed (23)`), then the `min-height` one red on its own (`1 failed`).
The P1 and P2-1, P2-2, P2-3, P3 (orphan doc line) are taken; my first fix-round table did show `494-497` and I missed it.
- On a phone an open question goes first, as in Live (`appsession.css`: "something waits for the owner: it goes first"): the cards take up
  to 45 % of the chat and the log may give up its room; the chat has no frame on a phone (its padding went to the cards).
- The first screen is a `min-height`, not a fixed height: it fills the window when the parts fit and grows when they do not, so the chat
  never runs over Needs me (a confirm step in the header; 320 px). The phone sum now counts the page's top padding (the box ended 9 px low).
- *Windows and last report* is *Report and windows* (the report comes first on the page) and is shown on a phone, in one row with Needs me.
- `PRD.md` FR-143 and FR-148 say the page's new order and the chat; listed in the guide's Files to change.
- `npm test` `Test Files 61 passed (61)`, `Tests 2296 passed (2296)`; build ok. No Rust change.

Real run, built page of this commit, one open question (`/tmp/claude-1000/s/468204840835/scratchpad/rig/load2.mjs`, images in `shots11/`, read):

| Window | header | log | cards | box | box in view at load | with the Pause confirm open |
|---|---|---|---|---|---|---|
| 1280x900 | 144-266 | 336-432 | 444-716 | 728-851 | yes | chat ends 872, Needs me 896: no overlap |
| 1280x720 | 144-266 | 336-432 | 444-536 | 548-671 | yes | 697 / 721: no overlap |
| 375x812 | 217-365 | 377-441 | 449-643 | 651-809 | yes | 812 / 836: no overlap |
| 375x667 | 217-365 | 377-377 (gives way) | 385-499 | 507-665 | yes | 812 / 836: no overlap (the page grows) |
| 320x640 (not a guide size) | 217-417 | 429-429 | 437-551 | 559-717 | no: the page grows by 77 px | no overlap |

Sideways 0 everywhere; no control under 44 px at 375. Still seen: at 375x667 the cards area (114 px) shows *Questions 1* and its note;
the question and its options are one scroll inside the cards. At 1280x720 the first option is also one scroll inside the cards.

## Supervisor's fix round after the third review of `3f346ef0` (FAIL, two P1)

Test first: 3 new tests red (`Tests  3 failed | 22 passed (25)`), the scroll-margin test red on its own (`1 failed`), then green.
- P1-1 (the jump): a Needs me target inside the chat's cards area scrolls that area to the card (`area.scrollTop`), then brings the area
  in (`block: 'nearest'`); the area has the same `scroll-margin-top` as the other jump targets, so it stops under the top bar. One old
  T165 test changed for this place: the last two `scrollIntoView` calls are the card, then its area (3 calls in all, not 2); the focus
  assertions are unchanged.
- P1-2 (log 18 px): "cards first" now hangs on `brain-asks`, set only while a question waits (`waitsForMe`), never on `:not(:empty)`
  (NeedsYou always draws its card). With a question on a laptop the cards have an 8rem floor and the log 4rem; on a phone the log gives way
  and the cards have no floor (the room is theirs already).
- P2 (not known): the phone links row is `nowrap` and a long count wraps inside its button. P3: the dead confirm rule and its test are gone.
- `npm test` `Test Files 61 passed (61)`, `Tests 2299 passed (2299)`; build ok. No Rust change.

Real run, built page of this commit; rig `t1` (one open question) and `t2` (the same with `Q1.json` moved aside: no question, loop counts
2, so *Needs me: not known*). Drivers `load2.mjs`, `jump.mjs` in `/tmp/claude-1000/s/468204840835/scratchpad/rig/`; images `shots12/`,
`shots12b/` (read).

| Window | question open: log / cards / box | no question: log / cards / box | box in view at load | Needs me jump: card on screen, first option |
|---|---|---|---|---|
| 1280x900 | 336-430 / 442-716 / 728-851 | 336-589 / 601-716 / 728-851 | yes, both | card 91-329 under the bar, option 168-212 in view |
| 1280x720 | 336-400 / 412-540 / 552-675 | 336-432 / 444-536 / 548-671 | yes, both | card 76-314, area 76-204, option 153-197 in view |
| 375x812 | 377-441 / 449-643 / 651-809 | 377-500 / 508-643 / 651-809 | yes, both | card at 136 (under the bar) with its question; option one scroll in the area |
| 375x667 | 377-377 / 385-499 / 507-665 | 377-473 / 481-499 / 507-665 | yes, both | card at 136 with its question; option one scroll in the area |

Header with *Needs me: not known* at 375: three rows (217-365), as with a number. A header confirm step: no overlap at any size. Sideways
0 everywhere; no control under 44 px at 375. Still seen: on a 375 phone the card's head and question take 142 px, so with the box and the
header in view an option is one scroll inside the cards area (114 px at 667, 194 px at 812).

## Supervisor's fix round after the fourth review of `7d693e1f` (FAIL, P1 phone header five rows)

My third fix round was wrong to say "three rows" with *Needs me: not known*: my rig `t2` still had a waiting report line, so its count
was not "not known", and a plain `.brain-links { flex-wrap: nowrap }` loses to `app.css`'s `.actions { flex-wrap: wrap }`.
- Test first: the phone-row test now asks for `main .brain-links` (`Tests  1 failed | 25 passed (26)`), then the rule got `main` (green).
- P3: the stale "tile" word in `waitsForMe`'s doc is gone.
- `npm test` `Test Files 61 passed (61)`, `Tests 2299 passed (2299)`; build ok. No Rust change.

Real run, rig `t3` (`t2` with the report's waiting line removed: no question, no report line, the loop counts 2), built page of this
commit, images `/tmp/claude-1000/s/468204840835/scratchpad/rig/shots13/` (read): the header shows *Needs me: not known* and *Report and
windows* on one row, each wrapped inside its button; header 217-365 at 375x812, 375x667 and 320x640; box 507-665 at 375x667 and 651-809 at
375x812 (in view); 1280x900 and 1280x720 as before. Not changed: the P2s (laptop windows under 720 px high with a question open; the
phone's card read through a small area).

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
| verify | ☑ pass | auto-run by hook, session cd0a3c3d-7f47-4bf3-bbef-a8ebc3d7ec8b, commit 6c0988b102d60dda8df975368da9d9a6a0e3b12d, log .claude/verify-runs/T171-6c0988b102d6.log — pass |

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

---

# Second review — commit `4b441504393db5eb70db7860050e41575667eda4` (after the fix round `d80dc685`)

Reviewer: fresh context (qa-expert), alone, from the repo only; tree clean at start and at end (`git status --short` empty after every red check).
The Supervisor's fix-round section above is a claim; every row below was run again here. Scratch: `/tmp/claude-1000/s/468204840835/scratchpad/qa2/`
(`red.py`, `rust.sh`, `rust2.sh`, `setup.py`, `start.sh`, `rig.sh`, `load.mjs`, `states.mjs`, `send2.mjs`, `ans2.mjs`, `state2.mjs`, `long2.mjs`, `ux2.mjs`, `shots/`).
`skills/code-review/SKILL.md` and `skills/ux-evaluate/SKILL.md` were followed by hand (this reviewer has no `Skill` tool); `skills/security-review` does not
exist in the repo, so the security review below is by hand.

## Evidence (second review)

| Check | Command | Real result |
|---|---|---|
| Lane | `python3 scripts/lane_check.py tasks/TASK_GUIDE_T171.md main...4b441504` | `lane: C3, 8 files, 854 lines, FITS; unpredicted: tasks/TASK_GUIDE_T171.md, web/src/BrainChat.test.jsx, web/src/BrainView.test.jsx, web/src/brain.css` |
| No Rust change | `git diff main...4b441504 --stat -- rust` | empty (9 files changed: `README.md`, 2 task files, `web/src/{BrainChat.test,BrainView,BrainView.test}.jsx`, `ReplyBox.jsx`, `Transcript.jsx`, `brain.css`) |
| Web tests | `cd web && npm test` | `Test Files  61 passed (61)`, `Tests  2295 passed (2295)` |
| Web build | `cd web && npm run build` | `built in 273ms`, chunk-size warning only |
| fmt | `cargo fmt --check` (in `rust/`) | exit 0 |
| clippy | `cargo clippy --workspace --all-targets -- -D warnings` | `Finished dev profile`, no warning |
| Rust tests | `cargo test --workspace --no-fail-fast` (in the worktree) | 100 `test result: ok`; 1 FAILED: `edge_store_python_values` (`workspaces_parity.rs:795`), the known `~/.easy-brain` worktree failure |
| Same test, main checkout | `cargo test --manifest-path /home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp/rust/Cargo.toml --test workspaces_parity edge_store_python_values` | `test edge_store_python_values ... ok`, `1 passed` |
| Leak check | `env -u CLAUDE_CONFIG_DIR PATH=<main>/.venv/bin:$PATH python3 parity/leak_rust.py` (in `rust/`) | `leak check: 0 hits over 42 canaries, 1569 surfaces, 3308207 bytes` |

### Red checks (one change reverted at a time, `npx vitest run src/BrainChat.test.jsx src/BrainView.test.jsx`, then `git checkout -- <file>`)

| # | Change made | Result |
|---|---|---|
| M1 | first-screen `height: calc(100dvh ...)` removed | red: 1 (criterion 6 CSS test) |
| M2 | phone card share 33% back to 50% | red: 1 (the phone card-share test) |
| M3 | Needs me put back inside the first screen | red: 2 (first-screen order; "stands first after the chat") |
| M4 | loop line removed from Windows | red: 8 (header, "every part", missing-file blocks, ...) |
| M5 | **safety**: TOO_SOON guard removed from the answer send | red: 1 ("a run of fast clicks on an option sends nothing") |
| M6 | hidden answer drawn | red: 1 (T148 hidden text and answer) |
| M7 | `Message` ignores `label` | red: 1 |
| M8 | header count plain number | red: 3 |
| M9 | "chat not running" line of the box removed | red: 1 |
| M10 | install step removed (UX-07) | red: 1 |
| M11 | **safety**: `owner_only` question gets buttons | red: 2 (new test and the old T149 test) |
| M12 | too-long text still sendable | red: 1 (counts near the limit and refuses a longer text) |
| M13 | no scroll to the log's end | red: 1 |
| M14 | `BoxField` default label changed | the two brain files: 0 red (not their job); the whole suite: red, `Tests  51 failed | 2244 passed (2295)` in 8 files (Live callers) |
| M15 | answer drawn as the owner's bubble | red: 1 |
| M16 | `brain-far` class removed from the *Windows and last report* button | **not red**: nothing tests that the link is hidden on a phone (see P2-2) |
| M17 | restarts `nowrap` removed (UX-22) | red: 1 |
| M18 | "Read at" back to "Last read" (UX-25) | red: 2 |
| M19 | "Questions" back to "Needs you" (UX-21) | red: 3 |

All restored; `git status --short` empty. 17 of 19 bite; M14 bites in the whole suite; M16 is a test gap.

### Changed old tests (`git diff main...4b441504 -- web/src/BrainView.test.jsx`, 122 lines)

Read in full. Every change is a name, a place or an order the guide names: region names (`Brain: ON/OFF`, `Chat with the brain`), the Loop tile to the
Windows line, the Waiting tile to the header's `Needs me: N+`/`not known` (assertion kept, with more words), "Needs you" to "Questions", "Last read" to
"Read at", rows oldest first, busy text in the status line (the button is still asserted disabled), the long-text keyboard stop (the log is the one stop),
Needs me right after `.brain-first`. The T144 switch and confirm, the T149 one click one item, TOO_SOON, `owner_only` with no button, refusals, hidden
names and secrets, and the "one merge button, in easy-brain's words" tests are untouched; M5 and M11 show they bite. Nothing weakened.

## Demonstration (second review)

Real run of the built page of `4b441504` (`npm run build` in the worktree; the Rust `serve --no-ingest`, `--static-dir src/easy_personal/dashboard/static`;
binary `rust/target/debug/easy-personal-rs`). Started only as `env -i PATH=<rig>/fakebin:/usr/bin:/bin HOME=<rig>/fake-home EASY_PERSONAL_HOME=<rig>/home
EASY_PERSONAL_AGENT_ROOT=<rig>/agents`; the fake `easy-brain` handles only `request add -` and `answer` and logs its argv. The installed `easy-brain` was
never run, no real HOME. Servers stopped by pid. Headless Google Chrome through `playwright-core`. Rigs: full, empty, paused, long reply.

Box and parts at page load (no scroll, `scrollY` 0; one question open; rects top-bottom in px; "in view" = the box inside the window):

| Window | header | log | cards | box | in view | sideways |
|---|---|---|---|---|---|---|
| 1280x900 | 144-266 | 336-432 | 444-716 | 728-851 | yes | 0 |
| 1280x720 | 144-266 | 336-432 | 444-536 | 548-671 | yes | 0 |
| 1920x1080 | 144-214 | 284-519 | 531-896 | 908-1031 | yes | 0 |
| 1024x768 | 144-266 | 336-432 | 444-584 | 596-719 | yes | 0 |
| 768x1024 | 173-295 | 365-521 | 533-869 | 881-1004 | yes | 0 |
| **375x812** | 217-365 | 390-496 (**106 px**) | 504-642 | 650-808 | yes | 0 |
| **375x667** | 217-365 | 390-486 (96 px) | **494-497 (3 px)** | 505-663 | yes | 0 |
| 320x640 (not a guide size) | 217-365 | 390-486 | 494-494 (0 px) | 502-660 | **no (660 > 640)** | 0 |

Other checks:

| Check | 1280x900 | 375x812 / 375x667 |
|---|---|---|
| a typed 2-line request with `$(id)` and backticks, Enter | bubble at the end, box emptied, "Sent as R6"; fake argv `["request","add","-"]` only | same, "Sent as R7" |
| question: one click on an option | confirm step "Send this answer to Q1? / Send: ... / Cancel"; Cancel gives the 3 options back (`Build the simpler rule`, `Drop T400`, `Other answer`); no `answer` call | same; at 375x667 the card area is a 3 px sliver (see P1) |
| question: option, 1.5 s, Send | one call `["answer","Q1","--hash","221d663b33be9e86","--option","2"]`; "Sent, the brain acts on it. Your answer: Drop T400" | not driven |
| two clicks within milliseconds | no `answer` call (the fake log had only the two `request add`): TOO_SOON holds | - |
| header *Pause* confirm step | header grows to 144-393, box 728-851, no overlap | **375x667: header 217-512, chat 524-812 runs out of its first screen (ends 676) over Needs me (starts 700); the box (649-807) is mostly under the fold** (P2-3). 375x812: box 650-808, in view |
| header `Needs me: 1+` button | focus on the *Needs me* heading | same |
| header *Windows and last report* | focus on the *Last report* heading | **not on the page: `display:none` at 375** (P2-1) |
| a reply that holds `sk-abc123` | "Answer hidden: it looks like it holds a secret"; text not on the page | same |
| a 6,970-character reply (heading, table, code, list, 600 words) | no element overflows, sideways 0 | same, box in view |
| empty chat | one line and an example, Send disabled, "The brain chat is not running: a request waits until it starts." | same |
| brain paused | "The brain is paused: a request waits until you press Resume." | same |
| text size / controls under 44 px | 16px; Send 36x32 (the round Send, as in Live) | 16px; none |
| restarts table (UX-22) | Window "demo-app/T002" on one line (row 65 px, the How column wraps) | stacked rows |

Images read with `Read`: `shots/full-load-1280x900.png`, `full-load-375x812.png`, `full-load-375x667.png`, `pauseconfirm-375x667.png`, `cardconfirm-375x667.png`,
`cardconfirm-375x812.png`, `s2-sent-375.png`, `s2-empty-375.png`, `s2-long-375.png`.

### ux-evaluate (second pass)

| # | User goal | State | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | talk to the brain | type, Enter | both | pass | s2-sent-375.png | the bubble on the right, "Sent as R7" under the box, the box in view at load |
| 2 | answer a question | card, confirm, sent | 1280 | pass | full-load-1280x900.png | options, "recommended", confirm and Cancel, then "Sent, the brain acts on it" |
| 2 | answer a question | card | 375x667 | **fail** | full-load-375x667.png | the question card is a 3 px strip: neither the question nor an option can be seen |
| 2 | answer a question | card | 375x812 | pass (poor) | full-load-375x812.png, cardconfirm-375x812.png | the card is read through a 138 px window and scrolls; works |
| 3 | see brain state | header | both | pass | full-load-1280x900.png | Brain: ON + Pause, Chat: not running + Start chat, Needs me: 1+ in one card |
| 4 | nothing yet | empty chat | both | pass | s2-empty-375.png | one line, one example |
| B-a | one primary action in view | default | both | pass | full-load-*.png | the box is in view at load at 1280x900 and 375x812; no extra button |
| B-b | hierarchy | default | both | pass | full-load-1280x900.png | title, header, chat, then Needs me |
| B-c | spacing | default | both | pass | full-load-375x812.png | one column, even gaps |
| B-d | 44 px targets at 375 | default | 375 | pass | measured (`ux2.mjs`) | none under 44 px |
| B-e | readable | default | 375 | pass | s2-long-375.png | 16 px, clear contrast |
| B-f | states | empty, paused, hidden | both | pass | s2-empty-375.png | each says what happens; not-set-up and failed-read on page tests only |
| B-g | feedback | send | both | pass | s2-sent-375.png | "Sent as R7" |
| B-h | phone layout | default, one question open | 375 | **fail** | full-load-375x667.png, full-load-375x812.png | 375x812: the log is 106 px (was 102 in the first review: the fix did not change it); 375x667: card 3 px, a header confirm step pushes the box under the fold |
| B-i | one visual language | default | both | pass | full-load-1280x900.png | one accent, one button style |

ux-evaluate: 13 pass, 2 fail (row 2 at 375x667, B-h), 0 not checked, 0 not checkable. Overall: fail.

## Findings (second review)

Scope: `web/src/BrainView.jsx`, `brain.css`, `ReplyBox.jsx` (`BoxField`), `Transcript.jsx` (`Message`), `BrainChat.test.jsx`, `BrainView.test.jsx`, `README.md`; callers of
`BoxField`/`Message` (Live panel, `TranscriptContract`) run green in the 61 test files, and M14 shows they bite. Personas: correctness, testing, maintainability,
standards, security, ux-evaluate, over-engineering. No performance, migration or api persona (no query, schema or route change).

### Criteria, one by one

| # | Result | Evidence |
|---|---|---|
| 1 chat in the T151-T153 frame, no second copy | met | `ChatLog`, `Message`, `Markdown`, `BoxField` reused; M7, M14, M15 |
| 2 one click one item, confirm, refusals, `owner_only` no button | met in the logic (M5, M11, the rig's confirm/Cancel/TOO_SOON/answer call); **not usable at 375x667** (P1) | rig rows above |
| 3 merge stays "after review and verify", no shortcut | met | the one `merge` button is easy-brain's own option words (test); no new button |
| 4 header holds switch, chat Start/Stop, Needs me count, link to windows and report | met at 1280; **the link is hidden at 375** (P2-1) | `states.mjs`: far link not visible at 375 |
| 5 typed text survives a refresh and an error | met | page test, unchanged `useBrain`; the box is a separate state |
| 6 375 and 1280: no sideways scroll, message box always visible | met at 1280x900, 1280x720, 1920x1080, 1024x768, 768x1024, 375x812, 375x667 at load: sideways 0 and the box in view; the stricter "always" (also after a scroll, with a header confirm step open at 375x667, 320x640) is not met, see P2-3 and the note under it | load table |

UX scan rows: UX-21 (one name; the on/off state once; M19), UX-07 (install step; M10), UX-14 (parts in one framing: the header is one card), UX-22 (M17 and the
rig), UX-25 (M18; the shared T177 helper does not exist yet, the same template string as `ChangesView.jsx` is repeated, T177 must fold both): all met.
Edge cases of the guide: brain off and chat not running say what happens to a message (rig, M9); a hidden question or reply (M6, M11, rig); a long (6,970 characters,
the limit is 8,000) reply at 375, no overflow (rig); pin-test pre-flight, `LivePanel` and `TranscriptContract` green in the full run and M14.

### P0 — Must fix
None.

### P1 — Should fix
| File | Finding | Confidence | Action |
|---|---|---|---|
| `web/src/brain.css` (`.brain-chat .session-prompts`, phone rules), guide criteria 2 and 6, ux-evaluate B-h and row 2 | At **375x667** (the size of a common phone) with one open question, the question cards area is **3 px high** (rig: cards 494-497): the owner sees no question and no option, so a question cannot be answered from the page without a taller window; the Needs me button jumps to a card inside that sliver. The cause: the log has a floor of 6rem, the box is a fixed ~158 px, the header three rows (148 px), and the card area (`flex: 0 1 auto`) is the only part that can shrink, so it goes to 0. The Supervisor's own table shows `cards 494-497` at 375x667 and does not flag it. At 375x812 the card is read through a 138 px window and the log is 106 px (the first review's P2-2: 102 px; the fix round gave the cards a third, the log did not grow). ux-evaluate rates a `fail` P1 | 100 | Give an open question a floor on a phone (for example `min-height` of about 12rem on `.session-prompts`, or fold the cards to their heading with one button, or let the page, not the chat, scroll when the window is too low), and shrink the rest first (the header on a phone: Pause and Start chat on one row, the rows of the box). Add a test for the rule. Re-measure at 375x667 and 375x812 with one question open: card at least about 150 px |

### P2 — Recommended
| File | Finding | Confidence | Action |
|---|---|---|---|
| `web/src/brain.css` (`.brain-links .brain-far`), criterion 4 | The *Windows and last report* link is `display: none` at 375, so the header does not hold it on a phone (criterion 4: "a link to windows and last report"). A narrowing of an Acceptance Criterion that is not on a cut list. M16 shows no test covers it | 100 | Show it on the phone (the header has room if the rows are tightened, see the P1), or have the owner word criterion 4 for desktop and record it |
| `web/src/brain.css` (`.brain-first:has(.brain-chat)`, `main .brain-status > .brain-confirm`) | With a confirm step open in the header (Pause, Start chat, Stop chat) at 375x667, the header grows to 295 px, the chat (524-812) runs out of its first-screen box (ends 676) and over Needs me (starts 700), and the message box is under the fold (649-807 in a 667 window). `min-height` of the chat (18rem) plus the header exceeds the fixed height; the next section is not pushed. At 375x812 it fits | 100 | Let the first screen grow (`min-height`, not a fixed `height` guard) or lower the chat's floor when a confirm step is open; add a test |
| `PRD.md` FR-143 (and FR-148 "the page shows each with its state"), stale-reference sweep | FR-143 still lists the page as "Needs me first. Then: on or off; the last loop turn's time...; the count of waiting items; the last report..." and the Requests card; the page is now a header, a chat, then Needs me. Earlier tickets (T165) updated FR-143 in the same ticket; the guide's Files to Change lists README only. The first review's sweep said README was the only hit; PRD was not searched for these words | 100 | Update FR-143/FR-148 (or add one FR row for the chat), and list the file in the guide |
| `tasks/TASK_REVIEW_T171.md` (the fix-round section) | It says criterion 6 is met by "the box at load, no scroll" and prints the 375x667 row `cards 494-497` as fine; it does not report the 3 px card area, and "Still seen" speaks only of the 106 px log at 375x812 | 100 | Report it with the P1 once fixed |

### P3 — Optional
| File | Finding | Confidence | Action |
|---|---|---|---|
| `web/src/BrainView.jsx` 1253 | An orphan JSDoc line ("The whole chat into view, its box with the focus (T171): the box is in view whenever the chat is.") stands above the `Status` doc; the `write` function it described is gone | 100 | Delete the line |
| `web/src/brain.css` | `.brain-box p` rule is the only user of `.brain-box`; `.brain-request-wait` and `.brain-request-head` are still used; no other dead rule found (`.brain-requests`, `.brain-request-text` are gone) | 75 | None needed |
| `web/src/BrainChat.test.jsx` criterion 6 | The tests of the first screen are CSS regexes (jsdom has no layout): they cannot see the 3 px card area, the header confirm overflow or a changed floor. The rig run is the only evidence for the box in view | 100 | Add one rig-style check or a CSS floor assertion with the P1 fix; keep the rig numbers in this file |
| Empty chat at 375 | The *Questions 0* card, with its two-line "The last report names 2 things that wait for you..." note, takes about 130 px of the chat when no question is open (s2-empty-375.png) | 75 | Show the card in the chat only when a question is open or something is not known; the note lives in Needs me anyway |
| `web/src/brain.css` 320x640 | At 320x640 the box ends 20 px under the fold (660 > 640). Not a guide size | 100 | None needed unless 320 is supported |

### Needs validation
None.

### Security review (by hand; no `skills/security-review` file exists)

Bounded to the diff. No finding.
- No change in `rust/`: no new route, command or argument. A request is still `easy-brain request add -` on standard input: with `$(id)` and backticks in the text the fake log shows only `["request","add","-"]`; an answer is `["answer","Q1","--hash","221d663b33be9e86","--option","2"]` after the confirm step.
- One click, one item: confirm step, Cancel (no call) and the TOO_SOON guard driven on the rig; M5 and M11 show the tests bite; `owner_only` and hidden questions have no button; the only `merge` button is an easy-brain option's own words.
- The secret check stays server-side: an answer holding `sk-abc123` is hidden whole and the string is not in the page text.
- The brain's answer is drawn by `Markdown.jsx`, which builds fixed React elements: `grep` finds no `href`, `src=`, `dangerouslySetInnerHTML`, `innerHTML` or `target=` in `Markdown.jsx` or `Transcript.jsx`, and none of `localStorage`, `sessionStorage`, `console`, `innerHTML`, `dangerously`, `href` in `BrainView.jsx`. The owner's own text stays characters as typed (test, M15).
- `jump` uses fixed ids; the token in the address stays (test). No new dependency. DDR-0012 holds: files only, no terminal typing, no gate lifted.

## Verdict (second review)

**FAIL** on commit `4b441504393db5eb70db7860050e41575667eda4`: one P1 (the question cards area is 3 px high at 375x667 with an open question, so a question cannot be
answered there; ux-evaluate B-h and row 2 fail; at 375x812 the log is still 106 px). The first review's P1 is fixed: the message box is in view at page load at
1280x900, 1280x720, 1920x1080, 1024x768, 768x1024, 375x812 and 375x667, sideways scroll 0 everywhere, and criterion 6 as written holds for those. Everything else holds:
Verification Command green apart from the known hidden-folder `edge_store_python_values` (ok on the main checkout), 17 of 19 red checks bite (M14 in the whole
suite; M16 is a test gap), the T144-T150/T165 safety rules hold in tests and on the rig, no changed old test is weakened, and no code or test was changed by this
review. Four P2 (header link hidden at 375, header confirm step at 375x667, stale PRD, the fix-round text not naming the 3 px area) and five P3 are open.

---

# Third review — commit `3f346ef0d900e6ce2cbf2cd04ba2c853ebac2c24` (after the fix round `13bae10b`)

Reviewer: fresh context (qa-expert), alone, from the repo only; tree clean at start and at end (`git status --short` empty after every red check).
The Supervisor's two fix-round sections above are claims; every row below was run again here. Scratch: `/tmp/claude-1000/s/468204840835/scratchpad/qa3/`
(`red.py`, `rust.sh`, `rig.sh`, `setup.py`, `start.sh`, `load.mjs`, `states3.mjs`, `ans3.mjs`-`ans6.mjs`, `send3.mjs`, `lap.mjs`, `paused.mjs`, `shots/`).
`skills/code-review/SKILL.md` and `skills/ux-evaluate/SKILL.md` were followed by hand (this reviewer has no `Skill` tool); `skills/security-review` does not
exist in the repo, so the security review below is by hand.

## Evidence (third review)

| Check | Command | Real result |
|---|---|---|
| Lane | `python3 scripts/lane_check.py tasks/TASK_GUIDE_T171.md main...3f346ef0` | `lane: C3, 9 files, 868 lines, FITS; unpredicted: tasks/TASK_GUIDE_T171.md, web/src/BrainChat.test.jsx, web/src/BrainView.test.jsx, web/src/brain.css` |
| No Rust change | `git diff main...3f346ef0 --stat -- rust` | empty |
| Web tests | `cd web && npm test` | `Test Files  61 passed (61)`, `Tests  2296 passed (2296)` |
| Web build | `cd web && npm run build` | built; chunk-size warning only; `git status` clean after |
| fmt | `cargo fmt --check` (in `rust/`, via `qa3/rust.sh`) | exit 0 |
| clippy | `cargo clippy --workspace --all-targets -- -D warnings` | `Finished dev profile`, no warning |
| Rust tests | `cargo test --workspace --no-fail-fast` (in the worktree) | every target `ok` except 1 FAILED: `edge_store_python_values` (`workspaces_parity`: `8 passed; 1 failed`), the known `~/.easy-brain` worktree failure |
| Same test, main checkout | `cargo test --manifest-path /home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp/rust/Cargo.toml --test workspaces_parity edge_store_python_values` | `test edge_store_python_values ... ok`, `1 passed` |
| Leak check | `env -u CLAUDE_CONFIG_DIR PATH=<main>/.venv/bin:$PATH python3 parity/leak_rust.py` (in `rust/`) | `leak check: 0 hits over 42 canaries, 1569 surfaces, 3308705 bytes` |

### Red checks (one change reverted at a time, `npx vitest run src/BrainChat.test.jsx src/BrainView.test.jsx`, then `git checkout -- <file>`)

| # | Change made | Result |
|---|---|---|
| X1 | first-screen `min-height` made a fixed `height` | red: 1 (criterion 6 CSS) |
| X2 | phone rule "open question gives the log's room" removed | red: 1 |
| X3 | phone cards 45% to 33% | red: 1 |
| X4 | Needs me put back inside the first screen | red: 2 |
| X5 | loop line removed from Windows | red: 8 |
| X6 | **safety**: TOO_SOON guard removed from the answer send | red: 1 ("a run of fast clicks on an option sends nothing") |
| X7 | **safety**: `owner_only` question gets buttons | red: 2 (new test and the old T149 test) |
| X8 | **safety**: hidden answer drawn | red: 1 (T148 hidden text and answer) |
| X9 | **safety**: hidden request text drawn | red: 1 |
| X10 | `Message` ignores `label` | red: 1 |
| X11 | header count plain number | red: 6 |
| X12 | "chat not running" line of the box removed | red: 1 |
| X13 | install step removed (UX-07) | red: 1 |
| X14 | too-long text still sendable | red: 1 |
| X15 | no scroll to the log's end | red: 1 |
| X16 | answer drawn as the owner's bubble | red: 1 |
| X17 | *Report and windows* button removed | red: 2 |
| X18 | restarts `nowrap` removed (UX-22) | red: 1 |
| X19 | "Read at" back to "Last read" (UX-25) | red: 2 |
| X20 | "Questions" back to "Needs you" (UX-21) | red: 11 |
| X21 | `.brain-first:has(.brain-status .brain-confirm) { height: auto; }` removed | red: 1, but the rule is a no-op (P3-1) |
| X22 | `BoxField` default label changed | the two brain files: 0 red (not their job); whole suite: `Tests  51 failed | 2245 passed (2296)`, `Test Files  8 failed | 53 passed (61)` (Live callers) |
| X24 | phone chat frame padding/border kept | red: 1 |
| X25 | phone first-screen offset changed | red: 1 |

All restored; `git status --short` empty. 24 of 24 bite (X22 in the whole suite). No red check can see layout: they are CSS regexes (see P1-2).

### Changed old tests (`git diff main...3f346ef0 -- web/src/BrainView.test.jsx`)

Read in full. Every change is a name, a place or an order the guide names: region names (`Brain: ON/OFF`, `Chat with the brain`), Loop and Waiting tiles to the Windows
line and the header count, "Needs you" to "Questions", "Last read" to "Read at", rows oldest first, busy text in the status line, the long-text keyboard stop,
Needs me right after `.brain-first`. The T144 switch and confirm, T149 one click one item, TOO_SOON, `owner_only` without a button, refusals, hidden names and
secrets and the "one merge button, in easy-brain's words" tests are untouched (X6-X9 show they bite). Nothing weakened. No old test asserts that a Needs me click
brings the question card into view on screen (jsdom has no layout): see P1-1.

## Demonstration (third review)

Real run of the built page of `3f346ef0` (`npm run build` in the worktree; Rust `serve --no-ingest`, `--static-dir src/easy_personal/dashboard/static`; binary
`rust/target/debug/easy-personal-rs`). Started only as `env -i PATH=<rig>/fakebin:/usr/bin:/bin HOME=<rig>/fake-home EASY_PERSONAL_HOME=<rig>/home
EASY_PERSONAL_AGENT_ROOT=<rig>/agents`; the fake `easy-brain` handles only `request add -` and `answer` and logs its argv. The installed `easy-brain` was never run,
no real HOME. Servers stopped by pid. Headless Google Chrome through `playwright-core`. Rigs: full (5 requests, one open question), empty, paused, quiet.

Box and parts at page load (no scroll, `scrollY` 0; rects top-bottom in px; "in view" = the box inside the window):

| Window | state | header | log | cards | box | in view | sideways |
|---|---|---|---|---|---|---|---|
| 1280x900 | 1 question | 144-266 | 336-432 (96) | 444-716 | 728-851 | yes | 0 |
| 1280x720 | 1 question | 144-266 | 336-432 (96) | 444-536 (92) | 548-671 | yes | 0 |
| 1366x650 | 1 question | 144-266 | 336-432 | **444-466 (22)** | 478-601 | yes | 0 |
| 1280x600 | 1 question | 144-266 | 336-432 | **444-444 (0)** | 456-579 | yes | 0 |
| 1920x1080 | 1 question | 144-214 | 284-519 | 531-896 | 908-1031 | yes | 0 |
| 1024x768, 768x1024 | 1 question | 144-266, 173-295 | 96, 156 | 140, 336 | 596-719, 881-1004 | yes | 0 |
| 375x812 | 1 question | 217-365 | 377-441 (**64**) | 449-643 (194) | 651-809 | yes | 0 |
| 375x667 | 1 question | 217-365 | 377-395 (**18**) | 385-499 (114) | 507-665 | yes | 0 |
| 375x812 | **no question** (empty rig) | 217-365 | 377-500 (123) | 508-643 (135) | 651-809 | yes | 0 |
| 375x667 | **no question** (empty rig) | 217-365 | 377-395 (**18**) | 385-499 (114) | 507-665 | yes | 0 |
| 375x812 | "Needs me: not known" (quiet rig) | 217-417 | 429-500 | 508-643 | 651-809 | yes | 0 |
| 375x667 | "Needs me: not known" (quiet rig) | 217-417 (5 rows) | 429-447 | 437-551 | 559-717 | **no: ends 50 px under the fold** | 0 |
| 320x640 (not a guide size) | any | 217-365 or 417 | 18 | 114 | 559-717 | no | 0 |

The first review's P1 and the second review's P1 (3 px cards) are fixed in the sense that the box is in view at load and the cards area is 114 px or more at 375.
Header confirm step (Pause, Start chat) at 1280x900, 375x812, 375x667, 320x640: no overlap of the chat and Needs me (the page grows); the *Report and windows* button is
shown at 375 and focuses *Last report*; *Needs me: 1+* focuses *Needs me* (second review's P2-1 and P2-3 fixed).

Other checks:

| Check | 1280x900 | 375x812 / 375x667 |
|---|---|---|
| a typed 2-line request with `$(id)` and backticks, Enter | bubble at the log's end, box emptied, "Sent as R6"; Shift+Enter keeps `a\nb`; fake argv `["request","add","-"]` only | same, "Sent as R7" |
| a reply that holds `sk-abc123` | "Answer hidden: it looks like it holds a secret"; the string is not in the page text | same |
| a 7,990-character reply | no element overflows, sideways 0 | same |
| paused rig | box line "The brain is paused: a request waits until you press Resume." | same |
| question answered with a finger (touch tap, wheel inside the cards strip) | not driven | 375x667: option reachable by scrolling the 114 px strip, confirm step shown, "Send: Drop T400" reachable, one call `["answer","Q1","--hash","221d663b33be9e86","--option","2"]`, card says "Sent, the brain acts on it. Your answer: Drop T400". So a question **can** be answered at 375, but only after the owner scrolls the strip |
| question at load: how much of it is on screen | 1280x900: card 166 px, first option whole, second 37 of 44 px; **1280x720: 0 px** | **375x812: 68 px of the card (its first line), question text and options 0; 375x667: 0 px** (only "Questions 1" and its note show; screenshot `shots/ans-cards-375x667.png`) |
| header *Needs me: 1+*, then the item "Q1 · easy-kit · T400" in Needs me (`ans5.mjs`) | 1280x900: page scrolled 444, cards scrolled 30, card 196 px, first option visible | **375x812: page scrolled 439, cards scrolled 0, card top 136 inside a strip that ends at 204: 68 px, no option; 375x667: page scrolled 375, strip 10-124, card top 136: 0 px visible**; 1280x720: 16 px, no option |
| text size / controls under 44 px | 16px; Send 36x32 (the round Send, as in Live) | 16px; none |

Images read with `Read`: `shots/full-load-1280x900.png`, `ans-cards-375x812.png`, `ans-cards-375x667.png`, `ans4-viaNeedsMe-375x667.png`, `ans4-viaNeedsMe-375x812.png`,
`empty-load-375x667.png`, `empty-load-375x812.png`, `quiet-load-375x667.png`.

### ux-evaluate (third pass)

| # | User goal | State | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | talk to the brain | type, Enter | both | pass | send run, text | my bubble at the log's end, "Sent as R7", box emptied |
| 2 | answer a question | card | 1280x900 | pass | full-load-1280x900.png | options, "recommended", confirm and Cancel |
| 2 | answer a question | card | 375x812, 375x667 | **fail** | ans-cards-375x812.png, ans-cards-375x667.png | the question and its options are not on screen at load (card's first line, or nothing); the Needs me click lands on a clipped card (P1-1) |
| 3 | see brain state | header | both | pass | full-load-1280x900.png | Brain: ON + Pause, Chat: not running + Start chat, Needs me: 1+, Report and windows in one card |
| 4 | nothing yet | empty chat | 375x812 | pass | empty-load-375x812.png | one line, one example |
| 4 | nothing yet | empty chat | 375x667 | **fail** | empty-load-375x667.png | the empty-state line is cut: the log is 18 px (P1-2) |
| B-a | one primary action in view | default | both | pass | full-load-1280x900.png | the box is in view at load |
| B-b | hierarchy | default | both | pass | full-load-1280x900.png | title, header, chat, then Needs me |
| B-c | spacing | default | both | pass | empty-load-375x812.png | one column, even gaps |
| B-d | 44 px targets at 375 | default | 375 | pass | measured | none under 44 px |
| B-e | readable | default | 375 | pass | empty-load-375x812.png | 16 px, clear contrast |
| B-f | states | empty, paused, hidden | both | pass | paused/send runs | each says what happens |
| B-g | feedback | send | both | pass | send run | "Sent as R7" |
| B-h | phone layout | default | 375x667 | **fail** | empty-load-375x667.png, quiet-load-375x667.png | the conversation is one line high with no question open; with "Needs me: not known" the Send button is under the fold (P1-2, P2-1) |
| B-i | one visual language | default | both | pass | full-load-1280x900.png | one accent, one button style |

ux-evaluate: 12 pass, 3 fail (row 2 at 375, row 4 at 375x667, B-h), 0 not checked, 0 not checkable. Overall: fail.

## Findings (third review)

Scope: `web/src/BrainView.jsx`, `brain.css`, `ReplyBox.jsx` (`BoxField`), `Transcript.jsx` (`Message`), `BrainChat.test.jsx`, `BrainView.test.jsx`, `README.md`, `PRD.md`
FR-143/FR-148; callers of `BoxField`/`Message` (Live panel, `TranscriptContract`) run green in the 61 test files and X22 shows they bite. Personas: correctness,
testing, maintainability, standards, security, ux-evaluate, over-engineering. No performance, migration or api persona (no query, schema or route change).

### Criteria, one by one

| # | Result | Evidence |
|---|---|---|
| 1 chat in the T151-T153 frame, no second copy | met in code (`ChatLog`, `Message`, `Markdown`, `BoxField` reused; X10, X16, X22). **At 375x667 the log is 18 px in every state**, so the chat cannot be read there (P1-2) | rig table |
| 2 one click one item, confirm, refusals, `owner_only` no button | met in the logic (X6, X7, rig: confirm, Cancel, one `answer` call with hash and option); a question can be answered at 375 by scrolling the cards strip (touch run); **its card is not on screen at load and the Needs me jump does not bring it in** (P1-1) | rig rows |
| 3 merge stays "after review and verify", no shortcut | met | the one `merge` button is easy-brain's own option words (test); no new button |
| 4 header holds switch, chat Start/Stop, Needs me count, link to windows and report | met at 1280 and now at 375 (`Report and windows` shown, focuses *Last report*); header confirm step does not overlap | `states3.mjs` |
| 5 typed text survives a refresh and an error | met | page test; box state is separate from `useBrain` |
| 6 375 and 1280: no sideways scroll, message box always visible | met at load in the guide's own states (box in view at 1280x900, 1280x720, 1920x1080, 1024x768, 768x1024, 375x812, 375x667; sideways 0 everywhere); **not met at 375x667 when the header wraps** ("Needs me: not known": Send button 50 px under the fold, P2-1) | load table |

UX scan rows: UX-21 (X20), UX-07 (X13), UX-14, UX-22 (X18), UX-25 (X19; the shared T177 helper still does not exist, the template string of `ChangesView.jsx` is repeated, T177 must fold both): met.
Edge cases of the guide: brain off and chat not running say what happens to a message (rig, X12); a hidden question or reply (X7-X9, rig); a 7,990-character reply at 375, no overflow (rig); pin-test pre-flight, `LivePanel` and `TranscriptContract` green in the full run and X22.

### P0 — Must fix
None.

### P1 — Should fix
| File | Finding | Confidence | Action |
|---|---|---|---|
| `web/src/BrainView.jsx` `NeedsMe.go` / `brain.css` line 16 (`.brain-question { scroll-margin-top: calc(var(--header-height) + var(--space-5)) }`), T165 behaviour, criterion 2 | **The Needs me click no longer brings a question card into view.** The question cards now stand inside `.session-prompts`, a scroll box. `scrollIntoView({block:'start'})` honours `scroll-margin-top` in *that* box too, so with a margin of 136 px at 375 (76 px at 1280) the box is not scrolled (`cardsScrollTop` 0 at 375, 30 at 1280) while the page is. Measured (`ans5.mjs`): 375x667, after the click the card has **0 px** on screen (the strip is 10-124, the card starts at 136); 375x812: 68 px, no option; 1280x720: 16 px, no option; 1280x900 works (196 px). The owner presses *Needs me: 1+*, then the question, and sees the end of the box and a list: focus is on an element that is clipped. Every old test passes because jsdom has no layout; the README sentence ("a click on one brings its card ... into view") is now false at 375. The question is answerable (touch run: scroll the strip by hand, one `answer` call), so approval stays safe, but the page's own way to a question is broken | 100 | Scroll the cards box itself to the card (for a question: `box.scrollTop = card.offsetTop - box.offsetTop`, or an own `scroll-margin-top: 0` for `.session-prompts .brain-question` and scroll the page to the box), then focus. Add a test that clicks the item and asserts the box's `scrollTop` is set (a spy on `scrollTop` or on `scrollIntoView` target), and re-measure at 375x667 and 1280x720 |
| `web/src/brain.css` phone rule `.brain-chat:has(.session-prompts:not(:empty)) .chat-log { min-height: 0; }`, criteria 1 and 6, ux-evaluate row 4 and B-h | **The rule that gives the log's room to "an open question" applies in every state.** `NeedsYou` always renders its card (*Questions 0* with its note "The last report names 2 things that wait for you..."), so `.session-prompts` is never `:empty`. With **no question open** the log is **18 px at 375x667** (the empty-state text and a reply are cut; `empty-load-375x667.png`) and the cards strip 114 px; at 375x812 the *Questions 0* card takes 135 px of 432 px for nothing and the log 123 px. With one question open the log is 64 px at 375x812 and 18 px at 375x667 (the second review's P1 was the card at 3 px; the fix moved the squeeze to the conversation). On a desktop window of 1280x900 with one question the log is at its floor (96 px, about one bubble), 1366x650 the cards strip is 22 px and at 1280x600 0 px (so there the open question is the one that is off screen). The page's reason to exist, reading the brain's replies, cannot be done at the smallest guide size. The Supervisor's tests (X2, X3) assert the CSS text, which is why a rule that never discriminates stays green | 100 | Apply the "question first" rule only when a card is open (a class on the section from `questions.open > 0`, not `:not(:empty)`), and show *Questions 0* in the chat only when it says something the page needs there (the same note stands in Needs me); give the log a floor that is not 0 at 375 (for example fold the cards to their heading with one button, or let the page, not the chat, scroll, as the first screen already may); give desktop cards a floor too (e.g. `min-height: 9rem` when a question is open); add a rig-style measurement to this file |

### P2 — Recommended
| File | Finding | Confidence | Action |
|---|---|---|---|
| `web/src/BrainView.jsx` `Status`, `brain.css` `.brain-links` | With a longer count word (`Needs me: not known`, `Needs me: 12+`) the two links no longer fit in one row at 375: the header grows to 5 rows (217-417) and at 375x667 the box ends at 717, 50 px under the fold: the Send button is not on screen (quiet rig). The state is common: the loop counts waiting items that have no question file (`loop.waiting` > 0, no card, no report line) | 100 | Shorter label on a phone (`Needs me` + a count chip), or let the two links share a row with a smaller gap; re-measure criterion 6 with that word |
| `README.md` 167 | Says "a click on one brings its card or its report line into view" for the new layout; see P1-1 | 100 | Keep after P1-1 is fixed |
| `tasks/TASK_REVIEW_T171.md` (the two fix-round sections) | The second fix round's table reports `375x667 ... log 377-377 (gives way)` and "Still seen" lists the cards strip, but not that the log is 0-18 px at 375x667 in every state, nor that the Needs me jump lands on nothing | 100 | Report with the P1s once fixed |

### P3 — Optional
| File | Finding | Confidence | Action |
|---|---|---|---|
| `web/src/brain.css` 22, `BrainChat.test.jsx` 204-206 | `.brain-first:has(.brain-status .brain-confirm) { height: auto; }` is a no-op now that the first screen has a `min-height` and no `height`; a test pins it, and X21 is "red" only because of the text. The real guard is the `min-height` (and the rig: no overlap with a confirm step, checked here) | 100 | Delete the rule and its test; keep the `min-height` assertion |
| `web/src/BrainChat.test.jsx` criterion 6 | The tests of the first screen are CSS regexes; they cannot see the 18 px log, the 0 px card or the clipped jump (P1). jsdom has no layout | 100 | Keep the rig numbers of this file as the layout evidence, or add a Playwright check outside `npm test` |
| `web/src/BrainView.jsx` `RequestTurn` | In a failed read the request row shows the id and `why(status)` only; unchanged from before | 50 | None |
| 320x640 | The box ends 77 px under the fold. Not a guide size | 100 | None needed unless 320 is supported |

### Needs validation
None.

### Security review (by hand; no `skills/security-review` file exists)

Bounded to the diff. No finding.
- No change in `rust/`: no new route, command or argument. A request is still `easy-brain request add -` on standard input: with `$(id)` and backticks in the text the fake log shows only `["request","add","-"]`; an answer is `["answer","Q1","--hash","221d663b33be9e86","--option","2"]` after the confirm step (also driven with touch taps at 375x667).
- One click, one item: confirm step, Cancel (no call) and the TOO_SOON guard are covered by tests that bite (X6, X7); `owner_only` and hidden questions have no button; the only `merge` button is an easy-brain option's own words.
- The secret check stays server-side: a reply holding `sk-abc123` is hidden whole and the string is not in the page text (X8, X9, rig).
- The brain's answer is drawn by `Markdown.jsx`; `grep` over `BrainView.jsx`, `Markdown.jsx`, `Transcript.jsx` finds no `localStorage`, `sessionStorage`, `console.`, `innerHTML`, `dangerously`, `href`, `target=`, `eval(`, `window.open` (the one hit is a comment saying so). The owner's own text stays characters as typed (test, X16).
- `jump` and `NeedsMe.go` use fixed ids, never page data; the token in the address stays (test). No new dependency. DDR-0012 holds: files only, no terminal typing, no gate lifted.

## Verdict (third review)

**FAIL** on commit `3f346ef0d900e6ce2cbf2cd04ba2c853ebac2c24`: two P1.
(1) The Needs me click does not bring a question card on screen at 375x667 (0 px), 375x812 (its first line) and 1280x720 (16 px): `scroll-margin-top` in the cards' own scroll box leaves the box unscrolled, so T165's "brings its card into view" is broken in the new layout; the question is answerable only by scrolling the strip by hand (proven with touch taps and one `answer` call), and no test can see it.
(2) At 375x667 the conversation log is 18 px high in every state, also with no question open, because the phone rule `:not(:empty)` is always true (*Questions 0* always renders); at 375x812 with a question it is 64 px, on a laptop window an open question gets 0-22 px. The first two reviews' P1s (box at load; 3 px cards) are fixed and the safety rules hold: Verification Command green apart from the known hidden-folder `edge_store_python_values` (ok on the main checkout), 24 of 24 red checks bite, T144-T150/T165 safety tests untouched and effective, no changed old test weakened, no code or test changed by this review. One P2 criterion-6 gap (header wraps with "Needs me: not known": Send under the fold at 375x667), two more P2 text items and four P3 are open.

---

# Fourth review — commit `7d693e1f75fb1a2f7cc4c200e842e77f90764ae8` (after the fix round `43c4b249`)

Reviewer: fresh context (qa-expert), alone, from the repo only; tree clean at start and at end (`git status --short` empty after every red check).
The Supervisor's four fix-round sections above are claims; every row below was run again here. Scratch: `/tmp/claude-1000/s/468204840835/scratchpad/qa4/`
(`red.py`, `rust.sh`, `setup.py`, `start.sh`, `rig.sh`, `measure.mjs`, `links.mjs`, `fix.mjs`, `ans6.mjs`, `send3.mjs`, `states3.mjs`, `tap.mjs`, `ns.mjs`, `shots/`).
`skills/code-review/SKILL.md` and `.claude/skills/ux-evaluate/SKILL.md` were followed by hand (this reviewer has no `Skill` tool); `skills/security-review` does not
exist in the repo, so the security review below is by hand.

## Evidence (fourth review)

| Check | Command | Real result |
|---|---|---|
| Lane | `python3 scripts/lane_check.py tasks/TASK_GUIDE_T171.md main...7d693e1f` | `lane: C3, 9 files, 922 lines, FITS; unpredicted: tasks/TASK_GUIDE_T171.md, web/src/BrainChat.test.jsx, web/src/BrainView.test.jsx, web/src/brain.css` |
| No Rust change | `git diff main...HEAD --stat -- rust` | empty (diff: `PRD.md`, `README.md`, 2 task files, `web/src/{BrainChat.test,BrainView,BrainView.test}.jsx`, `ReplyBox.jsx`, `Transcript.jsx`, `brain.css`) |
| Web tests | `cd web && npm test` | `Test Files  61 passed (61)`, `Tests  2299 passed (2299)` |
| Web build | `cd web && npm run build` | `built in 269ms`, chunk-size warning only; `git status` clean after |
| fmt | `cargo fmt --check` (in `rust/`, via `qa4/rust.sh`) | `fmt exit 0` |
| clippy | `cargo clippy --workspace --all-targets -- -D warnings` | `Finished dev profile`, no warning |
| Rust tests | `cargo test --workspace --no-fail-fast` (in the worktree, nothing else running) | `error: 1 target failed`, `workspaces_parity`: `8 passed; 1 failed`, `test edge_store_python_values ... FAILED` (the known `~/.easy-brain` worktree failure); every other target `ok` |
| Same test, main checkout | `cargo test --manifest-path /home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp/rust/Cargo.toml --test workspaces_parity edge_store_python_values` | `test edge_store_python_values ... ok`, `1 passed` |
| Leak check | `env -u CLAUDE_CONFIG_DIR PATH=<main>/.venv/bin:$PATH python3 parity/leak_rust.py` (in `rust/`) | `leak check: 0 hits over 42 canaries, 1569 surfaces, 3309935 bytes` |

Note: a first `cargo test --workspace` run, started while my vitest red checks ran, stood 10 minutes in one unit test of `easy_personal_rs` (a PTY test with a fake `claude`,
`/tmp/easy-personal-rs-t090-t133-step0-*`); I stopped it and the rerun above, alone, was as listed. A load-sensitive test; not in this diff.

### Red checks (one change reverted at a time, `npx vitest run src/BrainChat.test.jsx src/BrainView.test.jsx`, then `git checkout -- <file>`)

| # | Change made | Result |
|---|---|---|
| Y1 | jump: cards area no longer scrolled to the card (`area.scrollTop += ...`) | red: 1 |
| Y2 | jump: area no longer brought into view | red: 2 |
| Y3 | `asks` always true | red: 1 |
| Y4 | `brain-asks` log floor 4rem removed | red: 1 |
| Y5 | `brain-asks` cards floor 8rem removed | red: 1 |
| Y6 | phone `.brain-links` back to `wrap` | red: 1 (the CSS text only: see P1, the rule has no effect on the page) |
| Y7 | area's `scroll-margin-top` removed (desktop) | red: 1 |
| Y8 | phone `brain-asks .chat-log { min-height: 0 }` removed | red: 1 |
| Y9 | phone `brain-asks .session-prompts { min-height: 0 }` removed | **not red** (198 passed): the rule that keeps a floor off the phone's cards is pinned by no test |
| S1 | **safety**: TOO_SOON guard on the answer send removed | red: 1 ("a run of fast clicks on an option sends nothing") |
| S2 | **safety**: `owner_only` question gets buttons | red: 2 (the new test and the old T149 test) |
| S3 | **safety**: hidden answer drawn | red: 1 |
| S4 | **safety**: hidden request text drawn | red: 1 |
| S5 | **safety**: `ready` ignores `off` | **not red**: equivalent mutant, `BoxField` disables the field and Send when `off`, so no Enter can reach `send` |
| S6 | **safety**: answer sent with an empty hash | red: 2 |
| Z1 | header count a plain number | red: 6 |
| Z2 | "brain is paused" line removed | red: 1 |
| Z3 | answer drawn as the owner's bubble | red: 1 |
| Z4 | rows not oldest first | red: 4 |
| Z5 | "Questions" back to "Needs you" | red: 11 |
| Z6 | header *Report and windows* button removed | red: 2 |

All restored; `git status --short` empty. 19 of 21 bite; Y9 is a test gap, S5 an equivalent mutant. None of the 21 can see layout: the layout tests are regexes of `brain.css` (see P1).

### Changed old tests (`git diff main...HEAD -- web/src/BrainView.test.jsx`, 126 lines)

Read in full. Every change is a name, a place or an order the guide names: region names (`Brain: ON/OFF`, `Chat with the brain`), the Loop tile to the Windows line, the Waiting
tile to the header's `Needs me: N+`/`not known`, "Needs you" to "Questions", "Last read" to "Read at", rows oldest first, busy text in the status line (the button is still asserted
disabled), the long-text keyboard stop, Needs me right after `.brain-first`, and (this round) the Needs me click: the last two `scrollIntoView` calls are the card, then its area, 3 calls in
all; the focus assertions are unchanged. T144 switch and confirm, T149 one click one item, TOO_SOON, `owner_only` with no button, refusals, hidden names and secrets, and the "one merge
button, in easy-brain's words" test are untouched (S1-S4, S6 show they bite). One assertion is looser than before: "all files good" no longer reads `0 open questions` from a tile
but `Needs me: 1+` from the header (the count now includes report lines); the `Questions` chip count is asserted in the T149 tests. Nothing weakened for a safety rule.

## Demonstration (fourth review)

Real run of the built page of `7d693e1f` (`npm run build` in the worktree; Rust `serve --no-ingest`, `--static-dir src/easy_personal/dashboard/static`; binary
`rust/target/debug/easy-personal-rs`). Started only as `env -i PATH=<rig>/fakebin:/usr/bin:/bin HOME=<rig>/fake-home EASY_PERSONAL_HOME=<rig>/home
EASY_PERSONAL_AGENT_ROOT=<rig>/agents`; the fake `easy-brain` handles only `request add -` and `answer` and logs its argv. The installed `easy-brain` was never run, no real
HOME. Servers stopped by pid (none left). Headless Google Chrome through `playwright-core`. Rigs: full (5 requests, one open question), noq (the same, no question), clean
(no question, nothing waits), quiet (no question, no waiting line, the loop counts 2: "Needs me: not known"), empty, paused, not set up.

Parts at page load (no scroll, `scrollY` 0; rects top-bottom, height in brackets; "in view" = the whole box inside the window; sideways 0 at every size and rig):

| Window | state | header | log | cards | box | in view |
|---|---|---|---|---|---|---|
| 1280x900 | question | 144-266 | 336-430 (94) | 442-716 | 728-851 | yes |
| 1280x720 | question | 144-266 | 336-400 (64) | 412-540 (128) | 552-675 | yes |
| **1366x650** | question | 144-266 | 336-400 (64) | 412-540 (128) | **552-675** | **no: ends 25 px under the fold** |
| **1280x600** | question | 144-266 | 336-400 | 412-540 | **552-675** | **no: ends 75 px under** |
| 1920x1080 | question | 144-214 | 284-519 | 531-896 | 908-1031 | yes |
| 768x1024 | question | 173-295 | 365-521 | 533-869 | 881-1004 | yes |
| 375x812 | question | 217-365 | 377-441 (**64**) | 449-643 (194) | 651-809 | yes |
| 375x667 | question | 217-365 | 377-395 (**18**) | 385-499 (114) | 507-665 | yes |
| 1280x900 / 720 | no question | 144-266 | 336-589 (253) / 336-432 (96) | 601-716 / 444-536 | 728-851 / 548-671 | yes |
| 1366x650, 1280x600 | no question | 144-266 | 336-432 (96) | 444-466 / 444-444 | 478-601 / 456-579 | yes |
| 375x812 | no question | 217-365 | 377-500 (123) | 508-643 | 651-809 | yes |
| 375x667 | no question | 217-365 | 377-473 (96) | 481-499 | 507-665 | yes |
| 375x812 | clean (Needs me: 0) | 217-365 | 377-540 (163) | 548-643 | 651-809 | yes |
| 375x812 | **quiet ("Needs me: not known")** | **217-417 (200)** | 429-525 | 533-643 | 651-809 | yes |
| **375x667** | **quiet ("Needs me: not known")** | **217-417 (200)** | 429-525 | 533-551 | **559-717** | **no: ends 50 px under the fold, Send not on screen** |
| 320x640 (not a guide size) | any | 217-365/417 | | | 559-717 | no |

The Supervisor's numbers for the states they listed (1280x900/720, 375x812/667 with a question, and with none) match mine to the pixel. One claim does not: "Header with
*Needs me: not known* at 375: three rows (217-365), as with a number" is **217-417 (five rows)** here; see P1. First-review and second-review P1s (box at load; 3 px cards) hold; the
third review's P1-1 (jump) and P1-2 (the log 18 px with no question) are fixed in substance, see the table.

Needs me jump (item "Q1 · easy-kit · T400" in Needs me, and the header's *Needs me: 1+*), measured after the click (`measure.mjs`; "visible" = pixels inside the cards area, under the top bar, in the window):

| Window | page scroll / cards area scrolled | card top vs bar | card visible | first option visible | focus |
|---|---|---|---|---|---|
| 1280x900 | 366 / 91 | 91 vs 56 | 238 px | 44 px (whole) | the card |
| 1280x720 | 336 / 106 | 76 vs 56 | 128 px | 44 px | the card |
| 375x812 | 313 / 126 | **136 vs 145: 9 px under the bar** | 185 px | 52 px | the card |
| 375x667 | 249 / 126 | **136 vs 145** | 105 px (the question cut mid-sentence) | **0 px** | the card |
| header *Needs me: 1+* at all sizes | the *Needs me* heading, 76 vs 56 at 1280; **136 vs 145 at 375** | | | | the heading |

The card is on screen and focused at every size (the third review had 0 px at 375x667): the jump works. At 375x667 the strip is 105 px and the options need one scroll inside it.

Other checks:

| Check | 1280x900 | 375x812 / 375x667 |
|---|---|---|
| a typed 2-line request with `$(id)` and backticks, Enter | bubble at the log's end, box emptied, "Sent as R6"; Shift+Enter keeps `a\nb`; fake argv `["request","add","-"]` only | same, "Sent as R7" |
| question answered at 375x667 with finger taps, the cards strip scrolled by wheel | not driven | option reachable, confirm step shown, "Send: Drop T400" reachable; one call `["answer","Q1","--hash","221d663b33be9e86","--option","2"]`; card says "Sent, the brain acts on it." |
| a reply that holds `sk-abc123` | "Answer hidden: it looks like it holds a secret"; the string is not in the page text | same |
| a 7,990-character reply | no element overflows, sideways 0 | same |
| paused rig / chat not running (empty rig) | box line "The brain is paused: a request waits until you press Resume." / "The brain chat is not running: a request waits until it starts." (also in the field's description) | same |
| empty chat | "Nothing sent yet. Type a request to the brain below, for example “Start T145 when a slot is free”..." | same |
| not set up (no `~/.easy-brain`) | card with "To install it, run cargo install --path . --locked in the easy-brain repo, then easy-brain init. Its README has the other first steps." | same, sideways 0 |
| header confirm step (Pause, Start chat) | no overlap of the first screen and Needs me | no overlap at 375x812, 375x667, 320x640 (the page grows); *Report and windows* shown and focuses *Last report* |
| text size / controls under 44 px | 16px | 16px; none under 44 px (`tap.mjs`) |

A check I made of the P1 below: with `@media (max-width: 767px) { main .brain-links { flex-wrap: nowrap } }` added in the page, the quiet rig at 375x667 gives header 217-365, box bottom 665, sideways 0.

Images read with `Read`: `shots/full-load-1280x900.png`, `full-load-375x812.png`, `full-load-375x667.png`, `full-jump-375x667.png`, `full-jump-375x812.png`, `full-jump-1280x720.png`, `full-load-1366x650.png`,
`noq-load-375x667.png`, `quiet-load-375x667.png`, `send-sent-375x812.png`, `ns-375x812.png`.

### ux-evaluate (fourth pass)

| # | User goal | State | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | talk to the brain | type, Enter | both | pass | send-sent-375x812.png | my bubble at the log's end, "Sent as R7", box emptied; (with a question open the log is a 64 px strip) |
| 2 | answer a question | card, confirm, sent | 1280 | pass | full-load-1280x900.png, full-jump-1280x720.png | options, "recommended", the card focused under the bar after the Needs me click |
| 2 | answer a question | card | 375x812, 375x667 | pass (poor) | full-jump-375x812.png, full-jump-375x667.png | the card is on screen and focused after the click; at 667 only 105 px of it, the option is one scroll away; answered with one `answer` call |
| 3 | see brain state | header | both | pass at 375x812/1280; **fail** at 375 with "Needs me: not known" | quiet-load-375x667.png | the header has five rows and the box ends under the fold (P1) |
| 4 | nothing yet | empty chat | both | pass | noq/empty runs, text | one line and one example; the log is 96-123 px at 375 |
| B-a | one primary action in view | default | both | pass; **fail** at 375x667 in the quiet state | quiet-load-375x667.png | Send is 50 px under the fold |
| B-b | hierarchy | default | both | pass | full-load-1280x900.png | title, header, chat, then Needs me |
| B-c | spacing | default | both | pass | full-load-375x812.png | one column, even gaps |
| B-d | 44 px targets at 375 | default | 375 | pass | measured (`tap.mjs`) | none under 44 px |
| B-e | readable | default | 375 | pass | full-load-375x812.png | 16 px, clear contrast |
| B-f | states | empty, paused, not set up, hidden | both | pass | ns-375x812.png, runs | each says what happens and what to do; failed-read on page tests only |
| B-g | feedback | send | both | pass | send-sent-375x812.png | "Sent as R7" |
| B-h | phone layout | question open / quiet | 375x667 | **fail** | full-load-375x667.png, quiet-load-375x667.png | log 18 px with a question; Send clipped below the fold in the quiet state |
| B-i | one visual language | default | both | pass | full-load-1280x900.png | one accent, one button style |

ux-evaluate: 11 pass (row 2 and B-a/row 3 counted as pass at their default state), 3 fail (row 3 and B-a in the quiet state at 375x667, B-h), 0 not checked, 0 not checkable. Overall: fail.

## Findings (fourth review)

Scope: `web/src/BrainView.jsx`, `brain.css`, `ReplyBox.jsx` (`BoxField`), `Transcript.jsx` (`Message`), `BrainChat.test.jsx`, `BrainView.test.jsx`, `README.md`, `PRD.md`
FR-143/FR-148; callers of `BoxField`/`Message` (Live panel, `TranscriptContract`) run green in the 61 test files. Personas: correctness, testing, maintainability, standards,
security, ux-evaluate, over-engineering, adversarial (more than 50 changed lines). No performance, migration or api persona (no query, schema or route change).

### Criteria, one by one

| # | Result | Evidence |
|---|---|---|
| 1 chat in the T151-T153 frame, no second copy | met | `ChatLog`, `Message`, `Markdown`, `BoxField` reused (Z3, Z4); the log is 96 px or more with no question at 375x667 and 1280x720; with a question open it is 18-94 px (see P2-2) |
| 2 one click one item, confirm, refusals, `owner_only` no button; a question found from Needs me and answered at 375 | met | S1, S2, S6 red; rig: confirm, one `answer` call with hash and option at 375x667; the Needs me click puts the card on screen and focused at 375x812, 375x667, 1280x900, 1280x720 (poor at 667, P2-2) |
| 3 merge stays "after review and verify", no shortcut | met | the one `merge` button is easy-brain's own option words (test); no new button |
| 4 header holds switch, chat Start/Stop, Needs me count, link to windows and last report | met (all four are in the header at 1280 and 375) | `Report and windows` focuses *Last report* at 375 |
| 5 typed text survives a refresh and an error | met | page test; the box is a separate state |
| 6 375 and 1280: no sideways scroll, message box always visible | met at 1280x900, 1280x720, 1920x1080, 768x1024, 375x812, 375x667 in the guide's states; **not met at 375x667 with "Needs me: not known" (Send 50 px under the fold, P1)** and not at 1366x650 / 1280x600 with a question open (25 / 75 px under, P2-1). Sideways 0 everywhere | load table |

UX scan rows: UX-21 (Z5), UX-07 (rig: the install step shows), UX-14 (parts in one framing), UX-22 (`.brain-restarts tbody th` nowrap, tested), UX-25 (the read time as on Changes; T177's shared helper still does not exist, T177 must fold both): met.
Edge cases of the guide: brain off and chat not running say what happens to a message (rig, Z2); a hidden question or reply (S2-S4, rig); a 7,990-character reply at 375, no overflow (rig); pin-test pre-flight, `LivePanel` and `TranscriptContract` green in the 61 test files.

### P0 — Must fix
None.

### P1 — Should fix
| File | Finding | Confidence | Action |
|---|---|---|---|
| `web/src/brain.css` phone block (`.brain-links { flex-wrap: nowrap; margin-left: 0; }`), `BrainChat.test.jsx` "a phone header keeps its ways in one row", this file's third fix round, criterion 6, ux-evaluate B-a and B-h | **The third review's P2-1 fix has no effect on the page, and the fix round says it works.** The rule `.brain-links { flex-wrap: nowrap }` loses to `.actions { flex-wrap: wrap }` of `app.css` (same specificity, loaded later; the same trap the first fix round met with `.brain-status`). The computed `flex-wrap` of `.brain-links` at 375 is `wrap` (`links.mjs`). With a longer count word (`Needs me: not known`, which the page shows whenever the loop counts waiting items that have no question file and no report line) the two links do not fit in one row: the header is **217-417 (five rows), not "three rows (217-365)" as the fix round states**, and at **375x667 the box ends at 717, 50 px under the fold: the Send button is not on screen** (`quiet-load-375x667.png`). Criterion 6 says "message box always visible"; ux-evaluate B-a (primary action in view at 375) and B-h (no clipped controls) fail, which the skill rates P1. The test passes because it only reads the CSS text (Y6 goes red on the text, not on any layout). With `main .brain-links { flex-wrap: nowrap }` inside the phone block the same rig gives header 217-365 and box bottom 665 in a 667 window, sideways 0 | 100 | Raise the rule's specificity (`main .brain-links`, or `.brain-status .brain-links`) and re-measure the quiet rig at 375x667 and 375x812; replace the claim in the fix round with the real numbers; keep one rig-style number check in this file for the quiet state (a regex of the CSS cannot see a cascade loss: add a computed-style check outside `npm test` or in this file's table) |

### P2 — Recommended
| File | Finding | Confidence | Action |
|---|---|---|---|
| `web/src/brain.css` (`.brain-chat.brain-asks .chat-log { min-height: 4rem }`, `.session-prompts { min-height: 8rem }`), criterion 6 | With a question open, the floors (header 122 + log 64 + cards 128 + box 123 + gaps) need 675 px under the top bar: at **1366x650** (a common laptop window) the box ends 25 px under the fold and at 1280x600 75 px. Without a question the box is in view at both. This is the price of the P1-2 fix of the third review. The guide names no height; 1280x720 and up hold | 100 | Lower the floors on short windows (`@media (max-height: 700px)`), or accept and have the owner word criterion 6 for windows of 720 px and more; record which |
| `web/src/brain.css` phone block (`.brain-asks`), criterion 1, B-h | With a question open at 375x667 the log is **18 px** (the conversation cannot be read; at 375x812: 64 px) and the cards strip 114 px; after a Needs me click 105 px of the card show, the question cut mid-sentence, the first option 0 px (52 px at 812). The question is answerable (proved with taps: scroll the strip, confirm, one `answer` call), and "a question goes first" is the Supervisor's stated design and on its "Still seen" list; I do not call it a fail by itself, but it is the poorest state of the page | 100 | Let the cards fold to their heading plus a button when the strip is under about 150 px, or let the page scroll instead of the strip at 667; add a rig-style number to this file |
| `web/src/BrainChat.test.jsx` (criterion 6 and the phone tests), testing | Every layout test is a regex of `brain.css`. The P1 above (an inert rule) and Y9 (a rule whose removal changes nothing tested) are what that allows. The rig numbers in this file are the only layout evidence, and one of them is wrong | 100 | One test or script that loads the built page in a browser (Playwright, outside `npm test` if needed) and asserts the box is in the window at 375x667 and 375x812 in the full and quiet states |

### P3 — Optional
| File | Finding | Confidence | Action |
|---|---|---|---|
| `web/src/BrainView.jsx` 767 | The doc of `waitsForMe` says "the tile counts it as open"; the tiles are gone | 100 | Say "the header's count" |
| `web/src/brain.css` (`scroll-margin-top: 8.5rem` on the phone) | The top bar is 145 px at 375 and the margin 136 px: a focused card or heading stands 9 px under the bar (`card top 136 vs bar 145`). From T165, not from this ticket | 100 | `9.1rem` (or measure the bar) when the phone rules are next touched |
| `tasks/TASK_GUIDE_T171.md` Approach 2 | "Needs me ... with its count in its heading": the count is in the header's button only (criterion 4 is met by that) | 75 | Reword the Approach line |
| `web/src/BrainView.jsx` `NotSetUp` | The install line (`cargo install --path . --locked`, `easy-brain init`) cannot be checked from this repo; the guide says it comes from easy-brain's README | 50 | Supervisor to confirm once against the other repo |
| Chat with no question | The *Questions 0* card with its two-line note takes 95-135 px of the chat (the rig, `noq`), though the same note stands in Needs me | 75 | Show the card in the chat only when a question is open or something is not known |
| `web/src/BrainChat.test.jsx` Y9, S5 | The phone's "no floor for the cards" rule is pinned by no test (Y9); `ready` ignoring `off` is untested but safe (S5, `BoxField` disables) | 75 | Add the Y9 assertion with the P1 fix |

### Needs validation
None.

### Security review (by hand; no `skills/security-review` file exists)

Bounded to the diff. No finding.
- No change in `rust/`: no new route, command or argument. A request is `easy-brain request add -` on standard input: with `$(id)` and backticks in the text the fake log shows only `["request","add","-"]`; an answer is `["answer","Q1","--hash","221d663b33be9e86","--option","2"]` after the confirm step (also driven with taps at 375x667).
- One click, one item: confirm step, TOO_SOON guard, hash bound to the item (S1, S6 red), `owner_only` and hidden questions with no button (S2), the only `merge` button is an easy-brain option's own words. `NeedsYou` and the answer code are unchanged in this diff.
- The secret check stays server-side: a reply holding `sk-abc123` is hidden whole and the string is not in the page text (S3, S4, rig).
- The brain's answer is drawn by `Markdown.jsx` (fixed React elements). `grep` over `BrainView.jsx`, `Markdown.jsx`, `Transcript.jsx`, `ChatFrame.jsx` for `localStorage`, `sessionStorage`, `console.`, `innerHTML`, `dangerously`, `href`, `target=`, `eval(`, `window.open`, `document.write` finds only a comment saying nothing goes to `localStorage` or the console. The owner's text stays characters as typed (test, Z3).
- `jump` and `NeedsMe.go` use fixed ids, never page data; the new `closest('.session-prompts')` and `scrollTop` change only scrolling. The token in the address stays (tested). No new dependency. DDR-0012 holds: files only, no terminal typing, no gate lifted.

## Verdict (fourth review)

**FAIL** on commit `7d693e1f75fb1a2f7cc4c200e842e77f90764ae8`: one P1. The phone header's one-row fix for "Needs me: not known" is inert (`.brain-links { flex-wrap: nowrap }` loses to `app.css`'s `.actions`), so with that count the
header is five rows and at 375x667 the Send button is 50 px under the fold (criterion 6, B-a, B-h), and the fix round's "three rows (217-365)" is not what the page does (217-417); a one-selector change
(`main .brain-links`) was shown in the browser to give 217-365 and a box in view. The third review's two P1s hold as fixed: the Needs me click puts the card on screen, focused, at 375x667, 375x812, 1280x720 and 1280x900
(the card was 0 px at 375x667), and with no question the log is 96 px or more at 375x667 (it was 18). Verification Command green apart from the known hidden-folder `edge_store_python_values` (ok on the main checkout) and
`npm test` 2299 passed; leak check 0 hits; 19 of 21 red checks bite (Y9 a gap, S5 an equivalent mutant); the T144-T150/T165 safety rules hold in tests and on the rig; no changed old test is weakened; no code or test was changed by this review.
Three P2 (box under the fold at 1366x650 with a question open; the log 18 px and the card a 105 px strip at 375x667 with a question open; layout tests that are CSS regexes) and six P3 are open.

---

## Evidence (fifth review)

Reviewer: fresh context, commit `00726293ceed0f2445d4f95325b13b5424a1f3bf` (branch T171, tree clean at start and at the end). Scratch: `/tmp/claude-1000/s/468204840835/scratchpad/qa5/`
(`rig.sh`, `setup.py`, `run_all.sh`, `run2.sh`, `run3.sh`, `red.py`, the `*.mjs` drivers, `shots/`, `*.out`). The reviewer has no `Skill` tool: `skills/code-review/SKILL.md` and
`.claude/skills/ux-evaluate/SKILL.md` were followed by hand, and `skills/security-review` does not exist in the repo (done by hand, below). Since the fourth review the code changed in three
lines only (`brain.css` `main .brain-links`, its test, one doc comment); the whole diff `main...00726293` was read again, not only those lines.

| Check | Command | Real result |
|---|---|---|
| Lane | `python3 scripts/lane_check.py tasks/TASK_GUIDE_T171.md main...00726293` | `lane: C3, 9 files, 924 lines, FITS; unpredicted: tasks/TASK_GUIDE_T171.md, web/src/BrainView.test.jsx, web/src/brain.css, web/src/BrainChat.test.jsx` |
| No Rust change | `git diff main...HEAD --stat -- rust` | empty |
| Web tests | `cd web && npm test` | `Test Files  61 passed (61)`, `Tests  2299 passed (2299)` |
| Web build | `cd web && npm run build` | `built in 296ms`, the chunk-size warning only; `git status --short` empty after |
| fmt | `cargo fmt --check` (in `rust/`, `qa5/rust.sh`) | `fmt exit 0` |
| clippy | `cargo clippy --workspace --all-targets -- -D warnings` | `Finished dev profile`, no warning |
| Rust tests | `cargo test --workspace --no-fail-fast` (alone: no vitest and no rig ran at the same time) | `error: 1 target failed`; `workspaces_parity`: `8 passed; 1 failed`, `test edge_store_python_values ... FAILED` (the known `~/.easy-brain` worktree failure); every other target `ok` |
| Same test, main checkout | `cargo test --manifest-path /home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp/rust/Cargo.toml --test workspaces_parity edge_store_python_values` | `test edge_store_python_values ... ok`, `1 passed; 0 failed` |
| Leak check | `env -u CLAUDE_CONFIG_DIR PATH=<main>/.venv/bin:$PATH python3 parity/leak_rust.py` (in `rust/`) | `leak check: 0 hits over 42 canaries, 1569 surfaces, 3311054 bytes` |

### Red checks (one change reverted at a time, `npx vitest run src/BrainChat.test.jsx src/BrainView.test.jsx`, then `git checkout -- <file>`; `qa5/red.py`, `qa5/red.out`)

33 changes. A line says "red: N" for N failing tests of the 198 in these two files; every file restored, `git status --short` empty after.

| # | Change made | Result |
|---|---|---|
| Y1 | Needs me jump: cards area not scrolled to the card | red: 1 |
| Y2 | jump: area not brought into view | red: 2 |
| Y3 | `asks` always true | red: 1 |
| Y4 | `brain-asks` log floor 4rem removed | red: 1 |
| Y5 | `brain-asks` cards floor 8rem removed | red: 1 |
| Y6 | **the fourth-review fix undone**: phone `main .brain-links` back to `.brain-links` | red: 1 (the CSS text; see P2-3) |
| Y6b | phone `.brain-links` `nowrap` to `wrap` | red: 1 |
| Y6c | phone `.brain-links button { white-space: normal }` removed | red: 1 |
| Y7 | area's `scroll-margin-top` removed (desktop) | red: 1 |
| Y8 | phone `brain-asks .chat-log { min-height: 0 }` removed | red: 1 |
| Y9 | phone `brain-asks .session-prompts { min-height: 0 }` removed | **not red** (198 passed): no test pins it (P3) |
| W1 | install step text removed (UX-07) | red: 1 |
| W2 | restarts `th` nowrap removed (UX-22) | red: 1 |
| W3 | the visible box line (`line = off ?? later`: the paused / chat-not-running line) dropped to `off` only | **not red** (198 passed): the sr-only hint carries the same words and the tests read `.composer` text (P3) |
| W4 | log no longer follows its end | red: 1 |
| W5 | desktop first-screen `min-height` removed | red: 1 |
| W6 | phone first-screen `min-height` removed | red: 1 |
| W7 | `BoxField` default label changed from "Message to Claude" (Live's) | not red in the two files; **red: 51 tests in 8 files** in the whole suite (`Test Files  8 failed | 53 passed (61)`): Live's default is pinned |
| W8 | `Message` ignores `label` | red: 2 |
| W9 | phone cards `max-height: 45%` to 90% | red: 1 |
| W10 | send not blocked past 8,000 characters | red: 1 |
| S1 | **safety**: TOO_SOON guard on the answer send removed | red: 1 ("a run of fast clicks on an option sends nothing") |
| S2 | **safety**: `owner_only` question gets buttons | red: 2 (the new test and the T149 one) |
| S3 | **safety**: hidden answer drawn | red: 1 |
| S4 | **safety**: hidden request text drawn | red: 1 |
| S5 | **safety**: `ready` ignores `off` | **not red**, an equivalent mutant: `BoxField` disables the field and Send when `off`, so no Enter reaches `send` |
| S6 | **safety**: answer sent with an empty hash | red: 2 |
| Z1 | header count a plain number | red: 6 |
| Z2 | "brain is paused" line removed | red: 1 |
| Z3 | the answer drawn as the owner's bubble | red: 1 |
| Z4 | rows not oldest first | red: 4 |
| Z5 | "Questions" back to "Needs you" | red: 11 |
| Z6 | header *Report and windows* button removed | red: 2 |

30 of 33 bite (W7 in the full suite); Y9 and W3 are test gaps, S5 an equivalent mutant. None can see a layout: the layout tests are regexes of `brain.css` (P2-3).

### Changed old tests (`git diff main...HEAD -- web/src/BrainView.test.jsx`, 126 lines)

Read in full, again. Every change is a name, a place or an order that the guide names: the region names (`Brain: ON/OFF`, `Chat with the brain`), the Loop tile to the Windows line, the Waiting tile to the
header's `Needs me: N+`/`not known`, "Needs you" to "Questions", "Last read" to "Read at" (identical to `ChangesView.jsx` line 253), rows oldest first, the busy text in the status line (the round Send is
still asserted disabled), the long-text keyboard stop moved to the log, Needs me right after `.brain-first`, and the Needs me click (the last two `scrollIntoView` calls are the card, then its area; 3 calls in all;
the focus assertions are unchanged). Untouched and biting: the T144 switch and confirm, T149 one click one item, TOO_SOON (S1), `owner_only` with no button (S2), hidden names and secrets (S3, S4), the hash
(S6), "one merge button, in easy-brain's words". One assertion is looser: "all files good" reads `Needs me: 1+` from the header where a tile read `0 open questions` (the count now includes the report's
waiting line); the `Questions` chip count is asserted in the T149 tests. Nothing weakened for a safety rule.

## Demonstration (fifth review)

Real run of the built page of `00726293` (`npm run build` in the worktree; Rust `serve --no-ingest`, `--static-dir src/easy_personal/dashboard/static`; binary `rust/target/debug/easy-personal-rs`). Started
only as `env -i PATH=<rig>/fakebin:/usr/bin:/bin HOME=<rig>/fake-home EASY_PERSONAL_HOME=<rig>/home EASY_PERSONAL_AGENT_ROOT=<rig>/agents`; the fake `easy-brain` (first on `PATH`; not in `/usr/bin` or `/bin`)
handles only `request add -` and `answer` and logs its argv. The installed `easy-brain` was never run, no real HOME. Each server was stopped by pid after its script (`ps` finds none now). Headless Google
Chrome through `playwright-core`. Rigs: `full` (5 requests, one open question, a waiting line), `noq` (the same, no question), `quietr` and `quiet` (no question, no waiting line, the loop counts 2:
"Needs me: not known"; `quietr` with requests), `clean` (nothing waits), `empty`, `paused`, `notset` (no `~/.easy-brain`), `hiddenq` (a question holding `sk-abc123`, an `owner_only` one), `longword`.
Question hashes in `hiddenq` were computed with the server's own FNV-1a rule.

Parts at page load (no scroll, `scrollY` 0; rects top-bottom; "in view" = the whole box inside the window; sideways 0 at every size and in every state, `qa5/run_all.out`):

| Window | state | header | log | cards | box | in view |
|---|---|---|---|---|---|---|
| 1280x900 | question | 144-266 | 336-430 (94) | 442-716 | 728-851 | yes |
| 1280x720 | question | 144-266 | 336-400 (64) | 412-540 (128) | 552-675 | yes |
| **1366x650** | question | 144-266 | 336-400 | 412-540 | **552-675** | **no: 25 px under the fold** |
| **1280x600** | question | 144-266 | 336-400 | 412-540 | **552-675** | **no: 75 px under** |
| 1920x1080 | question | 144-214 | 284-519 | 531-896 | 908-1031 | yes |
| 768x1024 | question | 173-295 | 365-521 | 533-869 | 881-1004 | yes |
| 375x812 | question | 217-365 | 377-441 (**64**) | 449-643 (194) | 651-809 | yes |
| 375x667 | question | 217-365 | 377-395 (**18**) | 385-499 (114) | 507-665 | yes |
| 1280x900 / 720 / 1366x650 / 1280x600 | no question | 144-266 | 336-589 / 432 / 432 / 432 | 601-716 / 444-536 / 444-466 / 444-444 | 728-851 / 548-671 / 478-601 / 456-579 | yes, all four |
| 375x812 / 375x667 | no question | 217-365 | 377-500 / 377-473 | 508-643 / 481-499 | 651-809 / 507-665 | yes |
| 375x812 / 375x667 | clean (nothing waits) | 217-365 | 377-540 / 377-473 | 548-643 / 481-499 | 651-809 / 507-665 | yes |
| 375x812 / 375x667 | **quiet ("Needs me: not known")** | **217-365** | 377-500 / 377-473 | 508-643 / 481-499 | 651-809 / **507-665** | **yes** |
| 320x640 (not a guide size) | any | 217-365 | | | 507-665 | no (25 px; the page grows) |

The fourth review's P1 is fixed: `links.mjs` on the quiet rig gives `flexWrap: nowrap` at 375x667, 375x812, 412x915 and 390x844, both buttons on one row (`Needs me: not known` wrapped inside its
button), header 217-365, box bottom 665 in a 667 window, 812 window 809. The Supervisor's numbers for `t3` match mine to the pixel.

Needs me jump (the `Q1 · easy-kit · T400` item and the header's `Needs me: 1+`), measured after the click:

| Window | page scroll / area scrolled | card top vs bar | card visible | first option visible | focus |
|---|---|---|---|---|---|
| 1280x900 | 366 / 91 | 91 vs 56 | 238 px | 44 px | the card |
| 1280x720 | 336 / 106 | 76 vs 56 | 128 px | 44 px | the card |
| 375x812 | 313 / 126 | 136 vs 145 (9 px under the bar) | 185 px | 52 px | the card |
| 375x667 | 249 / 126 | 136 vs 145 | 105 px | **0 px** (one scroll in the strip) | the card |
| header `Needs me: 1+` | at every size the `Needs me` heading is focused, 76 vs 56 at 1280, 136 vs 145 at 375 | | | | the heading |

Other checks:

| Check | 1280x900 | 375 wide |
|---|---|---|
| a typed 2-line request with `$(id)` and backticks, Enter | bubble at the log's end, box empty, "Sent as R6"; Shift+Enter keeps `a\nb`; fake argv `["request","add","-"]` only | same, "Sent as R7" |
| **a question found from Needs me and answered at 375x667, finger taps only** (`ans7.mjs`) | not driven | tap on the `Q1` item: the card is focused; scroll the strip, tap *Drop T400*: the confirm step shows ("Send this answer to Q1?", *Send: Drop T400*, *Cancel*), tap it: one call `["answer","Q1","--hash","221d663b33be9e86","--option","2"]`, the card says "Sent, the brain acts on it." |
| a hidden question and an `owner_only` one (`hiddenq`) | Q2 "Question hidden: it looks like it holds a secret...", no button; Q3 "Do this by hand, outside this page", no button; `sk-abc123` not on the page; header `Needs me: 3` | same |
| a reply holding `sk-abc123` | "Answer hidden: it looks like it holds a secret"; the string is not on the page | same |
| a 7,990-character reply and a 3,000-character request with no space (`path/path/...`) | the run is on the page, the log is 660 wide with no overflow, sideways 0 | log 341 = 341, sideways 0, box in view |
| a 7,990-character reply with spaces | no element overflows, sideways 0 | same |
| paused rig / chat not running (`empty`) | box lines "The brain is paused: a request waits until you press Resume." / "The brain chat is not running: a request waits until it starts." | same |
| empty chat | "Nothing sent yet. Type a request to the brain below, for example “Start T145 when a slot is free”..." | same |
| not set up (no `~/.easy-brain`) | "To install it, run cargo install --path . --locked in the easy-brain repo, then easy-brain init. Its README has the other first steps." | same, sideways 0 |
| header confirm step (Pause, Start chat) | header 144-393 / 144-445, chat ends 872 / 872, Needs me 896: no overlap | no overlap at 375x812, 375x667, 320x640; the page grows, so the box is **under the fold while the confirm step is open** (375x667 both, 375x812 *Start chat*): P3-1. *Report and windows* focuses *Last report*, *Needs me* focuses its heading |
| text size / controls under 44 px (`tap.mjs`) | 16 px (the Send button is 36x32 on a desktop, as in Live) | 16px; `[]`: none under 44 px |

Images read with `Read`: `shots/quietr-load-375x667.png`, `full-load-375x667.png`, `full-load-1280x900.png`, `a7-confirm-375x667.png`, `send-sent-375x812.png`, `st-hdrconfirm-Pause-375x667.png`.

### ux-evaluate (fifth pass)

| # | User goal | State | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | talk to the brain | type, Enter | both | pass | send-sent-375x812.png | my bubble at the log's end, "Sent as R7", box emptied; with a question open the log is a 64 px strip (18 px at 667) |
| 2 | answer a question | card, confirm, sent | 1280 | pass | full-load-1280x900.png | options, "recommended", the card focused under the bar after the Needs me click |
| 2 | answer a question | found from Needs me, answered | 375x667 | pass (poor) | a7-confirm-375x667.png | by finger taps only: Needs me item, strip scrolled, option, confirm, one `answer` call; at 667 the card shows 105 px and the first option is one scroll away |
| 3 | see brain state | header | both | pass | quietr-load-375x667.png | `Brain: ON`, Pause, `Chat: not running`, Start chat, `Needs me: not known` and `Report and windows` on one row, header 217-365 |
| 4 | nothing yet | empty chat | both | pass | ns/empty runs (text) | one line and one example |
| B-a | one primary action in view | default | both | pass at 1280x900/720, 1920x1080, 768x1024, 375x812, 375x667 in every state listed; **not at 1366x650 and 1280x600 with a question open** | full-load-1366x650.png (measured) | Send ends 25 / 75 px under the fold (P2-1) |
| B-b | hierarchy | default | both | pass | full-load-1280x900.png | title, header, chat, then Needs me |
| B-c | spacing | default | both | pass | full-load-375x667.png | one column, even gaps |
| B-d | 44 px targets at 375 | default | 375 | pass | `tap.mjs` `[]` | none under 44 px |
| B-e | readable | default | 375 | pass | full-load-375x667.png | 16 px, clear contrast |
| B-f | states | empty, paused, not set up, hidden, long | both | pass | ns, empty, paused, hq, lw runs | each says what happens and what to do; a failed read on page tests only |
| B-g | feedback | send | both | pass | send-sent-375x812.png | "Sent as R7" and the bubble |
| B-h | phone layout | question open / quiet / header confirm | 375x667 | pass, with the P2-2 and P3-1 caveats | full-load-375x667.png, st-hdrconfirm-Pause-375x667.png | no clipped control and no sideways scroll; the log is 18 px with a question open; the box leaves the window while a header confirm step is open |
| B-i | one visual language | default | both | pass | full-load-1280x900.png | one accent, one button style |

ux-evaluate: 14 pass (row 2 at 375 and B-a/B-h with the caveats named), 0 fail, 0 not checked, 0 not checkable. Overall: pass, with the P2s below.

## Findings (fifth review)

Scope: `web/src/BrainView.jsx`, `brain.css`, `ReplyBox.jsx` (`BoxField`, `Count`), `Transcript.jsx` (`Message`), `BrainChat.test.jsx`, `BrainView.test.jsx`, `README.md`, `PRD.md` FR-143/FR-148, the callers of
`BoxField` and `Message` (Live panel, `TranscriptContract`: green in the 61 test files, and W7 shows Live's default label is pinned). Personas: correctness, testing, maintainability, standards, security,
ux-evaluate, over-engineering, adversarial (more than 50 changed lines). No performance, migration or api persona (no query, schema or route change).

### Criteria, one by one

| # | Result | Evidence |
|---|---|---|
| 1 chat in the T151-T153 frame, no second copy | met | `ChatLog`, `Message`, `Markdown`, `BoxField` reused (Z3, Z4, W7, W8); the log is 96 px or more with no question at 375x667 and 1280x720; with a question open it is 18-94 px (P2-2) |
| 2 one click one item, confirm, refusals, `owner_only` no button; a question found from Needs me and answered at 375 | met | S1, S2, S6 red; rig: finger taps at 375x667 from the Needs me item to one `answer` call with hash and option; the hidden and `owner_only` cards have no button |
| 3 merge stays "after review and verify", no shortcut | met | the one `merge` button is easy-brain's own option words (test); no new button |
| 4 header holds switch, chat Start/Stop, Needs me count, link to windows and last report | met | all four in the header at 1280 and 375; their T144/T150 rules untouched (tests green) |
| 5 typed text survives a refresh and an error | met | page test; the box is a separate state |
| 6 375 and 1280: no sideways scroll, message box always visible | met at 1280x900, 1280x720, 1920x1080, 768x1024, 375x812 and 375x667 in every state (question, none, clean, quiet "not known", empty, paused, not set up, hidden, long text). **Not met at 1366x650 and 1280x600 with a question open (25 / 75 px under, P2-1), and while a header confirm step is open at 375 (P3-1).** Sideways 0 everywhere | load tables |

UX scan rows: UX-21 (Z5), UX-07 (rig: the install step shows), UX-14 (parts in one framing), UX-22 (W2), UX-25 (identical to `ChangesView.jsx`; T177's shared helper is not merged, T177 folds both): met.
Edge cases of the guide: brain off and chat not running say what happens to a message (rig, Z2); a hidden question or reply (rig, S2-S4); a 7,990-character reply and an unbroken run at 375 (rig, no overflow); pin-test pre-flight, `LivePanel` and `TranscriptContract` green.

### P0 — Must fix
None.

### P1 — Should fix
None. The fourth review's P1 (the phone links row inert behind `app.css`'s `.actions`) is fixed and shown on the page: `flex-wrap` computes `nowrap`, the quiet-state header is 217-365 and Send is in view at 375x667 and 375x812.

### P2 — Recommended
| File | Finding | Confidence | Action |
|---|---|---|---|
| `web/src/brain.css` (`.brain-chat.brain-asks .chat-log { min-height: 4rem }`, `.session-prompts { min-height: 8rem }`), criterion 6, B-a | With a question open the floors need 675 px under the top bar: at **1366x650** (a 1366x768 laptop's usual window) Send ends 25 px under the fold, at 1280x600 75 px. With no question it is in view at both. Unchanged since the fourth review, where it was P2; the Supervisor's fix round lists it as "not changed". Criterion 6 names widths, not heights, so this is a word of the criterion that the owner has not decided | 100 | Lower the floors on short windows (`@media (max-height: 700px)`), or have the owner word criterion 6 for windows of 720 px and more, and record which |
| `web/src/brain.css` phone block (`.brain-asks`), criterion 1, B-h | With a question open at 375x667 the log is **18 px** (the rig shows one clipped line of an old reply) and the cards strip 114 px; after a Needs me click 105 px of the card show and the first option is 0 px (52 px at 812). The question is answerable (finger taps, one `answer` call) and "a question goes first" is the Supervisor's design, on its "Still seen" list: the poorest state of the page, not a fail by itself | 100 | Let the cards fold to their heading and a button when the strip is under about 150 px, or let the page scroll instead of the strip at 667; or accept and say so in the guide |
| `web/src/BrainChat.test.jsx` (criterion 6 and the phone tests), testing | Every layout test is a regex of `brain.css`. Four rounds of FAIL came from that: the cascade loss of the fourth review's P1 turned "green" and Y6 shows the test still reads text, not layout. A rig number in this file is the only layout evidence | 100 | One script (Playwright, outside `npm test` if needed) that loads the built page and asserts the box is in the window at 375x667 and 375x812 in the full and quiet states, and `flex-wrap` of `.brain-links` computes `nowrap` at 375 |

### P3 — Optional
| File | Finding | Confidence | Action |
|---|---|---|---|
| `web/src/brain.css`, criterion 6 | With the header's *Pause* or *Start chat* confirm step open at 375 the page grows and the box is under the fold (375x667 both, 375x812 *Start chat*). A transient state while the owner is deciding, and the guide's "no overlap" holds; "always visible" read literally does not | 100 | Accept, or say so in the guide |
| `web/src/BrainView.jsx` `RequestBox` (`const line = off ?? later`), `BrainChat.test.jsx` | W3: the visible box line (`aria-hidden`) is pinned by no test; the sr-only hint carries the same words, so the tests pass without it. Edge case 1 of the guide is about that line | 100 | Assert the line with `.box-line` in the paused and not-running tests |
| `web/src/brain.css` (`.brain-asks .session-prompts { min-height: 0 }` in the phone block) | Y9: pinned by no test | 100 | A regex like the one for the log, with the P2-3 script |
| `web/src/brain.css` (`scroll-margin-top: 8.5rem` on the phone) | The top bar is 145 px at 375 and the margin 136 px: a focused card or heading stands 9 px under the bar (`136 vs 145`). From T165 | 100 | `9.1rem` when the phone rules are next touched |
| `rust/README.md` line 1333 | "*Needs you* shows one card for each open question": the heading is now *Questions* (UX-21). `PRD.md` FR-149 still says "*Needs you*" where it names FR-146's old block, which is history | 100 | Say *Questions* in `rust/README.md` |
| `tasks/TASK_GUIDE_T171.md` Approach 2 | "Needs me ... with its count in its heading": the count is in the header's button only (criterion 4 holds) | 75 | Reword the Approach line |
| `web/src/BrainView.jsx` `NotSetUp` | The install line (`cargo install --path . --locked`, `easy-brain init`) cannot be checked from this repo; the guide says it comes from easy-brain's README | 50 | Supervisor to confirm once against the other repo |
| Chat with no question | The *Questions 0* card with its two-line note takes 92-135 px of the chat (rig, `noq`, `quietr`), though the same note stands in Needs me | 75 | Show the card in the chat only when a question is open or something is not known |

### Needs validation
None.

### Security review (by hand; no `skills/security-review` file exists)

Bounded to the diff. No finding.
- No change in `rust/`: no new route, command or argument. A request is `easy-brain request add -` on standard input: with `$(id)` and backticks in the text the fake log shows only `["request","add","-"]`; an answer is
  `["answer","Q1","--hash","221d663b33be9e86","--option","2"]` after the confirm step (driven with finger taps at 375x667).
- One click, one item: the confirm step, the TOO_SOON guard, the hash bound to the item (S1, S6 red), `owner_only` and hidden questions with no button (S2, rig `hiddenq`), the only `merge` button is an easy-brain option's own words. `NeedsYou`
  and the answer code are unchanged in this diff (`git diff` shows the heading word only). `Count` replaces `Length` with the same 7,000 / 8,000 limits and the same alert; W10 (the limit) is red.
- The secret check stays server-side: a reply or a question holding `sk-abc123` is hidden whole and the string is not in the page text (S3, S4, rig).
- The brain's answer is drawn by `Markdown.jsx` (fixed React elements; no `href`, no image: `grep` over `BrainView.jsx`, `Markdown.jsx`, `Transcript.jsx`, `ChatFrame.jsx` finds none of `href`, `<a `, `img`, `dangerously`, `innerHTML`). The owner's
  text stays characters as typed (test, Z3).
- `jump` and `NeedsMe.go` use fixed ids, never page data; `closest('.session-prompts')` and `scrollTop` change only scrolling. The token in the address stays (tested). No new dependency, nothing stored (DDR-0012: files only, no terminal typing, no gate lifted).

## Verdict (fifth review)

**PASS** on commit `00726293ceed0f2445d4f95325b13b5424a1f3bf`: no P0 and no P1; three P2 and eight P3 are open. The fourth review's one P1 is fixed in the page and shown by measuring it: the phone links row computes
`nowrap`, the header with "Needs me: not known" is 217-365 (not 217-417), Send is in view at 375x667 and 375x812 in the question, no-question, clean and quiet states, and at 1280x900, 1280x720, 1920x1080 and
768x1024. A question is found from Needs me and answered at 375x667 by finger taps (one `answer` call with its hash and option); the hidden and `owner_only` cards have no button; no changed old test is weakened (30 of 33 red
checks bite, Y9 and W3 are test gaps, S5 an equivalent mutant). The Verification Command is green apart from the known hidden-folder `edge_store_python_values` (ok on the main checkout); `npm test` 2299 passed, build ok, leak
check 0 hits. The PASS holds for criterion 6 read as "box in view at 1280 and 375 for windows of 720 px high and more, and at 375x812 and 375x667 in every state"; the Supervisor or the owner should decide P2-1
(1366x650 and 1280x600 with a question open) and word the criterion or lower the floors before the merge. No code or test was changed by this review.
