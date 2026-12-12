# TASK_GUIDE — T181: The flaky page test "says when the target is gone at the click" in `BrainView.test.jsx`
**Date**: 2026-12-12
**Complexity Level**: C1
**Risk Level**: Low
**Priority**: P3
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`

> Track: extended, because a guide exists. Risk Low: one test file, and maybe one small fix in `web/src/BrainView.jsx` (`NeedsMe`) if the flake comes from the page; no shared logic, no server, easy to revert.

> Do not start until the owner or the brain types the tag for T181.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/frontend.md`, `tasks/TASK_GUIDE_T163.md`, `tasks/TASK_REVIEW_T163.md` (sections "Later ticket", the forced probe, findings P3 1 and P3 2), `memory/learnings.md` entry "2026-12-10 — a fetch-driven render runs its effects after `findBy*` may resolve (T163)", `web/src/BrainView.test.jsx` (helpers `stub`, `show`, `me` and the block `describe('the Needs me list (T165)')`), and `web/src/BrainView.jsx` (`useBrain`, `NeedsMe`). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

Board row T181 (added by the T163 Supervisor, 2026-12-10): fix the flaky page test found in T163's 10 full `npx vitest run` runs:
- `web/src/BrainView.test.jsx` "says when the target is gone at the click, and gives the focus to its heading" (it starts at line 1281 today; it failed once at line 1287, `Unable to find an accessible element with the role "status"`; 0 of the T163 reviewer's 10 runs)

**Restated intent**:
> The full web suite passes every time: this test does not fail at random, and it still checks what its name says.

**Out of scope**:
- Other flaky tests, unless they have the same cause (see AC 4).
- Any change to what *Needs me* does for a user, except the smallest fix if the flake turns out to be a real timing bug in the page.
- The server (`rust/`), the Python app (`src/`).

**Requirement Refs**: none (test reliability; no PRD requirement changes).

### Requirement Fidelity Gate
- [x] Restated intent matches the board row and T163's "Later ticket"
- [x] Every criterion traces to it

---

## Dependencies & Reachability

**Depends on**: None

**Entry point**: `cd web && npx vitest run src/BrainView.test.jsx` (the named test)

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | The cause of the flake is found and written in `tasks/TASK_REVIEW_T181.md`, with the evidence (a forced failure, see SC 1), not a guess | the test |
| 2 | The test passes every run and still asserts: the `status` note says `Q1 · a · T5 is gone from the page.`, the *Questions* heading has the focus, and the next read (Refresh) ends the note | the test |
| 3 | If the cause is in the page (the note is cleared by a late effect of an earlier read, not by a new read), the fix is in `NeedsMe` and keeps the rule "the next read ends the note"; if it is only the test's timing, the fix is in the test alone | the test |
| 4 | Other tests of the `the Needs me list (T165)` block with the same cause get the same fix; other causes are listed in the review record as a later ticket, not fixed here | same block, same class |
| 5 | No assert is removed or loosened just to get a pass (no wider timeouts or retries without a found cause); every other web test passes | no regression |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | the test with its suspected race forced (for example T163's probe: a wait that resolves in a MutationObserver callback right after the first data commit, before its effects, then the click) | it fails on today's code and passes after the fix | red first, then green; keep the forcing step as a named test if it is cheap |
| 2 | `npx vitest run src/BrainView.test.jsx` 30 times | 0 failures | loop, counts in `tasks/TASK_REVIEW_T181.md` |
| 3 | the full `npx vitest run` 10 times in a row | 0 failures | loop, counts and any failing name in the review record |

### Verification Command

```bash
cd web && npm test && npm run build && cd .. && python3 scripts/check_static.py
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T181.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T181.md`.

---

## Approach

**Pattern reference**: T163 (`tasks/TASK_GUIDE_T163.md`, `tasks/TASK_REVIEW_T163.md`): a flake proven by forcing the timing first, then fixed at its cause with a wait on the effect's own result.

Facts by reading on 2026-12-12 (`main` at `ccfc1935`), not by a run:
- `show()` stubs `fetch` and resolves on `findByRole('region', { name: 'Brain' })`. The first data read is answered outside `act`.
- `NeedsMe` clears the note with `useEffect(() => setGone(null), [data])`. The click sets the note with `setGone(...)` inside `act`.
- T163's learning: after a fetch-driven commit, React can run that render's effects in a later task, after `findBy*` has resolved. If the first data render's `[data]` effect is still pending at the click, React runs it when it handles the click. Its `setGone(null)` then queues after the click's `setGone(text)`, and the note is gone at line 1287. This matches the error ("no role status"). It is the likely cause, still to be proven (AC 1).
- The T163 Supervisor's own reading (a list read landing between the click and the assert) is the other candidate. `useBrain` reads again only every 30 s (`REFRESH_MS`) or after an action, so it is less likely here. The forcing step decides between the two.
- Candidate fixes, chosen only after AC 1: (a) in the test, wait after `show()` until the first render's effects have run, before the click. Or (b) in the page, end the note only when `data` really changes after it was set: no effect from the render the note was made on clears it. Prefer (a) unless the cause can also reach a real user.

**Vital slice**: AC 1 to 3 (cause and fix of the named test).
**Cut list**: a sweep of every web test file for the click-right-after-`show()` pattern (a later ticket if another test fails).

## Edge Case Checklist

- [ ] A test that waits must still fail when the page is really broken (do not wait on something that is always true; for example, the note must still be required)
- [ ] The "the next read ends the note" assert still fails if a new read does not end the note
- [ ] No fake timers are needed; if any are used, with the 30 s poll and `waitFor`, no test hangs
- [ ] The fix runs the same alone and in the full suite (the flake showed up only in full runs)
- [ ] Pin-test pre-flight: check `web/src/*.test.jsx` for shared helpers before changing `show()` or `stub()`; a change to `show()` reaches every `BrainView.test.jsx` test
- [ ] Stale references: grep the board and review records for "T181" and "BrainView.test.jsx:1287" after the fix; the T163 notes stay as history

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/BrainView.test.jsx` | wait for the first render's effects before the click, or the fix the cause needs |
| `web/src/BrainView.jsx` (`NeedsMe` only) | only if the cause is a real page timing bug; smallest change |
| Pre-existing pin tests | none known; check as in the Edge Case Checklist |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `.claude/settings*.json`, `.claude/hooks/` | Standing owner rule |
| `rust/`, `src/` | No server change |
| `web/vite.config.*`, `web/package.json` | No suite-wide retry or timeout change to hide a flake |
| `web/src/test/*` | No shared helper change for one test file |

## Test Plan

Tests first: Success Criterion 1 red on `main`. Then the fix, then the Verification Command and the loops of Success Criteria 2 and 3.

**Safety, also for the auto verify run**: page tests only. If the app is started, use a temp `HOME`, an empty folder as `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME`. Never run the installed `easy-brain` (memory `never-run-real-easy-brain`). Leave the owner's running app alone. Push nothing.

## Completion Checklist

- [ ] Implementation done, test first
- [ ] `code-review` run (Risk Low: no `security-review`)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T181.md` (Hard-Stop Gate 5)
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
