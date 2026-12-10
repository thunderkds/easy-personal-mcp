# TASK_GUIDE — T163: The flaky page tests of `LiveTerm.test.jsx` and `FlowEditor.test.jsx`
**Date**: 2026-12-10
**Complexity Level**: C1
**Risk Level**: Low
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`

> Track: extended, because a guide exists. Risk Low: two test files, and maybe one small fix in the page code they test if the flake comes from there; no shared logic, no server, easy to revert.

> Do not start until the owner or the brain types the tag for T163.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/frontend.md`, `tasks/TASK_REVIEW_T162.md` (line 21 and finding P3 2), `web/src/LiveTerm.test.jsx`, `web/src/FlowEditor.test.jsx`, and the page code each test drives (`web/src/LiveView.jsx` and its terminal panel, `web/src/WorkflowView.jsx` and its flow editor), plus the helpers `web/src/test/fakeXterm.js`, `web/src/test/appSessions.js` and `web/src/test/fixtures.js`. Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

Board row T163 (added by the T162 Supervisor; the owner's word 2026-12-07: a later ticket, not fixed in T162): fix the two flaky page tests found in T162's 10 full `npm test` runs, each of which failed once there:
- `web/src/LiveTerm.test.jsx` "the page asked to open a started terminal session (wantedApp term:<id>): its panel opens once it is listed" (line 169 today)
- `web/src/FlowEditor.test.jsx` "sends the typed flow and the repo map, and picks the new flow" (reported as line 57 in T162; line 74 today)

**Restated intent**:
> The full web suite passes every time: these two tests do not fail at random, and each still checks what its name says.

**Out of scope**:
- Other flaky tests, unless they have the same cause as one of the two (see AC 4).
- Any change to what the Live view or the flow editor does for a user, except the smallest fix if the flake turns out to be a real timing bug in the page.
- The server (`rust/`), the Python app.

**Requirement Refs**: none (test reliability; no PRD requirement changes).

### Requirement Fidelity Gate
- [x] Restated intent matches the board row and the owner's word
- [x] Every criterion traces to it

---

## Dependencies & Reachability

**Depends on**: None

**Entry point**: `cd web && npm test` (the two named tests in `web/src/LiveTerm.test.jsx` and `web/src/FlowEditor.test.jsx`)

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | The cause of each flake is found and written in `tasks/TASK_REVIEW_T163.md`, with the evidence (a forced failure, see SC 1), not a guess | both tests |
| 2 | The LiveTerm test passes every run and still asserts: the terminal panel opens, `onWantedAppUsed` is called, and the socket URL is `ws://localhost:3000/api/term/t9` | LiveTerm test |
| 3 | The FlowEditor test passes every run and still asserts all it does today: the focus moves (Flow name, Step 2's Step name), the chips, the writes sent (flow and repo map), and that the new flow is picked | FlowEditor test |
| 4 | If other `FlowEditor.test.jsx` tests share the same cause (T177's review saw "asks once before it deletes" fail in 2 of 5 full runs), the same fix covers them; otherwise they are listed in the review record as a later ticket, not fixed here | same file, same class |
| 5 | No assert is removed or loosened just to get a pass (no wider timeouts or retries without a found cause); every other web test passes | no regression |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | each test with its suspected race forced (for example a delayed fake answer, a slower first render, or a test step that holds the timing the cause needs) | it fails on today's code and passes after the fix | red first, then green; keep the forcing step as a named test if it is cheap |
| 2 | `npx vitest run src/LiveTerm.test.jsx` 30 times and `npx vitest run src/FlowEditor.test.jsx` 30 times | 0 failures | loop, counts in `tasks/TASK_REVIEW_T163.md` |
| 3 | the full `npm test` 10 times in a row | 0 failures | loop, counts and any failing name in the review record |

### Verification Command

```bash
cd web && npm test && npm run build && cd .. && python3 scripts/check_static.py
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T163.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T163.md`.

---

## Approach

**Pattern reference**: `tasks/TASK_GUIDE_T162.md` and its fix of `web/src/TermBox.test.jsx` (a flake found by forcing the timing first, then fixed at its cause); `findBy*` / `waitFor` as the other tests of the same files use them.

Facts by reading on 2026-12-10 (`main` at `8236eebd`), not by a run:
- The LiveTerm test asserts the region with `await screen.findByRole`, then `onWantedAppUsed` and `FakeSocket.last.url` at once, with no wait. If the panel shows before the hand-off call or before the socket opens, those two asserts can run too early. Likely cause, to be proven (AC 1).
- The FlowEditor test is long and fully synchronous after `renderView()`: `toHaveFocus` right after `newFlow()` and after *Add step*, chips, then the writes. A focus set in an effect or a later tick, or the repo list (`repo()` uses `findByRole`) still loading, can make one step run early. Likely cause, to be proven (AC 1).
- T162's review record (line 21) has the two failing names; T177's review saw a third `FlowEditor.test.jsx` name fail ("asks once before it deletes"); T168 and T177 saw the named test pass in later runs.

**Vital slice**: AC 1 to 3 (cause and fix of the two named tests).
**Cut list**: a sweep of every web test file for the same pattern (a later ticket if another one fails).

## Edge Case Checklist

- [ ] A test that waits must still fail when the page is really broken (do not wait on something that is always true)
- [ ] Fake timers, if used, with the 2 s polls and `waitFor`: use `shouldAdvanceTime` or advance by hand, so no test hangs
- [ ] The fix runs the same alone and in the full suite (the flakes showed up only in full runs)
- [ ] Pin-test pre-flight: no test pins these test files; check `web/src/*.test.jsx` for shared helpers before changing `web/src/test/*`
- [ ] Stale references: grep the board and review records for "T163" after the fix; the T162 and T177 notes stay as history

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/LiveTerm.test.jsx` | wait for the hand-off and the socket, or the fix the cause needs |
| `web/src/FlowEditor.test.jsx` | the same for the named test (and others with the same cause, AC 4) |
| `web/src/LiveView.jsx` or `web/src/WorkflowView.jsx` (or a flow editor part) | only if the cause is a real page timing bug; smallest change |
| `web/src/test/*.js` | only if a helper is the cause |
| Pre-existing pin tests | none known; check as in the Edge Case Checklist |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `.claude/settings*.json`, `.claude/hooks/` | Standing owner rule |
| `rust/`, `src/` | No server change |
| `web/vite.config.*`, `web/package.json` | No suite-wide retry or timeout change to hide a flake |

## Test Plan

Tests first: Success Criterion 1 red on `main` for each test. Then the fix, then the Verification Command and the loops of Success Criteria 2 and 3.

**Safety, also for the auto verify run**: page tests only; if the app is started, use a temp `HOME`, an empty folder as `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME`. Never run the installed `easy-brain`. Leave the owner's running app alone. Push nothing.

## Completion Checklist

- [ ] Implementation done, test first
- [ ] `code-review` run (Risk Low: no `security-review`)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T163.md` (Hard-Stop Gate 5)
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
