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
Checks: tests `npm test` in `web` on the tree of `ab5302dc` — 2087 passed, 57 files, twice; `ChatFrame.test.jsx` alone 10 of 10 runs green; `npm run build` — built; `python3 scripts/check_static.py` — `check_static: ok`; reviews — running; real run: `easy-personal-rs serve` on a throwaway `HOME`, driven over Chrome's debug port at 375 and 1280, on `main` and on the branch — see "Supervisor's real run" (auto-checked, not /verify)
Memory: not run yet
Not done: merge (admin: after the auto verify pass); auto verify: running (T182); push (told not to)
Paused: auto-mode check failed — no test run in memory/event-trace/T155.jsonl — write /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T155/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID with the task ID (minimal-track step 1): `mkdir -p /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T155/.claude/hooks/.state/active_task.d && printf '%s\n%s\n' "T155" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T155/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID`, then rerun the task's tests so the trace records them under the task, then stop [report d5a2d1c2ed2d]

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
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass / ☐ fail | `web/src/ChatFrame.test.jsx` (AC 1, 4, 5, 6; SC 1 to 6), `web/src/LiveTerm.test.jsx` (AC 7; SC 8, 9). Every AC and SC has a case; but one of them is flaky (finding P1-1), see the mutants and the criteria table below |
| Verification command run | ☐ pass / ☑ fail | Reviewer, 2026-12-04, three plain commands: `npm --prefix …/T155/web test` ran twice, **both red**: run 1 `Test Files 2 failed \| 55 passed (57)`, `Tests 2 failed \| 2083 passed (2085)` (`ChatFrame.test.jsx:269` "a chat opened by wantedApp > as the first thing of the page: Back scrolls nowhere", `Expected the element to have attribute: aria-expanded="true" Received: aria-expanded="false"`, and the known `LiveTerm.test.jsx:175`, `TypeError: Cannot read properties of undefined (reading 'url')`); run 2 `Test Files 1 failed \| 56 passed (57)`, `Tests 1 failed \| 2084 passed (2085)` (the ChatFrame case again). `npx vitest run src/ChatFrame.test.jsx` alone, 6 runs: 4 green (`Tests  37 passed (37)`), 2 red with the same case. `npm --prefix …/T155/web run build`: `✓ built in 2.26s` (only the usual chunk-size notice). `python3 …/scripts/check_static.py`: `check_static: ok`. With one line of the test changed to `await waitFor(...)` (temporary, undone): `ChatFrame.test.jsx` + `LiveTerm.test.jsx` 10 runs, `Tests  61 passed (61)` each time |
| Negative cases hold | ☑ pass / ☐ fail | 6 mutants, each non-empty `git diff --stat`, each red, each undone; the output is in the "Mutants" table of `## Independent review`. SC 1 mutant (`selected !== null && form === null`): `LiveView.jsx \| 2 +-`, `× does not mark an open terminal as a chat (T155)`, `AssertionError: expected 'true' to be undefined` |
| verify | ☐ pass / ☐ fail / ☐ N/A | [leave it: the auto verify hook writes this row, with its run record. If you ran /verify yourself, tick pass and make the whole Notes cell "/verify by the user, session <id>, commit <sha>" (the full 40-character commit). The merge gate counts no other row, even with the word "pass" in it] |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass / ☐ fail | Reviewed: the 4 files of `main...dd5e2e12` (`PRD.md`, `web/src/LiveView.jsx`, `web/src/ChatFrame.test.jsx`, `web/src/LiveTerm.test.jsx`); every writer and reader of `place.current` and `openRef` in `LiveView.jsx` (lines 631-705, 782-810); the pin tests the guide names, run as part of the whole suite. Skipped: `rust/`, `src/`, other pages (no change, no caller of `place`). `lane_check.py`: `lane: C1, 4 files, 129 lines, FITS`. Stale-reference grep for "panel header" in `PRD.md`, `README.md`, `rust/README.md`, `web/src`: one hit, `LiveAppPanel.test.jsx:67`, out of scope by the guide |
| Full smoke suite still green (no regression) | ☐ pass / ☑ fail | Not green in 2 of 2 full runs (see "Verification command run"). The flaky case is one this ticket added; the second failure (`LiveTerm.test.jsx:175`) is the old one of T153, not in this diff |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☑ N/A | N/A: no easy-verifier session was run for this ticket (C1, Low). |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass / ☐ fail / ☐ N/A | Reviewer's own run of the Supervisor's driver (read first) on `static-main` and `static-t155` (the latter byte-identical to my own `npm run build` of `dd5e2e12`: `diff -rq` no output). Pixel compare of 12 pictures at 375x812 and 1280x800 (`/tmp/claude-1000/s/087614117272/scratchpad/ui/review/compare_review.py`): `card`, `chat`, `term`, `back-click` identical (`differs in None`) at both widths; `back-dock-375` and `back-new-1280` differ, as the guide expects (where the page is scrolled after Back). Pictures opened: `review/t155/card-375.png`, `review/t155/chat-375.png`, `review/sheet-back-375.png`, `review/sheet-back-1280.png` |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass / ☐ fail / ☐ N/A | `git diff --name-only main...dd5e2e12`: `PRD.md`, `web/src/ChatFrame.test.jsx`, `web/src/LiveTerm.test.jsx`, `web/src/LiveView.jsx` — no `.css`. Computed font sizes at 375 and 1280 are in "Success Criterion 7" below: all 16px, header second line 14px |
| **UI: Responsiveness at target viewports** | ☑ pass / ☐ fail / ☐ N/A | 375x812 (touch emulation) and 1280x800; after Back the list shows and the focused row is in view in all 8 flows (`inView: true`); no horizontal overflow seen in the pictures (a code block scrolls inside itself, as before). 0 page exceptions (`exceptions []`) |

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

**AFTER** (reviewer, 2026-12-04, commit `dd5e2e1297b8bb7b7a0af6f9906e30c05822f97f`; the full suite is **not** stable; the four cases that were red in BEFORE are green in every run):

```
npm --prefix .../T155/web test          (run 1)
 FAIL  src/ChatFrame.test.jsx > where Back leaves the list (T155) > a chat opened by wantedApp > as the first thing of the page: Back scrolls nowhere
 FAIL  src/LiveTerm.test.jsx > starting one (AC 1, AC 6) > the page asked to open a started terminal session (wantedApp term:<id>): its panel opens once it is listed
 Test Files  2 failed | 55 passed (57)
      Tests  2 failed | 2083 passed (2085)
npm --prefix .../T155/web test          (run 2)
 Test Files  1 failed | 56 passed (57)
      Tests  1 failed | 2084 passed (2085)
npm --prefix .../T155/web run build     -> ✓ built in 2.26s
python3 .../scripts/check_static.py     -> check_static: ok
```

**DELTA**: the Supervisor's note says 2085 of 2085 passed; the reviewer got 2 full runs with 2 and 1 failures. The case that fails is new in this commit (`ChatFrame.test.jsx:269`), a timing race in the test, not in the code: with `await waitFor(...)` on that one line, 10 runs of the two changed test files were 61 of 61 (temporary, undone). The page in a real browser behaves as the guide says: `scrollY` after Back on `main` and the branch at the same flows is in the review's table below, and it equals the Supervisor's table in every cell.

**WITNESS**: the reviewer's own driver run: `python3 run.py static-t155 …/review/t155 t155.mjs` and the same with `static-main` → `…/review/main`; output in `/tmp/claude-1000/s/087614117272/scratchpad/ui/review/t155.txt` and `main.txt`; pictures in `review/t155/` and `review/main/`; `exceptions []` in both.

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
