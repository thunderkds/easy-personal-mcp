# TASK_GUIDE — T162: T157 follow-up — the flaky "waits" test of `TermBox.test.jsx`, and T157's four P3 findings
**Date**: 2026-12-05
**Complexity Level**: C1
**Risk Level**: Low
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`

> Track: extended, because a guide exists. Risk Low: one test file, one guide, two CSS rules and maybe one label of the same box; no shared logic, no server, easy to revert.

> Do not start until the owner or the brain types the tag for T162.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/frontend.md`, `tasks/TASK_GUIDE_T157.md`, `tasks/TASK_REVIEW_T157.md` (the four P3 rows and the `Not done:` line), `web/src/TermBox.test.jsx`, `web/src/ReplyBox.jsx`, `web/src/Composer.jsx` and `web/src/appsession.css`. Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, Q27 (answered 2026-12-05): write one follow-up ticket that fixes (1) the flaky test in `web/src/TermBox.test.jsx`, which fails about 1 run in 8 (one test of 2201, found in T157's verify run and on `main` after the merge `72611e61`), and (2) the four P3 findings that T157 left open: the test name at `TermBox.test.jsx:166`, the picture names in the guide's UI 1, the *Hand back* button that wraps at 375 px, and the 14 px line.

**Restated intent**:
> The T157 tests pass every time, a test checks what its name says, the T157 guide names pictures that exist, and at 375 px the waiting box keeps its controls in one row with text a person reads easily.

**Out of scope**: other flaky tests (`LiveTerm.test.jsx:175`, the `FlowEditor` focus test); the words, states and requests of the message box (T157's criteria stay); other 14 px text of the app (labels, badges, the sidebar); the server.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [x] Every criterion traces to it

---

## Dependencies & Reachability

**Depends on**: none

**Entry point**: `cd web && npm test`; the Live tab → a terminal session → its message box (waiting and working states).

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | The test "a session that waits: the field \"Message to Claude\", one round Send and the line \"Claude waits for you: 1m 20s more\"" passes however long the run takes from the file's load to the test. Its hold's `until` comes from the test's own clock (for example `vi.useFakeTimers()` with `vi.setSystemTime`, or a hold made inside the test), not from `Date.now()` when the file loads (`WAITS`, `TermBox.test.jsx:20`) | (1) |
| 2 | No other test of `TermBox.test.jsx` keeps a time made when the file loads | (1) |
| 3 | The test at `TermBox.test.jsx:166` ("… and the text is in the conversation") also asserts that `run the tests` is shown in the conversation (`.session-log`), as its name says | P3 1 |
| 4 | `tasks/TASK_GUIDE_T157.md` UI 1 names pictures that are in `docs/design/live-chat/`: `desktop-1280-whole-chat.png` and `phone-375-whole-chat.png` (the ones the review compared with), with a short note of the change | P3 2 |
| 5 | At 375 px a waiting terminal session's *Hand back to terminal*, *Reply from the app* and Send stand in one row, Send at the right, each at least 44 px high, the box inside the window. The buttons' accessible names and their requests do not change (a shorter visible text is allowed only with the full name kept as the accessible name) | P3 3 |
| 6 | Below 40rem the line under the field (`.box-line`, `Composer.jsx:163`) and the queue hint (`.chat-panel .queue-box > .muted`) are 16 px (`--fs-note`); from 40rem they stay as they are | P3 4, UX check B-e |
| 7 | All of T157's criteria still hold; every other web test passes | no regression |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | the "waits" test with the clock moved 2 s on between the file's load and the test (a test-only step, as a check of the fix) | it fails on today's file and passes after the fix | red first, then green; then remove or keep the step as a named test |
| 2 | `npx vitest run src/TermBox.test.jsx` 30 times in a row, and the full `npm test` 10 times | 0 failures | loop, counts in `tasks/TASK_REVIEW_T162.md` |
| 3 | the test at line 166 with the conversation's text removed from the fake page | it fails | red check, then restore |
| 4 | `grep working.png tasks/TASK_GUIDE_T157.md` | no hit | grep |
| 5 | the waiting box at 375 px and 1280 px in the real app (made-up session) | one row at 375 px; 1280 px as before | ux-evaluate, screenshots in the review record |
| 6 | computed `font-size` of `.box-line` at 375 px | 16px | page test or ux-evaluate |

### Verification Command

```bash
cd web && npm test && npm run build && cd .. && python3 scripts/check_static.py
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T162.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T162.md`.

---

## Approach

**Pattern reference**: `AgentRun.test.jsx` (`vi.useFakeTimers()`, `vi.setSystemTime`) for a fixed clock; `appsession.css` `@media (max-width: 39.999rem)` for the phone rules.

Facts by reading on 2026-12-05 (`main` at `ec53cf82`), not by a run:
- `hold()` (`TermBox.test.jsx:18`) sets `until: Date.now() / 1000 + 80`. `WAITS` (line 20) calls it once, when the file loads. The test at line 64 expects "1m 20s more", so a run that takes over 1 s before it shows "1m 19s". T157's review record names this as the likely cause.
- `.box-line` (`appsession.css:180`) and `.chat-panel .queue-box > .muted` (line 343) use `--fs-label` (0.875rem, 14 px); `--fs-note` is 1rem.
- `docs/design/live-chat/` holds `desktop-1280-whole-chat.png`, `desktop-1280-asks-permission.png`, `phone-375-whole-chat.png`, `phone-375-asks-permission.png`.

**Vital slice**: AC 1 to 3 (the tests).
**Cut list**: a sweep of other test files for clocks made at load time (a later ticket if one fails); 16 px for other small text of the app.

## Edge Case Checklist

- [x] Fake timers and the 2 s transcript poll and `waitFor`: use `shouldAdvanceTime` or advance by hand, so no test hangs
- [x] The countdown line ticks each second: the text at a fixed clock is exact
- [ ] 375 px with the waiting box *and* an error line (not checked: listed in `tasks/TASK_REVIEW_T162.md`)
- [ ] Dark and light theme of the bigger line (dark checked; light not checked, listed in `tasks/TASK_REVIEW_T162.md`)
- [x] An app session's box (not a terminal) is unchanged at 1280 px

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/TermBox.test.jsx` | the clock of the "waits" test; the assert of line 166 |
| `tasks/TASK_GUIDE_T157.md` | the two picture names in UI 1 |
| `web/src/appsession.css` | the phone rules for the row and the 16 px line |
| `web/src/ReplyBox.jsx` | only if a shorter visible text is needed (AC 5) |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `.claude/settings*.json`, `.claude/hooks/` | Standing owner rule |
| `rust/` | No server change |
| `web/src/tokens.css` | The sizes stay; only which size these lines use |

## Test Plan

Tests first: Success Criteria 1 and 3 red on `main`. Then the test fixes, then the guide, then the CSS. Then the Verification Command, the loops of Success Criterion 2 and ux-evaluate.

**Safety, also for the auto verify run**: start the app only with a temp `HOME`, an empty folder as `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158). Never run the installed `easy-brain`. Leave the owner's running app alone. Push nothing.

## Completion Checklist

- [x] Implementation done, test first
- [x] `code-review` run (Risk Low: no `security-review`); ux-evaluate
- [x] Verification Command passes, output in `tasks/TASK_REVIEW_T162.md` (Hard-Stop Gate 5)
- [x] Auto verify run passed
- [x] New learnings flagged to the Supervisor
