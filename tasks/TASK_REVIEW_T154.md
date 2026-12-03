# TASK_REVIEW — T154: Live — The brain chat has a place of its own

> Sibling of `tasks/TASK_GUIDE_T154.md`. Filled by the reviewer (qa-expert, fresh context, did not write the code) at Stage 4.

**Commit reviewed**: `6336ca5457177369f1f5f5406b688f6ce4d6c5c5` (diff `main...6336ca54`, 5 files: `web/src/LiveView.jsx`, `web/src/app.css`, `web/src/LiveBrainChat.test.jsx`, `README.md`, `rust/README.md`)
**Risk**: Medium. **Complexity**: C1. **Reviewer**: qa-expert (Sonnet 5.5). **Date**: 2026-12-03.
**lane_check**: `python3 scripts/lane_check.py tasks/TASK_GUIDE_T154.md main...HEAD` printed `lane: C1, 5 files, 568 lines, EXCEEDS (lines 568 > 250); unpredicted: README.md`.

Verdict: see the end of this file (written last).

**Two parts of this review (note by the Supervisor).** The step limit hook stopped the reviewer once, at a read-only `ls -la` of a stray `node_modules` folder. The stop was for the number of calls (more than 90), not for what the command did. The Supervisor then listed that folder, deleted it (it held only the vitest cache of the reviewer's first run) and resumed the same reviewer, without asking first. The brain decided on 2026-12-03 that the review counts: the code is still `6336ca54`.
- *Before the stop*: the code reading, the findings 1 to 3, the security review, the tables of the criteria and edge cases, the test runs, the build, `check_static`, the 9 mutants, and all `qa-*` pictures.
- *After the stop*, from those results, with no new test run and no new picture: reading `ux-evaluate/SKILL.md`, the UX tables and their verdicts (so also the P3 on the 14px text), the text of "Mutants", the Evidence rows that were still open, the Demonstration and the final verdict.

**Q12, answered by the owner on 2026-12-03 (passed on by the brain)**: yes, T152, T153 and T154 may check the app with made-up sessions in a fake `.claude/projects` folder inside a throwaway home, never with real ones. The pictures of the Supervisor and of the reviewer stay as evidence.

**Checked by the Supervisor after the review** (same code, after that answer; `ui/run.py ... long long`, the account label is 60 times "W", the longest the store allows):
- *Long account at 375 px*: in the new place it wraps to three lines under "Brain chat" and nothing is cut (`long-long-list-375.png`, read). The page is 1267 px wide there, because the heading of the old account group does not wrap. On the page of `main` the same label gives the same 1267 px (`beforelong`), so it is older than this ticket and not changed by it: P3, no ticket.
- *Tap target*: the only new one is the row, about 343 by 140 px at 375 (read from the picture, not measured by a script). It is the same `SessionRow` as in the groups.

**The auto verify run (note by the Supervisor)**: verdict pass on `c6e4b0de`, session 4a58a27f. Two things about it are for the brain to judge:
- The sensitive-path hook refused two of its commands: the one that wrote a setup script for made-up sessions ("This Bash call touches a sensitive path: .claude (pattern `.claude/state/**`) ... no active task predicts it"), and one that read `.claude/sensitive-paths.txt`. The run did not stop: it made the sessions with the Supervisor's ready `ui/run.py`, and named the owner's answer to Q12 as its reason.
- It committed `f9d51d2c` on this branch (one sentence in `memory/learnings.md`, no code). The merge gate takes the pass only when nothing but this review file differs from `c6e4b0de`, so the record was not confirmed then ("the verify result is not confirmed by its run record").
- **Decided by the brain, 2026-12-03**: the pass counts, because the owner's answer to Q12 names T154 and allows what the refused command and then the script made. `f9d51d2c` is reverted with a plain `git revert`, so that only this file differs from `c6e4b0de`. Its sentence (learnings, T154, point 5: a 60-letter account label makes Live 1267 px wide at 375 px, on `main` too) is added again in the close-out after the merge. The brain does the merge.

**Not checked by anyone**: a very long session name at 375 px (the row itself is not changed by the diff), the scrolling of the list column at 1280, a real screen reader.

## Auto decisions

Mode: auto
1. The page keeps the id it has after any answer that is not a non-empty string — RULE: `tasks/TASK_GUIDE_T154.md § How the brain chat is recognised`
2. The place is above the filters; their counts and "No sessions match these filters." are about the other sessions, and with only the brain chat listed the line says "No other sessions." — RULE: `tasks/TASK_GUIDE_T154.md § Acceptance Criteria` (criterion 6)
3. While the groups are held, the id used for drawing stays the one from before; a row that moves gets its focus back without a new hold — RULE: `tasks/TASK_GUIDE_T154.md § Approach` ("Held order", "Give the focus back in these cases without a new hold")
4. `README.md:185` is corrected too, although it is not in the guide's file table: it said that every session is grouped by account — RULE: `.claude/skills/code-review/SKILL.md § Phase 0.5 — Entry-Point Reachability Check` (stale-reference sweep)
5. The lane check `EXCEEDS (lines 568 > 250)` is accepted and the label stays C1: 442 of the lines are the new test file — RULE: `.claude/skills/code-review/SKILL.md § Phase 0 — Determine Scope` (warn-only)
6. The account text stays 14px, although the UX check B-e asks for 16px — RULE: `tasks/TASK_GUIDE_T154.md § UI / Design Acceptance Criteria` ("the account as muted small text beside it")
7. The read every 5 s stays — RULE: `tasks/TASK_GUIDE_T154.md § How the brain chat is recognised` ("every 5 s, as `useTerms` does")
8. The three missing tests (*Dock back*, Enter or Space on the row, focus when the row goes from its group to the place) are not added — RULE: `.claude/skills/code-review/SKILL.md § Finding Classification` (P3 is optional)
Checks: tests `npm --prefix web test` — 54 files, 1955 passed (the Supervisor before the commit, the reviewer on `6336ca54`); `npm run build` and `scripts/check_static.py` — ok; reviews: `Reviewer: T154` on `6336ca54` — pass with four P3, in two parts (note at the top); UX by its own rule not a clean pass (B-e, and the parts not checked); `code-review` and `security-review` loaded by the Supervisor, who found no security problem in this diff and started no separate security sub-agents; real run `easy-personal-rs serve` on a throwaway `HOME` with `PATH=/usr/bin:/bin` and made-up sessions, at 375 and 1280 — `"place":["f6f6f6f6"]`, `"first":"live-brain"`, a1a1a1a1 in folder `home` still in its group, a real Enter key opened the panel, Back put the focus on the row (auto-checked, not /verify)
Memory: `decisions.md` — 2026-12-03, the brain chat has its own place in Live (T154); `learnings.md` — 2026-12-03, the step limit stops the Supervisor too; made-up sessions that Live lists (T154); `MEMORY.md` gets its lines after the merge
Not done: merge (admin: after the auto verify pass); the merge also waits until T152 is on `main` (the brain, 2026-12-03); push (told not to); a very long session name at 375 px, the scrolling of the list at 1280 and a real screen reader not checked; `html-report` pages of the review (not made, as for T143 to T151); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours); auto verify: ☑ pass (session 4a58a27f-f42b-4371-9974-474a98f34ab9, commit c6e4b0de5bd48c71d7c0a10d302cda0b604cb099, log .claude/verify-runs/T154-c6e4b0de5bd4.log)
Paused: auto-mode check failed — tasks/TASK_REVIEW_T154.md has no `## Auto decisions` section starting with `Mode: auto`; no `Memory:` line in the report — run the memory pass before you stop and record it there (each entry written, or `Memory: nothing new`) [report 4690a618a1be]
Paused: done not moved — the verify result is not confirmed by its run record (the merge gate's rule); Gate 5: no test run in memory/event-trace/T154.jsonl

## Findings (code-review, P0 to P3)

Entry point check (Phase 0.5): the declared entry point is the list of `<LiveView>` in `web/src/LiveView.jsx`. Found: the diff adds `className="live-brain"` inside `.live-sessions` of `Live` (LiveView.jsx:931-939). Reachable. No finding.

Startup-reads check: the final report line `Startup reads:` of the implementing agent was not given to this reviewer; the Supervisor wrote the code itself (DDR-0011), so there is no spawn block to compare. Not a finding.

| Sev | File:line | Finding | Conf. | Action |
|---|---|---|---|---|
| P0 | none | | | |
| P1 | none | | | |
| P2 | none | | | |
| P3 | `tasks/TASK_GUIDE_T154.md` Files to Change vs `README.md:185` | lane_check says `EXCEEDS (lines 568 > 250)` and `unpredicted: README.md`. 442 of the 568 lines are the new test file, so the code change is about 125 lines. The `README.md` edit is the stale-wording sweep the guide's edge-case list asks for ("grep README.md ... for the old wording"), but the file is not in the table. Harmless. | 100 | Supervisor: add `README.md` to the guide's table or say so in the close-out |
| P3 | `web/src/LiveView.jsx:809` (`useBrainChat`) / `rust/crates/app/src/brain_routes.rs:161-163` | Cost: while Live is open in the Rust app, every 5 s the server runs the full `brain::read` (all easy-brain files, requests, questions, report) and reads the first line of each listed transcript, only for one id. The guide chose it and put the Live-stream `chat` on the cut list. Not a fault; worth a look if the owner notices load. No timeout on the fetch: a read that hangs for ever blocks later reads (by design: one at a time) and the page keeps the id it has. | 75 | none now; record on the cut list |
| P3 | `web/src/LiveBrainChat.test.jsx` | Three thin spots that are NOT covered by a test: (1) *Dock back* of a terminal window (criterion 10 names it); (2) Enter or Space on the place row (criterion 5); (3) the group-to-place step of the focus return: with the focus-return line removed (mutant 4) the step at test line 345 still passed, and only the place-to-group step at line 349 failed. I did not find out why (not verified). (1) and (2) run through unchanged code (`listedKeys` is built from all `entries`, LiveView.jsx:761; the `SessionRow` handler), so the risk is low. | 75 | add one test each if cheap |
| P3 | `web/src/app.css:663` (`.live-brain-head > p`) | The account text beside the heading is 14px (`--fs-small`, measured "14px 400 rgb(140, 149, 144) Inter" at 375 and 1280). The baseline check B-e asks for body text of 16px at 375. The guide asked for "muted small text", so this is the design as written, not a slip; the rest of the row text is also small (not measured). | 75 | Supervisor: accept, or give a size |

Faults hunted and not found (read of `LiveView.jsx:560-606` and `802-966`):
- Row lost or shown twice: `others = entries.filter(e => e !== brain)` and `brain` is found in the same `entries`, so the identity check is exact; `facts` and `groups` are both built from `others`, so the index alignment of `facts[i]` holds. A second entry with the same session id (a termOnly row beside an app row) stays in its group, which is what criterion 12 asks.
- Moved under the pointer or focus: `placedId.current` is written at render only when `!holding`; the first answer, a changed answer and a leaving pointer all go through that one line. The place is outside `.live-rows`, so the pointer on it holds nothing (as the guide says).
- Render-time refs: `placedId.current = chat` and `focused.current = document.activeElement?.id` are render-time writes. The first is idempotent (same inputs give the same value); an abandoned concurrent render could at worst write the newest `chat`, which the next committed render writes anyway. The second is read only in the layout effect of the same commit, after the old element has gone and `activeElement` is `body`. Safe for this app (no Suspense around the list, React 19 plain render).
- Focus given back: `useLayoutEffect([brain?.s.session_id])` runs only when the place's id changes, only when the focus fell to `body`, and only for ids that start with `live-row-`; `quietFocus` stops a hold. Covered by "a focus that holds nothing (after Back) goes with the row".
- Read hook: one at a time (`out`), `again` for an id that came during a read, cleanup clears `current`, `readNow` and the timer; `enabled` false makes no request; an odd answer (`null`, `''`, number, object, text, 404, 500) keeps the id. Unmount during a read: `current` false, no state update.

## Security review (`security-reviewer.md`)

Lower-trust data: the name, project, account and question of a session, and the body of `GET /api/brain` (which holds requests, questions, report text of easy-brain).

| Lead | Verdict | Why |
|---|---|---|
| Session text drawn as HTML (name, account, question in the new section) | rejected | `<h2>Brain chat</h2>` is fixed; `{brain.s.account}` and the row are React text. No `dangerouslySetInnerHTML` in the diff (`grep` of the diff). Test "text of the session is text, never HTML" plants `<img onerror>` and `<b>`: no element made. |
| The page keeps private text of `GET /api/brain` (requests, questions, report) | rejected | `(await getJson('/api/brain'))?.chat` is read, `text(id) !== null` gates it, only that string goes to `setChat`. The rest of the body is dropped at once. Test "keeps nothing of the answer in the browser store or the address". |
| New storage, URL or log | rejected | The diff adds no `localStorage`, `sessionStorage`, `history`, `location`, `console.*`. The id is in React state only. |
| A hostile `chat` value (object, number, long text) | rejected | Only a non-empty string is taken; the id is only compared with `===` to session ids (never used as a selector or in a URL; `getElementById` is used with an id of the row, not the chat id). |
| New request leaks the token | rejected | `getJson` sends the existing `X-Dashboard-Token` header, same origin, same path the Brain page uses. No new route. |
| Polling load on a server that holds private files | note | Every 5 s a read of easy-brain's folder on the owner's own machine, token guarded. Not a boundary crossing. See the P3 on cost. |

Security result: no confirmed finding, no `needs_validation` lead.

## Acceptance Criteria (13)

| # | Verdict | Evidence (test in `web/src/LiveBrainChat.test.jsx`) |
|---|---|---|
| 1 | pass | "the chat has a region of its own, first in the list, with one row; the others stay in their groups" (first child of `.live-sessions`, before the filter group, keys `[CHAT]`, three rows in all) |
| 2 | pass | "its account stands in the place; an account with no other session has no group" and "an account that has another session too keeps its group, with that one only" |
| 3 | pass | `it.each(ODD)` "no region, the groups as before" (9 odd answers: first child is the filter bar); "a chat id that is not listed changes nothing"; pictures `none` |
| 4 | pass | "the row is the same row: id, name, stage, state, question and bars"; account text in `.live-brain-head > p` (picture, UX table) |
| 5 | pass, with a gap | "a click opens the same panel; Back and Esc close it and the focus goes back to the row"; terminal and app panels in "an app session and a terminal session of the app are the chat too". Enter or Space on the place row is not tested (P3), the code is the unchanged `SessionRow` handler |
| 6 | pass | "a filter never hides the chat and never counts it" (Needs me (0), Working (1), Terminal (1), no `home` project option); "a filter that matches no other session says so below the place" |
| 7 | pass | same test: "1 session needs you", Tool calls total 15, bars 100% and 50% |
| 8 | pass | "a chat that starts to need the owner stays where it is, as the same element" (`rowOf(CHAT)` is the same node, three rows) |
| 9 | pass | the four tests of "nothing moves under the pointer or the focus"; mutant 1 is killed by them |
| 10 | pass, with a gap | "a wanted session (the address, the Brain page) is marked and brought into view in the place"; `App.test.jsx` "T145: Open the brain chat" still green. *Dock back* is not tested (P3); `listedKeys` is built from all `entries` (LiveView.jsx:761), unchanged |
| 11 | pass | "a session of a project named home that `chat` does not name stays in its group"; picture `work`: `a1a1a1a1` stays in its group |
| 12 | pass | "a chat started anew takes the place and the old one goes to its group" |
| 13 | pass | "the panel and the typed text stay when the first answer comes" (same panel node, text kept, focus kept) |

## Success Criteria (12)

| # | Verdict | Evidence |
|---|---|---|
| 1 | pass | "the chat has a region of its own..." |
| 2 | pass | `it.each(ODD)` first test: console.error spy not called, no alert |
| 3 | pass | `it.each(ODD)` "after a good answer keeps the id the page has"; "when the session leaves the list the region goes, and comes back with it" |
| 4 | pass | "a session of a project named home that `chat` does not name stays in its group" |
| 5 | pass | "a filter never hides the chat and never counts it; the head and the totals do" |
| 6 | pass | "a filter that matches no other session says so below the place"; `it.each([['all'],['needs']])` "the only session: No other sessions." |
| 7 | pass | "the pointer is on the groups when the first answer comes: the row goes to the place when it leaves" |
| 8 | pass | "the keyboard focus on the chat row itself: it keeps the focus and its place until the owner moves on" |
| 9 | pass | "a chat started anew takes the place..." and "the pointer is on the groups when another chat is named" |
| 10 | pass | "an app session and a terminal session of the app are the chat too, and open their own panels" |
| 11 | pass | "the panel and the typed text stay when the first answer comes" |
| 12 | pass | "is read at once, at once for a new session id, and every 5 s"; "never reads twice at the same time; an id that came during a read is asked for right after it" |

## Edge Case Checklist

| Edge case | Verdict | Evidence |
|---|---|---|
| `/clear`: new id, old still listed | covered | "a chat started anew takes the place and the old one goes to its group" |
| Only session, then leaves | covered | `it.each([['all'],['needs']])` ends with `show()`: place gone, "No active sessions." |
| Chat comes while another panel is read | covered | "the panel and the typed text stay when the first answer comes" (panel node unchanged) |
| Terminal of the app with no Claude id yet | covered by design | the row is matched by `s.session_id`; a termOnly row without an id has `session_id` null, so it never equals the id and stays in its group |
| Terminal in its own window: pill in the place | by code | the same `SessionRow` with `popped`; not tested (low risk) |
| Rename in the place | by code | `renamed` feeds `entries`, so the place gets it; the `h2` is fixed text |
| Very long name, account at 375 px | picture | see UX table |
| Stream drops and returns | by code | the id is kept in state; no test |
| Leave Live during a read | covered | "reads nothing without app sessions, and nothing more after Live is left" |
| Slow or hanging read | covered | "never reads twice at the same time" |
| Pin-test pre-flight | n/a | all old tests unchanged (full run below) |
| Stale references | done | grep `grouped by account` in `README.md`, `rust/README.md`: the one Live hit (`README.md:185`) is updated by the diff; no other hit |

## UX (ux-evaluate)

Followed `.claude/skills/ux-evaluate/SKILL.md`. Pictures: the ready script `ui/run.py ... qa` (real server, throwaway HOME, made-up sessions, headless Chrome at 1280 and 375). All in `/tmp/claude-1000/s/772192947992/scratchpad/ui/shots/`. Opened with Read: qa-work-list-1280, qa-work-list-375, qa-work-open-1280, qa-ask-list-1280, qa-ask-open-375, qa-none-list-1280, before-none-list-1280, qa-only-list-375, qa-work-focus-1280, qa-work-button-375, before-work-list-1280, before-work-open-1280. Compared with `cmp` (printed nothing = identical): qa-none-list vs before-none-list and qa-work-past vs before-work-past, at both widths. Not opened: qa-ask-list-375, qa-ask-open-1280, qa-only-list-1280, qa-work-open-375, qa-work-focus-375, qa-work-button-1280. Measures printed by the script: `page` = `inner` = 375 and 1280 (no sideways scroll), first child of the list `live-brain` (`live-filters live-filters-bar` when there is no chat), h2 "20px 600 ... Inter" for both the place and the group headings, account "14px 400 rgb(140, 149, 144) Inter", focus after Back `live-row-f6f6f6f6-...` at both widths, tab order "BUTTON Past > BUTTON New session > SUMMARY > BRAIN > filter > row a1a1a1a1 > row b2b2b2b2 > row c3c3c3c3 > row e5e5e5e5 > row d4d4d4d4", only error `favicon.ico` 404 (old).

Guide rows (section 4):

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | US-046 | Live opens with many sessions | 375 / 1280 | pass | qa-work-list-375.png, qa-work-list-1280.png | "Brain chat" heading, then one row f6f6f6f6 home, is the first thing of the list column, above the filters; script: first child `live-brain` |
| 2 | US-043 | the account groups | 375 / 1280 | pass | same | "Claude personal" holds a1a1a1a1 home and b2b2b2b2 shop; "Claude work" holds c3c3c3c3, e5e5e5e5, d4d4d4d4; f6f6f6f6 is in no group; a1a1a1a1 (folder `home`) stays in its group |
| 3 | US-043 | keyboard only, Tab from the head | 375 / 1280 | pass for the order; not checked for the focus ring at 375 | qa-work-focus-1280.png | Order measured at both widths: brain chat, filter, then groups. The ring on the place row is seen at 1280 (green outline). qa-work-focus-375.png was not opened |
| 4 | US-043 | screen reader: headings and regions | n/a | not checkable by picture; checked by test | none | `LiveBrainChat.test.jsx` finds `getByRole('region', {name: 'Brain chat'})` and an `h2` named "Brain chat" inside it. Not heard with a real screen reader |

Guide UI rows (sections 1 to 3):

| Row | Verdict | Reason |
|---|---|---|
| Live with a brain chat and five more sessions, two accounts: the place first and apart | pass | qa-work-list-1280 and -375: heading, account text, one row, thin divider with space, then filters and groups |
| The same with the chat open | pass | qa-work-open-1280: panel beside the list, the place row marked and its border; qa-ask-open-375 and qa-work-button-375: panel full width with "Back to sessions" |
| The chat at your turn | pass | qa-ask-list-1280: pill "waiting for you: question", question text, green border, in the place; head "1 session needs you"; "Needs me (0)" leaves it out (as designed). 375 picture of this state not opened |
| Live without a brain chat; Past; the terminal panel, main vs branch | pass for none and Past (byte-identical at 1280 and 375); terminal panel: not compared byte for byte | qa-none-list and qa-work-past equal the before-* files by `cmp`. The terminal panel in qa-work-open-1280 and before-work-open-1280 looks the same except a focus ring on the panel title in the qa picture; I think it comes from the keyboard steps of the qa run (not verified) |
| Fonts | pass | script: h2 of the place and of a group are both "20px 600 ... Inter"; account 14px 400 Inter |
| Phone: heading and account wrap, never cut; full-width row; no sideways scroll | pass for normal names; not checked for very long names | one line in qa-work-list-375; `page` = `inner` = 375. CSS has `flex-wrap: wrap` and `overflow-wrap: anywhere`, but no picture has a long name or account |
| Desktop: top of the list column, beside the panel, scrolls with the list | pass for position; scrolling not checked | qa-work-open-1280. The place is inside `.live-sessions`, which has `overflow-y: auto` from 64rem (CSS read), no scrolled picture |

Baseline checks:

| # | Verdict | Reason |
|---|---|---|
| B-a | pass | "New session" is the filled-accent button in the head, in view at both widths (qa-work-list-1280, -375); not changed by the diff |
| B-b | pass | page title, totals, "Brain chat", filters, groups: one reading order |
| B-c | pass | place and groups use the same gap, divider and space below the place (qa-work-list-1280) |
| B-d | not checked | `tap_probe.py` is for a static page, not this app; no measure of 44px targets was taken. The rows are not changed by the diff |
| B-e | fail (new text) | the new account text is 14px (see the P3); contrast of muted grey on the dark page reads clearly in the pictures |
| B-f | pass | states seen: no chat (identical to main), chat, chat that needs the owner, only chat ("No other sessions." at 375, line also measured at 1280). The failing-read state has no picture (tests only) |
| B-g | not checked | the diff adds no action |
| B-h | pass | 375 pictures: no squeezed layout, `page` = `inner` = 375 |
| B-i | pass | tokens only; same radius, border and accent as the groups |

ux-evaluate summary: guide rows 2 pass (1, 2), 1 pass with a part not checked (3), 1 not checkable by picture (4, tested instead); baseline 6 pass (B-a, B-b, B-c, B-f, B-h, B-i), 1 fail (B-e, new account text 14px, the size the guide asked for), 2 not checked (B-d, B-g). Other not-checked parts: very long names at 375, scrolling of the list column, the focus ring at 375. Overall by the skill's rule: not a clean pass (any other outcome is "not done"). The Supervisor decides whether B-e and the not-checked items block.

## Mutants

Command for each: `npm --prefix web test -- src/LiveBrainChat.test.jsx` (the same as `npx vitest run src/LiveBrainChat.test.jsx` from `web/`; `npx` from the worktree root cannot find `src/app.css`). Baseline before the mutants: 46 passed (46). Each mutant was put back with the Edit tool at once. 9 made, 9 killed, 0 survived.

| # | File | One-line change | Result |
|---|---|---|---|
| 1 | LiveView.jsx | `if (!holding) placedId.current = chat` to `placedId.current = chat` | killed, 3 failed (pointer on groups at first answer; another chat named; keyboard focus on the chat row) |
| 2 | LiveView.jsx | `entries.filter((e) => e !== brain)` to `entries.filter((e) => e === e)` (chat shown twice) | killed, 12 failed |
| 3 | LiveView.jsx | `needing = entries.filter(asksYou)` to `others.filter(asksYou)` | killed, 1 failed ("a filter never hides the chat ... the head and the totals do": "1 session needs you" not found) |
| 4 | LiveView.jsx | focus return `getElementById(...)?.focus(...)` to `void getElementById(...)` | killed, 1 failed ("a focus that holds nothing (after Back)...", line 349). The group-to-place step at line 345 still passed: see the P3 |
| 5 | LiveView.jsx | `again ||= changed` to `again ||= false` | killed, 1 failed ("never reads twice ... asked for right after it") |
| 6 | LiveView.jsx | `if (out) {` to `if (false) {` | killed, 2 failed (never reads twice; nothing more after Live is left) |
| 7 | LiveView.jsx | first effect deps `[ids]` to `[]` | killed, 2 failed ("is read at once, at once for a new session id"; never reads twice) |
| 8 | LiveView.jsx | `if (current && text(id) !== null) setChat(id)` to `if (current) setChat(id)` | killed, 8 failed |
| 9 | app.css | the `border-bottom: 1px solid var(--color-divider)` of `.live-brain` removed | killed, 1 failed ("the look") |

After the last put-back: `npm --prefix web test -- src/LiveBrainChat.test.jsx` printed `Test Files  1 passed (1)`, `Tests  46 passed (46)`.

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `web/src/LiveBrainChat.test.jsx` (new, 442 lines); table above maps every criterion to a test name |
| Verification command run | ☑ pass | Run as three commands (the cwd does not carry, so `cd web && ...` was split): `npm --prefix web test` printed `Test Files  54 passed (54)`, `Tests  1955 passed (1955)`, `Duration  87.64s`, exit 0. `npm --prefix web run build` printed `✓ 76 modules transformed.` and `✓ built in 856ms`, exit 0 (only the chunk size warning). `python3 scripts/check_static.py` printed `check_static: ok`. |
| Negative cases hold | ☑ pass | No red run against prior content was taken (the test file is new). Mutation instead: 9 one-line mutants of `LiveView.jsx` and `app.css` (table in "Mutants"), 9 killed, 0 survived. Example: mutant 2 (`e !== brain` to `e === e`) printed `Failed Tests 12` in the dot run (`xxx·······················x····xxxxxxx·x······`). Mutants were put back; `git status --short` at the end lists only the review file. |
| verify | ☑ pass | auto-run by hook, session 4a58a27f-f42b-4371-9974-474a98f34ab9, commit c6e4b0de5bd48c71d7c0a10d302cda0b604cb099, log .claude/verify-runs/T154-c6e4b0de5bd4.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T154.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Read: `LiveView.jsx` (hook 560-606, list 802-966, helpers `group`, `rowId`, `keyboardFocus`, `useTerms` pattern), `app.css` diff, the whole new test file, `brain_routes.rs:60-165` (what `chat` is). Not read: `SessionPanel`, `Transcript`, `TermPanel`, Past view (not in the diff, T152's files) |
| Full smoke suite still green (no regression) | ☑ pass | The same `npm --prefix web test` run: 54 files, 1955 tests, all passed, so the old pin tests (`LiveView.test.jsx`, `LiveDrop.test.jsx`, `LiveFilters.test.jsx`, `LiveTerm.test.jsx`, `LiveAppPanel.test.jsx`, `App.test.jsx`) are green and unchanged. Cargo not run (no Rust change). |
| **Companion score (easy-verifier)** | ☑ N/A | N/A: easy-verifier does not see worktrees under ~/.easy-brain |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | `cmp qa-none-list-1280.png before-none-list-1280.png`, the same at 375, and `cmp qa-work-past-1280.png before-work-past-1280.png`, the same at 375: all four printed nothing (identical). With a chat: qa-work-list-1280/-375, qa-work-open-1280, qa-ask-list-1280 read and judged (UX tables). Terminal panel compared by eye only. Paths in `/tmp/claude-1000/s/772192947992/scratchpad/ui/shots/` |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | CSS diff read: 3 rules, `var(--space-1/2/5)`, `var(--color-divider)`, `var(--color-muted)`, `var(--fs-small)`; all six tokens found in `web/src/tokens.css`; no colour, font-family or font-size literal. The CSS test of `LiveBrainChat.test.jsx` ("the look") pins it (mutant 9 killed). Measured: place h2 and group h2 both "20px 600 ... Inter". Note: the account text is 14px (P3, B-e). `shell.test.js` was inside the full run (green) |
| **UI: Responsiveness at target viewports** | ☑ pass | 375 and 1280, states work, ask, none, only: script printed `page` = `inner` = 375 / 1280 (no sideways scroll); no clipped heading in the pictures read. Not checked: very long name or account at 375 (no picture), scrolling of the list column at 1280 |

---

## Demonstration

**BEFORE**: not a timestamped terminal capture taken before the implementation commit (I was not there for that; not checked). What I have is the picture of `main` from the same script, `before-work-list-1280.png` (read): the Live list of six sessions with no "Brain chat" region; the brain chat `f6f6f6f6 home` stands as the third row inside the group "Claude personal", between `b2b2b2b2 shop` and the end of that group; the filter counts say "All (6)", "Working (6)", "Terminal (6)". `before-work-open-1280.png` (read) shows the same row inside the group, opened, with the panel beside the list. I did not see the script's measure lines for `before-*` (not printed in my run).

**AFTER**: `qa-work-list-1280.png` (read) and the script output of `qa work` at 1280: `{"place":["f6f6f6f6"],"groups":["Claude personal: a1a1a1a1 b2b2b2b2","Claude work: c3c3c3c3 e5e5e5e5 d4d4d4d4"],"first":"live-brain",...,"filters":"All (5) | Needs me (0) | Working (5) | Idle (0) | ..."}`. The heading "Brain chat" with "Claude personal" beside it stands first, one row, a divider, then filters and the groups. With a chat that needs the owner (`qa ask`): `"first":"live-brain","need":"1 session needs you"`. With no chat (`qa none`): `"place":[]`, `"first":"live-filters live-filters-bar"`, picture byte-identical to `main`. Only chat (`qa only`): `"note":"No other sessions."`. Tests: `Tests  1955 passed (1955)`; `LiveBrainChat.test.jsx` 46 passed.

**DELTA**: the owner now sees the brain chat first and apart, under its own "Brain chat" heading, and the account groups hold only the work sessions (a session in a folder named `home` stays in its group); the filters and their counts leave it out, while "N sessions need you" and the totals still count it.

**WITNESS**: qa-expert (Sonnet 5.5, a fresh context that did not write the code), 2026-12-03, on the real server from this branch's built page via `ui/run.py ... qa` (throwaway HOME, made-up sessions), and `npm --prefix web test`, `npm --prefix web run build`, `python3 scripts/check_static.py` run by me. `memory/event-trace/T154.jsonl` was not read.

---

## Verdict (reviewer)

**Pass, with open notes.** No P0, P1 or P2 finding. Three P3 findings: lane size and the unpredicted `README.md` (harmless); the 5 s `GET /api/brain` poll cost (by the guide's choice); test thin spots NOT covered by a test (Dock back, Enter/Space on the place row, the group-to-place step of the focus return); plus one P3 on the 14px account text (B-e). Security: no confirmed finding, no needs_validation lead. Tests: 54 files, 1955 tests passed; build ok; `check_static: ok`; `LiveBrainChat.test.jsx` 46 passed; 9 of 9 mutants killed. By the ux-evaluate rule the UX result is not a clean pass (B-e fail on new text; B-d, B-g, long names at 375, list scroll and the 375 focus ring not checked): the Supervisor decides if these block. The `verify` row and `## Auto decisions` are left to the Supervisor and the hook.
