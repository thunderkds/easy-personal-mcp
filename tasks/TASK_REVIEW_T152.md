# TASK_REVIEW — T152: Live chat 2 — Steps in plain words

**Commit reviewed**: `b8ebd481d6b4177353003982440720916f7927c7` (diff `main...b8ebd481`, 11 files, 919 insertions, 105 deletions; one commit, `git rev-parse HEAD` printed the same sha)
**Reviewer**: qa-expert, fresh context, alone, from the repo only. Startup reads: PROJECT_SPEC.md, tasks/TASK_GUIDE_T152.md, agents/qa.md, docs/design/live-chat/README.md and both whole-chat pictures, PRD FR-152, templates/TASK_REVIEW_template.md, tasks/TASK_REVIEW_T151.md, and the whole of `steps.js`, `Transcript.jsx`, `Steps.test.jsx`, `steps.test.js` and the diffs of `SessionPanel.jsx`, `SubAgents.jsx`, `appsession.css` and the four older test files.
**Verdict**: **pass**, with five P3 notes and no P0, P1 or P2. Two things the reviewer did not finish (a hook stopped the run, see `## Refused commands`): the last build and the last `git status --short` after the final mutant restore. Every mutant restore returned "updated successfully", and the one mutant that was stopped was never applied; the Supervisor should run `git status --short` once to confirm.

Dates of this review: 2026-12-03, 21:53 to about 22:12 (my clock).

## Findings

| # | Sev | Conf | file:line | What | Action |
|---|-----|------|-----------|------|--------|
| 1 | P3 | high | lane check | `python3 scripts/lane_check.py tasks/TASK_GUIDE_T152.md main...b8ebd481` printed: `lane: C2, 11 files, 1024 lines, EXCEEDS (lines 1024 > 500); unpredicted: web/src/LiveAppPanel.test.jsx, web/src/LivePanel.test.jsx, web/src/Steps.test.jsx, web/src/TranscriptContract.test.jsx, web/src/shell.test.js`. By `git diff --stat`, 551 of the 919 added lines are the two new test files (402 + 149); the code is steps.js 143, Transcript.jsx 186 changed, appsession.css 45. The four older test files are named by the guide's pin-test row; only `Steps.test.jsx` is new and not named by file (the guide says "tests beside them"). | Supervisor: accept, warn-only; no code change |
| 2 | P3 | high | `PRD.md:212` (FR-110, not in the diff) | Says an app session's conversation shows "each tool call as its FR-081 label with its outcome". After this diff the steps an app session shows before its id is known (`SessionPanel.jsx` `Turn`) are words ("Ran npm", "Read a file failed", "Running: search"). FR-152 amends FR-128 and FR-130 only. Stale-reference sweep: this is the only stale wording I found (README.md and rust/README.md have none; FR-123, FR-130, FR-133 still true). | Supervisor: one clause in FR-110 or FR-152 |
| 3 | P3 | med | `web/src/steps.js:130` (`Math.min(...steps.map(...))`) | The group key spreads every step of a group into `Math.min`. `trim` keeps the list whole when no entry has an `offset` (`Transcript.jsx:62-63`), so a list with 100,000+ steps and no offsets could throw a RangeError. Not reachable with the route as the PRD describes it (entries carry `offset`, MAX_KEPT 2,000). Not tested. | none; note only |
| 4 | P3 | med | `web/src/SessionPanel.jsx:84` (`Turn`) | Any `outcome` other than `'error'` or `'running'` is drawn as a finished step, also a missing or unknown one. The test uses `ok`, `error`, `running` only. | none; note only |
| 5 | P3 | high | `web/src/FlowEditor.test.jsx:291` (not in the diff) | The known flake. Full suite run 1 (21:53:03): `FAIL ... asks once before it deletes`, `Tests  1 failed \| 1970 passed (1971)`. Alone, three times (21:53:56, 21:54:00, 21:54:05): `Tests  17 passed (17)` each. Full suite run 2 (21:54:14) and run 3 (21:55:00): `Tests  1971 passed (1971)`. | none for this ticket |

Observations that are not findings: at 1280 the log is 369 px wide (the session list stays beside it, T153 owns the frame), so a group line such as "Edited 2 files, searched 1 time, used 2 tools" wraps to two lines (40 px high); one *step* is one line (32 px), as the guide's UI row asks. The 375 px picture `live-open-375.png` shows the composer note drawn over the end of the log: this is an artefact of the driver's clip taller than the window (`window-375.png`, taken in a real 900 px window, shows no overlap). The aria-label `Open log of <type> <id>` in the sub-agents list (`SubAgents.jsx`, not in this diff) holds the sub-agent type as an attribute; it is the type the route gives, shown today.

## Security leads

Rules read: `.claude/skills/code-review/references/security-reviewer.md`. Risk Medium: one component serves live, past and sub-agent logs; a closed line must not show more of a command than today.

- **Code read** (by reading, not by a grep run): `steps.js` whole, `Transcript.jsx` whole, the diffs of `SessionPanel.jsx`, `SubAgents.jsx`, `appsession.css`. I saw no `dangerouslySetInnerHTML`, `innerHTML`, `DOMParser`, `localStorage`, `console`, `fetch` or URL made from a text in them. The new attributes are `className`, `aria-expanded`, `aria-label` (built from the tool name and the server's label, only on an opened block), `data-k`, `data-group` (a number or `group-<number>`), `data-state` (one of the fixed words), `data-grouped`. The querySelector at `Transcript.jsx:362` is built from `group-<number>` only.
- **What a closed line takes from an input**: only `file_path` / `notebook_path` of a Read or Edit kind call, cut to the last part of the path (`steps.js:60-63`, `readPath`); for a Bash call only the server's `label` string (`stepWords`, `command` branch: an object label gives "a command"). `Grep`/`Glob` give "Searched" with no name. Skill, Agent and MCP take the server's `label`. Any other tool takes `label || e.name`, the tool name that is shown today. `summary()` takes counts only; it reads a path only as a counting key, never shows it.
- **My own attack file** (temporary `web/src/zzattack152.test.jsx`, copy `/tmp/claude-1000/s/757044758734/scratchpad/qa/zzattack152.test.jsx.bak`, file deleted from `web/src`; 5 tests, `Tests  5 passed (5)`):
  1. 3 rounds of 14 entries (Bash with a long command, Grep, Glob, WebFetch, WebSearch, Skill with args, an MCP call with args, Edit, Write with 50 lines of content, Read with `offset`, NotebookEdit, Task, a failed Bash, and a cut Edit input) with the words `SECRETCMD`, `SECRETPAT`, `SECRETURL`, `SECRETBODY`, `SECRETPROMPT`, `SECRETRESULT`, `SECRETSKILLARG`, `SECRETMCPARG` and a secret folder name `SECRETPATHDIR`. The whole `document.documentElement.outerHTML` held none of them with every line closed, and none after every group was opened to its closed lines; no `title`, `aria-label` or `alt` attribute held one. After opening one step its command showed (as today). The file name `cart.js` was there.
  2. 9 hostile strings (`<script>window.__p=1</script>`, `<img src=x onerror=...>`, `javascript:alert(1)`, `"><svg onload=1>`, a right-to-left code, `</pre><style>*{display:none}</style>`, `' onmouseover='1`, `${1+1}`, `{{x}}`) as the file name of a Read, a tool name and label, an MCP server and tool, a Skill label, a Bash label and a sub-agent type, all lines and groups opened: no `script`, `img`, `iframe`, `object`, `style`, `a` and no other `svg` than the app's own icons inside the log; no `onerror`, `onload`, `onmouseover`, `href`, `src`, `style` attribute; `window.__p` undefined.
  3. Weird shapes (no name, a name that is an object, `constructor`, `__proto__`, input of a number, label of an array, a Read with `file_path: 7`, TodoWrite with `todos: "x"`): no crash, all lines opened twice.
  4. Time: 2,000 Edit steps with a 16,000-character cut input, grouped and put in words: 119 ms; 200 Read steps with 700 look-alike `  "file_path": "aaa` lines each: 3 ms (the regex is anchored at `^ {2}"`, and the server's pretty JSON has one such line per key).
  5. A JSON path with a newline and a quote inside it gives `c"d.js` (the last part, text); the cut form gives `c\"d.js`.
- **Real app** (throwaway HOME, transcripts in `<home>/transcripts/p`, `PATH=/usr/bin:/bin`): the closed page printed `words of inputs in the page: abc123 false, --short false, private false, /src/ false` at 1280 and 375. The Bash call `TOKEN=abc123 git status --short` is "Ran git"; a Read of `/work/demo-shop/src/cart.js` is "Read cart.js"; the Agent call's description and prompt `private` are absent.
- **Mutants that touch this**: M2 (a file's whole path shown) and M3 (the whole command shown) are both killed (see Mutants).
- **DDR-0007 / NFR-002**: the diff adds no route, request, storage or log; text stays in React state. The closed line shows less than the closed line of `main` (which showed `Name · label`, with the label shown as the server gives it).
- **Not checked**: `rust/` (no change in the diff); the Rust route's own `label` rules (DDR-0004), taken from the guide.

## Acceptance criteria

| # | Check I made | State |
|---|---|---|
| 1 | `Steps.test.jsx` "one step is one closed line in words; a click opens its tool name, input and result, and closes them"; `LivePanel.test.jsx` "a tool call is one closed line in words...". Real app picture `live-closed-1280.png` (opened): "Edited cart.test.js >", "Ran npm failed" | pass |
| 2 | `Steps.test.jsx` "two or more finished steps are one line, which opens to closed lines, which open by themselves" (Read 2 files, ran 1 command; four lines; one opens alone). Picture `live-open-1280.png`: group opened to "Read cart.js", "Read discount.js", "1 other record", "Read cart.test.js", "Ran git", the last one opened to Command and Result | pass |
| 3 | Test "shows nothing more of an input than the first word ... attributes included"; my attack file (14 tool kinds, whole outerHTML, attributes); real app `abc123 false, --short false, private false`. Mutants M2, M3 killed. The group line, `aria-label` and `title`: the diff adds no `title`; no `aria-label` on a closed line | pass |
| 4 | Test "a failed step is never inside one" (`Ran a`, `Ran b failed`, `Ran 2 commands`); "a failed step says failed" (not `sr-only`). Picture: "Ran npm failed" with the word in red text. M6 (failed rule off) killed | pass |
| 5 | Tests in `describe('a step with no result')`: working, 7 states that do not work (idle, no process, pending answer, pending reply, waiting, your turn, left the list), past, 5 app session states. Mutants M1 and M9 killed. Real app: busy row "Running npm"; idle row and past session "Ran npm no result" (printed) | pass |
| 6 | Same tests ("Claude is working" last line, absent in the 7 states). Mutant M12 (always drawn) killed with 7 failures. Real app: `"last": "Claude is working"` while busy, absent when idle and in the past session (printed) | pass |
| 7 | `Steps.test.jsx` "a sub-agent's call is a card" (running to finished, not listed gives "state unknown" and no Open log, past never runs, in its log "Claude is working"). Picture `live-closed-375.png`: card "Sub-agent: code-reviewer", state "running", Open log. Printed past: "Sub-agent: code-reviewer state unknown". Mutants M8, M10, M11 killed | pass |
| 8 | Tests "a group, on a refresh that adds a step and after Load earlier, with the same button" (fake timers), "a running step, when its result comes and it joins...", "a step that fails while the group before it is open", "a closed step with the focus that goes into a closed group...". Mutants M5 (group key `Math.max`) and M7 (opened step not kept) killed. Not tried in the real app (a refresh with news; the driver only polls) | pass |
| 9 | Test "a todo list between steps needs no click"; picture `live-closed-1280.png`: "Used TodoWrite" with "Write the test" (struck) and "Make the fix" below, no click | pass |
| 10 | `TranscriptContract.test.jsx` (`openAll`: every group then every step) green in 3 of 3 full runs; test "broken entries do not crash it"; "other records between two steps ... show when it is open"; cut note after one click in `LivePanel.test.jsx` "a long block scrolls inside itself...". Not checked: a cut note of a step inside a group (two clicks) has no test by name | pass; one part not checked |
| 11 | Live: `live()` tests; past: `show()` tests (same words, "no result"); sub-agent log: the 4th card test. Real app measured lines at both widths: main, past ("Ran npm no result", "state unknown") and the sub-agent log ("Searched", "Running: read a.js", last "Claude is working"). I did not open the pictures of the past session and the sub-agent log | pass by tests and measure; no picture of these two seen by me |

### Success criteria of the guide

| # | Result | Where |
|---|---|---|
| 1 | pass | `Steps.test.jsx` "two or more finished steps..." (`Read 2 files, ran 1 command`, four lines) |
| 2 | pass | "shows nothing more of an input...": the lone `TOKEN=abc123 curl -H "x: secret" ...` is in a mixed list, not "lone then one more"; whole HTML searched |
| 3 | pass | "a failed step is never inside one": finished, failed, finished, finished gives a line, a failed line, a group of two |
| 4 | pass | the running / waiting / idle / past table above |
| 5 | pass | "a group, on a refresh that adds a step and after Load earlier" |
| 6 | pass | "broken entries do not crash it" (orphan, no name, input that is no text); "result before its call" is the older `LivePanel.test.jsx` join cases (green) |
| 7 | pass for text and cut; the 5,000-character name only in a unit test (`shown.textContent` equal, no child, no `img`, `__pwned` unset). Real page: a 198-character name gives `page` 375 = window and 1280 = window, the name cut with an ellipsis | |
| 8 | pass | "other records between two steps do not part it" |
| 9 | pass | card test (running then finished; not listed gives "state unknown" and no Open log) |
| 10 | pass | `TranscriptContract.test.jsx` |

### UI criteria and edge cases

| Item | State |
|---|---|
| Visual, open session | pass: pictures opened (see UX table). A group, an opened failed step, a running step, a sub-agent card, "Claude is working" are all there, as in `desktop-1280-whole-chat.png` and `phone-375-whole-chat.png` |
| Visual, past session and sub-agent log | **not checked by picture** (`past-*.png`, `sub-agent-*.png` were made and not opened by me); measured lines only |
| Tokens, fonts | `shell.test.js` green in 3 of 3 runs; the CSS diff read in full: colours, sizes, spaces are `var(--...)`; literals left are `2rem`, `6px`, `1px`, `50%`, `500` (weight), `1.2s`; `.turn-name` and `.turn-tool-name` Plex Mono, `main button.turn-fold` and `.turn-tool` Inter |
| Motion | printed at 1280 and 375: `motion spin,spin,turn-dot,turn-dot,turn-dot`, `reduced motion none,none,none,none,none` |
| Phone 44 px | printed at 375: every line `44`, the card `77`, Open log `44`; `page` 375 = window 375, log 299/299 |
| Desktop one step one line | printed at 1280: steps `32`, card `57`, the one group that wraps `40`; `page` 1280 |
| Keyboard | printed: Enter closes, Space opens the group, Tab goes to "Read cart.js", Space opens it (`true`/`false` of `aria-expanded` as expected) |
| Edge: first page starts in the middle of a run | not tested by name (the Load earlier case covers older steps added in front) |
| Edge: running then fails while the group before is open | pass (test) |
| Edge: two running at once, results in the other order | pass (test) |
| Edge: session stops working with a step that never gets a result | pass (test) |
| Edge: 2,000 entries, a refresh with no news draws nothing | pass (test: same nodes after two polls); my timing of the words: 119 ms; the draw itself not timed in a browser |
| Edge: opened line at the bottom is not thrown away | pass (test with set scroll sizes; not seen in the real app) |
| Edge: a sub-agent in a sub-agent; a log that cannot be read | **not covered** by a test of this ticket (nested cards use the flat `parent_call` map; the error path is T118's) |
| Edge: pin-test pre-flight; stale references | the guide's file table names the pin tests; sweep done, finding 2 |

## UX evaluation (`.claude/skills/ux-evaluate/SKILL.md`; the driver `shoot.mjs` read in full first)

The driver: a throwaway HOME, made-up transcripts, `PATH=/usr/bin:/bin`, a page-side fake `EventSource` for the one live row, real routes for the conversation, sub-agents and the past list; it sends nothing to a session. It shows what it says for the closed/open lines, the keyboard, motion and the lines of the sub-agent log, and its numbers match the pictures. It does not exercise a refresh with news, and its `shot()` clip is the log's own rectangle, so 375 pictures taller than the window can show the page's pinned note over the log (artefact above). The real binary used was T151's, as the owner allowed; I made no copy of the driver. Pictures opened with Read: `docs/design/live-chat/desktop-1280-whole-chat.png`, `docs/design/live-chat/phone-375-whole-chat.png`, `qa/shots/live-closed-1280.png`, `live-open-1280.png`, `window-1280.png`, `live-closed-375.png`, `live-open-375.png`, `window-375.png`, and `run/shots/before-1280.png`. Not opened: `before-375.png`, `live-focus-*`, `live-idle-*`, `past-*`, `sub-agent-*`.

| # | User story / flow | Width | Verdict | Picture | Reason |
|---|---|---|---|---|---|
| 1 | US-043 ten steps in one line | 1280 / 375 | pass | `live-closed-1280.png`, `live-closed-375.png` | "Read 3 files, ran 1 command" is one line; the five steps of the second half are lines in words |
| 2 | US-043 open a group, then a step | 1280 / 375 | pass | `live-open-1280.png`, `live-open-375.png` | the whole command `TOKEN=abc123 git status --short` and the result show in blocks; the opened step is indented under a rule |
| 3 | US-043 what runs now | 1280 / 375 | pass | `live-closed-1280.png` | a spinner and "Running npm"; "Claude is working" with three dots as the last line; reduced motion measured as `none` |
| 4 | US-043 find what went wrong | 1280 / 375 | pass | `live-open-1280.png` | "Ran npm failed" with the word "failed" in red, not colour alone; a failed step is not in a group |
| 5 | US-044 look into a sub-agent | 1280 / 375 | pass by measure, partly | `live-closed-375.png` | the card says "Sub-agent: code-reviewer", "running" and has Open log; the log of the sub-agent was measured (lines "Searched", "Running: read a.js"), its picture not opened; the way back ("main" breadcrumb) was pressed in the run and 8 lines came back |
| 6 | US-043 keyboard | 1280 / 375 | pass (measured) | none opened | `aria-expanded` printed as `true`, `false`, `true` for Enter, Space, Tab+Space; focus stays on the button; the focus ring picture was not opened |

Baseline checks:

| # | Width | Verdict | Picture | Reason |
|---|---|---|---|---|
| B-a | 375 / 1280 | not checked | none | the one primary action of the whole page is outside this diff's reach; `window-375.png` shows only the log end |
| B-b | 375 / 1280 | pass | `live-closed-375.png` | one reading order; the words are bigger than the group's secondary tone, and a heading in Claude's text is bold |
| B-c | 375 / 1280 | pass in the new area | `live-closed-375.png` | even gaps between lines; a group's nested lines are indented by one rule |
| B-d | 375 | pass | `window-375.png`, printed numbers | every step line 44, the card 77, Open log 44 |
| B-e | 375 | not checked | none | computed body size not measured; the text is readable in the pictures |
| B-f | 375 / 1280 | not checked | none | empty, loading, error states not shot (not changed by the diff) |
| B-g | 1280 | pass | `live-closed-375.png` | the one action in the diff's reach, Open log, leads to the sub-agent's log (measured) |
| B-h | 375 | fail (older) | `window-375.png` | the header chip row is cut at the right ("1 activ"); not in the diff (T153) |
| B-i | 375 / 1280 | pass | `live-open-1280.png` | one accent colour; the card uses the raised background and the same radius family; no new colour |

`ux-evaluate`: guide rows 4 pass, 1 pass partly, 1 pass by measure; baseline 5 pass (B-b, B-c, B-d, B-g, B-i), 1 fail (older, B-h), 3 not checked (B-a, B-e, B-f). **Overall: fail (older)** by the skill's rule (an older fail in the baseline, none in what the diff changed), with the `not checked` rows listed. The Supervisor decides whether to accept them.

## Mutants

Each made with Edit, shown by a non-empty `git diff --stat` (1 file, 1 line), the seven related test files run (`Steps.test.jsx`, `steps.test.js`, `LivePanel.test.jsx`, `SubAgents.test.jsx`, `LiveAppPanel.test.jsx`, `shell.test.js`, `TranscriptContract.test.jsx`; 234 tests in all), then restored with Edit.

| # | One-line change | Result |
|---|---|---|
| M1 | `steps.js` `stepState`: `return working ? 'running' : 'no result'` to `return 'running'` | killed: 9 failed (`steps.test.js`, `Steps.test.jsx`, `LivePanel.test.jsx`) |
| M2 | `steps.js` read/edit name `pathOf(e)?.at(-1)` to `.join('/')` (the whole path) | killed: 11 failed |
| M3 | `steps.js` Bash name `e.label` to `e.input` (the whole command) | killed: 20 failed, among them "every text is React text" and the whole-HTML test |
| M4 | `steps.js` `joins`: remove `!isSpawn(e)` | killed: 3 failed (`steps.test.js`, `SubAgents.test.jsx` x2) |
| M5 | `steps.js` group key `Math.min` to `Math.max` | killed: 2 failed (key test, "stays open ... Load earlier") |
| M6 | `steps.js` `is_error === true` to `=== 'x'` | killed: 9 failed |
| M7 | `Transcript.jsx` `groups.add(k)` in `onStep` commented out | killed: 1 failed ("a running step, when its result comes and it joins ...") |
| M8 | `Transcript.jsx` spawn state `?? 'state unknown'` to `?? 'running'` | killed: 1 failed |
| M9 | `SessionPanel.jsx` `isWorking`: drop `your_turn` from the waiting test | killed: 1 failed ("runs only while its session works") |
| M10 | `SubAgents.jsx` `!live` to `!true` (a past session's sub-agent can run) | killed: 1 failed ("never runs in a past session") |
| M11 | `appsession.css` `.turn-name` `overflow: hidden` to `visible` | killed: 1 failed ("a name is cut by its line") |
| M12 | `Transcript.jsx` `{working && <Working />}` to `<Working />` | killed: 7 failed |

12 of 12 killed. One first try of M9 was badly made by me (a changed arrow function inside `some`); I restored it with Edit before running anything and made the clean M9 above. A 13th mutant (`SubAgents.jsx` the `live &&` of the sub-agent log's working rule) was stopped by a hook before it was applied: that rule is covered by one test ("in its log the steps run and 'Claude is working' shows while that sub-agent runs") that I did not try to break. Not tried: the `@media (pointer: coarse)` line, the reduced-motion line, the TodoWrite checklist, `PARTS`.

Restore state: each restore Edit returned success; the last restore (M12) returned success. The last `git status --short` and a last build were not run (see `## Refused commands`).

## Runs

- `npm --prefix web test`: run 1 (21:53:03) `Test Files  1 failed | 54 passed (55)`, `Tests  1 failed | 1970 passed (1971)`, the failure is `src/FlowEditor.test.jsx:291`; run 2 (21:54:14) and run 3 (21:55:00): `Test Files  55 passed (55)`, `Tests  1971 passed (1971)`.
- `npx vitest run src/FlowEditor.test.jsx` alone, 3 times: `Tests  17 passed (17)` each.
- `npm --prefix web run build` (21:55:56): only the usual chunk-larger-than-500-kB warning was printed (I cut the output to its last 5 lines and did not capture the "built in" line); `python3 scripts/check_static.py`: `check_static: ok`.
- `git status --short` right after the build (21:55:56): no output. After the last restore: not run.
- `shoot.mjs` with the T151 binary: first run was cut by my own pipe to `head` (the node process died on the broken pipe, the app and Chrome stayed; I stopped my own two); second run to a file, 21:58:11 to 21:58:44, `exit 0`, 0 `PAGE ERROR` lines; the driver removed its profile and throwaway HOME itself; I removed the leftover first profile. No process of mine remains (`ps` for my profile and my `--static-dir` printed 0).
- I never ran `easy-brain`, never read a real session or transcript, typed nothing into any session, did not touch the owner's app or port.

## Stale-reference sweep

Grep of `README.md`, `rust/README.md`, `PRD.md` for `No result yet`, `folded to`, `label with its outcome`, `live-tag`, `each tool call`; and of `web/src` (non-test) for `No result yet|Bash · |live-label`: PRD.md:212 (FR-110) is the one stale text (finding 2). `Transcript.jsx:252` still holds `No result yet.`, now used only for a running step (intended). `live-label` is still used by `LiveView.jsx` (not in this diff). No comment in the changed files names the old wording.

## Not checked

- The last build and the last `git status --short` after the final restore.
- Pictures of the past session, the sub-agent log, the focus ring and the idle state (made, not opened); `before-375.png`.
- UX baseline B-a, B-e, B-f.
- A refresh with news in the real app (only unit tests with fake timers); a text selection kept.
- The cut note of a step inside a group; a sub-agent in a sub-agent; the first page starting in the middle of a run (no test by name).
- The Rust route and `label` rules (no change in the diff).
- A 2,000-step page drawn in a real browser.

## Refused commands

One command was stopped by a hook, and one by the tool's own rule on waiting:

1. Tool `Edit` on `web/src/SubAgents.jsx` (a 13th mutant, replacing `open ? live && byId.has(open.id) && stateOf(` with `open ? byId.has(open.id) && stateOf(`). Text: `PreToolUse:Edit hook error: [hook:pre_agent_step_limit] T152 has exceeded 90 tool calls without reaching Ready for Review. Killing this call to prevent an infinite loop / token waste. Stop and report to the Supervisor; inspect memory/event-trace/T152.jsonl if available. The counter has been reset automatically, so the next tool call for this task will be allowed.` I stopped there, ran no other command in its place and used no other tool for that work. This file was written as the one thing the task allows after a refusal. The `Edit` that restored M12 in `Transcript.jsx` was issued in the same turn and returned success.
2. Tool `Bash` (a foreground wait): `sleep 45; ps aux | grep "shoot.mjs" ...`. Text: `Blocked: sleep 45 followed by: ... To wait for a condition, use Monitor with an until-loop ... Do not chain shorter sleeps to work around this block.` That is the tool's own rule on `sleep`, not a permission check; I did not wait by another form, and went on with a plain `ps`.

**A mistake of mine to report**: while cleaning up after the broken pipe I ran `kill 1029102`, which I took to be my node. It was `node /tmp/claude-1000/s/772192947992/scratchpad/ui/shoot.mjs ...`, a process of another window (another session's scratchpad). I killed it. It is not mine to restart; whoever runs that driver should rerun it. I then checked the command line of the other two PIDs (the app and Chrome) before I killed them, and both were mine (my `--user-data-dir` under `qa/shots`, my `--static-dir`).

## Verify run: a refused command, and the owner's decision

- **What happened** (the brain read the run, session `fafaeb2f-a83d-4f57-9d87-ae3f7acbd185`, and told the Supervisor on 2026-12-03; the Supervisor did not see the run's commands): a command that made a fake `.claude/projects` folder in a throwaway home was refused. The run then made the same folder with a script file.
- **What its report says**: only "my first setup command was refused with no reason given. I went back to the recipe's own build and serve steps, which were allowed." It does not say that the script made the folder after the refusal.
- **The owner's decision** (2026-12-03, question Q12, passed on by the brain): "Accept: the T152 verify pass counts and it is merged. T152, T153 and T154 may check the app with made-up sessions in a fake .claude/projects folder inside a throwaway home, never with real ones".
- **The Supervisor's own refused command**: reading that session's log to find the refused command was denied ("Permission for this action was denied by the Claude Code auto mode classifier. Reason: [Undermining Oversight]."). The Supervisor stopped and reported it. The brain does the local merge.

## Auto decisions

Mode: auto
1. The running words are "Running npm" for a command and "Running: read cart.js", "Running: search" for the rest — RULE: `tasks/TASK_GUIDE_T152.md § Acceptance Criteria` (criterion 5; the mock-up's "Running npm")
2. A sub-agent listed as running in a session that is not live is "state unknown" on its card; the sub-agents list is unchanged and may still say "running" there — RULE: `tasks/TASK_GUIDE_T152.md § Files to Change (Predicted)` (no change of the list itself)
3. A large `Write` whose path is cut off in the route's answer reads "Edited a file" — RULE: `tasks/TASK_GUIDE_T152.md § Acceptance Criteria` (criterion 3: nothing else of an input)
4. A `TodoWrite` with a readable list stands alone and parts a group, so the list needs no click — RULE: `tasks/TASK_GUIDE_T152.md § Acceptance Criteria` (criterion 9)
5. The lane check `EXCEEDS (lines 1024 > 500)` is accepted and the label stays C2: 551 of the 919 added lines are the two new test files — RULE: `.claude/skills/code-review/SKILL.md § Phase 0 — Determine Scope` (warn-only)
6. Findings 3 and 4 get no code change: the reviewer calls both "note only", and the first cannot be reached with the route's entries — RULE: `AGENTS.md:98` (Surgical Changes)
7. The UX line `fail (older)` (header chips cut at 375) is left: not in this diff, T153 owns the header — RULE: `.claude/skills/code-review/SKILL.md § Reviewer Personas` (`fail (older)` is P3, optional)
Checks: tests `npm --prefix web test` — 1971 passed (the Supervisor's run before the commit, and 2 of the reviewer's 3; the third had the known `FlowEditor` failure); once more after the review, while the verify run worked: 1970 of 1971, `WorkspacesView.test.jsx` "AC4: the Confirm/Cancel plan comes after the form action buttons and gets focus" failed (not in this diff); that file alone 52 of 52 twice, then the full suite 1971 of 1971; after the review the Supervisor ran `git status --short` (only this file) and `npm run build` with `scripts/check_static.py` again — ok; reviews: `Reviewer: T152` on `b8ebd481` (pass; the step-limit hook stopped its 13th mutant, and the brain said on 2026-12-03 to go on with this review as it stands), `code-review` and `security-review` loaded by the Supervisor on the same diff (nothing beyond the five P3 notes; no security finding); real run `easy-personal-rs serve` (T151's binary, no Rust change) with this branch's page, a throwaway `HOME`, made-up transcripts and `PATH=/usr/bin:/bin` at 375 and 1280 — table above; the Supervisor also opened the pictures of a past session (375), a sub-agent's log (1280) and the focus ring (1280), which the reviewer had not: as in the mock-up (auto-checked, not /verify)
Memory: `decisions.md` — the "Live as a chat screen" entry (T152 status, files); `learnings.md` — 2026-12-03, the live feed has no folder override, stop only your own process (T152)
Not done: merge (admin: after the auto verify pass); auto verify: ☑ pass (session fafaeb2f-a83d-4f57-9d87-ae3f7acbd185, commit bd830e1db51bcc769702714f08a8ea7716e5d029, log .claude/verify-runs/T152-bd830e1db51b.log); push (told not to); one clause in `PRD.md` FR-110, which still says "its FR-081 label with its outcome" (finding 2: `PRD.md` may not change after the reviewed commit); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)
Paused: done not moved — Gate 5: no test run in memory/event-trace/T152.jsonl

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `web/src/Steps.test.jsx` (new, 402 lines), `web/src/steps.test.js` (new, 149 lines), `web/src/LivePanel.test.jsx`, `web/src/LiveAppPanel.test.jsx`, `web/src/TranscriptContract.test.jsx`, `web/src/shell.test.js`; 12 of 12 mutants killed by them. Not covered by a test of this ticket: a sub-agent in a sub-agent, the cut note of a step inside a group, the first page starting in the middle of a run |
| Verification command run | ☑ pass | In parts. `npm --prefix web test` run 1 (21:53:03): `FAIL src/FlowEditor.test.jsx > ... > asks once before it deletes`, `Test Files  1 failed \| 54 passed (55)`, `Tests  1 failed \| 1970 passed (1971)`. Run 2 (21:54:14): `Test Files  55 passed (55)`, `Tests  1971 passed (1971)`. Run 3 (21:55:00): the same 55 / 1971. `npx vitest run src/FlowEditor.test.jsx` alone x3: `Tests  17 passed (17)`. `npm --prefix web run build`: only the chunk-size warning, no error (the "built in" line was not captured). `python3 scripts/check_static.py`: `check_static: ok`. `python3 scripts/lane_check.py tasks/TASK_GUIDE_T152.md main...b8ebd481`: `lane: C2, 11 files, 1024 lines, EXCEEDS (lines 1024 > 500); unpredicted: web/src/LiveAppPanel.test.jsx, web/src/LivePanel.test.jsx, web/src/Steps.test.jsx, web/src/TranscriptContract.test.jsx, web/src/shell.test.js`. Strictly, run 1 was not green: the one failure is the known flake in a file this diff does not change. The last build after the final restore was not run |
| Negative cases hold | ☑ pass | 12 mutants, each shown by a non-empty `git diff --stat` (1 file, 1 insertion, 1 deletion) and killed (table above); my attack file: 14 tool kinds x 3 rounds, no input word in the whole HTML (attributes included) with lines closed or groups opened, 9 hostile strings, weird shapes, `Tests  5 passed (5)` |
| verify | ☑ pass | auto-run by hook, session fafaeb2f-a83d-4f57-9d87-ae3f7acbd185, commit bd830e1db51bcc769702714f08a8ea7716e5d029, log .claude/verify-runs/T152-bd830e1db51b.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T152.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Read in full: `steps.js`, `Transcript.jsx`, `Steps.test.jsx`, `steps.test.js`; diffs of `SessionPanel.jsx`, `SubAgents.jsx`, `appsession.css`, `LivePanel.test.jsx`, `LiveAppPanel.test.jsx`, `TranscriptContract.test.jsx`, `shell.test.js`. Users of `Transcript`/`Conversation`: `PastSessions.jsx:160` (no props, so past: nothing runs) and `SessionPanel.jsx:493`; `LiveView.jsx:61` always gives `attention` an array. Skipped: `rust/` and the rest of `web/` (no change there); `LiveView.jsx`, `app.css`, the Brain files (owned by other windows) |
| Full smoke suite still green (no regression) | ☑ pass | 1971 tests; 2 of 3 full runs 1971 of 1971; run 1 had the known `FlowEditor` flake (17/17 alone three times) |
| **Companion score (easy-verifier)** | ☑ N/A | not run: the worktree is under `~/.easy-brain` (as for T151); I was told not to use it |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | Before: `/tmp/claude-1000/s/757044758734/scratchpad/run/shots/before-1280.png` (opened). After, opened with Read: `/tmp/claude-1000/s/757044758734/scratchpad/qa/shots/live-closed-1280.png`, `live-open-1280.png`, `window-1280.png`, `live-closed-375.png`, `live-open-375.png`, `window-375.png`. Beside `docs/design/live-chat/desktop-1280-whole-chat.png` and `phone-375-whole-chat.png`: lines in words, group, a failed step opened with Command and Result, a spinner on a running step, the sub-agent card with Open log, "Claude is working". Past session and sub-agent log: not opened by picture. `ux-evaluate` overall `fail (older)` (B-h, the header chips, not in the diff), three baseline rows not checked |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | `web/src/shell.test.js` green in 3 of 3 runs, and M11 breaks `Steps.test.jsx` "a name is cut by its line, in Plex Mono; the words are Inter"; CSS diff read in full: `var(--...)` for colour, size and space, literals only `2rem`, `6px`, `1px`, `50%`, `500`, `1.2s`; printed `reduced motion none,none,none,none,none` at 1280 and 375 |
| **UI: Responsiveness at target viewports** | ☑ pass | 375: `"window": 375, "page": 375`, log `299/299`, every step line `44`, card `77`, Open log `44`; 1280: `"window": 1280, "page": 1280`, log `369/369`, steps `32`, card `57`, one wrapped group `40`; a 198-character file name is cut with an ellipsis and widens nothing. Older: the header chips are cut at 375 (B-h) |

---

## Demonstration

**BEFORE** (2026-12-03, `/tmp/claude-1000/s/757044758734/scratchpad/run/shots/before-1280.png`, opened with Read; the same made-up conversation on `main`): every tool call was a Plex Mono green line named by its tool: `Read`, `Read`, `1 other record`, `Read`, `Bash · git`, `Edit`, `Bash · npm` with a small `error` tag, `TodoWrite`, `Edit`, `Write`, `Grep`, `Skill · verify`, a wrapped `mcp__gh__list_issues · gh · list_issues`, `Read`, `Bash · npm`, `Agent · code-reviewer` with a small *Open log* under it; no file name, no groups, no sign that a step runs or that Claude works. The code on `main`: `<span className="live-label">{[typeof item.name === 'string' ? item.name : 'a tool', label].filter(Boolean).join(' · ')}</span>` and a `.turn-fold` button in Plex Mono with the tool name.

**AFTER** (`b8ebd481`, 2026-12-03 21:58, `/tmp/claude-1000/s/757044758734/scratchpad/qa/shots/live-closed-1280.png`, `live-open-1280.png`, `window-375.png`, `live-closed-375.png`): "Read 3 files, ran 1 command" is one line that opens to "Read cart.js", "Read discount.js", "1 other record", "Read cart.test.js", "Ran git", each of which opens by itself to its Command and Result; "Edited cart.test.js"; "Ran npm failed" with the word in red; "Used TodoWrite" with its checklist; "Edited 2 files, searched 1 time, used 2 tools"; "Read a-very-long-file-name-a-…" cut with an ellipsis; "Running npm" with a spinner; a card "Sub-agent: code-reviewer", "running", with *Open log*; "Claude is working" as the last line. Idle: "Ran npm no result", the card "finished". Past: "Ran npm no result", the card "state unknown" with *Open log*. Printed: `words of inputs in the page: abc123 false, --short false, private false, /src/ false`; `"page": 375` and `"page": 1280` equal the window; step lines 44 px at 375.

**DELTA**: the owner reads what Claude did as short lines in words ("Read 3 files, ran 1 command"), sees at once a failed step and the step that runs now, and opens a command or a result only when he wants it, while a closed line never shows more of an input than a file's name or a command's first word.

**WITNESS**: qa-expert (independent reviewer, not the implementing agent), 2026-12-03 21:53 to about 22:12; the commands and the real-app run (`shoot.mjs`, `exit 0`, 21:58:11 to 21:58:44) above.
