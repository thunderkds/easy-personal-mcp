# TASK_REVIEW — T155: Live chat 4 — Small open points of the chat frame

> **Safety rule for every run of this task, also `/verify`**: type, send, queue, answer, interrupt or stop nothing in a real
> session of the owner, and open no real conversation. Never run the installed `easy-brain`. Start the server only with a temp
> `HOME`, a temp `EASY_PERSONAL_HOME` and `PATH=/usr/bin:/bin`, on made-up data. Leave the owner's running app and its port alone.

> Sibling of `tasks/TASK_GUIDE_T155.md`. "Auto decisions" and "Supervisor's real run" are by the Supervisor (who wrote the code);
> the rest is filled by the reviewer (fresh context).

---

## Auto decisions

Mode: auto
1. The cases for `wantedApp`, `wantedId` and a chat that went away by *Close* are in `ChatFrame.test.jsx`, the ones for *Dock back* in `LiveTerm.test.jsx` — RULE: `tasks/TASK_GUIDE_T155.md § Files to Change (Predicted)`
2. The group name in `web/src/LiveAppPanel.test.jsx:67` ("the panel header") stays — RULE: `tasks/TASK_GUIDE_T155.md § Requirement (Pillar 1)` (out of scope)
3. The header's second line is 14 px; it is written down and not judged — RULE: `tasks/TASK_GUIDE_T155.md § Approach`
4. The first review (FAIL on `dd5e2e12`) is answered in `ab5302dc`: its P1 (a race in one new case) is fixed, its P3 (no case for *Past*) has a case, and a row no case used is gone. Its P2 (touch targets) is measured below. Only `web/src/ChatFrame.test.jsx` changed — RULE: `.claude/skills/code-review/SKILL.md § Severity Scale`
5. The old failure of `web/src/LiveTerm.test.jsx:175` is left as it is, now with its error text (first review, P3) — RULE: `tasks/TASK_GUIDE_T155.md § Requirement (Pillar 1)` (out of scope)
6. The two P3 notes of the second review (PASS on `ab5302dc`) are settled. The `Paused:` line below is the stop hook's own text from the time before the first review: the trace hook counts a plain `npm test` only, and the Supervisor had run `npm --prefix ... test`. Plain runs are in the trace since then, so the line is out of date and stays only as a record. The Edge Case boxes of the guide are ticked on `main` after the merge — RULE: `docs/claude-md/pipeline-stages.md § Stage 4: Review` (a change of the guide after the reviewed commit would need a new review)
Checks: tests `npm test` in `web` on the tree of `ab5302dc` — 2087 passed, 57 files, twice; `ChatFrame.test.jsx` alone 10 of 10 runs green; `npm run build` — built; `python3 scripts/check_static.py` — `check_static: ok`; reviews — two fresh-context `Reviewer: T155`: FAIL on `dd5e2e12` (1 P1, a race in a new test), PASS on `ab5302dc` (0 P0, 0 P1, 0 P2, 2 P3); the Supervisor loaded `code-review` and read the diff too; no `security-review` (Risk Low); HTML page `reports/code-review_T155_20261204T163000.html` (not in git); real run: `easy-personal-rs serve` on a throwaway `HOME`, driven over Chrome's debug port at 375 and 1280, on `main` and on the branch — see "Supervisor's real run" (auto-checked, not /verify)
Memory: `learnings.md` — 2026-12-04, a page test that reads too early, plain `npm test` for the trace (T155); `decisions.md` and `MEMORY.md` — after the merge, on `main`
Not done: merge (admin: after the auto verify pass); auto verify: ☑ pass (session 86e3ae7a-de79-45c2-8465-072508a59207, commit 7289e3d65b9a85a90b09ba6ce03af07a5a62781b, log .claude/verify-runs/T155-7289e3d65b9a.log); push (told not to); the old failure of `web/src/LiveTerm.test.jsx:175` (out of scope, its cause is in the first review); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)

Refused commands of the Supervisor: (1) the first combined verification command (nested brackets) was declined by the owner; it was run as plain, separate commands, as the owner then asked. (2) `git status --short` after the second review was refused by `pre_agent_step_limit` ("T155 has exceeded 90 tool calls without reaching Ready for Review ..."). The Supervisor stopped and reported it; the owner said to go on.

Paused: auto-mode check failed — no test run in memory/event-trace/T155.jsonl — write /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T155/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID with the task ID (minimal-track step 1): `mkdir -p /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T155/.claude/hooks/.state/active_task.d && printf '%s\n%s\n' "T155" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T155/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID`, then rerun the task's tests so the trace records them under the task, then stop [report d5a2d1c2ed2d]
Paused: done not moved — Gate 5: no test run in memory/event-trace/T155.jsonl

## Supervisor's real run (2026-12-04, build of `dd5e2e12` beside a build of `main`)

Driver: `/tmp/claude-1000/s/087614117272/scratchpad/ui/run.py` with `t155.mjs` (a copy of T153's driver). Server: the debug build of the T153 worktree (T155 changes no Rust) with `--static-dir`, temp `HOME`, `PATH=/usr/bin:/bin`. The list, the sessions and the answers are made up inside the page; the only write was one `POST /api/app-sessions`, answered in the page. No exception in the page.

Computed font sizes (Success Criterion 7), the same at 375x812 and 1280x800, root 16 px:

| Element | Size |
|---|---|
| `.turn-user > .turn-text` | 16px |
| `.md p` | 16px |
| `.md li` | 16px |
| `.prompt-text` | 16px |
| `.prompt-summary` | 16px |
| the box's `textarea` | 16px |
| header, second line (`.chat-head p`; not body text) | 14px |

Where *Back* leaves the page (`scrollY`; the focused row was in view each time):

| Flow | `main` 375 | branch 375 | `main` 1280 | branch 1280 |
|---|---|---|---|---|
| a row far down clicked, *Back* | 7412, as before the click | 7412, as before the click | 191, as before the click | 191, as before the click |
| then *New session*, its chat opens, *Back* | 503 | 503 | 191 (the old place) | 0 |
| a row clicked again, *Back*, then *Dock back* of a terminal, *Back* | 639 | 430 | 191 | 191 |

Where `main` and the branch are the same at a flow with no place, the browser itself left the page there or the focus brought the row into view. Pictures: `card`, `chat`, `term` and `back-click` at both widths are the same pixel by pixel on `main` and the branch; only `back-dock-375` and `back-new-1280` differ. Folders `out-main/` and `out-t155/` beside the driver.

The mutant for point 1 (`framed = selected !== null && form === null`, `web/src/LiveView.jsx | 7 +++++--` in `git diff --stat` together with the change): `× does not mark an open terminal as a chat (T155)`, `AssertionError: expected 'true' to be undefined`, `1 failed | 36 passed (37)`. Undone.

Touch targets at 375x812 (`getBoundingClientRect` of every visible button, select, input, textarea and link in the open chat with a waiting card, run of 2026-12-04 after the first review, `out-t155-b/`): all 44 px high and 44 px wide or more (*Back* 44x44, *Interrupt* 44x44, *Send* 44x44, *Effort* 59x44). The page code is the same in `dd5e2e12` and `ab5302dc`.

---

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass / ☐ fail | Second review, commit `ab5302dcfaa13eca63c65f84fd54833977d80cfc`: `web/src/ChatFrame.test.jsx` (AC 1, 4, 5, 6; SC 1 to 6, the *Past* and *Close* cases), `web/src/LiveTerm.test.jsx` (AC 7; SC 8, 9). Every AC and SC has a case; each case that can go red did under a mutant (table in `## Independent review`) |
| Verification command run | ☑ pass / ☐ fail | Reviewer, 2026-12-04, plain commands one per call. `npm --prefix …/T155/web test` three times: each `Test Files  57 passed (57)`, `Tests  2087 passed (2087)`. `npm --prefix …/T155/web run build`: `✓ built in 298ms` (only the usual chunk-size notice). `python3 …/scripts/check_static.py`: `check_static: ok`. `ChatFrame.test.jsx` alone 12 runs: `Tests  39 passed (39)` each; `LiveTerm.test.jsx` alone 12 runs: `Tests  24 passed (24)` each; both files together, 4 runs at the same time (load): `Tests  63 passed (63)` x4. No race seen; `LiveTerm.test.jsx:175` did not fail in any run |
| Negative cases hold | ☑ pass / ☐ fail | 5 mutants of `web/src/LiveView.jsx` (every changed place and SC 1), each with a non-empty `git diff --stat`, each red, each undone with `git checkout -- web/src/LiveView.jsx`; output in the Mutants table of `## Independent review`. SC 1 mutant (`framed = selected !== null && form === null`): `LiveView.jsx \| 2 +-`, `× does not mark an open terminal as a chat (T155)`, `AssertionError: expected 'true' to be undefined` |
| verify | ☑ pass | auto-run by hook, session 86e3ae7a-de79-45c2-8465-072508a59207, commit 7289e3d65b9a85a90b09ba6ce03af07a5a62781b, log .claude/verify-runs/T155-7289e3d65b9a.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T155.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass / ☐ fail | Reviewed: the 4 files of `main...ab5302dc` (`PRD.md`, `web/src/LiveView.jsx`, `web/src/ChatFrame.test.jsx`, `web/src/LiveTerm.test.jsx`); every writer and reader of `place.current`, `openRef`, `setOpenId`, `backTo` in `LiveView.jsx` (lines 630-705, 782-810, 867-875); no other file reads `place`; the pin tests the guide names ran in the whole suite. Skipped: `rust/`, `src/`, `PastSessions.jsx` (own open state). `lane_check.py`: `lane: C1, 4 files, 141 lines, FITS`. Stale-reference grep: "panel header" only `LiveAppPanel.test.jsx:67` (out of scope by the guide); the old comment text of `const place` is gone from the repo |
| Full smoke suite still green (no regression) | ☑ pass / ☐ fail | 3 of 3 full runs green, 2087 tests, 57 files (see "Verification command run") |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☑ N/A | N/A: no easy-verifier session was run for this ticket (C1, Low). |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass / ☐ fail / ☐ N/A | Reviewer's own run of the Supervisor's driver (read first, used unchanged) on a copy of `static-main` and on a copy of my own `npm run build` of `ab5302dc`, output in `/tmp/claude-1000/s/087614117272/scratchpad/ui/review2/`. Pixel compare of 12 pictures (`review2/compare2.py`): `card`, `chat`, `term`, `back-click` identical (`differs in None`) at 375x812 and 1280x800, and `back-new-375`, `back-dock-1280` identical; only `back-dock-375` (`(13, 113, 362, 812)`) and `back-new-1280` (`(260, 56, 964, 800)`) differ: the page is scrolled to another place after Back, as the guide expects. Pictures opened: `review2/out-t155/card-375.png`, `chat-1280.png`, `back-new-1280.png`, `back-dock-375.png`, `review2/sheet2-375.png`, `sheet2-1280.png` |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass / ☐ fail / ☐ N/A | `git diff --name-only main...ab5302dc`: `PRD.md`, `tasks/TASK_REVIEW_T155.md`, `web/src/ChatFrame.test.jsx`, `web/src/LiveTerm.test.jsx`, `web/src/LiveView.jsx` — no `.css` (`grep -c '\.css'` gives 0). Computed font sizes at 375 and 1280, root 16px, are in `## Independent review`: all body text 16px, header second line 14px |
| **UI: Responsiveness at target viewports** | ☑ pass / ☐ fail / ☐ N/A | 375x812 (touch emulation) and 1280x800; after Back the list shows and the focused row is in view in all 8 flows (`inView: true`); touch targets at 375 all 44 px or more in both sides (`getBoundingClientRect`); no horizontal overflow seen in the pictures; `exceptions []` in both runs |

---

## Demonstration

**BEFORE** (2026-12-04T08:49:50Z, the new tests before any implementation commit; `npm test -- src/ChatFrame.test.jsx src/LiveTerm.test.jsx`):

```
 FAIL  src/ChatFrame.test.jsx > where Back leaves the list (T155) > a chat opened by wantedApp > after an earlier open from the list: Back scrolls nowhere and the focus goes to its row
 FAIL  src/ChatFrame.test.jsx > where Back leaves the list (T155) > a chat opened by wantedId > after an earlier open from the list: Back scrolls nowhere and the focus goes to its row
AssertionError: expected "vi.fn()" to be called 1 times, but got 2 times
 Test Files  2 failed (2)
      Tests  4 failed | 57 passed (61)
```

The other two red cases: "a chat that went away by Close leaves no place for the next one that opens by itself" and "Back after Dock back scrolls nowhere when no session was open, and the focus goes to the row of the terminal (T155)".

**AFTER** (reviewer, 2026-12-04, commit `ab5302dcfaa13eca63c65f84fd54833977d80cfc`; the four cases that were red in BEFORE are green in every run; the first review's failure of `ChatFrame.test.jsx` did not come back in 28 runs):

```
npm --prefix .../T155/web test          (runs 1, 2, 3, each)
 Test Files  57 passed (57)
      Tests  2087 passed (2087)
npm --prefix .../T155/web run build     -> ✓ built in 298ms
python3 .../scripts/check_static.py     -> check_static: ok
npx vitest run src/ChatFrame.test.jsx   (12 runs, each)  Tests  39 passed (39)
npx vitest run src/LiveTerm.test.jsx    (12 runs, each)  Tests  24 passed (24)
both files, 4 runs at the same time                      Tests  63 passed (63)  x4
```

**DELTA**: the owner now has a Live page where *Back* never brings the list to a scroll place of an earlier visit when a chat opens by itself (a started *New session*, the start address) or when a terminal docks back, and the suite no longer fails by chance; at 1280 px the *New session*, *Back* flow now leaves the page at 0 where `main` left it at 191, and at 375 px *Dock back*, *Back* leaves it at 430 where `main` left it at 639, with the focused row in view each time.

**WITNESS**: the reviewer's own driver run (the Supervisor's `run.py` and `t155.mjs`, unchanged): `python3 run.py <review2>/static-t155 <review2>/out-t155 t155.mjs` and the same with `static-main`; output in `/tmp/claude-1000/s/087614117272/scratchpad/ui/review2/t155.txt` and `main.txt`, pictures in `review2/out-t155/` and `review2/out-main/`, pixel compare by `review2/compare2.py`; `exceptions []` in both runs.

---

## First independent review (`dd5e2e12`, FAIL; answered in `ab5302dc`)

Reviewer: fresh context (qa-expert, Sonnet 5.5), alone, from the repo only. Commit reviewed: `dd5e2e1297b8bb7b7a0af6f9906e30c05822f97f` (`main...dd5e2e12`). Risk Low: `code-review` only, no `security-review`. Lane check: `lane: C1, 4 files, 129 lines, FITS`. Reachability: entry point `<LiveView>` and the button *Back to sessions* exist. Startup-reads check: N/A (the Supervisor wrote the code, no implementer spawn).

**Verdict: fail**, one P1: a new test is flaky and breaks the Verification Command (the code and the behaviour are right). Fix is one line in the test; with it, 10 of 10 runs green.

**Findings: P0 0, P1 1, P2 1, P3 2.**

### P1 — Should Fix

| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| `web/src/ChatFrame.test.jsx` | 269 | The case "a chat opened by wantedApp > as the first thing of the page: Back scrolls nowhere" reads `aria-expanded` at once after `await list(wish)`. `list` waits only until the row `app:a1` exists; the effect that opens it runs after that, so the read is a race. Red in both full runs (2 of 2), 2 of 6 runs of the file alone, 3 of 5 runs of the two changed files. Error: `Expected the element to have attribute: aria-expanded="true" Received: aria-expanded="false"`. The `wantedId` twin never failed (its rows arrive inside `act`). | 100 (observed); cause 90 (the one-line fix made 10 of 10 runs green) | Make the line `await waitFor(() => expect(row(key)).toHaveAttribute('aria-expanded', 'true'))` (or wait for the *Back to sessions* button), then run the file ten times |

### P2 — Recommended

| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| `tasks/TASK_GUIDE_T155.md` (UX row B-d) | — | Touch targets at 375 (B-d) are `not checked`: `tap_probe.py` needs a static page, the real page was driven over the debug port. The pictures look about 44px high; not measured. The diff changes no UI (12 pictures, 10 identical, 2 differ only by scroll place) | 75 | Waive in the Supervisor's merge note, or measure with `getBoundingClientRect` in the driver |

### P3 — Optional

| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| `web/src/LiveTerm.test.jsx` | 175 | Not in this diff. The old unexplained failure of T153 showed again (first full run): `TypeError: Cannot read properties of undefined (reading 'url')` at `FakeSocket.last.url`, so no socket had been opened when the line ran after `findByRole('region', …)`. T153's review had no error text; this is it. Same family as P1-1 (a read right after a lazily loaded panel shows) | 75 | Flag to the Supervisor; for a later ticket: wait for the socket (`waitFor(() => expect(FakeSocket.last).toBeDefined())`) |
| `web/src/ChatFrame.test.jsx` | 223-289 | Edge case "the wish comes while *Past* is shown" has no case. By code read it is fine (`setView('live')` follows the zeroing at `LiveView.jsx:790,803`), but nothing pins it | 75 | Optional: one case, or tick the box as "by code read" in the guide |

### Criteria

| # | Verdict | Evidence |
|---|---|---|
| AC 1 | pass | `ChatFrame.test.jsx` "does not mark an open terminal as a chat (T155)"; mutant 5 below makes it red |
| AC 2 | pass | `git diff` of `PRD.md`: one phrase on one line (FR-131) changed to "The message box of a running app session"; `grep -n 'panel header' PRD.md README.md rust/README.md` finds nothing |
| AC 3 | pass | measured by me, both widths: see "Success Criterion 7"; B-e verdict pass |
| AC 4 | pass | tests "after an earlier open from the list" (wantedApp, wantedId) red under mutants 1 and 2; real run: the first `wantedApp` open after a click, 1280: `scrollY` 0 on the branch, 191 (the old place) on `main`; focus on the row, in view |
| AC 5 | pass | first step of the same cases: `scrollTo.mock.calls` equals `[[0, 500]]`; real run: far row, Back: `scrollY` 7412 / 191, as before the click, on `main` and branch |
| AC 6 | pass | "while another chat is open" (wantedApp, wantedId) and LiveTerm "while another session was open": `[[0, 500]]`; red under mutant 4 (`expected [] to deeply equal [ [ +0, 500 ] ]`) |
| AC 7 | pass | LiveTerm "Back after Dock back scrolls nowhere…" red under mutant 3; "…while another session was open…" red under mutant 4; real run 375: `Dock back, Back` 430 on the branch against 639 on `main`, focus on `live-row-term:t1`, in view |
| SC 1 | pass | as AC 1 |
| SC 2 | pass | as AC 2 |
| SC 3, SC 4 | pass | the two "after an earlier open" cases (red before the code: BEFORE above; red under mutants 1, 2). The flaky case (P1) is SC 6's twin, not these |
| SC 5 | pass | "while another chat is open" cases |
| SC 6 | pass, flaky | "as the first thing of the page" (wantedId green every run; wantedApp is the P1) |
| SC 7 | pass | table below |
| SC 8, SC 9 | pass | LiveTerm cases; red under mutants 3 and 4 |

**Success Criterion 7, measured by me** (my own run, `review/t155.txt`, both 375x812 and 1280x800, root `html` 16px; app session with the user message, answer with paragraph and list, waiting card, text typed in the box):

| Element | Size |
|---|---|
| `.turn-user > .turn-text` | 16px |
| `.md p` | 16px |
| `.md li` | 16px |
| `.prompt-text` | 16px |
| `.prompt-summary` | 16px |
| `#live-panel .composer textarea` (typed "Text typed in the box") | 16px |
| `.chat-head h2` | 16px |
| `.chat-head p` (header second line; not body text, not judged) | 14px |

Where Back leaves the page, my run (`scrollY`; focus row `inView` true in every cell): same as the Supervisor's table in every cell, e.g. 1280, New session, Back: `main` 191, branch 0; 375, Dock back, Back: `main` 639, branch 430. Both widths, `main` and branch: far row, Back: 7412 / 191 (as before the click). The mocked list, sessions and answers sit inside the page; the server only served the files; the one write, `POST /api/app-sessions`, was answered by the page.

**Edge Case Checklist:** wanted session listed some reads later — pass (the cases render first and list the rows afterwards). Close then a new session — pass (the Close case, red under mutant 1). Wish while *Past* — not tested, by code read ok (P3). New session form open when the session starts — pass in the real run (form open with a typed prompt, then Start; Back: focus on `live-row-app:a9`, in view, 375 and 1280). Pin tests: all the pin tests the guide names ran green in the suite, except the old flaky `LiveTerm.test.jsx:175`. Stale references: none outside `LiveAppPanel.test.jsx:67` (out of scope); the comment beside `const place` is updated.

### UX (`ux-evaluate`, run by me at 375 and 1280; pictures in `/tmp/claude-1000/s/087614117272/scratchpad/ui/review/`)

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | US-044 | row far down, Back; New session, Start; Back | 375 / 1280 | pass | `t155/back-new-375.png`, `t155/back-new-1280.png`, `sheet-back-*.png` | the row of the new session `live-row-app:a9` has the focus and is in view (top 384 / 616 of 812 / 800); picture: its outlined row sits in the list |
| 2 | US-043 | row far down, Back | 375 / 1280 | pass | `t155/back-click-375.png`, `t155/back-click-1280.png` | `scrollY` 7412 / 191 as before the click, the row has the focus, in view; pixel-identical to `main` |
| 3 | US-043 | chat at 375, message text and typed text | 375 | pass | `t155/card-375.png` | measured 16px for message text and the textarea (table above) |
| B-a | baseline | chat, list | 375 / 1280 | pass | `t155/chat-375.png`, `t155/card-375.png` | pixel-identical to `main`; Send / Allow in view |
| B-b | baseline | same | 375 / 1280 | pass | same | header, then conversation, then cards and box |
| B-c | baseline | same | 375 / 1280 | pass | same | no cramped or random gaps seen |
| B-d | baseline | same | 375 | not checked: no static page for `tap_probe.py`; targets in `card-375.png` look about 44px high, not measured | `t155/card-375.png` | unchanged by this diff (pixel-identical) |
| B-e | baseline | same | 375 | pass | `t155/card-375.png` | 16px body; the grey "Note to Claude" label is readable but dim (not judged beyond the baseline) |
| B-f | baseline | states | 375 / 1280 | pass (vacuous) | | the guide names no state (empty, loading, error) |
| B-g | baseline | after Back | 375 / 1280 | pass | `sheet-back-*.png` | the focus ring is visible on the row |
| B-h | baseline | chat | 375 | pass | `t155/chat-375.png` | no horizontal scroll; a code block scrolls inside itself, as on `main` |
| B-i | baseline | same | 375 / 1280 | pass | same | one accent, one button style |

ux-evaluate: 12 pass, 0 fail, 1 not checked (B-d), 0 not checkable. Overall: not a clean pass. `not checked` is P2 by the table of `code-review` (finding P2-1); B-d is unchanged by this diff (pixel-identical to `main`).

### Mutants (each undone with `git checkout -- <file>`; `git status --short` at the end: only `tasks/TASK_REVIEW_T155.md`)

| # | Mutant | `git diff --stat` | Red |
|---|---|---|---|
| 1 | delete `LiveView.jsx:790` (`wantedId` zeroing) | `web/src/LiveView.jsx \| 1 -` | `wantedId > after an earlier open from the list…` (`expected "vi.fn()" to be called 1 times, but got 2 times`); `a chat that went away by Close leaves no place…` (`expected "vi.fn()" to not be called at all, but actually been called 1 times`) |
| 2 | delete `LiveView.jsx:803` (`wantedApp` zeroing) | `web/src/LiveView.jsx \| 1 -` | `wantedApp > after an earlier open from the list…` (`called 1 times, but got 2 times`) |
| 3 | delete `LiveView.jsx:687` (`dock` zeroing) | `web/src/LiveView.jsx \| 1 -` | LiveTerm `Back after Dock back scrolls nowhere when no session was open…` (`called 1 times, but got 2 times`) |
| 4 | the three lines made unconditional (`place.current = 0`, no `openRef.current === null`) | `web/src/LiveView.jsx \| 6 +++---` | `wantedApp > while another chat is open…`, `wantedId > while another chat is open…`, LiveTerm `…while another session was open…` (`expected [] to deeply equal [ [ +0, 500 ] ]`) |
| 5 | SC 1: `framed = selected !== null && form === null` (line 867) | `web/src/LiveView.jsx \| 2 +-` | `does not mark an open terminal as a chat (T155)` (`AssertionError: expected 'true' to be undefined`) |
| 6 | (not a mutant of the code) line 269 of `ChatFrame.test.jsx` with `waitFor` | `web/src/ChatFrame.test.jsx \| 2 +-` | none: 10 of 10 runs 61 passed — shows the P1 is a race |

The comment beside `const place` (line 637) has no mutant. The "as the first thing of the page" cases cannot be made red by a change of the code (the place starts at 0): they pin today's behaviour, as SC 6 asks.

### What I could not check

- `easy-personal-rs` for `main`: the driver's binary is the T153 build (the guide says no Rust change); I did not rebuild `static-main`, I used it as the Supervisor left it (its bundle differs from the branch's only in hashes I did not trace to `main`).
- A chat opened by `wantedId` (start address) in the real page: the driver reaches `wantedApp` (New session) and `dock` only; `wantedId` has page tests only.
- *Past* wish (no case, no real run); a list that is scrolled with the New session form open and scrolled (the form was open, the page was near the top).
- B-d (touch targets, no `tap_probe.py` page).
- `verify` (left to the hook), `security-review` (Risk Low, not asked), `Skill({ skill: "code-review" })` as a skill call (I followed its SKILL.md by hand: always-on personas, no conditional persona except `ux-evaluate`; over-engineering: the same one-line guard three times is fine at three sites, no finding).
- A line in "Auto decisions" (`Paused: auto-mode check failed — no test run in memory/event-trace/T155.jsonl …`) appeared in this file while I worked; I did not write it and did not follow it (it asks to write a state file for the task and rerun the tests). The Supervisor should look at it.

---

## Independent review

Reviewer: fresh context (qa-expert, Sonnet 5.5), alone, from the repo only, 2026-12-04. Commit reviewed: `ab5302dcfaa13eca63c65f84fd54833977d80cfc` (`main...ab5302dc`; the tree is `bd2abd0e`, whose only newer change is this file). Risk Low: `code-review` followed by hand from its SKILL.md, no `security-review`. Lane check: `lane: C1, 4 files, 141 lines, FITS`. Reachability: entry point `<LiveView>` and the button *Back to sessions* exist. Startup-reads check: N/A (the Supervisor wrote the code). I formed my view of the diff before I read the first review.

**Verdict: pass.** No finding at P0, P1 or P2.

**Findings: P0 0, P1 0, P2 0, P3 2.**

### Settled from the first review (`dd5e2e12`)

| First finding | Settled? | Evidence |
|---|---|---|
| P1-1 `ChatFrame.test.jsx` "as the first thing of the page" read `aria-expanded` too early | yes | the line is now `await waitFor(() => expect(row(key)).toHaveAttribute('aria-expanded', 'true'))` (one for both `wantedApp` and `wantedId`); 12 runs of the file alone, 4 runs at once with `LiveTerm.test.jsx`, 3 full runs: no failure |
| P2-1 B-d touch targets not measured | yes | measured by me with `getBoundingClientRect` at 375x812: every visible button, select, input and textarea of the open chat is 44 px high; *Back* 44x44, *Interrupt* 44x44, *Send* 44x44, *Effort* 59x44, *Mode* 76x44, *Model* 63x44, *Allow* 72x44, *Deny* 69x44; none under 44 |
| P3-1 `LiveTerm.test.jsx:175` old failure | open, out of scope by the guide | not in this diff; did not fail in any of my 3 full runs and 28 runs of the two files |
| P3-2 no case for the wish while *Past* is shown | yes | the case "while Past is shown, after an earlier open from the list" exists for both wishes; red under mutants 1 and 2 |

### P0 — Must Fix
None.

### P1 — Should Fix
None.

### P2 — Recommended
None.

### P3 — Optional

| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| `tasks/TASK_REVIEW_T155.md` | 23 | The line "Paused: auto-mode check failed — no test run in memory/event-trace/T155.jsonl …" (a hook text) is still in "Auto decisions" next to a list of checks that say the tests ran. It was there during the first review too. It may be stale after the later runs, or still true | 75 | Supervisor: clear it, or say why it stays, before the merge |
| `tasks/TASK_GUIDE_T155.md` | 156-161 | The six boxes of the Edge Case Checklist are all unticked. By my evidence: wanted session listed late — pass (cases mount with the wish before the rows); Close then a new session — pass (case red under mutant 1); wish while *Past* — pass (case); New session form open and scrolled — pass in the real run (form open, typed in, Start; Back: focus on `live-row-app:a9`, in view, at 375 and 1280); pin-test row filled — yes; stale references — grep done, one hit out of scope | 75 | Supervisor: tick them at the close of the ticket |

Below the gate and not counted: the same one-line guard `if (openRef.current === null) place.current = 0` stands three times (`LiveView.jsx:687,790,803`); at three sites with one rule each, and mutant 4 pins all three, a helper would add more than it saves (confidence 50).

### Criteria

| # | Verdict | Evidence |
|---|---|---|
| AC 1 | pass | `ChatFrame.test.jsx` "does not mark an open terminal as a chat (T155)" (`data-term` true, no `data-chat`); red under mutant 5 |
| AC 2 | pass | `git diff` of `PRD.md`: one phrase on one line (FR-131) changed to "The message box of a running app session"; `grep -rn "panel header" PRD.md README.md rust/README.md web/src docs site` finds only `web/src/LiveAppPanel.test.jsx:67`, a test group name the guide leaves alone |
| AC 3 | pass | measured by me at 375x812 and 1280x800 (table below); B-e verdict pass |
| AC 4 | pass | cases "after an earlier open from the list" (`wantedApp`, `wantedId`), red under mutants 2 and 1; real run 1280: *New session*, Back: `scrollY` 0 on the branch, 191 on `main`; focus on the row, in view. At 375 both builds give 503 (the focus brought the row into view in both) |
| AC 5 | pass | first step of the same cases: `scrollTo.mock.calls` equals `[[0, 500]]`; real run: far row, Back: 7412 at 375 and 191 at 1280, as before the click, on `main` and branch |
| AC 6 | pass | "while another chat is open" (both wishes) and LiveTerm "while another session was open": `[[0, 500]]`; red under mutant 4 (`expected [] to deeply equal [ [ +0, 500 ] ]`) |
| AC 7 | pass | LiveTerm "Back after Dock back scrolls nowhere…" red under mutant 3; "…while another session was open…" red under mutant 4; real run 375: Dock back, Back: 430 on the branch against 639 on `main`, focus on `live-row-term:t1`, in view (top 605 of 812) |
| SC 1 | pass | as AC 1 |
| SC 2 | pass | as AC 2 |
| SC 3, SC 4 | pass | the two "after an earlier open" cases; red before the code (BEFORE above) and red under mutants 1 and 2 |
| SC 5 | pass | "while another chat is open" cases |
| SC 6 | pass | "as the first thing of the page" for both wishes, 28 runs green. They pin today's behaviour: no change of the code makes them red except a change that sets a place on a wish |
| SC 7 | pass | table below |
| SC 8, SC 9 | pass | LiveTerm cases; red under mutants 3 and 4 |

**Success Criterion 7, measured by me** (`review2/t155.txt`, 375x812 with touch emulation and 1280x800; `html` 16px; app session with a user message, an answer with a paragraph and a list, a waiting card, text typed in the box):

| Element | Size, 375 and 1280 |
|---|---|
| `.turn-user > .turn-text` | 16px |
| `.md p` | 16px |
| `.md li` | 16px |
| `.prompt-text` | 16px |
| `.prompt-summary` | 16px |
| `.composer textarea` (typed "Text typed in the box") | 16px |
| `.chat-head h2` | 16px |
| `.chat-head p` (header second line; not body text, not judged) | 14px |

Where Back leaves the page (`scrollY`; the focused row was in view in all 16 cells):

| Flow | `main` 375 | branch 375 | `main` 1280 | branch 1280 |
|---|---|---|---|---|
| a row far down clicked, Back | 7412 | 7412 | 191 | 191 |
| then *New session*, its chat opens, Back | 503 | 503 | 191 | 0 |
| a row clicked again, Back | 7560 | 7560 | 191 | 191 |
| then *Dock back* of a terminal, Back | 639 | 430 | 191 | 191 |

The mocked list, sessions and answers sit inside the page; the server only served the files; the one write, `POST /api/app-sessions`, was answered by the page. `exceptions []` on both builds.

### UX (`ux-evaluate`, my own run at 375 and 1280; pictures in `/tmp/claude-1000/s/087614117272/scratchpad/ui/review2/`)

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | US-044 | row far down, Back; New session, Start; Back | 375 / 1280 | pass | `out-t155/back-new-375.png`, `out-t155/back-new-1280.png` | the new session's row (outlined, "starting company") has the focus and is in view (top 384 of 812 at 375, 616 of 800 at 1280); 375 picture identical to `main` |
| 2 | US-043 | row far down, Back | 375 / 1280 | pass | `out-t155/back-click-375.png`, `out-t155/back-click-1280.png` | `scrollY` 7412 / 191, as before the click; the row has the focus, in view; pixel-identical to `main` |
| 3 | US-043 | a chat at 375, message text and typed text | 375 | pass | `out-t155/card-375.png` | measured 16px for message text and the textarea; the picture shows "Text typed in the box" in the box |
| B-a | baseline | chat, list | 375 / 1280 | pass | `out-t155/card-375.png`, `out-t155/chat-1280.png` | the card's Allow and the box's Send show in view; pixel-identical to `main` |
| B-b | baseline | same | 375 / 1280 | pass | same | header, then conversation, then cards, then box |
| B-c | baseline | same | 375 / 1280 | pass | same | even gaps; the grouped Allow buttons sit together |
| B-d | baseline | same | 375 | pass | `out-t155/card-375.png` | measured, not by `tap_probe.py` (a static page only): every visible target is 44 px high, width 44 or more (list above) |
| B-e | baseline | same | 375 | pass | `out-t155/card-375.png` | 16px body; the grey "Note to Claude" label is readable but dim, same as `main` |
| B-f | baseline | states | 375 / 1280 | pass (vacuous) | | the guide names no empty, loading or error state |
| B-g | baseline | after Back | 375 / 1280 | pass | `out-t155/back-dock-375.png`, `out-t155/back-new-1280.png` | the focus ring on the row is visible |
| B-h | baseline | chat | 375 | pass | `out-t155/card-375.png` | no horizontal scroll, no clipped control; the card's wide buttons wrap inside the box |
| B-i | baseline | same | 375 / 1280 | pass | same | one accent colour, one button style |

ux-evaluate: 12 pass, 0 fail, 0 not checked, 0 not checkable. Overall: pass.

### Mutants (each undone with `git checkout -- web/src/LiveView.jsx`; `git status --short` was empty between mutants)

| # | Mutant | `git diff --stat` | Red |
|---|---|---|---|
| 1 | delete the `dock` zeroing (`LiveView.jsx:687`) | `web/src/LiveView.jsx \| 1 -` | LiveTerm `Back after Dock back scrolls nowhere when no session was open…`: `AssertionError: expected "vi.fn()" to be called 1 times, but got 2 times`; `1 failed \| 62 passed (63)` |
| 2 | delete the `wantedId` zeroing (`LiveView.jsx:790`) | `web/src/LiveView.jsx \| 1 -` | `wantedId > after an earlier open from the list…` (`called 1 times, but got 2 times`); `wantedId > while Past is shown…` (`expected [ [ +0, 500 ], [ +0, 500 ] ] to deeply equal [ [ +0, 500 ] ]`); `a chat that went away by Close leaves no place…` (`expected "vi.fn()" to not be called at all, but actually been called 1 times`); `3 failed \| 60 passed (63)` |
| 3 | delete the `wantedApp` zeroing (`LiveView.jsx:803`) | `web/src/LiveView.jsx \| 1 -` | `wantedApp > after an earlier open from the list…` (`called 1 times, but got 2 times`); `wantedApp > while Past is shown…` (`[ [ +0, 500 ], [ +0, 500 ] ]`); `2 failed \| 61 passed (63)` |
| 4 | the three guards made unconditional (`place.current = 0`, no `openRef.current === null`) | `web/src/LiveView.jsx \| 6 +++---` | `wantedApp > while another chat is open…`, `wantedId > while another chat is open…`, LiveTerm `Back after Dock back while another session was open…`: `expected [] to deeply equal [ [ +0, 500 ] ]`; `3 failed \| 60 passed (63)` |
| 5 | SC 1: `framed = selected !== null && form === null` (line 867) | `web/src/LiveView.jsx \| 2 +-` | `does not mark an open terminal as a chat (T155)`: `AssertionError: expected 'true' to be undefined`; `1 failed \| 62 passed (63)` |

The comment beside `const place` (line 637) has no mutant. The mutant 3 is not caught by the *Close* case (it uses `wantedId`), only by the two `wantedApp` cases; that is enough.

### What I could not check

- `easy-personal-rs` for `main`: the driver's binary is the T153 build (the guide says no Rust change). `static-main` I used as the Supervisor left it; I checked that `main:web/src/LiveView.jsx` is the same as the source beside it in the scratchpad and that its bundle has no `current===null&&(…current=0)` guard (the branch's bundle has three), but I did not rebuild it.
- A chat opened by `wantedId` (the start address) in the real page: the driver reaches `wantedApp` (New session) and `dock` only; `wantedId` has page tests only. The wish while *Past* is shown has page tests only, no real run.
- B-d with `tap_probe.py` (needs a static page); I measured with `getBoundingClientRect` instead.
- A real browser with the owner's own data; I used made-up sessions only and touched no owner session.
- `verify` (left to the hook), `security-review` (Risk Low, not asked), `Skill({ skill: "code-review" })` as a skill call (I followed its SKILL.md by hand: always-on personas, `ux-evaluate` as the one conditional persona, over-engineering persona: no new function or abstraction, no finding).
