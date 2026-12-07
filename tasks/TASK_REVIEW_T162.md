# TASK_REVIEW — T162: T157 follow-up — the flaky "waits" test of `TermBox.test.jsx`, and T157's four P3 findings

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158), `PATH=/usr/bin:/bin`, on made-up data. Never run the installed
> `easy-brain`. Send, queue, answer or stop nothing in a real session of the owner. Leave the owner's running app and its port alone. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T162.md`. "Supervisor's test-first steps", "Supervisor's loops" and "Supervisor's real run" are by the
> Supervisor (who wrote the code); the rest is filled by the reviewer (fresh context).

---

## Supervisor's test-first steps (on `5c532d80`, before any fix)

- SC 1: the "waits" test with `vi.useFakeTimers({ toFake: ['Date'] })` and `vi.setSystemTime(Date.now() + 2000)` added before it, on today's file: **failed**, the box showed `Claude waits for you: 1m 18s more` (`WAITS` made its `until` when the file loaded). After the fix (the hold is made when the test opens the session): passes. The step is kept in the test, so it checks a slow run every time.
- SC 3: the test of line 166 with `findByText('run the tests', { selector: '.session-log *' })` added: passes; with the conversation's text removed from the fake page: **failed** (`Unable to find an element with the text: run the tests, which matches selector '.session-log *'`, after 4 s); fake page restored.
- AC 5 and 6: two new tests (`T162: a phone (375 px)`) failed before the change (no `.box-more` span; no `--fs-note` rule below 40rem), pass after.

## Supervisor's loops (SC 2, on `f7c6ad74`)

- `npx vitest run src/TermBox.test.jsx` 30 times in a row: **30 of 30 passed**, `Tests  27 passed (27)` each time (0 failed runs).
- the full `npm test` 10 times in a row: 8 runs `Tests  2203 passed (2203)`; 2 runs `Tests  1 failed | 2202 passed (2203)`, and in neither was it a test of `TermBox.test.jsx`: `src/LiveTerm.test.jsx` "the page asked to open a started terminal session (wantedApp term:<id>): its panel opens once it is listed" (line 169) once, and `src/FlowEditor.test.jsx` "sends the typed flow and the repo map, and picks the new flow" (line 57) once. These are the two flaky tests named **out of scope** in the guide; this branch does not touch either file (`git diff --stat 5c532d80` of both is empty). So SC 2 holds for T162's tests (0 of 40 runs failed in `TermBox.test.jsx`); the full-suite count is 2 of 10 because of these out-of-scope tests, which are left for a later ticket.
- Verification Command on `f7c6ad74`: `npm test` 58 files, 2203 passed; `npm run build` built; `python3 scripts/check_static.py` `check_static: ok`.

## Supervisor's real run (2026-12-05, built page of `f7c6ad74` and of the base `5c532d80`)

Driver: `/tmp/claude-1000/s/138030162989/scratchpad/ui/fake.mjs` (a fake server: a built page and made-up Live snapshots, one session per state; copied from T157's driver) and `drive.mjs` (headless Chrome over its debug port, with measures of the box's `.actions` row and the line's computed `font-size` added). Not the Rust server. Nothing real was read or sent. Pictures in `out/` (this branch) and `out-main/` (base) beside the driver, each read with Read. Page exceptions: none in either world. No process of mine left (`ps` checked).

| State | 375 x 667, branch | 375 x 667, base | 1280 x 800 |
|---|---|---|---|
| waits | *Hand back* (name "Hand back to terminal", text "Hand back"), *Reply from the app*, Send: all `top 602`, 44 px high; Send `left 306 right 350`; box `12..363` (window 375); line 16px | *Hand back to terminal* alone at `top 550`, the other two at `602`; line 14px | branch = base, `ImageChops.difference(...).getbbox()` `None`; line 14px |
| works | *Reply from the app* and Send at `602`; line and queue hint 16px | line and hint 14px | `(527, 231, 533, 237)`: a 6 x 6 px box, the "Claude is working" dots (animated); rows equal |
| queued | same as base | — | `None` |
| a permission card and a hold (`card`, `card-typed-375`) | *Hand back* and Send at `602`, 44 px, inside the window; no sideways scroll | *Hand back to terminal* and Send at `602` | `None` |

---

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass / ☐ fail | `web/src/TermBox.test.jsx`: the "waits" test (AC 1, SC 1), the line-166 test (AC 3, SC 3), `describe('T162: a phone (375 px)')`, 2 tests (AC 5, 6). `grep -c working.png tasks/TASK_GUIDE_T157.md` gives `0` (AC 4, SC 4). Gap: P3 1 below (the phone tests read the CSS as text) |
| Verification command run | ☑ pass / ☐ fail | `cd web && npm test`: `Test Files  58 passed (58)`, `Tests  2203 passed (2203)`. `npm run build`: `✓ built in 382ms`. `python3 scripts/check_static.py`: `check_static: ok`, exit 0. `git status --short` empty after it. Run in pieces, not as one `&&` line (the owner's way, Q32) |
| Negative cases hold | ☑ pass / ☐ fail | 2 red checks, each restored with `git checkout -- web/src/TermBox.test.jsx`, `git status --short` empty after: see "Red checks" |
| verify | ☑ pass | auto-run by hook, session 11cfea6f-609b-4f79-a894-4e9e4d6e5290, commit 63627b186c9853b7a6d089fffc2d8272c1d79582, log .claude/verify-runs/T162-63627b186c98.log — pass |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass / ☐ fail | scope = the 4 files of `main...377d7579` + callers: `ReplyBox` (used by `Composer`/`BoxField`), `.box-line` (`Composer.jsx:163`, `ReplyBox.jsx:172`), `.box-more` (`ReplyBox.jsx:166` only), `WAITS` / `hold()` (only `TermBox.test.jsx`). `lane: C1, 4 files, 60 lines, FITS` |
| Full smoke suite still green (no regression) | ☑ pass / ☐ fail | whole web suite 2203 of 2203 in my run; no Rust or Python file in the diff, so `cargo` and `pytest` not run |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☑ N/A | not part of the guide's verification command |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass / ☐ fail / ☐ N/A | no pixel diff against `main` by me (the Supervisor's `ImageChops` result is above). 1280 px: I read the three boxes: the line is `14px` in the waiting and working box, the buttons are inline and small, as the diff leaves them (the new rules are inside `@media (max-width: 39.999rem)`). App session box: not run (needs a real `claude`); `.box-line` is used only by terminal boxes |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass / ☐ fail / ☐ N/A | CSS diff is 4 lines, only `var(--fs-note)`, `display: none`; no colour literal; `tokens.css` untouched. Computed at 375 px: `.box-line` `16px` (waits and works), queue hint `16px`; at 1280 px `14px` |
| **UI: Responsiveness at target viewports** | ☑ pass / ☐ fail / ☐ N/A | 375 px, waiting box: *Hand back to terminal* (shows "Hand back"), *Reply from the app*, Send all `top 935`, `h 44`; Send `left 306 right 350` (the right edge of the box is 363 px: Send at the right); box `left 0 right 375`; `sideways` `0`. Works box: *Reply from the app* and Send in one row, 44 px. Queued box: *Edit*, *Cancel queued text* (44 px), then *Reply from the app* in a second row; no sideways scroll. 1280 px: `sideways` `0` in all three |

**Red checks** (the Edit tool for the temporary change, then `npx vitest run src/TermBox.test.jsx`, then `git checkout -- web/src/TermBox.test.jsx`, then `git status --short`):

| # | Change | Result |
|---|--------|--------|
| SC 1 | `WAITS` made a load-time object again (`const WAITS = { reply_bridge: true, pending_reply: hold(), attention: [...] }`), the 2 s `setSystemTime` step kept | `× a session that waits: the field "Message to Claude", one round Send and the line "Claude waits for you: 1m 20s more"`; `Unable to find an element with the text: Claude waits for you: 1m 20s more`; `Tests  1 failed \| 26 passed (27)` |
| SC 3 | `{ kind: 'reply', text: 'run the tests' }` removed from the second `fn.state.pages` of the "queue delivered" test | `× a queue delivered at the turn end leaves the box's place, and the text is in the conversation 4040ms`; `Unable to find an element with the text: run the tests, which matches selector '.session-log *'`; `Tests  1 failed \| 26 passed (27)` |

**Loops of my own** (SC 2, in addition to the Supervisor's): `npx vitest run src/TermBox.test.jsx` 10 times in a row: `Tests  27 passed (27)` each time; 6 at once (a loaded machine): `Tests  27 passed (27)` in all 6. No full-suite loop by me.

---

## Demonstration

**BEFORE**: the Supervisor's red steps above (the "waits" test failed with the clock moved 2 s; the new phone tests failed before the change). The reviewer did not run the base.

**AFTER** (reviewer, 2026-12-07, tree of `377d7579`):

```
$ cd web && npm test
 Test Files  58 passed (58)
      Tests  2203 passed (2203)
$ npm run build
✓ built in 382ms
$ python3 scripts/check_static.py
check_static: ok          exit 0
```

**WITNESS** (own run; a fake server of mine on `127.0.0.1:47615` serving the built page of this branch and made-up Live snapshots, one session per state; headless `google-chrome` with a fresh profile, one command per state and width; measures by a script injected by the fake server, read in the page. Not the Rust server, no real session, no installed `easy-brain`; the owner's app and port left alone. The fake server and its pid were killed; `ps` shows no process of mine left. Pictures in a `mktemp -d` folder outside the repo, not committed, each read with Read: `waits-375.png`, `waits-1280.png`, `works-375.png`, `works-1280.png`, `queued-375.png`, `queued-1280.png`):

| State | 375 px | 1280 px |
|---|---|---|
| waits | line "Claude waits for you: 1m 20s more" `16px`; *Hand back* (accessible name "Hand back to terminal"), *Reply from the app*, Send in one row at `top 935`, each 44 px high; Send at the right (`306..350`); box `0..375`; `sideways 0` | line `14px`; buttons "Hand back to terminal" and "Reply from the app" in full, small; Send round at the right; `sideways 0` |
| works | line "Sent when Claude finishes this turn" `16px`; *Reply from the app* and Send in one row, 44 px | line `14px`, same layout as waiting without *Hand back* |
| queued | "Queued", the text, the in-memory note (`16px`), *Edit* and *Cancel queued text* (44 px) in a row, *Reply from the app* in the row below; no field | the same words, the three buttons in one row |

The fake transcript route answers late on some takes ("Loading the conversation" in 5 of 6 pictures): this is the fake server's timing, not the page; `waits-375.png` of the last take shows the conversation. It has no effect on the box.

---

## Independent review

**Reviewer**: qa-expert, fresh context, 2026-12-07, alone, from the repo only. **Commit reviewed**: `377d7579f8acc293d0f80d2fb48dc1c190682230` (`main...377d7579`, 5 files with this record). The `Skill` tool was not available, so `code-review` and `ux-evaluate` were run by hand from their SKILL.md files. Risk Low: no `security-review`. Lane check, as printed: `lane: C1, 4 files, 60 lines, FITS`. Entry point (the Live tab, a terminal session's box, `Composer` / `ReplyBox`): in the diff and reached in my run. Stale-reference sweep: `desktop-1280-working.png` and `phone-375-working.png` are named only in the review records of T157 (history); `tasks/TASK_GUIDE_T157.md` has none. Files-must-not-touch: none touched (`rust/`, `.claude/`, `tokens.css`).

**Verdict: PASS.** P0: 0, P1: 0, P2: 0, P3: 2, needs validation: 0. Phase 4 (apply fixes): not done, nothing at P0 or P1.

### Findings

| # | Sev | File:line | Finding | Conf | Action |
|---|-----|-----------|---------|------|--------|
| 1 | P3 | `web/src/TermBox.test.jsx` (`T162: a phone (375 px)`, about lines 208-242) | The CSS tests read `appsession.css` as text: they split on the string `@media (max-width: 39.999rem)` and end a block at the first `\n}`. They prove the rule is written, not that it applies, and break if the media string or the layout of the file changes. The real computed values are seen in the browser run (`16px` at 375 px, `14px` at 1280 px, one row at 375 px) | 75 | Optional |
| 2 | P3 | `tasks/TASK_REVIEW_T162.md` (Supervisor's loops) | SC 2 says the full `npm test` 10 times in a row with 0 failures; the record shows 8 clean runs and 2 with one failure in the guide's named out-of-scope files (`LiveTerm.test.jsx:169`, `FlowEditor.test.jsx:57`), none in `TermBox.test.jsx` (40 of 40). The record says so openly. The criterion as written is met only for `TermBox.test.jsx` | 75 | The owner confirms that reading, or a later ticket takes the two other flaky tests |

### Acceptance Criteria

| # | Verdict | Evidence (mine) |
|---|---|---|
| 1 | pass | the hold is made inside the test (`WAITS()`), the test moves the clock 2 s on; red check SC 1 fails with a load-time `WAITS`; 10 + 6 runs green |
| 2 | pass | `grep -n "Date.now\|WAITS\|hold(" web/src/TermBox.test.jsx`: `Date.now` only in `hold` (called inside `WAITS()`) and in the two clock lines of the "waits" loop |
| 3 | pass | red check SC 3 fails when the conversation's text is removed |
| 4 | pass | `grep -c working.png tasks/TASK_GUIDE_T157.md` is `0`; the two names are in `docs/design/live-chat/` |
| 5 | pass | measured at 375 px in the browser, see Responsiveness above: one row, Send at the right, 44 px, box inside the window; `aria-label="Hand back to terminal"` kept; requests unchanged by diff read |
| 6 | pass | computed `font-size` `16px` for `.box-line` and the queue hint at 375 px, `14px` for `.box-line` at 1280 px |
| 7 | pass | `npm test` 2203 of 2203; T157's box tests unchanged except the `WAITS` shape and the added assert |

### Success Criteria

| # | Verdict | Evidence (mine) |
|---|---|---|
| 1 | pass | red then green (above, and the Supervisor's record) |
| 2 | pass for `TermBox.test.jsx`, see P3 2 | mine: 10 serial + 6 at once, 16 of 16; the Supervisor's 30 of 30 and 10 full-suite runs (8 clean) |
| 3 | pass | red check SC 3 |
| 4 | pass | grep `0` |
| 5 | pass | pictures read at both widths |
| 6 | pass | measured `16px` at 375 px |

### Edge Case Checklist

| Case | Verdict | Evidence |
|---|---|---|
| Fake timers and the 2 s poll / `waitFor`: no hang | pass | only `Date` is faked (`toFake: ['Date']`); 16 runs, no hang |
| The countdown line is exact at a fixed clock | pass | "1m 20s more" in every run, also with the clock moved 2 s |
| 375 px with the waiting box and an error line | not run | no way to make a refusal in a fake page without sending; the error line is a flex item `order: -1` before the row (diff read, `.composer .actions > [role='alert']`, unchanged) |
| Dark and light theme of the bigger line | not run | dark only; the rule sets only the size, the colour token is unchanged |
| An app session's box is unchanged at 1280 px | pass (by code) | the new rules are inside `@media (max-width: 39.999rem)`; not run with a real `claude` |

### UX table (`ux-evaluate` by hand; no UX rows in the guide: baseline checks only, the guide's SC 5 and 6 judged as the rows)

| # | Story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|-------|--------------|-------|---------|------------|--------|
| SC 5 | T162 | waiting box | 375 / 1280 | pass | `waits-375.png`, `waits-1280.png` | at 375 px *Hand back*, *Reply from the app* and Send stand in one row, Send at the right; at 1280 px the box reads "Hand back to terminal", "Reply from the app", Send, as before |
| SC 6 | T162 | line under the field | 375 / 1280 | pass | `waits-375.png`, `works-375.png` | computed `16px` at 375, `14px` at 1280 |
| B-a | baseline | waiting, working | 375 / 1280 | pass | `waits-375.png`, `works-1280.png` | Send (round, accent) is the one primary action, at the bottom right, in view |
| B-b | baseline | hierarchy | 375 / 1280 | pass | `waits-375.png` | conversation, then the field, the line, the small controls, Send |
| B-c | baseline | spacing and alignment | 375 / 1280 | pass | `waits-375.png`, `queued-375.png` | one left edge (25 px), equal gaps (8 px) between the buttons |
| B-d | baseline | touch targets 44 px | 375 | pass | measured | *Hand back* 97 x 44, *Reply from the app* 151 x 44, Send 44 x 44, *Edit* 51 x 44, *Cancel queued text* 154 x 44 |
| B-e | baseline | readable text | 375 / 1280 | pass, with a limit | `waits-375.png` | the line is 16 px at 375 px (as the guide asks); at 1280 px it is 14 px, the guide's own rule ("from 40rem they stay as they are") |
| B-f | baseline | states | 375 / 1280 | pass | `waits-*`, `works-*`, `queued-*` | waits, works and queued each say in words what happens next |
| B-g | baseline | feedback after an action | 375 / 1280 | not checked | none | no request sent from a fake page; the T157 page tests cover the feedback and are unchanged |
| B-h | baseline | phone layout | 375 | pass | `waits-375.png`, `works-375.png`, `queued-375.png` | `sideways 0` in every state, nothing clipped |
| B-i | baseline | one visual language | 375 / 1280 | pass | all six | same outlined small button, round accent Send |

ux-evaluate: 11 pass (B-e with its limit), 0 fail, 1 not checked (B-g, with the reason), 0 not checkable. Overall: pass for what T162 changes; B-g is covered by the T157 page tests and not part of this diff.

### What I could not check

- The app session's box in the real app (needs a real `claude`), and the real Rust server: I used a fake server of my own with made-up data.
- The error line at 375 px beside the waiting row, the light theme, and a full-suite loop of my own.
- `npm run lint`: no such script in `web/package.json` (as in T157).
