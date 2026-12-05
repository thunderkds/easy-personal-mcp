# TASK_REVIEW — T161: Live chat 7 — In the brain chat, Claude's answers to automatic messages fold into the grey line too

> **Safety rule for every run of this task, also `/verify`**: open no real conversation and never run the installed `easy-brain`.
> Start the app only with a temp `HOME`, a temp `EASY_PERSONAL_HOME`, an empty folder as `EASY_PERSONAL_AGENT_ROOT`, a fake
> `easy-brain` and `PATH=/usr/bin:/bin`, on made-up data. Leave the owner's running app and its port alone. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T161.md`. "Auto decisions", "Supervisor's real run" and "Demonstration" are by the Supervisor (who
> wrote the code); the rest is filled by the reviewer (fresh context).

---

## Auto decisions

Mode: auto
1. The steps of an automatic turn fold with its texts, and the line counts both ("2 automatic updates · 1 answer · 3 steps") — RULE: `tasks/TASK_GUIDE_T161.md § Acceptance Criteria` (2)
2. A call with no result folds as a step when the session does not work; it stays in view only while it runs — FACT: `web/src/steps.js:50 "\`running\` only while the session works"`
3. Opened, a turn draws its automatic messages as plain text (no nested "1 automatic update" lines) and its finished steps in a row as one T152 line — RULE: `tasks/TASK_GUIDE_T161.md § Acceptance Criteria` (7)
4. A turn's open state is kept by the `k` of its automatic messages only, so opening a turn never opens the step lines inside it — RULE: `tasks/TASK_GUIDE_T161.md § Approach` (`useOpened` keys by the members' own `k`)
5. The grey line's words wrap at 375 px (`.turn-autos .turn-words` as `.turn-group .turn-words`): before, "24 automatic updates · 24 answers · 36 steps" ran under its arrow — RULE: `tasks/TASK_GUIDE_T161.md § Acceptance Criteria` (10)
6. The screenshots use a fake server with the built page; the run on the real server is the auto verify run — RULE: `tasks/TASK_GUIDE_T161.md § Evaluation & Acceptance` (Success Criterion 8)
7. The four P3 findings of the reviews are left open (indent of Claude's texts in an open turn; a failed step, sub-agent card or todo list shows only when its turn is opened; `inner` worked out on every refresh; README does not say the line starts closed) and listed under `Not done:` — RULE: `.claude/skills/code-review/SKILL.md § Severity Scale` (P3: must fix before merge — Optional)
Checks: tests `npm test` in `web` on the tree of `f2ab95e6` — 2221 passed, 58 files; `npm run build` — built; `python3 scripts/check_static.py` — `check_static: ok`; red run of the 3 test files against `main`'s `web/` (`720f8bed`) — 14 failed, 133 passed; ux-evaluate by the Supervisor — pass; reviews — fresh-context `Reviewer: T161`: PASS on `c1d6ca6b` (0 P0, 0 P1, 2 P2, 4 P3), the 2 P2 test gaps closed in `f2ab95e6`, then a second fresh `Reviewer: T161`: PASS on `f2ab95e6` (0 P0, 0 P1, 0 P2, 4 P3), both mutations red; the Supervisor loaded `code-review` (lane `C2, 10 files, 325 lines, FITS`; one P2, the stale `README.md:223`, fixed in `f2ab95e6`) and `security-review` (one read-only scan of `main...c1d6ca6b`: no finding; no new HTML, storage, URL, console or request; `rust/` unchanged)
Memory: pending (after the auto verify pass)
Not done: merge (admin: after the auto verify pass); auto verify: ☑ pass (session 0f8bd25b-a76b-44f7-9d89-cf457fb705d0, commit 6e1302c47ce9, log .claude/verify-runs/T161-6e1302c47ce9.log in the main checkout; started from the main checkout after the board row moved there in `ec53cf82`; install, `--version`, `ping`, MCP stdio, `vitest run` 2221 of 2221, `vite build`; it did not look at the screens in a browser: Success Criterion 8 rests on the ux-evaluate runs above, on a fake server); push (told not to); the 4 P3 findings (decision 7) — yours to confirm
Paused: done not moved — Gate 5: no test run in memory/event-trace/T161.jsonl (the hook read the main checkout's trace, 1 line; this session's test runs are in the worktree's trace, 101 lines; as on T157)
Paused: done not moved — Gate 5: no test run in memory/event-trace/T161.jsonl; report incomplete: auto verify slot

## Supervisor's real run (2026-12-05, built page of `edd56ef6`)

Driver: `/tmp/claude-1000/s/036061655149/scratchpad/ux161/fake.mjs` (a fake server: the built page of this branch, made-up Live
snapshots and a made-up brain chat of 13 automatic turns, 2 typed messages; `after` answers no new entries) and `drive.mjs` (headless
Chrome over its debug port). Not the Rust server. Nothing real was read or sent. Pictures in `out/` beside the driver, each opened with Read.

| # | Check | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|
| 1 | AC 2, 3, 4: closed lines, typed turns and the newest answer | 375 / 1280 | pass | `brain-closed-375.png`, `brain-closed-1280.png` | "24 automatic updates · 24 answers · 36 steps", the two typed bubbles and their answers, then "2 automatic updates · 1 answer · 3 steps" and the newest answer "Made-up: noted the report of helper 13." under it |
| 2 | AC 7: open the last line | 375 / 1280 | pass | `brain-open-375.png`, `brain-open-1280.png` | the tick and the report as plain indented text, "Made-up: tick 13 …" as Claude's text, "Read 2 files, ran 1 command" as one step line, arrow turned |
| 3 | AC 8: open state and focus through a 2 s refresh | 375 / 1280 | pass | (measured) | `aria-expanded` `true` before and after, `document.activeElement` the line's button |
| 4 | AC 1: another session | 375 / 1280 | pass | `plain-closed-375.png`, `plain-closed-1280.png` | the same entries draw as on `main`: "1 automatic update" lines, Claude's texts and "Read 2 files, ran 1 command" in view |
| 5 | AC 10: fit | 375 / 1280 | pass | `brain-closed-375.png` | the line wraps to two lines beside its arrow; no sideways scroll of the page or the log; 44 px high at 375, 32 px at 1280; 16 px words |
| B-a | one primary action | 375 / 1280 | pass | `brain-closed-*.png` | the box and Send stay the screen's action, in view; the change adds no action |
| B-b | hierarchy | 375 / 1280 | pass | `brain-closed-*.png` | bubbles, Claude's text, then the quieter grey lines |
| B-c | spacing | 375 / 1280 | pass | `brain-open-1280.png` | open members on the same indent and border as T152 / T156 |
| B-d | touch targets | 375 | pass | `brain-closed-375.png` | measured 351 x 44 px |
| B-e | readable text | 375 / 1280 | pass | all | computed 16 px; muted colour as T156 |
| B-f | states | 375 / 1280 | pass | `brain-closed-*`, `brain-open-*` | closed and open; loading and error unchanged |
| B-g | feedback | 375 / 1280 | pass | `brain-open-*.png` | the arrow turns and the turn's entries show |
| B-h | phone layout | 375 | pass | `brain-closed-375.png` | the long line wraps, nothing clipped, no sideways scroll |
| B-i | one visual language | 375 / 1280 | pass | all | the existing fold look and tokens only |

ux-evaluate: 14 pass, 0 fail, 0 not checked, 0 not checkable. Overall: pass. Page exceptions: none.

---

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass / ☐ fail | `web/src/steps.test.js` (9 new cases, SC 1-5), `web/src/Steps.test.jsx` (8 new, AC 1-5, 7, 8), `web/src/LiveBrainChat.test.jsx` (2 new, SC 6). First review: two gaps, both P2 (Findings 1 and 2: AC 1's sub-agent case and the nested focus holder). Both closed by two tests in `web/src/Steps.test.jsx` in `f2ab95e6` (second review below) |
| Verification command run | ☑ pass / ☐ fail | `cd web && npm test`: `Test Files  58 passed (58)`, `Tests  2220 passed (2220)`; `npm run build`: `✓ built in 173ms`; `python3 scripts/check_static.py`: `check_static: ok` (run by the reviewer on `c1d6ca6b`). Again on `f2ab95e6`: `Test Files  58 passed (58)`, `Tests  2221 passed (2221)`; `✓ built in 193ms`; `check_static: ok` |
| Negative cases hold | ☑ pass / ☐ fail | Three mutations, each reverted at once (`git diff --stat` empty after): (a) `note` taken out of `ENDS_TURN`: 1 red, "a note ends the turn and is never folded (SC 5)"; (b) `keep` only the newest text: 3 red (SC 4, AC 5, the focus case); (c) `brain && !open` to `brain` in `SubAgents.jsx`: **0 red** (Finding 1); (d) the nested step of `holder` in `Transcript.jsx` cut: **0 red** (Finding 2). (c) with a second text in the sub-agent log gave `Expected "1 automatic update" / Received "1 automatic update · 1 answer"`, so the code is right and the test is too weak. On `f2ab95e6` (c) and (d) redone: (c) 1 red, "a sub-agent's log of the brain chat draws as before (AC 1)"; (d) 1 red, "a step that had the focus and joins a closed line inside an open turn gives the focus to that line, not to the turn"; both reverted at once, `git diff --stat -- web` empty |
| verify | ☑ pass | auto-run by hook, session 0f8bd25b-a76b-44f7-9d89-cf457fb705d0, commit 6e1302c47ce9ef5b02c52d8f2319b065dcf6e51b, log .claude/verify-runs/T161-6e1302c47ce9.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T161.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass / ☐ fail | `steps.js`, `Transcript.jsx`, `SubAgents.jsx`, `SessionPanel.jsx`, `appsession.css` and the callers: `LiveView.jsx:1001` (only `brain` source), `PastSessions.jsx:159` (`Conversation` with no `brain`), the only `<SessionPanel` is `LiveView.jsx:997`. `lane_check.py`: `lane: C2, 10 files, 325 lines, FITS; unpredicted: tasks/TASK_GUIDE_T161.md, web/src/Steps.test.jsx, web/src/appsession.css, web/src/steps.test.js` (the guide said `app.css`; the selector is in `appsession.css`) |
| Full smoke suite still green (no regression) | ☑ pass / ☐ fail | the whole `npm test` above: 2220 of 2220 on `c1d6ca6b`, 2221 of 2221 on `f2ab95e6`; `git diff --stat main...f2ab95e6 -- rust` is empty |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☑ N/A | easy-verifier not run |
| **UI: Visual regression (diff or verdict pasted)** | ☐ pass / ☐ fail / ☑ N/A | no baseline pictures in the repo; the other session's draw (`plain-closed-*.png`) read by eye as the same as before: "1 automatic update" lines, texts and "Read 2 files, ran 1 command" |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass / ☐ fail / ☐ N/A | one CSS selector added (`.turn-autos .turn-words` as `.turn-group .turn-words`), only existing tokens; computed font 16px on the line and on Claude's text |
| **UI: Responsiveness at target viewports** | ☑ pass / ☐ fail / ☐ N/A | 375 and 1280: `sideways false`, `logSideways false`; the long line wraps to two lines at 375 (44px high, 351px wide) and is one line at 1280 (32px high) |

---

## Demonstration

**BEFORE** (2026-12-05T09:24:00Z, the 3 test files of `edd56ef6` run against `main`'s `web/` at `720f8bed`, in a scratch copy):

```
     × an automatic turn is one line with its answers and steps; the owner's turn after it is not folded (SC 1)
     × the newest text of the conversation stays in view under its line; the line counts the rest (SC 3)
     × a running step stays in view while the session works; with no work it is a step of the line (SC 4)
     × a note ends the turn and is never folded (SC 5)
     × the answers of an automatic turn are in its closed line; the owner's turn after it is not (AC 2, 3)
     × opened, it shows every message, answer and step in order, drawn as today; a step opens to its input (AC 7)
     × the newest answer stays in view; when a newer one comes, it goes into its line (AC 4)
     × stays open, with its focus, through the refresh, when entries join it and after Load earlier; nothing it showed is drawn anew (AC 8)
     × the brain chat folds its answers; another session draws as before
 Test Files  3 failed (3)
      Tests  14 failed | 133 passed (147)
```

**AFTER**: the same 3 files on `edd56ef6`: all pass; `npm test` 2220 passed, 58 files.

**DELTA**: in the brain chat, Claude's answers and steps for loop ticks and helper reports sit inside the grey line, so the screen shows what the owner typed, Claude's answers to it and Claude's newest text; every line still opens.

**WITNESS**: the Supervisor's run above; the reviewer's own runs below.

---

## Independent review

**Verdict: pass.** P0: 0, P1: 0, P2: 2, P3: 4. Reviewed commit `c1d6ca6b` (code `edd56ef6`, base `main` at `720f8bed`), by `Reviewer: T161` in a fresh context, from the code; the Supervisor's record was not taken as proof. Persona pass by hand: correctness, testing, maintainability, standards, security, over-engineering (no new dependency, one new function `turns` and one helper `turnWords`, each with callers), ux-evaluate. Reachability: entry point `<Transcript>` through `SubAgents.jsx` found.

### Findings

| # | Sev | File:line | What | Why | Conf |
|---|-----|-----------|------|-----|------|
| 1 | P2 | `web/src/Steps.test.jsx:541-551` (the test "a sub-agent's log of the brain chat draws as before (AC 1)") | The test cannot fail if `SubAgents.jsx:237` is changed from `brain={brain && !open}` to `brain={brain}`: its sub-agent log has one text, and that text is the newest of the log, so it is kept in view and the draw is the same either way. Mutation run: the test stayed green. With a second text before `done` in that log the test goes red (`Expected "1 automatic update" / Received "1 automatic update · 1 answer"`) | The guide names "the brain chat's sub-agent logs never fold" in AC 1 and the "Look hard at" list; the only guard for it is a test that does not guard it. The code is right today; a later edit could lose it unseen | 100 |
| 2 | P2 | `web/src/Transcript.jsx:401` (`holder`, the part `holder(x.inner) ?? x`) | No test reaches the case "a step that had the focus goes into a closed group inside an OPEN turn". Mutation run: replacing the line by `return x` kept all of `Steps.test.jsx` green. The case is reachable: a running step in an open turn finishes at the next refresh and joins the step line before it | In that case the focus would go to the turn's head instead of the step line the step went into (AC 8, the focus). Small harm, but it is a branch written for this ticket with no check | 100 |
| 3 | P3 | `web/src/Transcript.jsx:346`, `:328` (`Other`, `Message`) with `appsession.css:111` | In an open turn the `auto` messages and the step lines are indented with a border (`data-grouped`), Claude's texts are not (`Message` does not take `grouped`). In `brain-open-375.png` the turn's last text ("noted the report of helper 13.") looks the same as one outside the turn, so the end of an open turn cannot be seen | AC 7 says "drawn as today", so this follows the guide; the cost is only reading: where the open line ends is a guess | 75 |
| 4 | P3 | `web/src/steps.js:167-179` (`turns`) with `Auto decisions` 2 | Only a running step stays in view. A failed step, a sub-agent card, a todo list and a call with no result while the session does not work (for example an open question) go into the closed turn and are seen only when it is opened. `groupSteps` for the other conversations keeps these always in view (`joins`, line 111). Counted in "N steps", and the guide's AC 5 asks only for running steps, so this is within the guide | The owner may be surprised that a failed step in the brain chat is hidden under a grey line; a count of failed steps in the words would cost one clause. Raise to the Supervisor, not a defect | 75 |
| 5 | P3 | `README.md:223` | Says a program's messages are one grey line and does not say that the brain chat's grey line also holds Claude's answers and steps (FR-157). Stale-reference sweep hit outside the guide's `Files to Change`. Note: at review time `git status` showed `README.md` modified in the worktree, not by this reviewer and not in `c1d6ca6b`; I left it as it is | Docs drift | 75 |
| 6 | P3 | `web/src/steps.js:178` | `inner: lineUp(turn, stepsOnly)` is worked out for every turn on every refresh, also for closed turns that never use it. At 2000 entries (`MAX_KEPT`) it is a second linear pass; `npm test` shows no slowness | Could be lazy; not worth a change on its own | 75 |

Gate: nothing with confidence below 75 is listed. No P0 or P1.

### Security review (Risk Medium), by hand

| Check | Result | Evidence |
|-------|--------|----------|
| Text drawn as React text only | pass | `git diff main...c1d6ca6b -U0` over the five source files, added lines grep `dangerously\|localStorage\|sessionStorage\|console\|fetch\|location\|history\.`: no hit; the only match in the files is the comment at `Transcript.jsx:7` that forbids them. `Autos` shows `turnWords(group)`, built from counts only; texts of messages and answers still go through `Other`, `Message` and `Markdown` as before |
| Nothing new stored (localStorage, URL, console) | pass | same grep; `opened` is React state keyed by the page's own counter `k`, never persisted |
| No new request or route | pass | no `getTranscript` / `getJson` call added; `brain` comes from `LiveView.jsx:1001`, where `useBrainChat` already read `GET /api/brain` (no second read) |
| No change on the server | pass | `git diff --stat main...c1d6ca6b -- rust` prints nothing |
| New secrets or content leak | pass | the words of the line are fixed text plus numbers |

### Acceptance Criteria

| # | Verdict | Evidence |
|---|---------|----------|
| 1 | pass (test gap, Finding 1) | `LiveBrainChat.test.jsx` `T161: ... (criterion 1)`: the chat folds, another session draws as before, no `chat` folds nothing; `Steps.test.jsx` "without `brain`"; `SubAgents.jsx:237` `brain && !open`; `PastSessions.jsx:159` gives no `brain`; `git show` of `steps.js`: `groupSteps` with `brain` off is `lineUp(entries, runOf)`, the old loop with the same `runOf`, and `steps.test.js` "with `brain` off the lines are today's" passes with the old tests untouched. Screenshot `plain-closed-*.png` |
| 2 | pass | `steps.test.js` SC 1 words `2 automatic updates · 1 answer · 2 steps`, `1 automatic update · 2 steps` (no answers), `1 automatic update` (only autos); `brain-closed-*.png` shows "24 automatic updates · 24 answers · 36 steps", closed |
| 3 | pass | `steps.test.js` SC 1 (`user` and its text after the line) and the `reply` loop in the SC 5 test; `Steps.test.jsx` AC 2, 3: `mine` and `answer to mine` in view; screenshot: the two typed bubbles with their answers |
| 4 | pass | `steps.test.js` SC 3 (newest kept, and with a later turn the older one goes into the line); `Steps.test.jsx` AC 4 across a 2 s refresh; the newest text in a typed turn (SC 1) leaves nothing kept; screenshot: "noted the report of helper 13." under the line |
| 5 | pass | `steps.test.js` SC 4 (`kept: [2]` while working, folded with no work); `Steps.test.jsx` AC 5: `Running npm`, the text and "Claude is working" in view. Mutation (b) turns 3 tests red |
| 6 | pass | `steps.test.js` SC 5, `[auto, note, text]` gives the turn, the note and the text, and the loop over `user` and `reply`; mutation (a) turns it red |
| 7 | pass | `Steps.test.jsx` AC 7: open line shows every message, answer and step in order; "Read 2 files" opens to `Read a`, `Read b`; the input and result of a step open; the sub-agent test presses the turn and then `Open log`; `brain-open-*.png` |
| 8 | pass (Finding 2) | `Steps.test.jsx` AC 8: open, 2 s refresh with entries joining, the old answer's `<li>` is the same node, *Load earlier* keeps the key (`fold('3 automatic updates · 1 answer')` is the same button), open, focused; the focus-into-closed-turn case; my run of the driver: `aria-expanded true` and the line focused before and after a refresh at 375 and 1280 |
| 9 | pass | the diff touches no cut, cap, paging or `skipped` code; `rust/` empty; `Transcript.jsx` `useTranscript`, `merge`, `trim` unchanged (not in the diff) |
| 10 | pass | UX table below |

### Success Criteria

| # | Verdict | Evidence |
|---|---------|----------|
| 1 | pass | `steps.test.js` "an automatic turn is one line ... (SC 1)" |
| 2 | pass | "with `brain` off the lines are today's (SC 2)"; all the earlier tests of that file unchanged and green |
| 3 | pass | "the newest text ... stays in view (SC 3)" |
| 4 | pass | "a running step stays in view ... (SC 4)" |
| 5 | pass | "a note ends the turn ... (SC 5)" |
| 6 | pass | `LiveBrainChat.test.jsx` (2 new) for brain versus another live session and no `chat`; open, refresh, *Load earlier* and focus in `Steps.test.jsx` |
| 7 | pass | my screenshots, UX table below |
| 8 | not done here | the auto verify run is the `verify` row, left to the hook; not run by me (told not to) |

### Edge Case Checklist

| Case | Verdict | Evidence |
|------|---------|----------|
| A turn with only steps and no text | pass | `steps.test.js` "a turn with steps only names no answers": `1 automatic update · 2 steps` |
| Newest text in a turn the owner started | pass | SC 1 test: `[…, user, text]` gives no kept text and the text is a plain entry |
| An open line whose newest answer moves into it at the next refresh | pass | `Steps.test.jsx` AC 8: `first` keeps its `<li>` while `second` joins; open turns draw in order, so nothing is moved |
| An unknown kind inside a turn | pass | `steps.test.js` "records of other kinds go along": `new-kind` stays in the turn, does not end it |
| A `skipped` entry inside a turn | pass | the same test and "only automatic messages" (`[auto, skipped, auto]` is one turn) |
| The chat id changes, or no `chat` | pass | `LiveBrainChat.test.jsx` "with no chat named, nothing folds and nothing fails" (a 500 from `/api/brain`); a changing id is a prop change that recomputes `lines` (`useMemo` deps carry `brain`), and the open state is by `k`, so nothing is lost; not tested for the change itself |
| Only `auto` entries | pass | `[auto, skipped, auto]`: `2 automatic updates`, as T156's |

Also checked by reading: keys of the flat list stay unique (`group-<min k>` of autos or steps, `e.k` of entries; `k` is unique per entry); the key of a turn is its first automatic message's, so it holds when answers join, when older entries are put in front (test), and when `MAX_KEPT` trims the front (the open state is by any member in `groups`, and a turn is opened by all its automatic messages at once); `Autos` and `Group` get the same `grouped` prop path as before for the other conversations (`data-grouped` is `undefined` when false); `useMemo` now also lists `working`, which for `brain` off only makes new line objects, with no change in what is drawn.

### UX (ux-evaluate, the reviewer's own run)

Driver: the Supervisor's `fake.mjs` and `drive.mjs` unchanged, on port 47162, serving the built page of this tree with made-up data; headless Chrome on its own debug port; the real app, the Rust server and `easy-brain` were not started. Pictures in `/tmp/claude-1000/s/036061655149/scratchpad/rv161/`, each opened with Read.

| # | Check | Width | Verdict | Screenshot | Reason |
|---|-------|-------|---------|------------|--------|
| 1 | Closed lines, typed turns, newest answer | 375 / 1280 | pass | `brain-closed-375.png`, `brain-closed-1280.png` | "24 automatic updates · 24 answers · 36 steps" and "2 automatic updates · 1 answer · 3 steps" as grey lines; the owner's two bubbles each with Claude's answer; "noted the report of helper 13." under the last line |
| 2 | Opened line | 375 / 1280 | pass | `brain-open-375.png`, `brain-open-1280.png` | the tick and the report indented with a border, Claude's text between, "Read 2 files, ran 1 command" as one step line, the arrow turned down. See Finding 3 for the texts not indented |
| 3 | Open and focus through a refresh | 375 / 1280 | pass | (measured, `results.json`) | `expanded true` and the line focused before and after 2.6 s, both widths |
| 4 | Other session unchanged | 375 / 1280 | pass | `plain-closed-375.png`, `plain-closed-1280.png` | "1 automatic update" lines, texts, "Read 2 files, ran 1 command", "Claude is working" |
| 5 | Fit | 375 / 1280 | pass | `brain-closed-375.png` | the long line wraps to two lines beside its arrow, nothing under the arrow; 351 x 44 px at 375, 32 px at 1280; `sideways false`, `logSideways false` both widths |
| B-a | One primary action | 375 / 1280 | pass | all brain shots | the box and Send stay the action; the line adds none |
| B-b | Hierarchy | 375 / 1280 | pass | `brain-closed-*.png` | bubbles, Claude's text, quieter grey lines |
| B-c | Spacing | 375 / 1280 | pass | `brain-open-*.png` | same indent and border as T152 / T156 |
| B-d | Touch targets | 375 | pass | `brain-closed-375.png` | 44 px high line button |
| B-e | Readable text | 375 / 1280 | pass | all | computed 16px; muted colour as T156 |
| B-f | States | 375 / 1280 | pass | closed and open shots | loading and error unchanged by the diff |
| B-g | Feedback | 375 / 1280 | pass | `brain-open-*.png` | arrow turns, entries show |
| B-h | Phone layout | 375 | pass | `brain-closed-375.png` | wraps, nothing clipped, no sideways scroll |
| B-i | One visual language | 375 / 1280 | pass | all | existing fold look and tokens only |

ux-evaluate: 14 pass, 0 fail, 0 not checked. Overall: pass. Page exceptions: `[]`.

### What I could not check

- The auto verify run (Success Criterion 8): the real Rust server with a temp `HOME` and a fake `easy-brain`. Left to the hook; I did not start the real app.
- A real brain chat file of 1,700+ answers (the guide says copy none into the repo): speed of `turns` at `MAX_KEPT` was not measured, only that the suite and the driver's 13-turn made-up chat are fast.
- A running step whose call is a sub-agent spawn inside a folded turn with a live sub-agent state: the draw uses the same `draw` as before, but I ran no such page.
- Keyboard Enter and Space: the lines are `<button>`s, as T156's; I clicked in the driver and tests and did not send the keys.
- Browsers other than headless Chrome.

### Second review (f2ab95e6)

**Verdict: pass.** P0: 0, P1: 0, P2: 0, P3: 4. Reviewed commit `f2ab95e6` (base `main` at `720f8bed`), by `Reviewer: T161` in a fresh context, from the code. The whole change `git diff main...f2ab95e6` was read again, with extra weight on `git diff c1d6ca6b f2ab95e6`: that diff is `web/src/Steps.test.jsx` (two tests), one sentence of `README.md:223`, and the record file. `git diff --stat c1d6ca6b f2ab95e6 -- web/src` lists only `web/src/Steps.test.jsx`, so no source of the page changed since the first review. Persona pass by hand: correctness, testing, maintainability, standards, security, over-engineering (nothing new in this step: no function, no option), ux-evaluate (cited, see below).

#### Findings

| # | Sev | File:line | What | Why | Conf |
|---|-----|-----------|------|-----|------|
| 1 | P2 closed | `web/src/Steps.test.jsx:552-562` (was 541-551) | First review's Finding 1 is closed. The sub-agent log now has two texts (`checked`, then `done`) and expects `['checked', 'done']` in view with the line `1 automatic update`. Mutation `brain={brain && !open}` to `brain={brain}` in `SubAgents.jsx` turns exactly this test red | The test now guards AC 1's "sub-agent logs never fold" | 100 |
| 2 | P2 closed | `web/src/Steps.test.jsx:541-550`, guarding `web/src/Transcript.jsx:401-404` (`holder`) | First review's Finding 2 is closed. The new test opens the turn, focuses the running step, lets it finish at the next poll, and expects the lines `['1 automatic update · 2 steps', 'Read 1 file, ran 1 command']` with focus on the step line. Mutation of `(holder(x.inner) ?? x)` to `x` turns exactly this test red | The branch written for this ticket now has a check | 100 |
| 3 | P3 | `web/src/Transcript.jsx:346`, `:328` with `appsession.css:111` | Unchanged from the first review (Finding 3): the texts in an open turn are not indented, so its end cannot be seen. Follows AC 7 "drawn as today" | Reading only | 75 |
| 4 | P3 | `web/src/steps.js:167-179` | Unchanged (first review Finding 4): a failed step, a sub-agent card or a todo list in a closed turn is seen only when opened. Within the guide's AC 5. Raise to the Supervisor | Owner may be surprised | 75 |
| 5 | P3 | `web/src/steps.js:178` | Unchanged (first review Finding 6): `inner` is worked out for every turn on every refresh | Could be lazy | 75 |
| 6 | P3 | `README.md:223` | First review's Finding 5 is closed: the sentence now says the brain chat's line also holds what Claude said and did, "3 automatic updates · 2 answers · 4 steps", and that the newest answer stays in view. This matches FR-157. Sweep of `automatic update` outside `tasks/`: only `README.md`, `PRD.md`, `web/src/steps.js` and the three test files, nothing stale. Open only as a note: the README sentence does not say "closed by default", which the line itself shows | None needed | 75 |

Gate: nothing with confidence below 75 is listed. No P0 or P1. The first review's P3 numbers 3, 4 and 6 stay open as before (now rows 3 to 5); none blocks the merge.

Read of the two new tests: the focus test uses `working: true`, a running `bash` with `result: null`, then a poll that returns the result; the expected lines show the step joined the finished `Read` into one line inside the open turn, and `fold(...)toHaveFocus()` is the step line, not the turn's head. It uses the same helpers as its neighbours (`show`, `press`, `fold`, `settle`, `TRANSCRIPT_POLL_MS`), made-up text only. The sub-agent test change keeps the old assertion's meaning (a sub-agent log draws as before) and makes it able to fail.

#### Mutations (each reverted with the Edit tool at once; `git diff --stat -- web` empty after both)

| # | Mutation | Run | Result |
|---|----------|-----|--------|
| a | `web/src/SubAgents.jsx:237` `brain={brain && !open}` to `brain={brain}` | `npx vitest run src/Steps.test.jsx src/LiveBrainChat.test.jsx` | `Test Files  1 failed | 1 passed (2)`, `Tests  1 failed | 104 passed (105)`; red: "a sub-agent's log of the brain chat draws as before (AC 1)" |
| b | `web/src/Transcript.jsx:401-404` `(holder(x.inner) ?? x)` to `x` | `npx vitest run src/Steps.test.jsx src/LiveBrainChat.test.jsx src/steps.test.js` | `Test Files  1 failed | 2 passed (3)`, `Tests  1 failed | 147 passed (148)`; red: "a step that had the focus and joins a closed line inside an open turn gives the focus to that line, not to the turn", at the `toHaveFocus()` line |

#### Commands run and results

| Command | Result |
|---------|--------|
| `git diff --stat main...f2ab95e6` | 12 files, 505 insertions, 26 deletions |
| `git diff --stat c1d6ca6b f2ab95e6 -- web/src` | `web/src/Steps.test.jsx` only (13 insertions, 2 deletions) |
| `cd web && npm test` | `Test Files  58 passed (58)`, `Tests  2221 passed (2221)` |
| `cd web && npm run build` | `✓ built in 193ms` |
| `python3 scripts/check_static.py` | `check_static: ok` |
| `git diff --stat main...f2ab95e6 -- rust` | prints nothing |
| `git diff main...f2ab95e6 -U0 -- web/src README.md PRD.md`, added lines grep `dangerously\|localStorage\|sessionStorage\|console\|fetch\|location\|history\.\|getTranscript\|getJson` | one hit: `vi.stubGlobal('fetch', server)` in `LiveBrainChat.test.jsx` (a test's fake server, no page code) |
| `git status --short` after the runs | empty |

#### Security review (Risk Medium), by hand

| Check | Result | Evidence |
|-------|--------|----------|
| No `dangerouslySetInnerHTML`, no new storage, URL, console | pass | the grep above: no hit in page source; `Autos` shows `turnWords(group)`, built from counts only; texts still go through `Other`, `Message`, `Markdown` |
| No new request | pass | no `getTranscript` / `getJson` added; `brain` is a prop from `LiveView.jsx` through `SessionPanel.jsx:517` and `SubAgents.jsx` |
| No server change | pass | `git diff --stat main...f2ab95e6 -- rust` is empty |
| This step's own diff | pass | one test file and one README sentence |

#### UX

`git diff --stat c1d6ca6b f2ab95e6 -- web/src` lists only `Steps.test.jsx`, so the built page is the same as the one the first review and the Supervisor ran. The UX table of the first review (14 pass, 0 fail, Overall: pass, 375 and 1280 px) is cited as it stands; ux-evaluate was not run again, because no pixel of the page can differ. The build of `f2ab95e6` succeeded.

#### Acceptance Criteria after this step

AC 1 to 10 hold as in the first review. AC 1 (sub-agent logs) and AC 8 (focus into a group inside an open turn) now have a test that fails under the mutation, so "pass (test gap)" and "pass (Finding 2)" there become plain pass.

#### What I could not check

- The auto verify run (Success Criterion 8), real Rust server: left to the hook; I did not start the real app.
- Speed of `turns` at 2000 entries (`MAX_KEPT`) on a real brain chat file; same as the first review.
- Keyboard Enter and Space, and browsers other than headless Chrome; the lines are `<button>`s as T156's.
- The built page was not looked at again (see UX); only the test file changed.
