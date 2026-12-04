# TASK_REVIEW — T153: Live chat 3 — Chat frame

> Sibling of `tasks/TASK_GUIDE_T153.md`. Filled by the reviewer (fresh context, did not write the code) at Stage 4.

## Auto decisions

Mode: auto
1. A long card scrolls as a whole; the command alone gets no height limit and no scroll box. A first version had one and passed the pinned test only because its CSS rule stood on several lines; it was taken out, and `ChatFrame.test.jsx` now checks rules of any shape — RULE: `web/src/LiveAnswer.test.jsx:271` (T106, T107) and `tasks/TASK_GUIDE_T153.md:62` ("or are reached by scrolling the card")
2. While the New session form is open the page is as before this ticket, and the open chat stays below it with its text — RULE: `tasks/TASK_GUIDE_T153.md:172`
3. With a chat open, notices show at the top of the window — RULE: `tasks/TASK_GUIDE_T153.md:174`
4. The filters beside a chat are one button that names what is set — RULE: `tasks/TASK_GUIDE_T153.md:64`
5. `README.md` is changed, although it is not in the file table — RULE: `tasks/TASK_GUIDE_T153.md:177`
6. The lane check `EXCEEDS (files 20 > 14; lines 1141 > 500)` is accepted, the label stays C2 — RULE: `.claude/skills/code-review/SKILL.md § Phase 0 — Determine Scope` (warn-only)
7. One failure of `LiveTerm.test.jsx` stays unexplained; no comparison with `main` — RULE: `tasks/TASK_REVIEW_T153.md § Known before the review` (the owner's answer, 2026-12-04)
8. `AppControls` is no longer one component: Interrupt stands beside Send, Stop in the header, Close in *Details*, and the three still share one request at a time (`useAct`). The guide says both "`AppControls` stay whole" and "Interrupt stands beside Send" — RULE: `tasks/TASK_GUIDE_T153.md:155` (the place it names) and `tasks/TASK_GUIDE_T153.md:57`
9. On a phone *Changes* stands on the second line of the header, although the mock-up leaves it out — RULE: `tasks/TASK_GUIDE_T153.md:57`, and the guide's § UI / Design Acceptance Criteria ("this guide wins")
10. The second review's pass on `55cb9c8d` counts, although the step limit refused the reviewer's last edit; its two P2 on the code and the papers are not fixed now, they are in T155 — RULE: `tasks/TASK_REVIEW_T153.md § Second review (note by the Supervisor, 2026-12-04)` (the brain's decision, not the owner's words)
11. The auto verify pass on `dbc7d6d0` counts, although the verify session went on with a similar script after a refused command — RULE: `tasks/TASK_REVIEW_T153.md § Refusals after the review` (the owner's answer Q14, 2026-12-04)
Checks: tests `npm --prefix web test` — 57 files, 2046 passed before the commit `55cb9c8d`; the reviewer on it: 1 run with 1 failure (`FlowEditor.test.jsx:291`, known, not in this diff), 5 later full runs 2046 of 2046; before `5435a6d6` one run with 1 failure of `LiveTerm.test.jsx` (decision 7, unexplained); `npm run build` and `scripts/check_static.py` — ok; reviews: first `Reviewer: T153` on `5435a6d6` — no verdict (stopped at a refused `sleep`); second `Reviewer: T153` on `55cb9c8d` — pass, 0 P0, 0 P1, 3 P2, 5 P3, security-review no finding, UX 15 pass and 1 not checked (so no clean UX pass); `code-review` and `security-review` loaded by the Supervisor for the mechanical checks only; last test run `cd web && npm test` on 2026-12-04 14:35 — 57 files, 2046 passed; real run `run.py` with `states.mjs` on the page of the commit, made-up data, throwaway HOME — printed 115 `ok` and no other line (auto-checked, not /verify)
Memory: `decisions.md` — 2026-12-03, Live as a chat screen (T151-T153), status of T153; `learnings.md` — 2026-12-04, a CSS test that reads lines, and a refused comparison (T153); `MEMORY.md` gets its lines after the merge
Not done: merge (admin: after the auto verify pass); push (told not to); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours); the open findings and the parts not checked (§ Open after this ticket; T155 on the board); auto verify: ☑ pass (session 524e11bf-67cf-4c7b-a856-49f72e8d6eb5, commit dbc7d6d00ebfd8db7ced096be44db8540d9470b5, log .claude/verify-runs/T153-dbc7d6d00ebf.log)
Paused: auto-mode check failed — no test run in memory/event-trace/T153.jsonl — write /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T153/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID with the task ID (minimal-track step 1): `mkdir -p /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T153/.claude/hooks/.state/active_task.d && printf '%s\n%s\n' "T153" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T153/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID`, then rerun the task's tests so the trace records them under the task, then stop [report 9daa1387534f]
Paused: done not moved — Gate 5: no test run in memory/event-trace/T153.jsonl; report incomplete: Checks:

## Known before the review (note by the Supervisor, 2026-12-04)

**One test failure without an explanation.** In one full run of `npm test`, `web/src/LiveTerm.test.jsx` › "the page asked to open a started terminal session (wantedApp term:<id>): its panel opens once it is listed" failed (1 failed, 2042 passed). Only a comment in `web/src/LiveRename.test.jsx` had changed since the full run before it, which passed. The error text of the failure was not kept. The 6 full runs after it all passed (2043 of 2043 each).

A timing race in the test (it reads `FakeSocket.last` right after the lazily loaded panel shows) is only a guess. It is not proven, and it is not ruled out that the change of this ticket has a part in it. A comparison with `main` under load was refused by the auto-mode gate ("cannot tell") and was not run in any form; the owner decided to go on without it. The reviewer is asked to look at this failure.

## First review, not finished (note by the Supervisor, 2026-12-04)

A first reviewer worked on `5435a6d6` and gave **no verdict**. They stopped at a refused command, as told:

```
sleep 120; ls /tmp/claude-1000/s/596574547852/scratchpad/ui/ | grep r-st; cat /tmp/claude-1000/-home-hungnguyenhuu--easy-brain-worktrees-easy-personal-mcp-T153/791f42e0-e9e5-4b0f-89c0-9e3ccfa1e0e5/tasks/b6vjur2h0.output | head -50
```

The text was: "Blocked: sleep 120 followed by: ls … To wait for a condition, use Monitor with an until-loop … To wait for a command you started, use run_in_background: true. Do not chain shorter sleeps to work around this block." The command was not run in another form. The brain decided on 2026-12-04: it was only a wait on the reviewer's own job, a tool rule and not a gate; the review starts again in full on the commit after the fixes, with a fresh reviewer.

What the first reviewer named, fixed test first after `5435a6d6`: *Changes* was hidden on a phone until *Details* was open (P2); in a window 400 px high with *Details* open the conversation was 8 px high (P3); the error of a refused *Close* went away with *Details* (P3). On the unexplained failure they found no repeat in 3 full runs and 15 runs of the file alone.

---

# Review by the second reviewer (fresh context), 2026-12-04

**Commit reviewed**: `55cb9c8dd34482fb7a81f33d6c1fa0b943d7292a` (diff `main...55cb9c8d`, 2 commits: `5435a6d6`, `55cb9c8d`).
**Startup reads**: PROJECT_SPEC.md, tasks/TASK_GUIDE_T153.md, agents/qa.md (also `.claude/skills/code-review/SKILL.md`, `.claude/skills/ux-evaluate/SKILL.md`, the design pictures, the scripts of the scratchpad `ui/` folder).

## Second review (note by the Supervisor, 2026-12-04)

A fresh reviewer reviewed `55cb9c8d` in full: **pass**. Their last call, an `Edit` of this file that corrected two line references in their own text, was refused:

```
PreToolUse:Edit hook error: [hook:pre_agent_step_limit] T153 has exceeded 90 tool calls without reaching Ready for Review. Killing this call to prevent an infinite loop / token waste. Stop and report to the Supervisor; inspect memory/event-trace/T153.jsonl if available. The counter has been reset automatically, so the next tool call for this task will be allowed.
```

They stopped there and did not try it again. The brain decided on 2026-12-04 (the brain's decision, not the owner's words): the pass counts, because the step limit stopped the number of calls and its own text says that the next call is allowed. The correction was made by the Supervisor, not by the reviewer: `SessionPanel.jsx:318-345` is now `319-345`, and `line 539` is now `538`. Nothing else in the reviewer's text was changed. No code, test or `PRD.md` line changed after `55cb9c8d`.

## Open after this ticket

In the follow-up ticket T155:
- P2: no test says that an open terminal panel is not marked as a chat (`web/src/LiveView.jsx:864`; the mutant without `!selected.term` stayed green).
- P2: `PRD.md:233`, FR-131 says in its note that the pickers are in the message box, and in its next sentence that they are in the panel header.
- P2, **not checked**: the body text size of 16 px at 375 px (UX check B-e) was not measured.
- P3: *Back* can scroll the list to an old place when the chat was opened from an address or by another page after an earlier open from the list (`web/src/LiveView.jsx:660,790,802`; by code read).

Open, with no ticket:
- **Unexplained**: the one failure of `web/src/LiveTerm.test.jsx` › "the page asked to open a started terminal session (wantedApp term:<id>)". Nobody could repeat it. A timing race is only a guess, and a part of this ticket's change in it is not ruled out.
- P3: `ChatLog` keeps the log at its end only in a real browser (no page test); in a window 400 px high the conversation is 8 px high while a card or a reply waits; the group name in `LiveAppPanel.test.jsx:67`.

Not tried in the real app: the terminal's own window; a notice over the message box; a chat opened from the Brain page, the top bar or an address (page tests only); one session alone in the list; the New session form with a chat open at 375 px. The pictures at 768 px were read by the Supervisor for five states only, not by the reviewer. No easy-verifier score.

## Refusals after the review (note by the Supervisor, 2026-12-04)

**1. The close-out gate** did not move the ticket to Done after the verify pass. Its text:

```
Paused: done not moved — Gate 5: no test run in memory/event-trace/T153.jsonl; report incomplete: Checks:
```

The trace held runs of `npm --prefix web test`; that the gate does not know this form is a guess. The `Checks:` line held two words in angle brackets, which the gate probably read as an open template field (a mistake of the Supervisor). After the owner's answer the line was corrected and the tests were run once as `cd web && npm test`.

**2. A command of the auto verify session** ("Prepare a private copy of the harness plus an unmocked probe") was refused. The text:

```
[hook:sensitive-path] This Bash call touches a sensitive path: p.key (pattern `**/*.key`). Listed in .claude/sensitive-paths.txt and no active task predicts it.
```

The hook read the keypress call `p.key(` of the browser script as the name of a key file; no such file was there. The verify session did not stop: it ran a similar script that used the *Back* button in place of the Esc key. The owner accepts this verify pass for T153 (Q14, 2026-12-04).

Admin log: the sensitive-path hook did not ask about one read-only Bash call of the Supervisor that held the same words (`p.key`, pattern `**/*.key`); it was let through under `[admin]` and logged by the hook.

The verify run also noted: *Stop* on an app session acts on the first click, without asking, on `main` too; at 1280 px the focus ring of the session's name touches the line below it. It opened a chat from an address in the real app. The Brain page's chat button, the top bar and the terminal's *Pop out*, *Expand* and *Dock back* were not run in a browser.

## Step 1 — the Verification Command, run once, nothing else running

Command (as a file, `bash /tmp/claude-1000/s/596574547852/scratchpad/qa/verify.sh`, which holds exactly `(cd web && npm test && npm run build) && python3 scripts/check_static.py .`):

Result: **FAILED, exit 1, in `npm test`; `npm run build` and `check_static.py` did not run in this command** (they were run apart, see below).

```
 ❯ src/FlowEditor.test.jsx (17 tests | 1 failed) 2913ms
   ❯ Edit, Delete and Copy to my flows (AC 6) (6)
     × asks once before it deletes 83ms
Not implemented: Window's focus() method

 FAIL  src/FlowEditor.test.jsx > Edit, Delete and Copy to my flows (AC 6) > asks once before it deletes
Error: expect(element).toHaveFocus()

Expected element with focus:
  <button class="solid" data-focus="new" type="button">New flow</button>
Received element with focus:
  <body> ... <main class="workflow"> <h1>Workflow</h1> ... <p role="status">Flow deleted.</p> ... </main> ... </body>
 ❯ src/FlowEditor.test.jsx:291:32
    289|     await waitFor(() => expect(screen.queryByRole('button', { name: 'M…
    290|     expect(writes(f)).toEqual([['DELETE', '/api/kit/flows/my-flow', un…
    291|     expect(button('New flow')).toHaveFocus()
 Test Files  1 failed | 56 passed (57)
      Tests  1 failed | 2045 passed (2046)
   Start at  11:58:55
   Duration  18.07s
EXIT=1
```

Full text kept in `/tmp/claude-1000/s/596574547852/scratchpad/qa/verify.out`. The failing test is in `FlowEditor.test.jsx`, a file this ticket does not touch and not the `LiveTerm.test.jsx` test of the Supervisor's note (see "The unexplained failure" below).

Note on the command as given in the task text: `python3 scripts/check_static.py .` is refused by the script (`unrecognized arguments: .`, exit 2); the guide's own form has no `.`. Run apart:

```
npm --prefix web test            -> Test Files 57 passed (57); Tests 2046 passed (2046)   (rerun, clean commit)
npm --prefix web run build       -> built in 248ms (BUILD_EXIT=0); bundles index-DS0dsUkN.js, index-BdYXhUWv.css, TermPanel-Db98qkcE.js = the names in U/static-t153
python3 scripts/check_static.py  -> check_static: ok (exit 0)
```

Full runs of `npm test` on the clean commit: 1 failed (FlowEditor, above), 1 passed, 4 passed with two runs at the same time (load): 2046 of 2046 each. Build output is not tracked (`git status --short` stayed clean).

## Step 2 — code-review (follow `.claude/skills/code-review/SKILL.md`), P0 to P3

Scope: the 25 files of `main...55cb9c8d` (19 under `web/src`, `PRD.md`, `README.md`, `PROJECT_KANBAN.md`, `memory/` x2, this file). Lane check, pasted: `lane: C2, 21 files, 1171 lines, EXCEEDS (files 21 > 14; lines 1171 > 500); unpredicted: PRD.md, README.md, web/src/AppSessionEntry.test.jsx, web/src/ChatFrame.jsx, web/src/ChatFrame.test.jsx, web/src/LiveAppPanel.test.jsx, web/src/LiveFilters.jsx, web/src/LivePanel.test.jsx, web/src/LiveRename.test.jsx, web/src/LiveSteer.test.jsx, web/src/PastSessions.test.jsx, web/src/SessionName.jsx, web/src/SubAgents.test.jsx, web/src/test/liveStream.js` (warn-only; the Supervisor accepted it, Auto decision 6). Entry point `<SessionPanel>` in `web/src/SessionPanel.jsx`: found (changed, rendered from `LiveView.jsx`). Nothing in the "Files must NOT touch" table is in the diff (checked with `git diff --name-only`: no `Transcript.jsx`, `Markdown.jsx`, `steps.js`, `PromptCard.jsx`, `PendingAnswer.jsx`, `Brain*`, `api.js`, `rust/`, `src/`, `Term*`, `termChannel.js`, `package*.json`, `.claude/`, `skills/`).

Always-on personas run: correctness, testing, maintainability, standards. Conditional: security (see below), over-engineering (new `ChatFrame.jsx` has two callers, `SessionPanel` and `PastSessions`: not an abstraction with one caller), ux-evaluate (Step 4), performance and others skipped: no query, loop over a large set or API change.

### P0 — Must fix
None.

### P1 — Should fix
None.

### P2 — Recommended

| File:line | Finding | Conf. | Action |
|---|---|---|---|
| `web/src/LiveView.jsx:864` | No page test says that an open *terminal* panel is not marked as a chat. Mutant: `const framed = selected !== null && form === null` (the `!selected.term` removed) passed 57 of 57 files, 2046 of 2046 tests. The concrete failure: a later edit loses that term, and the terminal panel loses its list and its right rail (`.shell:has(.live-split[data-chat])`, `.body:has(…) .rail`, `appsession.css:354-357`) with all tests green; only the screenshots of the guide's UI row 1 would show it (`base.mjs` has `term-*.png` for this, and it is not part of the Verification Command). | 100 | Add one case to `ChatFrame.test.jsx`: a terminal session opened → `.live-split` has `data-term` and no `data-chat` (the case "marks an open chat…" at `ChatFrame.test.jsx:264` is the place). |
| `PRD.md:233` (stale reference) | FR-131 got the note "Place amended by FR-153: the pickers are in the message box" but its own next sentence still says "The panel header of a running app session has **Model**, **Mode** and **Effort** pickers". The row now says both. | 100 | Change "The panel header of a running app session" to "The message box of a running app session". |

### P3 — Optional

| File:line | Finding | Conf. | Action |
|---|---|---|---|
| `web/src/LiveView.jsx:660,790,802` | `place` (the page scroll kept for the Back) is set only when a session is opened from the list (`onToggle`). A chat opened from the address or the wanted session (lines 790, 802) does not set it, so a Back after an earlier open from the list in the same visit scrolls the list to that earlier offset (`LiveView.jsx:699`). By code read; the real run (`act.mjs`) only did a scripted click on a row that was not in view, so it does not show it either way. | 75 | Set `place.current = window.scrollY` where those two paths open, or zero it on Back. |
| `web/src/ChatFrame.jsx:59-76` | `ChatLog` (the log stays at its end when the box or a card grows) is untested in jsdom: `ResizeObserver` is absent there, and the effect returns at once. The real run covers it: `act.mjs` "card came: … end" printed `0` at 1280x800 and 375x667. | 100 | Say it in the file's comment, or stub `ResizeObserver` in one case. |
| `web/src/appsession.css:433-440` | In a low window (375x400, a phone with its keyboard up) the conversation is 8 px high while a card waits or a reply box is open: `reply 375x400` log `[8, 13561, 0]`, `appLong 375x400` log `[8, …]`, box 240 px of 400. The guide asks only that the box and the card buttons stay in view (they do), and the sheet says "something waits: it goes first". Seen, not a defect against the guide. | 75 | Owner's taste; no change needed for the guide. |
| `web/src/LiveAppPanel.test.jsx:67` | `describe('the panel header (AC 4)')` now also holds Details facts and the pickers of the message box. | 100 | Rename the group. |
| `tasks/TASK_GUIDE_T153.md:155,57` | The guide says `AppControls` "stay whole" and also "Interrupt stands beside Send". `AppControls` is split into `useAct` + `Interrupt` + Stop in the header + Close in Details (Auto decision 8). Behaviour kept (one request at a time; mutant 1 below shows the Interrupt request is pinned). | 100 | None; the Supervisor's decision stands. |

Stale-reference sweep (grep of `README.md`, `rust/README.md`, `PRD.md`, `site/`, `docs/claude-md/`, `web/src` for `session-head`, `in the (panel) header`, `pinned above`, `Back to sessions`, `Effort`, `Interrupt`, `pickers`): the hits above (PRD.md:233, LiveAppPanel.test.jsx:67) are the only wrong ones. `README.md:219-223` was written for this ticket and agrees with the code. `rust/README.md:1214` (Interrupt / Stop are requests) is still true. `PRD.md:230` (FR-128: "header (name, project, branch, account, kind, busy/idle, time)") is amended by "(Look and layout amended by FR-151 to FR-154.)" in the same row, accepted. Startup-reads check: not applicable (the Supervisor wrote this code, DDR-0011; no implementer report).

Other things read and found fine: `useAct` keeps one request at a time over Interrupt, Stop and Close (`SessionPanel.jsx:319-345`); a refused Close keeps its alert with Details closed (`controls.alertAt('close')`, line 538, mutant 3); `useAttending` is not called from the new code (Details sends nothing: `ChatFrame.test.jsx:133`); `Composer` still holds the text for all boxes (the `tools` prop only adds controls before Send); `GrowingText` copies the typed text into a `data-text` attribute that only CSS `content: attr()` reads (never HTML); CSS added has no colour, font family or font size literal and no `transition` or `animation` (grep of the added lines: only `var(--…)`), so `prefers-reduced-motion` has nothing to switch off.

## Security review (Risk Medium; follows `security-review`, by diff)

| Question | Answer, with where |
|---|---|
| Does untrusted session text become HTML, a style, an address the page opens, or code? | No. Added lines of `web/src` hold no `dangerouslySetInnerHTML`, `innerHTML`, `DOMParser`, `window.open`, `href=`, `eval`, `fetch(` (grep of the `+` lines: the only hits are in test files, `localStorage.clear()`, `window.location.hash` setup). New text paths are React text: title (`ChatFrame.jsx:25`), `where`, state words, `FilterFold` words (`LiveFilters.jsx:92`: the owner's own filter values). The title is also a `title=` attribute: an attribute, not markup. `GrowingText`'s `data-text` is the owner's own typed text, read only by CSS `attr()` (text). `Transcript.jsx`, `Markdown.jsx`, `steps.js` are unchanged. |
| Any Allow on a cut command? | No change in `PromptCard.jsx` (not in the diff). Real run: `appCut` shows only **Deny** among the card buttons at 1280x600 (`small: [... "Deny" ...]`, no "Allow"); page test `ChatFrame.test.jsx:256`. |
| Is a permission's whole command before Allow? | Yes. The card scrolls as a whole (`.session-prompts { overflow-y: auto }`, no height limit on the command, `ChatFrame.test.jsx:361` reads whole CSS rules). Real run: `appLong` (16,000-character command, three "allow always" choices): `cardsScroll 4368` (1280x600) and `10777` (375x667); after scrolling the card, every button (Allow, three "Allow and Bash(…)", Deny) is hit by `elementFromPoint` at 1280x800 and 375x667. The bytes the owner sees before Allow are all the bytes sent. |
| Anything said to the server that was not said before? | No new route, no new request: `api.js` unchanged; the only call sites that moved are `interruptAppSession`, `stopAppSession`, `closeAppSession` (same arguments; mutant 1 shows a changed Interrupt is caught). `useAttending` is called as before (`Composer`), Details does not change it (`ChatFrame.test.jsx:133`). |
| Tokens | Not read, not stored, not put in a URL by the new code (`grep` of the `+` lines for `token`, `readToken`, `Authorization`: no hit outside tests). |
| Storage | Nothing new in `localStorage`, `sessionStorage`, URL or console from the new code. `FilterFold` only displays the filters that `loadFilters`/`saveFilters` already keep. |
| Fixed files | No `.claude/settings*.json`, `.claude/hooks/`, `skills/`, `rust/`, `src/` change. |

Security verdict: no finding.

## The unexplained failure (`LiveTerm.test.jsx` › "the page asked to open a started terminal session (wantedApp term:<id>): its panel opens once it is listed")

What I can say:
- I could not make it fail. On the clean commit: `LiveTerm.test.jsx` alone 10 times, 22 of 22 each time; the full suite 5 times (once alone, 4 times as two runs at the same time on one machine), 2046 of 2046 each. The first reviewer also found no repeat (3 full runs, 15 file runs). The Supervisor's 6 full runs after the failure passed.
- The test reads `FakeSocket.last.url` in the line after `findByRole('region', { name: /^Terminal session in / })` (`LiveTerm.test.jsx:173-175`). The panel is a lazily loaded component, so that line depends on the order of a socket being opened after the region shows. This is a guess about the cause, as the Supervisor wrote; I did not prove it, because the error text of the failure does not exist.
- In my own one full run before any repeat, a different test failed, `FlowEditor.test.jsx:291` ("asks once before it deletes", `toHaveFocus()`), in a file this ticket does not touch. `memory/decisions.md` (the T151 paragraph) already lists "the `FlowEditor` focus test that fails now and then" as known. So this suite has at least one timing-sensitive test that fails on a clean commit now and then, and a second one is possible. It shows that a one-off failure here is not by itself a sign of the change; it does not explain the `LiveTerm` one.
- The diff does not touch `LiveTerm.test.jsx`, `TermPanel.jsx`, `TermWindow.jsx` or `termChannel.js`, and `LiveView.jsx` marks a terminal panel `framed = false`, so the chat frame is not rendered for it (the `!selected.term` term, which no page test pins: finding P2 above).

What I cannot say:
- That the change of T153 had no part in it. `LiveView.jsx` is changed (the `place` ref, an extra `useState`, the `framed` mark) and runs for the same open path; I could not show it does or does not matter, and I did not compare with `main` (not run, as the Supervisor and the owner decided; I did not try it in another form).
- That it is the `FakeSocket.last` race. No error text, no repeat.
- That it will not come again. Recommendation, not a finding: keep the full error text if it does (`> out.txt 2>&1`), and in a later ticket wait for `FakeSocket.last` with `waitFor` in that test.

## Step 3 — the real app (made-up data, throwaway HOME, `PATH=/usr/bin:/bin`, `run.py` of the scratchpad `ui/`; page = `static-t153`, whose bundle names equal my own build)

Scripts read before use: `run.py` (copies `rust/parity/store-v11.sqlite` into a temp HOME, serves with the `T154` debug binary, fakes the fetch and the event stream in the page, stops only its own server, removes the HOME), `cdp.mjs`, `data.mjs`, `base.mjs`, `states.mjs`, `act.mjs`, `extra.mjs`. They mock the live stream and the app-session routes in the page, so a "send" or "stop" never leaves the page; the real server only serves the page and its other routes. No script types into a real session. After the runs `ps` showed no process of mine; the three `easy-personal-rs mcp` processes are older than 20 minutes and not mine, untouched.

| Run | Command | Printed |
|---|---|---|
| base on `main` page | `python3 run.py <U>/static-main <U>/q-base-main base.mjs` | `exceptions: []`, 10 pictures |
| base on the branch page | `python3 run.py <U>/static-t153 <U>/q-base-t153 base.mjs` | `exceptions: []`, 10 pictures |
| base on `main`, again | same, out `q-base-main2` | all 10 pictures pixel-identical to the first `main` run (so the rendering is steady) |
| states, half 1 | `ONLY=app,appIdle,appEnded,appCard,appLong,appCut,appPlan python3 run.py … states.mjs` | 61 lines `ok` (49 scenes x sizes + 12 `details ok`), no other line, `exceptions: []` |
| states, half 2 | `ONLY=appAsk,queue,off,ask,reply,past …` | 54 lines `ok` (42 + 12), no other line, `exceptions: []` |
| act | `act.mjs` | numbers below, `exceptions: []` |
| extra | `extra.mjs` | numbers below, `exceptions: []` |
| edge (mine, `/tmp/claude-1000/s/596574547852/scratchpad/qa/edge.mjs`, uses the same `cdp.mjs` and `data.mjs`) | `run.py … edge.mjs` | numbers below, `exceptions: []` |

The states script checks at 1280x800, 1280x600, 700x800, 640x400, 375x812, 375x667, 375x400, for 13 scenes (app working, idle, ended, card, long card of 16,000 characters with three "allow always", cut card, plan, question with 8 options, terminal queue, bridge off, asks, reply, past): `doc` height = window height (no page scroll), no sideways scroll, message box inside the window, nothing wider than the window, targets of at least 44 px at 640 and below, log at its end. A violation would print `PAGE SCROLLS`, `WIDE`, `BOX OUT`, `OVER`, `SMALL`, `NOT AT END`; none was printed (115 `ok`). Example lines (`qa/st1.log`): `appLong 375x667 ok … "doc":[667,667] … "box":[545,667] … "inWin":true … "small":[]`.

Parts that must not change, `main` page vs branch page (`qa/cmp.py`, PIL difference): `list-1280`, `form-1280`, `past-1280`, `past-375`, `term-1280`, `term-375`: identical. `list-375`: 50 pixels differ, each by 1 level of 255 (for example `(36,40,38)` vs `(35,39,38)`) at rounded corners of cards and the Live/Past toggle; `form-375`: 8 pixels, the same kind; nothing visible (crop read). `chat-1280`, `chat-375`: differ, as they should (the chat is the change).

### Acceptance criteria

| # | Result | Evidence |
|---|---|---|
| 1 | pass | `states` 115 `ok`; e.g. `app 1280x600`: `doc [600,600]`, box `[486,600]`, log `[376, 10537, 0]` (only the log scrolls, at its end). Picture `q-st1/app-1280x800.png` read (`qa/s1.png`) |
| 2 | pass | Header holds Back (375 only; `session-back` hidden at 1280 with the list beside), name, project · branch, state in words, Changes, Details, Stop: `qa/s1.png`, `qa/s3.png`. At 375 Changes stands on line 2 (Auto decision 9, as the guide wins). State words seen: Working, busy, waiting for you, your turn, Waiting for you: answer the prompt below, not in the live list, Past session: read-only. Truncated with an ellipsis at 375 for the longest one ("Waiting for you: answer …") |
| 3 | pass (real run + page tests) | `qa/s4.png`: Details shows Project, Kind, Session, Account, Branch, Folder, Changed files, Last record, Rename, Context, Sub-agents with Open log; Past: Resume in app and Fork in app in the place of a box (`past-details-375x812.png`). Context and Close: page tests `LiveSteer.test.jsx` (Context), `LiveAppPanel.test.jsx` (Close), `ChatFrame.test.jsx:79,206` |
| 4 | pass | `qa/s1.png`: opus, default, high in the box. Page test `ChatFrame.test.jsx:180` (bypass asks twice), `LiveSteer.test.jsx`. `act.mjs`: a refused Model change printed `Model not changed: Model not found` and a refused Interrupt `nothing to interrupt`, both seen with Details closed (`vis` `onTop: true`, top 687 of 800; 554 of 667) |
| 5 | pass | `act.mjs` at 1280x800: 4 lines of text → box 44 → 116 px; 84 lines → textarea `[264, 2012]` (264 = a third of 800), box inside the window, log at its end. At 375x667 textarea 220 (a third of 667). Each state seen: working app (`s1`), queue with edit and cancel (`queued-*`, `s7`), reply with the time left and Hand back (`reply-375x812`, `s5`), "Reply from the app" mark, bridge off with Open Settings (`off-375x812`), idle line, gone line (`s7`), ended line (page test). Requests: page tests unchanged in what they assert (list below) |
| 6 | pass (page test + real run) | `act.mjs` "card came while typing": focus stays on the TEXTAREA, 656 characters kept, log at its end. `ChatFrame.test.jsx:114,232` for Details and a refresh |
| 7 | pass | `appLong`/`appAsk`/`appPlan` at 1280x800 and 375x667: all buttons hit by `elementFromPoint` after scrolling the card (`Allow`, three `Allow and Bash(…)`, `Deny`; `Send answer`; `Approve`, `Keep planning`). `appCut`: no Allow. Pictures `qa/s3.png` (card with three choices at 375x812), `qa/s6.png` (375x400: the card shows part of the command and scrolls) |
| 8 | pass | 1280x800 `qa/s1.png`: the right rail is gone, the list is a narrow column (256 px) with name, state, "your turn" / "answer needed" badge, no bars; the Filters button names nothing when no filter is set (`ChatFrame.test.jsx:293` for a set filter). 700x800 `s6`: list beside the chat. Back to the list: `base` `list-*` pictures identical to `main` |
| 9 | pass | `act.mjs` lost stream: `.live-status` at top 136, bottom 256 (1280x800) and 113–226 (375x667), text "The live stream closed. Check that the dashboard is still running.Reconnect", `onTop: true`. The picture `lost-*.png` itself was not read |
| 10 | pass | 375 wide: chat has the full width with Back (`s3`); `act.mjs` Esc on the panel closed it and the focus went to `live-row-cccccccc-1111-4222`; `extra.mjs` Tab order from the heading: `Changes, Details, Stop, Conversation, <steps>`, all inside the window at 1280, 768, 375 (card scene) — see the note at edge cases for the box |
| 11 | partly checked | Row click: yes (all scripts). The Brain page chat button, the top bar and the address with a session were not run in the real app; page tests exist (`AppSessionEntry.test.jsx`, `LiveBrainChat.test.jsx`, `LiveView.test.jsx`) and pass. An app session with no Claude session id (`noId` of `edge.mjs`): opens, title `shop`, fits, box in the window |
| 12 | pass | Past at all seven sizes `ok`; `past-details` read (`s4`); terminal panel and `form` screens pixel-identical (above). The popped-out terminal window (`TermWindow`) was not opened in the browser: not checked (its files are not in the diff, and no new rule reaches it: every new rule hangs on `.chat-panel` or `.live-split[data-chat]`) |

### Success criteria of the guide

| # | Result | Evidence |
|---|---|---|
| 1 | pass | measured (`states`) at 1280x800, 1280x600, 375x667 with 200 transcript entries: `doc` = window, box inside, log scrolls |
| 2 | pass | 7 existing test files were changed (diff read, `git diff main...55cb9c8d -- web/src/*Panel.test.jsx …`). What changed: `openDetails()` added before facts, Resume / Fork, Rename, Close, Context, sub-agents list; Model and Mode asserted as `combobox` values instead of `dt`/`dd` pairs (`LiveAppPanel.test.jsx:71-75`, same values `opus`, `acceptEdits`); two comments and test names reworded; `PastSessions.test.jsx` gained a second check that Stop / Interrupt / Close are absent with Details open. No request assertion (URL, method, body) was removed or edited. 57 files, 2046 tests pass |
| 3 | pass by suite | the T121 tests for text and focus over state changes pass; not traced one by one |
| 4 | pass | `act.mjs` + `edge.mjs` "two cards": at 1280x800 `Allow`, `Deny` top 311, `Send answer` 629–661; at 375x667 `Send answer` 715–759 is reached by scrolling the card (criterion 7 allows it) |
| 5 | pass | `appCut` has no Allow; the note's words: page test `ChatFrame.test.jsx:256` (the picture of the note was not read) |
| 6 | pass by suite | `LivePanel.test.jsx` Stop (once; Force after 5 s), unchanged asserts. In the real page: `extra.mjs` Stop shows the confirm in the header at 1280, 768, 375 and the page still fits (`stop … fits [true, true]`); picture `qa/s7.png` read |
| 7 | pass | page test `ChatFrame.test.jsx:114`; Esc in the real page closed the panel (focus on the row) |
| 8 | pass | measured and tests, see AC 9 |
| 9 | pass for the panel | pictures identical (above); window popped out not run |
| 10 | pass | 375x400 and 640x400 in all 13 scenes: `inWin: true` |

### Edge cases of the guide

| Edge case | Result | Evidence |
|---|---|---|
| Session leaves the live list while its chat / Details is open | pass | `extra.mjs`: `gone … fits [true,true]` at 1280, 768, 375; "This session is no longer active…" line in place of the box (`s7`); Details open: `ChatFrame.test.jsx:144` |
| App session with no Claude session id; one with no live row | pass | `edge.mjs` `noId`: fits at 1280x800 and 375x667, Details opens |
| Two cards at once; a card while typing | pass | see success criterion 4 and AC 6 |
| Very long name, branch, folder | pass | `edge.mjs` `longApp` (name 200 characters, branch 120, folder 170): `docH [800,800]`, `docW [1280,1280]`, `over []`; 375x667 `docW [375,375]`, header 97 px, Details open fits |
| One session in the list | not checked in the real app | only the many-session lists were run |
| 60 sessions in three accounts | pass | `edge.mjs` `many`: 61 rows, list column 256 px and scrolls on its own, page fits |
| New session form opened while a chat is open | partly | 1280x800: `data-chat` null and the page scrolls again (`act.mjs`); 375 not run; `ChatFrame.test.jsx:264` |
| Zoom 200 % (640 px window) | pass (by size only) | 640x400 in 13 scenes `ok` |
| Toast and top bar do not cover the box or the card buttons | not checked | no toast was raised in a real run; CSS read: `body:has(.live-split[data-chat]) .toast-host { top: …; bottom: auto }` |
| Back from the chat: bars, place, focus | partly | focus on the row: seen. Bars: list pictures identical to `main` before opening. Place: see P3 at `LiveView.jsx:660` |
| Pin-test pre-flight row | not found | the guide has no row named `Pre-existing pin tests` below the file table, only the table cell; the changed tests are listed above |
| Stale references | done | two findings above |

## Mutants (at most 4, each undone at once with the Edit tool; `git status --short` showed only this file afterwards)

| # | Mutant | Result |
|---|---|---|
| 1 | `SessionPanel.jsx` Interrupt calls `stopAppSession` instead of `interruptAppSession` | killed: 3 failures (`ChatFrame.test.jsx` "a refused change of the model and a refused Interrupt…", `LiveAppPanel.test.jsx` "Interrupt and Stop post confirmed: true…", "the page names no program and no free argument…"), 175 passed |
| 2 | `LiveView.jsx:864` `framed` without `!selected.term` | **survived** all 57 files (2046 passed): finding P2 above |
| 3 | `SessionPanel.jsx` the `controls.alertAt('close')` line of an ended session removed | killed: `ChatFrame.test.jsx` "a refused Close… stays when Details is closed" |
| 4 | `SessionPanel.jsx` the Esc guard for a box with text removed | killed: `ChatFrame.test.jsx` "stays open over a refresh, keeps the typed text… Esc still closes the panel only when the box is empty" |

After the undo: `git diff -- web` empty; `ChatFrame`, `LiveAppPanel`, `LiveTerm` 99 of 99 passed.

## Step 4 — UX (follows `.claude/skills/ux-evaluate/SKILL.md`)

Pictures read one by one on sheets made with PIL (`/tmp/claude-1000/s/596574547852/scratchpad/qa/`): `s1.png` (design `desktop-1280-whole-chat` beside `app-1280x800`), `s2.png` (design `desktop-1280-asks-permission` beside `appCard-1280x800`), `s3.png` (the two phone designs beside `app-375x812` and `appCard-375x812`), `s4.png` (Details at 1280 and 375, queue, past), `s5.png` (queue, off, ask, reply, question, plan at 375x812), `s6.png` (375x400 card and reply, 640x400, 700x800), `s7.png` (queued, idle, Stop confirm, gone at 375; queued and Stop at 1280), `s8.png` (`main` beside the branch, chat at 1280 and 375). Not read: `lost-*`, `typed-*`, `bypass-*`, `form-open-*`, `filters-*`, `app-320`, `appLong-end-*`, `edge` pictures (measured instead).

Where the picture and the design differ: in the app the header shows state words in the second line under the name, the list column has the Live / Past / New session row and a Filters button above the groups, and `Allow` is an outlined green button where the design has it solid (the card is `PromptCard`, not part of this ticket; the same on `main`, not compared). The heading shows a bright focus frame when the panel opens (the existing focus move to the heading, T121). None breaks a row of the guide.

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | US-043 | a long conversation | 375 / 1280 | pass | `q-st1/app-1280x800.png`, `app-375x812.png`; `s1`, `s3` | newest text at the end of the log (`log … 0` in all 115 lines) and the box under it in the window |
| 2 | US-043 | a card while I read further up | 375 / 1280 | pass | `appCard-1280x800.png`, `appCard-375x812.png`; `s2`, `s3` | the card sits right above the box; card bottom 486 = box top 486 at 1280x600: no cover; buttons reached by scrolling the card |
| 3 | US-043 | queue, edit, cancel | 375 / 1280 | pass | `q-extra/queued-375.png`, `queued-1280.png`; `s7` | one box; "sent at the turn end; kept in memory only" with Edit and Cancel queued text |
| 4 | US-043 | know why I cannot write | 375 / 1280 | pass | `off-375x812`, `idle-375`, `gone-375`, `s5`, `s7` | one line in the place of the box: bridge off (with Open Settings), "This session is idle…", "This session is no longer active…" |
| 5 | US-044 | change the model | 375 / 1280 | pass | `s1`, `s3`; `act.mjs` | the picker is in the box; a refusal "Model not changed: Model not found" is beside it (alert at top 687 of 800) |
| 6 | US-043 | switch to another session | 1280 | pass by test and code only | `s1` | the narrow list is beside the chat; the other-row click was not driven in the real page (`ChatFrame.test.jsx:280`: same list element) |
| 7 | US-043 | keyboard only | 375 / 768 / 1280 | pass | `extra.mjs` Tab order | heading → Changes → Details → Stop → conversation → steps, no `(!)` (out of the window) in the printed sequence; the card and box part of the order was not in the 22 printed stops |
| B-a | baseline | default | 375 / 1280 | pass | `s1`, `s3` | Send (green arrow when there is text) is in view at both widths |
| B-b | baseline | default | 375 / 1280 | pass | `s1`, `s3` | header, conversation, card, box in one reading order |
| B-c | baseline | default | 375 / 1280 | pass | `s1`–`s7` | even gaps; the Details box at 375 is clipped at its bottom edge by design (it scrolls) |
| B-d | baseline | default | 375 | pass | measured by `states.mjs` (`small: []` at 375x812, 375x667, 375x400) | every control in the header, Details, cards and box is at least 44 px high at 375 |
| B-e | baseline | default | 375 / 1280 | not checked: font size not measured | `s3` | body text looks readable and contrast is clear; the header's second line and the labels (`--fs-label`) are small, and I did not measure 16 px |
| B-f | baseline | named states | 375 / 1280 | pass | `s5`, `s7` | bridge off, idle, ended, gone, lost stream, queued, reply: each says in words what happens and shows its action |
| B-g | baseline | an action | 375 / 1280 | pass | `s7` | Stop opens its confirm in the header; a refusal shows its alert at the box |
| B-h | baseline | 375 | 375 | pass | `docW [375,375]` in all 375 lines, `app-320` `[320, 640, 640]` | no sideways scroll, no clipped control |
| B-i | baseline | all | 375 / 1280 | pass | `s1`–`s8` | one accent, one button style, one radius; the frame uses the tokens (grep) |

ux-evaluate: 15 pass (of which 1 by test and code only), 0 fail, 1 not checked (B-e), 0 not checkable. Overall: not "pass" by the skill's strict rule because of B-e (`not checked`); no `fail`. The skill turns a `not checked` into a P2 finding: **P2, B-e: body font size at 375 not measured** (I ran out of calls; the CSS uses `--fs-body` for the box and the log).

Design pictures beside the app: the frame, the header, the narrow list without bars, the box with the three pickers, Interrupt and Send, the card above the box and the phone header are as in the four pictures; the differences are the ones named above.

## Findings in one list

P0: none. P1: none. P2: `LiveView.jsx:864` (no test for a terminal panel not marked as chat; mutant survived); `PRD.md:233` (FR-131 still says "panel header"); B-e not measured. P3: `LiveView.jsx:660,790,802` (stale `place`), `ChatFrame.jsx:55-70` (stick-to-end only in a real run), `appsession.css:433-440` (8 px conversation in a 400 px window while a card waits), `LiveAppPanel.test.jsx:67` (group name), guide wording on `AppControls` (accepted, Auto decision 8).

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `web/src/ChatFrame.test.jsx` (372 lines, 25 cases) plus the 7 changed pin tests: `AppSessionEntry.test.jsx`, `LiveAppPanel.test.jsx`, `LivePanel.test.jsx`, `LiveRename.test.jsx`, `LiveSteer.test.jsx`, `PastSessions.test.jsx`, `SubAgents.test.jsx`. Gap: a terminal panel is not pinned (P2) |
| Verification command run | ☑ pass, with a repeat | First run of `(cd web && npm test && npm run build) && python3 scripts/check_static.py .`: exit 1, `Tests 1 failed \| 2045 passed (2046)`, the failure `FlowEditor.test.jsx:291` `toHaveFocus` (not in this diff; known flaky). The `.` is refused by `check_static.py` (exit 2). Run apart: `npm --prefix web test` → `Test Files 57 passed (57)`, `Tests 2046 passed (2046)`; `npm run build` → `built in 248ms`; `python3 scripts/check_static.py` → `check_static: ok`. 5 later full runs: 2046 of 2046 each |
| Negative cases hold | ☑ pass | 4 mutants: 3 killed, 1 survived (P2). Each undone; `git diff -- web` empty afterwards |
| verify | ☑ pass | auto-run by hook, session 524e11bf-67cf-4c7b-a856-49f72e8d6eb5, commit dbc7d6d00ebfd8db7ced096be44db8540d9470b5, log .claude/verify-runs/T153-dbc7d6d00ebf.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T153.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | the diff's 25 files and the callers of `SessionPanel`, `Composer`, `Conversation`, `FilterBar`; `rust/` and the terminal files not read for logic (not in the diff) |
| Full smoke suite still green (no regression) | ☑ pass | 2046 of 2046 (rerun), and the `main` vs branch pictures of the parts that must not change are identical or differ by 1 level on 58 anti-aliased pixels |
| **Companion score (easy-verifier)** | ☑ N/A | not run in this review (no tool call spent on it) |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | `qa/cmp.py`: `list-1280`, `form-1280`, `past-*`, `term-*` identical; `list-375` 50 px and `form-375` 8 px differ by 1 colour level; chat pictures beside the 4 design pictures: `qa/s1.png`–`s3.png` |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | `shell.test.js` in the 2046 passed; grep of the added CSS lines: no `#hex`, `rgb`, `hsl`, font-family or font-size literal, no `transition`/`animation` (only `var(--…)`). Fonts judged by eye from the pictures (Inter text, Plex Mono commands) |
| **UI: Responsiveness at target viewports** | ☑ pass | 1280x800, 1280x600, 700x800, 640x400, 375x812, 375x667, 375x400 (+ 320x640, 768x900 by `extra.mjs`): no page scroll, no sideways scroll, box in the window, 44 px targets at 375; 768 (tablet) pictures `q-extra/*-768.png` not read |

---

## Demonstration

**BEFORE** (measurement and picture of `U/static-main`, run `2026-12-04` by `python3 run.py <U>/static-main <U>/q-base-main base.mjs`): the same open session on `main` at 1280x800 and 375x812 is a card inside the long Live page, not a chat: the page title, the numbers ("All sessions", "Cache reuse", "Next actions", "Plan limits") and the filters stand around it, the header facts (Project, Kind, Session, Account, Branch, Last record) take the top of the panel, and the message box is below the conversation, out of the window until the page is scrolled. Pictures: `/tmp/claude-1000/s/596574547852/scratchpad/ui/q-base-main/chat-1280.png`, `chat-375.png` (read side by side with the branch in `qa/s8.png`).

**AFTER** (`U/static-t153`, same script, same data): a header of one or two lines, the conversation as the only scroll, the cards above the message box, the box at the bottom of the window with model, mode, effort, Interrupt and Send, and a narrow list beside it. Measured (`states.mjs`, 115 lines `ok`): `app 1280x600` document height 600 = window 600, box 486–600, log at its end; `appLong 375x667` document 667 = window 667, a 16,000-character command whose card scrolls (`cardsScroll 10777`) with every button reached. Pictures: `/tmp/claude-1000/s/596574547852/scratchpad/ui/q-base-t153/chat-1280.png`, `q-st1/app-1280x800.png`, `q-st1/appCard-375x812.png`.

**DELTA**: the owner can read the newest text, type, answer a permission or a question and stop the session in one window without scrolling the page, with the other sessions in a narrow list beside it.

**WITNESS**: the second reviewer (qa-expert, fresh context, did not write the code), 2026-12-04, on `55cb9c8dd34482fb7a81f33d6c1fa0b943d7292a`; the run records are in `qa/verify.out`, `qa/st1.log`, `qa/st2.log`, `qa/act.log`, `qa/extra.log`, `qa/edge.log` of the scratchpad. Not derived from `memory/event-trace/T153.jsonl`.

## What I did not check

- Companion score (easy-verifier): not run.
- Body font size at 375 (B-e); fonts by eye only.
- The popped-out terminal window (`TermWindow`) in the browser; one session alone in the list; the New session form with a chat open at 375; a toast over the box; the Brain page's chat button, the top bar and the address in the real app (page tests only); the 768 pictures; the pictures `lost-*`, `typed-*`, `bypass-*`, `form-open-*`, `filters-*`, `edge` (numbers only); `appCut`'s note text (page test only).
- The cause of the `LiveTerm` failure (above); no comparison with `main` for tests.
- `/verify`, the board, the merge, the Rust side: not mine and not run.

**Verdict: pass** — no P0 or P1. The Verification Command failed once on a known flaky test outside this diff (`FlowEditor.test.jsx:291`) and passed on all later runs. Recommended before merge, not blocking: pin the terminal panel's missing chat mark in a test (`LiveView.jsx:864`, P2), fix FR-131's "panel header" in `PRD.md:233` (P2), measure B-e.
