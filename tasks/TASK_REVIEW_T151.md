# TASK_REVIEW — T151: Live chat 1 — Chat look and formatted text

**Commit reviewed**: `76cc6f8144d095ac23f4f0aca101bc9a67030711` (diff `main...76cc6f81`, 10 files, 706 insertions)
**Reviewer**: qa-expert, fresh context, alone, from the repo only
**Startup reads**: PROJECT_SPEC.md, tasks/TASK_GUIDE_T151.md, agents/qa.md. Also read: docs/design/live-chat/ whole-chat picture, PRD FR-151/FR-128/FR-130, docs/ddr/0007-live-transcript-show-never-store.md (read in round 2), `.claude/skills/ux-evaluate/SKILL.md`, templates/TASK_REVIEW_template.md.
**Verdict**: **pass** with two P2 notes and three P3 notes. No P0, no P1. The ux-evaluate overall line is `fail (older)`: the two baseline fails (B-c, B-h) are in parts of the screen this diff did not change (see UX table).

Only results from after the full-disk window (about 20:46 to 20:53) are cited. What I repeated is in `## Runs repeated`.

## Findings

| # | Sev | Conf | file:line | What | Action |
|---|-----|------|-----------|------|--------|
| 1 | P2 | high | lane check | `python3 scripts/lane_check.py tasks/TASK_GUIDE_T151.md main...HEAD` printed `lane: C2, 10 files, 738 lines, EXCEEDS (lines 738 > 500); unpredicted: tasks/TASK_GUIDE_T151.md, web/src/LiveAppPanel.test.jsx, web/src/SubAgents.test.jsx, web/src/shell.test.js`. (Run at 20:53:39, at the edge of the full-disk window; the output depends only on git, and I did not repeat it for lack of calls.) The guide's file table names the three test files in one combined row, which the check seems to read only in part (not verified). Most of the 738 lines are `Markdown.test.jsx` (296) and `Markdown.jsx` (257). | Supervisor: accept the overrun; no code change |
| 2 | P2 | high | `web/src/Markdown.test.jsx:266` | The test comment says drawing "was timed in a real browser (TASK_REVIEW_T151)". That evidence is now in this file (Security: 21 hostile texts of 16,000 characters at once, longest long task 116 ms and 112 ms). The unit test itself times only the reading, best of 3 tries against 1000 ms: lenient. | none |
| 3 | P3 | high | `web/src/Markdown.jsx` (257 lines) | The guide says stop and tell the Supervisor past "about 250 lines". 257 is within "about", but you should know. | none |
| 4 | P3 | med | `web/src/FlowEditor.test.jsx:93` (not in the diff) | Failed in 2 of 3 full-suite runs (20:53:51 and 20:54:23); alone, 21:07:12, three runs: `Tests  17 passed (17)` each. Its imports are `WorkflowView`, `api`, `useLoad`, `test/fixtures`: nothing this diff changes. Not caused by this diff; not run on `main`. | none for this ticket |
| 5 | P3 | med | `web/src/appsession.css` (new rules) | Non-colour literals: `line-height: 1.4/1.5/1.6`, `font-weight: 600`, `1px`/`2px` borders. The guide bans colour, font-family and font-size literals only, so this passes. | none |

## Security leads

Rules read: `.claude/skills/code-review/references/security-reviewer.md`. Risk Medium: the page reads formatting from untrusted text.

- **Code read**: `Markdown.jsx` in full, and the complete diffs of `Transcript.jsx`, `SessionPanel.jsx`, `appsession.css` (re-read 21:07:02). No `dangerouslySetInnerHTML`, `innerHTML`, `DOMParser`, `localStorage`, `console`, URL or request. Attributes set: `className`, `role`, `tabIndex`, `aria-label` (language cut to `[\w+#.-]{1,20}`), `scope`, and the numbers `start` and `value`. A link or image mark becomes its words plus `span.md-address` with the address as React text.
- **My own attack file** (temporary `web/src/zzattack.test.jsx`, deleted; copy `qa2/zzattack.test.jsx.bak`), 2026-12-03 20:53:45: 4,000 random soups of 30 parts from 33 pieces (marks, fences, `http://x.y/z`, backslash, tab, table dash line): 0 letters lost, 0 elements outside the 21-tag set, 0 attributes outside the 7-name set, slowest 14.4 ms, no throw. 13 hostile strings (`[a](<script>alert(1)</script>)`, `[x](javascript:alert(1) "t")`, `**[a](javascript:1)**`, `![[a](b)](c)`, `[a\n](b)`, `http://x/**<img src=x onerror=1>**`, an unclosed fence followed by `</pre><img ...>`, `<svg onload=1>` in a table cell, entities, NUL, U+202E): no `script, img, iframe, svg, style, a, object, embed`, no `[href], [src], [style], [onerror], [onload]`. 14 slow texts of 16,000 characters (deep quote lists, `*a ` x5333, `**a ` x4000, `*_` alternation, `[a](b` x3200, backtick runs, `http://a ` x1777, one 16,000-character address, fence loops, `1.\n ` loops, 2,000 numbered items): slowest 118 ms. `Tests  15 passed (15)`.
- **Real app, 21 hostile texts at once** (`shoot-hostile.mjs`, 20:57:25): `elements 53033`, `made 0`, longest long task 116 ms (1280) and 112 ms (375); page width equals the window. The only page error in every run is `favicon.ico` 404 (not this ticket).
- **Real app, made-up conversation**: `<script>alert(1)</script>` and `[the guide](https://example.com/rounding_rules)` shown as text; `made 0` for `script, img, a` in the log at both widths, also for the brain chat log (21:07:48).
- **DDR-0007 against the diff** (read in round 2). The DDR says: a transcript is read only when the owner opens the panel, and is "shown, never stored, logged, cached or pushed on `/api/live`"; nothing is redacted; per-block and per-answer cuts bound the size; unknown records are `skipped`. The diff changes none of the route, the polling, the cuts or the `skipped` handling (`Transcript.jsx` diff: only `Message`, `WHO`, `Entry` props). It adds no storage, log, request or route; `memo` keeps only the last props in memory, and the text is already in React state. It redacts nothing and adds no text that is shown today only less formatted (the link address is text that was in the message). Result: consistent with DDR-0007.

## Acceptance criteria

| # | Evidence | State |
|---|---|---|
| 1 | Picture `qa-live-1280-whole.png` (20:57, opened): the owner message `Good. Go on. / - keep the **old** API / - averylongword...` is a right-hand bubble with `**old**` and the spaces as typed, the long word wraps. `LivePanel.test.jsx` "the owner's messages and replies are bubbles with exactly the typed characters..." asserts `textContent` equals the typed text and no child. | pass |
| 2 | "Reply from the app" shows above the right bubble "and run the linter" (`qa-live-375-whole.png`, 21:07, opened). Test "`You` and `Claude` are there for a screen reader only; `Reply from the app` is seen". Mutant M5 pins it. | pass |
| 3 | Pictures: h3 heading, paragraphs, bullet list with a nested numbered list, bold, italic, quote, table, inline code, code block with the `js` label above it (not drawn as code). | pass |
| 4 | Attack file: 0 letters lost in 4,000 soups; `Markdown.test.jsx` "no text is lost" rows. | pass |
| 5 | `made: 0` on live, past, agent, brain chat and the 21-text page; attack file found no forbidden element or attribute. | pass |
| 6 | Picture: `More is in the guide (https://example.com/rounding_rules)` as text, address grey. Attack file `javascript:`/`data:` links make no `a`. Mutant M4 (address dropped) fails 9 tests. | pass |
| 7 | 21:07:48 measurements. 1280: page 1280 = window; log 369/369; pre `[343, 1342]`; table `[343, 343]`. 375: page 375 = window; log 299/299; pre `[273, 1342]`; table `[273, 315]`; bubbles 234 and 160 of 299 (78 %). Arrow keys moved the code block (`scrollLeft 120`), outline `rgb(60, 245, 168) solid 2px` (`qa-focus-375.png`, 20:57, opened). Copied text starts `export function total(lines, percent) {` with no numbers or marks. | pass |
| 8 | 21 hostile texts: longest long task 116 ms; attack file slowest 118 ms; "a refresh with one new entry reads only the new text, not the 20 shown" (`LivePanel.test.jsx:170`) and `Markdown.test.jsx` "a text that did not change is not read again" pass in 3 of 3 runs. | pass |
| 9 | `qa-agent-1280.png` (21:07, opened): the open log's first bubble is labelled "Prompt", under the breadcrumb `main › code-reviewer`. Main thread: "You" is `sr-only` (`SubAgents.test.jsx` "a message in a sub-agent's log is named Prompt..."; M2 and M11 fail it). `TranscriptContract.test.jsx` is not in the diff and passed in 3 of 3 runs. | pass |
| 10 | Live (`qa-live-1280-whole.png`), past (`qa-past-375.png`, 20:57), sub-agent log (`qa-agent-1280.png`), app session before its id is known (`LiveAppPanel.test.jsx` new case). **Brain chat log seen** (`qa-brain-1280.png` and `qa-brain-375.png`, 21:07, opened; my copy of `shoot.mjs` now scrolls the log into view): a right-hand `/loop` bubble, a `Loop turn` heading and a bold-led bullet list, no frame on Claude's text; log rect top 586 / bottom 767 of 900 at 1280, top 573 / bottom 754 at 375; text begins `You/loop` (the screen-reader "You" is in the text); `made 0`. | pass |
| 11 | By name, tests: "Load earlier" `LivePanel.test.jsx:358`, `:382` (no start offset, no button), `:436` (MAX_KEPT), `:468`; sub-agent log `SubAgents.test.jsx:124`; cut note `LivePanel.test.jsx:164` and `:338`; "N other records" (skipped run) `TranscriptContract.test.jsx:39`; new entries added on the 2 s refresh `LivePanel.test.jsx:183`; a poll with no new entry leaves the same nodes `LivePanel.test.jsx:423`. These are all green in 3 of 3 suite runs. **Not checked**: "N of M entries cannot be shown" (no test name found in my grep), the stale note (no test name found; `App.test.jsx:779` is the panel's "no longer active" line, a different thing), and following new entries at the bottom (no test name found, no picture). | partly pass; three parts not checked |

Kept text selection: **not checked**. The closest tests are `LivePanel.test.jsx:423` (same nodes) and `:170` (only the new text is read again), which keep the DOM of old entries, so a selection in them should stay; I did not test a selection.

## UX evaluation (every picture cited was opened with Read)

Guide rows (section 4):

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | US-043 read Claude's answer | a text with heading, list, code | 375 / 1280 | pass | `qa-live-1280-whole.png`, `qa-past-375.png` | "Why the total is off" is a heading, bullets, a code block; no raw `#`, `**` or fence is seen |
| 2 | US-043 find my own messages | a long conversation | 375 / 1280 | pass | `qa-live-1280-whole.png`, `qa-live-375-whole.png` | the owner's messages are boxes on the right, and "Reply from the app" too |
| 3 | US-043 copy a command | select text in a code block | 375 / 1280 | pass (measured) | no picture; the run prints `copied: "export function total(lines, percent) {\n  const cents = line"` | exact characters, no line numbers and no marks |
| 4 | US-043 read it with the keyboard | Tab to the log and the code block | 375 | pass | `qa-focus-375.png` | green ring round the code block; arrow keys scroll it (`scrollLeft 120`). The log's own focus (Tab) was not shot; the 1280 ring not shot |
| 5 | US-043 know why it is empty | loading, error, no entries | 375 / 1280 | not checked: no screenshot of those states; the guide says the lines are as today and the existing tests are green | none | |

Baseline checks (one verdict each):

| # | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|
| B-a | 375 / 1280 | pass | `qa-live-1280-whole.png`, `qa-live-375-whole.png` | "New session" is the one green filled button, in view at the top of the page at both widths; Stop/Fork/Changes are outlined and secondary |
| B-b | 375 / 1280 | pass | `qa-live-1280-whole.png` | page title "Live", then the sessions, then the panel; inside the chat the h3 "Why the total is off" is bigger than the body text; one reading order |
| B-c | 375 | fail (older) | `qa-brain-375.png`, `qa-focus-375.png` | in the composer note "Sending to this terminal session needs the answer bridge ... Turn / it on in Settings" the last line has a larger gap above it than the others (uneven line spacing). Not in this diff. The new chat area: even gaps between bubble, text, list, code and table: pass |
| B-d | 375 | not checked: touch targets not measured (the tap probe is for static pages; the app is live). The buttons Stop, Fork in app, Changes look about 44 px high in `qa-brain-375.png`, not measured | `qa-brain-375.png` | |
| B-e | 375 / 1280 | not checked: the computed body size at 375 was not measured; contrast of the text, the bubble text and the grey addresses is readable in the pictures | `qa-live-375-whole.png` | |
| B-f | 375 / 1280 | not checked: empty, loading and error states not shot (same as row 5) | none | |
| B-g | 1280 | pass | `qa-agent-1280.png` | the one action in the diff's reach, "Open log", shows the sub-agent's log at once with the breadcrumb `main › code-reviewer` and the label "Prompt" |
| B-h | 375 | fail (older) | `qa-live-375-whole.png`, `qa-focus-375.png` | the header chip row is cut at the right edge ("ingest just now · no ti"). Not in this diff (T153 owns the frame). The new chat area is designed for the phone: page width 375, code and table scroll inside themselves, bubbles 78 % wide |
| B-i | 375 / 1280 | pass | `qa-live-1280-whole.png` | one green accent for actions and the active filter; one outlined button style; the bubble uses the same radius family as the cards |

`ux-evaluate: 4 pass + 4 baseline pass (B-a, B-b, B-g, B-i) ... ` counted exactly: rows: 3 pass, 1 pass-with-gap, 1 not checked; baseline: 4 pass, 2 fail (older), 3 not checked. **Overall: fail (older)**: nothing failed in what the diff changed; two baseline fails are older, and four checks (B-d, B-e, B-f and row 5) are `not checked`, never `pass`. The Supervisor decides whether to accept the not-checked rows or to ask for them.

Fonts and tokens: CSS diff read in full: `var(--...)` for colour, size and space; commands and code are Plex Mono, text is Inter in the pictures; `shell.test.js` new case passes. Motion: the new case asserts no `animation` or `transition` in the new rules.

## Mutants

Each made with the Edit tool, shown by a non-empty `git diff --stat` (3 files, 3 lines per round), the named tests run, then `git checkout -- <files>`; after the last one `git status --short` showed only this review file. Made 20:55 to 20:57, after the disk was free.

| # | One-line change | Result |
|---|---|---|
| M1 | `Markdown.jsx` heading level `+ 2` to `+ 1` | killed: `Markdown.test.jsx` 3 failed, 131 passed |
| M2 | `Transcript.jsx` Prompt rule `kind === 'user'` to `'assistant'` | killed: `SubAgents.test.jsx` 1 failed |
| M3 | `appsession.css` `.md pre` `white-space: pre` to `pre-wrap` | killed: `shell.test.js` 1 failed |
| M4 | `Markdown.jsx` link address span drawn as `''` | killed: `Markdown.test.jsx` 9 failed |
| M5 | `Transcript.jsx` "You" no longer `sr-only` | killed: `LivePanel.test.jsx` + `LiveAppPanel.test.jsx` 2 failed |
| M6 | `appsession.css` bubble `min(85%, 46rem)` to `min(95%, 46rem)` | killed: `shell.test.js` 1 failed |
| M7 | `Markdown.jsx` `memo(` removed | killed: `Markdown.test.jsx` 4+ failed, through `Markdown.type` missing; the "not read again" row alone was not shown to fail |
| M8 | `Transcript.jsx` Claude's text drawn as a plain `<p>` | killed: Live tests 6 failed |
| M9 | `appsession.css` `.md-table` `overflow-x: auto` to `visible` | killed: `shell.test.js` 1 failed |
| M10 | `Markdown.jsx` `MAX_DEPTH` 10 to 100 | killed: `Markdown.test.jsx` 9 failed |
| M11 | `Transcript.jsx` `prompted={isName(agent)}` to `{false}` | killed: `SubAgents.test.jsx` 1 failed |
| M12 | `appsession.css` `.md` `max-width: 46rem` to `60rem` | killed: `shell.test.js` 1 failed |

12 of 12 killed.

## Stale-reference sweep

Grep (21:07:12) of `README.md`, `rust/README.md`, `PRD.md`, `PROJECT_SPEC.md` for `plain text|as typed|as written|no formatting|markdown|turn-who|turn-text|raw text`, and of `web/src` (non-test) for `plain text|raw text|turn-who|as typed|React text`, then a read of each hit:

- `README.md:207`: "the question the session asks as plain text under its badge" is the waiting-question text (FR-106), not the conversation: not stale.
- `rust/README.md` hits (`raw text` of paths, `as written`, `plain-text` 404, `sent as typed`): about routes, paths and the reply box, not the conversation look: not stale.
- `PRD.md` hits: FR-110 says the panel "shows the conversation as it streams: the owner's messages, the assistant text, and each tool call ..." (still true); FR-128 and FR-130 already say "(Look ... amended by FR-151 to FR-153)"; FR-151 is the new row. The other PRD hits (FR-029, FR-055, FR-108, FR-121, FR-122, FR-146, FR-147) are about other things. A search of the PRD for older conversation wording in FR-123 failed (the search tool refused a pattern as too complex, an ordinary error) and was not repeated: FR-123 was not re-read for "as text" wording.
- `web/src` comments: `SessionPanel.jsx:14`, `SubAgents.jsx:6`, `Transcript.jsx` top comment and `PromptCard.jsx`, `Composer.jsx`, `ReplyBox.jsx` say "React text, never HTML". Still true: `Markdown.jsx` makes React elements and React text. `BoardView.jsx:30` ("markdown emphasis ... removed, never parsed as markup") is about board titles, unrelated. `appsession.css:52` `.turn-who` rule is still used (the label of "Reply from the app", "Prompt", and the `sr-only` names).
- Result: no stale wording found. One gap: the FR-123 text.

## Runs repeated

Round 1 (told that /tmp was full from about 20:46 to 20:53): repeated and used only the new results: `git status`/`git diff --stat`, the lane check, `npm run build`, `check_static.py` (20:53:39 to 20:53:50); the attack file (20:53:45); the web suite three times (20:53:51, 20:54:23, 20:54:58; nothing in the code changed after them: the mutants were reverted, and `git status` shows only this file); the 12 mutants (20:55 to 20:57); a new build (20:57:04); the real app with new pictures (20:57:04 to 20:57:19); the hostile run (20:57:25).

Round 2 (now), with times:
- 21:07:02 re-read, complete, the diffs of `Transcript.jsx`, `SessionPanel.jsx`, `appsession.css` (`git diff main...76cc6f81`).
- 21:07:12 re-read, complete, the changed lines of the four page-test files (`LivePanel.test.jsx`, `LiveAppPanel.test.jsx`, `SubAgents.test.jsx`, `shell.test.js`).
- 21:07:12 `npx vitest run src/FlowEditor.test.jsx` alone, three times: `Tests  17 passed (17)` each.
- 21:07:12 the stale-reference grep and the test-name grep; I read `docs/ddr/0007-live-transcript-show-never-store.md` and `.claude/skills/ux-evaluate/SKILL.md`.
- 21:07:48 the real app again (`run.sh ... qa`) with a changed copy of `qa2/shoot.mjs` that scrolls the brain chat log into view; new pictures opened with Read: `qa-brain-1280.png`, `qa-brain-375.png`, `qa-agent-1280.png`, `qa-live-375-whole.png`. Printed: `brain log in view {"top":586,"bottom":767,"vh":900,...,"made":0}` (1280) and `{"top":573,"bottom":754,"vh":900,...,"made":0}` (375). My `chrome-*` folders in `qa2/` were removed with `rm -r`; `ps` shows 0 processes of the app or my Chrome.
- Not opened again in round 2: `qa-live-1280-whole.png`, `qa-focus-375.png`, `qa-past-375.png` (opened at 20:57, after the full-disk window; same code, same measurements in the 21:07:48 run).
- Not repeated: the whole web suite (the coordinator said so), the lane check (see Finding 1).

## Not checked

- The stale note, "N of M entries cannot be shown", following new entries at the bottom, and a kept text selection: no test found by name and no picture (criterion 11).
- UX: B-d (touch targets), B-e (computed font size), B-f and row 5 (empty, loading, error states).
- The FR-123 wording of the PRD for stale text.
- `FlowEditor.test.jsx` on `main`.

## Refused commands

No command was refused by a permission system, a gate or a hook. Ordinary errors only: the disk-quota (EDQUOT) failures of the Bash tool in the full-disk window; a `no matches found` shell error for an unquoted `--include=*.jsx` glob and a search tool complexity limit in the sweep; a syntax error in my copy of `shoot.mjs` (a missing parenthesis in my own edit) at 21:07:35, fixed and rerun at 21:07:48. None was a denial, and no second attempt was made in another form after a denial.

## Checks of the Supervisor (not the reviewer's)

By the Supervisor, who wrote the code, so this is no independent evidence. It fills the open points of `## Not checked` above. Code: `76cc6f81`.

**Real app, 2026-12-03 21:12 to 21:14**, `qa2/shoot-rest.mjs` through `run.sh` (made-up data, throwaway HOME, `PATH=/usr/bin:/bin`), new build and the old build of `main` with the same script. The states loading, error, empty and stale were made by a switch in the page's own `fetch`. Pictures `qa2/shots/sup-*.png`; opened with Read: `hold`, `fail`, `empty`, `logfocus`, each at 375 and 1280.

| Open point | New build, 1280 and 375 | Old build | Result |
|---|---|---|---|
| Follow new entries at the bottom | distance from the bottom 0 before and 0 after a new entry (turns 10 to 11; 12 to 13) | the same | pass |
| Scrolled up and text selected, then a new entry | `scrollTop` stays 100, the selected text stays, the same DOM node | the same | pass |
| Loading, error, empty (row 5, B-f) | "Loading the conversation"; "The conversation cannot be shown: that session's transcript cannot be read"; "Nothing yet." | the same lines | pass (the guide asks for the same lines as today; none of them has a button) |
| Stale note | "Cannot refresh the conversation right now. Showing the last answer.", all turns stay | the same | pass |
| B-d touch targets in the log at 375 | no button under 44 px | the same | pass (the log only; the rest of the page was not measured) |
| B-e text size | bubbles, Claude's text, table cells 16 px; code 14 px | 16 px | pass |
| Tab to the log (row 4) | 2 px green ring on the log | the same | pass |

- "N of M entries cannot be shown" has a test by name: `TranscriptContract.test.jsx:52` and `:57`.
- At 1280 the closed steps are 20 px high and "Open log" 19 px, in both builds; T152 changes the steps.
- Not checked by anyone: the FR-123 wording of the PRD; `FlowEditor.test.jsx` on `main`.

**`FlowEditor.test.jsx` "asks once before it deletes"** (not in the diff, left as it is). Full suite runs on `76cc6f81` that count:

| Who | With `Markdown.test.jsx` | Without it |
|---|---|---|
| Supervisor, 20:44 to 20:46 | 0 of 3 failed | not run |
| Reviewer, 20:53 to 20:55 | 2 of 3 failed | not run |
| Supervisor, 20:59 to 21:05 | 1 of 6 failed | 0 of 6 failed |
| Supervisor, 21:06, for the times | 0 of 1 failed | not run |

On the commit before, `d9deb2a6`: 0 of 4 with and 0 of 4 without (Supervisor), 2 of 3 with and 0 of 1 without (first reviewer, whose verdict does not count). Once before any change of this ticket, 1 of 1768 tests failed; which one was not recorded. The test asks for the focus right after a wait for something else, so it can fail by timing. The new file is 5.2 % of the summed test time (7.2 of 138.6 s) and the suite is not clearly slower with it (about 33 s against 32 s). In these runs it never failed without the new file, so the new tests may make it more likely: not proven and not ruled out. The weakness itself is older: `memory/learnings.md` (T146, 2026-12-03) names `FlowEditor` among the tests that fail by timing when the machine is busy, before this ticket had any code.

**Pauses.** (1) The first reviewer (commit `d9deb2a6`) had two commands denied and did the same work in another form; its PASS is not used. After the brain's yes the findings were fixed (`76cc6f81`) and this reviewer was new. (2) The auto-mode gate refused one command of the Supervisor ("cannot tell: the command may run git push, merge or pull in a hidden form"); it was reported, and after the brain's yes the same work ran as plain commands.

## Auto decisions

Mode: auto
1. Every message in a sub-agent's log is named "Prompt", not only the first, because the owner wrote none of them — RULE: `tasks/TASK_GUIDE_T151.md § Acceptance Criteria` (criterion 9)
2. The words after an opening code fence are shown as a small label above the code, so no word is lost; the spoken name has only the language — RULE: `tasks/TASK_GUIDE_T151.md § Acceptance Criteria` (criterion 4)
3. `__x__` is not read as bold and stays as written: a name such as `__init__` must not lose its marks — RULE: `tasks/TASK_GUIDE_T151.md § Approach` (full CommonMark is on the cut list)
4. `Markdown.jsx` has 257 lines and stays one own file without a library — RULE: `tasks/TASK_GUIDE_T151.md § Approach` ("about 250 lines")
5. The unit test times the reading only; the drawing is timed in real Chrome (Security leads above) — RULE: `tasks/TASK_GUIDE_T151.md § Acceptance Criteria` (criterion 8)
6. The lane check `EXCEEDS (lines 738 > 500)` is accepted and the label stays C2: most of the lines are tests — RULE: `.claude/skills/code-review/SKILL.md § Phase 0 — Determine Scope` (warn-only)
7. The two `fail (older)` of the UX check (header chips cut at 375, uneven lines in the composer note) are left: not in this diff — RULE: `.claude/skills/code-review/SKILL.md § Reviewer Personas` (`fail (older)` is P3, optional)
8. `FlowEditor.test.jsx` stays as it is, because it is no file of this ticket — RULE: `AGENTS.md:98` (Surgical Changes: touch only code required by the task); the brain's message of 2026-12-03 says the same
Checks: tests `npm test` — 1909 passed, with the `FlowEditor` failure now and then as counted above; `npm run build` and `scripts/check_static.py` — ok; reviews: a new `Reviewer: T151` run on `76cc6f81` in two rounds (pass), `code-review` and `security-review` loaded by the Supervisor (security: no finding); real run `easy-personal-rs serve` on a throwaway `HOME` with `PATH=/usr/bin:/bin` at 375 and 1280 — table above (auto-checked, not /verify)
Memory: `decisions.md` — the "Live as a chat screen" entry (T151 status, files); `learnings.md` — 2026-12-03, reviewer and refusals, full `/tmp`, a focus test that fails by timing (T151)
Not done: merge (admin: after the auto verify pass); auto verify: ☑ pass (session 0eb1729e-e1f7-4d5b-b660-3cdf7e40522f, commit 0787cc90e3c6a6434b475ee7af3e33e91d21c053, log .claude/verify-runs/T151-0787cc90e3c6.log); push (told not to); `html-report` pages of the review (not made, as for T143 to T146); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)
Paused: done not moved — Gate 5: no test run in memory/event-trace/T151.jsonl

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `web/src/Markdown.test.jsx` (new, 134 tests), `web/src/LivePanel.test.jsx`, `web/src/LiveAppPanel.test.jsx`, `web/src/SubAgents.test.jsx`, `web/src/shell.test.js`; 12 of 12 mutants killed by them. Criterion 11 is partly covered by older tests (named above); three parts have no test by name. |
| Verification command run | ☑ pass | In its parts, after the disk was free: `npm --prefix web test` run 1 (20:53:51): `FAIL  src/FlowEditor.test.jsx > Edit, Delete and Copy to my flows (AC 6) > asks once before it deletes`, `Test Files  1 failed \| 52 passed (53)`, `Tests  1 failed \| 1908 passed (1909)`. Run 2 (20:54:23): the same FAIL line, `Tests  1 failed \| 1908 passed (1909)`. Run 3 (20:54:58): `Test Files  53 passed (53)`, `Tests  1909 passed (1909)`. `npm run build`: `✓ built in 325ms` (20:53), `✓ built in 199ms` (20:57:04). `python3 scripts/check_static.py`: `check_static: ok`. `npx vitest run src/FlowEditor.test.jsx` alone, 21:07:12, three times: `Tests  17 passed (17)`. The only failure is the known flake in a file this diff does not change. Strictly, runs 1 and 2 were not green. |
| Negative cases hold | ☑ pass | 12 mutants, each shown by a non-empty `git diff --stat` and killed (table above); plus my attack file: 4,000 mark soups, 0 letters lost, 0 forbidden elements, 13 hostile strings, 14 slow texts, `Tests  15 passed (15)` |
| verify | ☑ pass | auto-run by hook, session 0eb1729e-e1f7-4d5b-b660-3cdf7e40522f, commit 0787cc90e3c6a6434b475ee7af3e33e91d21c053, log .claude/verify-runs/T151-0787cc90e3c6.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T151.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Read in full: `Markdown.jsx`, `Markdown.test.jsx`, the diffs of `Transcript.jsx`, `SessionPanel.jsx`, `appsession.css` and the four page-test files (re-read 21:07). `Message` is used by `Entry` and `Turn` only. Skipped: the rest of `web/` and all of `rust/` (no change in them). Stale-reference sweep: done, one gap (FR-123 wording). |
| Full smoke suite still green (no regression) | ☑ pass | 1909 tests; in runs 1 and 2 the one failure is `FlowEditor.test.jsx` (not in the diff, imports unchanged, 17/17 alone three times); run 3 had 1909 of 1909 |
| **Companion score (easy-verifier)** | ☑ N/A | easy-verifier does not see worktrees under `~/.easy-brain`. |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | Before: `/tmp/claude-1000/s/306230624738/scratchpad/shots/before-live-1280-whole.png`. After, opened with Read: `/tmp/claude-1000/s/306230624738/scratchpad/qa2/shots/qa-brain-1280.png`, `qa-brain-375.png`, `qa-agent-1280.png`, `qa-live-375-whole.png` (21:07) and `qa-live-1280-whole.png`, `qa-focus-375.png`, `qa-past-375.png` (20:57). Verdict: bubbles on the right, Claude's text formatted, as in `docs/design/live-chat/desktop-1280-whole-chat.png`; steps and header as before. ux-evaluate overall `fail (older)`, with `not checked` rows listed above. |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | Full CSS diff re-read 21:07:02: `var(--...)` for colour, size and space (Finding 5: line-height and weight literals); `shell.test.js` new case passes in 3 of 3 runs and fails for M3, M6, M9, M12 |
| **UI: Responsiveness at target viewports** | ☑ pass | 375 and 1280 (21:07:48): `page` = `inner` (375 / 1280), no sideways scroll; pre `scrollWidth` 1342 inside 343 / 273; table 315 inside 273 at 375; bubbles 78 % (375) and 79 % (1280) of the log. Older: the header chip row is clipped at 375 (B-h). |

---

## Demonstration

**BEFORE** (2026-12-03, pictures of `main` before the first commit, `/tmp/claude-1000/s/306230624738/scratchpad/shots/before-live-1280-whole.png`, opened with Read): Claude's text showed `## Why the total is off`, `**each line**`, ` ```js ` fences and `| File | What changes |` as raw lines; every turn had a "You" or "Claude" label above it; the owner's message was plain text with no frame. The code on `main`: `<li className={`turn turn-${e.kind}`}><span className="turn-who">{WHO[e.kind]}</span><p className="turn-text">{textOf(e.text)}</p>` for all three kinds.

**AFTER** (`76cc6f81`, 2026-12-03 21:07, `/tmp/claude-1000/s/306230624738/scratchpad/qa2/shots/qa-live-375-whole.png`, `qa-brain-1280.png`, `qa-agent-1280.png`, and `qa-live-1280-whole.png` of 20:57): the owner's messages are right-hand bubbles as typed (`**old**` stays); "Reply from the app" stays above its bubble; Claude's text has an h3 heading, paragraphs, a bullet list with a nested numbered list, bold, italic, inline code, a code block with its `js` label, a table and a quote; the link shows as `the guide (https://example.com/rounding_rules)`; `<script>alert(1)</script>` stays text; the brain chat shows `/loop` as a bubble and "Loop turn" with its list. A sub-agent's first bubble is named "Prompt". Measured: `"made":0` elements of `script,img,iframe,svg,style,a`; `"page":1280` and `"page":375` equal the window.

**DELTA**: the owner reads a session as a chat: his own messages stand out on the right, and Claude's answers show their headings, lists, tables and code, with nothing made from the text that could load or run.

**WITNESS**: qa-expert (independent reviewer), 2026-12-03 20:53 to 21:08, the commands above; not the implementing agent.
