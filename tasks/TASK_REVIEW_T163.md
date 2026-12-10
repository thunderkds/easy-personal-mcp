# TASK_REVIEW — T163: The flaky page tests of `LiveTerm.test.jsx` and `FlowEditor.test.jsx`

> **Safety rule for every run of this task, also `/verify`**: page tests only. If the app is started, use a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME`, `PATH=/usr/bin:/bin`, on made-up data. Never run the installed `easy-brain`.
> Leave the owner's running app and its port alone. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T163.md`. "Cause", "Supervisor's test-first steps" and "Supervisor's loops" are by the Supervisor (who wrote
> the change, `544c3a70`); the rest is filled by the reviewer (fresh context).

---

## Cause (AC 1)

One cause for both named tests and for "asks once before it deletes" (AC 4):

- The view changes because a **fetch answer** arrives, outside `act`: the term list opens the wanted panel (`LiveView.jsx` effect at the
  `wantedApp` line, about 800-811); the Save / Delete answer closes the form or drops the row (`WorkflowView.jsx` `onSaved`, `remove()`).
  React commits that render, and runs its **passive effects** (`useEffect`) in a later task.
- What the test reads next comes from such an effect: the socket is made in `TermPanel.jsx`'s connection effect (`new WebSocket`, line 127);
  the focus is moved by `WorkflowView.jsx`'s `focusOn` effect (lines 324-328).
- `findBy*` / `waitFor` resolve as soon as the DOM shows the commit (a MutationObserver or a poll). If the test's next line runs before
  the effect task, `FakeSocket.last` is still `undefined` / the focus is still on `body`. A quiet run almost always runs the effect first; a
  loaded full run sometimes does not. `TermWindow.test.jsx:29` already waits for the socket for the same reason ("the panel's effect opens it
  after the render").
- Not a page bug: in a browser the effect runs right after the paint; the user sees no difference. So the page code is unchanged.

`onWantedAppUsed` is called in the same effect that opens the panel (`LiveView.jsx`), so it is always called before the region shows; that
assert needs no wait and keeps its place.

## Supervisor's test-first steps (SC 1, on `c1912ef7` = `main` `499e7076` + board row)

Probe (not committed; text below): a wait that resolves at the **earliest** moment its condition holds (a MutationObserver callback, right
after the commit, before the passive effects). That is the timing a loaded run sometimes gives; the probe gives it every time.

- `T163_FIXED=0` (today's asserts): `× LiveTerm wantedApp term:t9`, `TypeError: Cannot read properties of undefined (reading 'url')`;
  `× FlowEditor: focus on the picked flow after Save`, `expect(element).toHaveFocus()` failed; `Tests  2 failed (2)`.
- `T163_FIXED=1` (the asserts wait for the effect, as in `544c3a70`): `Tests  2 passed (2)`.
- The probe is not kept as a named test: it would pin React's effect scheduling, not page behaviour (guide SC 1 "if it is cheap").

<details><summary>Probe `T163probe.test.jsx` (put in <code>web/src/</code>, run, removed)</summary>

```jsx
// T163 SC 1 probe (scratch, not committed): resolve the wait at the EARLIEST moment its condition holds — a MutationObserver callback,
// which runs right after React's commit and before the passive effects of a commit that a fetch caused (outside act). This is the
// timing a loaded full run sometimes gives `findBy*` / `waitFor`; here it is given every time.
import { fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import LiveView from './LiveView.jsx'
import WorkflowView from './WorkflowView.jsx'
import { FakeEventSource, snapshot, stream } from './test/liveStream.js'
import { FakeResizeObserver, FakeSocket, resetFakes } from './test/fakeXterm.js'
import { appServer, termSession } from './test/appSessions.js'
import { FakeChannel, resetChannels } from './test/fakeChannel.js'
import { fakeFetch, ownFlow, workflow, workspacesFull } from './test/fixtures.js'

vi.mock('@xterm/xterm', async () => ({ Terminal: (await import('./test/fakeXterm.js')).Terminal }))
vi.mock('@xterm/addon-fit', async () => ({ FitAddon: (await import('./test/fakeXterm.js')).FitAddon }))

const earliest = (get) =>
  new Promise((resolve, reject) => {
    const tryNow = () => {
      try {
        const v = get()
        obs.disconnect()
        resolve(v)
        return true
      } catch {
        return false
      }
    }
    const obs = new MutationObserver(tryNow)
    obs.observe(document.body, { childList: true, subtree: true, attributes: true, characterData: true })
    if (tryNow()) return
    setTimeout(() => (obs.disconnect(), reject(new Error('never'))), 10000)
  })

const FIXED = process.env.T163_FIXED === '1'

beforeEach(() => {
  resetFakes()
  resetChannels()
  vi.stubGlobal('BroadcastChannel', FakeChannel)
  window.location.hash = '#secret-token'
  window.localStorage.clear()
  FakeEventSource.instances = []
  vi.stubGlobal('EventSource', FakeEventSource)
  vi.stubGlobal('WebSocket', FakeSocket)
  vi.stubGlobal('ResizeObserver', FakeResizeObserver)
})
afterEach(() => vi.unstubAllGlobals())

describe('T163 forced timing', () => {
  it('LiveTerm wantedApp term:t9', async () => {
    vi.stubGlobal('fetch', appServer({ terms: [termSession({ id: 't9' })] }))
    const onWantedAppUsed = vi.fn()
    render(<LiveView appSessions wantedApp="term:t9" onWantedAppUsed={onWantedAppUsed} />)
    stream().emit('snapshot', snapshot([]))
    expect(await earliest(() => screen.getByRole('region', { name: /^Terminal session in / }))).toBeInTheDocument()
    expect(onWantedAppUsed).toHaveBeenCalled()
    if (FIXED) await waitFor(() => expect(FakeSocket.last?.url).toBe('ws://localhost:3000/api/term/t9'))
    else expect(FakeSocket.last.url).toBe('ws://localhost:3000/api/term/t9')
  })

  const base = { ...workflow, flows: [...workflow.flows, ownFlow], projects: { company: 'my-flow', elsewhere: 'plain' } }
  const view = async () => {
    vi.stubGlobal('fetch', fakeFetch({ workflow: base, workspaces: workspacesFull, flowWrite: (m, p, b) => (p === '/api/kit/flow-projects' ? { ...base, projects: b } : { ...base, flows: base.flows.map((f) => (f.id === b.id ? b : f)) }) }))
    render(<WorkflowView />)
    await screen.findByRole('group', { name: 'Flow' })
  }
  const picked = () => within(screen.getByRole('group', { name: 'Flow' })).getByRole('button', { pressed: true })

  it('FlowEditor: focus on the picked flow after Save', async () => {
    await view()
    fireEvent.click(screen.getByRole('button', { name: 'My flow' }))
    fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    fireEvent.click(screen.getByRole('button', { name: 'Save flow' }))
    await earliest(() => {
      if (screen.queryByLabelText('Flow name')) throw new Error('form still open')
    })
    if (FIXED) await waitFor(() => expect(picked()).toHaveFocus())
    else expect(picked()).toHaveFocus()
  })
})
```

</details>

**Red checks, the new waits still fail on a broken page** (page file changed, test run, file restored from a copy, `cmp` equal):

| Change | Result |
|---|---|
| `TermPanel.jsx` socket path `/api/term/` → `/api/wrong/` | `× the page asked to open a started terminal session (wantedApp term:<id>)...` 10426ms; `Tests  1 failed \| 23 skipped (24)` |
| `WorkflowView.jsx` focus effect does not focus (`void 0`) | `× sends the typed flow and the repo map, and picks the new flow` 10335ms; `× asks once before it deletes`; `Tests  2 failed \| 40 skipped (42)` |

## Supervisor's loops (on `544c3a70`'s tree)

- Baseline, before the change: full `npx vitest run` 6 times: `Tests  2402 passed (2402)` each (the flakes did not show on a quiet machine,
  load avg about 1; hence the forced probe).
- SC 2: `npx vitest run src/LiveTerm.test.jsx` 30 times: **30 of 30 passed** (`Tests  24 passed (24)`); `src/FlowEditor.test.jsx` 30 times:
  **30 of 30 passed** (`Tests  42 passed (42)`).
- SC 3: full `npx vitest run` 10 times: **9 runs `Tests  2402 passed (2402)`; run 9 `Tests  1 failed | 2401 passed (2402)`**, the failing
  test **not** one of T163's files: `src/BrainView.test.jsx` > the approval box (T149, FR-149) > the Needs me list (T165) > "says when the
  target is gone at the click, and gives the focus to its heading" (line 1287: `Unable to find an accessible element with the role "status"`).
  Different cause by reading (the note is gone at the check; the test says "the next read ends the note", so a read landing between the
  click and the assert fits), not the effect-after-fetch race of this ticket. **SC 3 is therefore 9 of 10, not 10 of 10.** Per AC 4 it is
  listed here as a later ticket, not fixed in T163.
- Verification Command pieces: `npm test` (above), `npm run build` built, `python3 scripts/check_static.py` `check_static: ok` exit 0,
  `git status --short` showed only the two test files before the commit.

## Later ticket (AC 4, cut list)

- `web/src/BrainView.test.jsx:1287` "says when the target is gone at the click, and gives the focus to its heading": failed 1 in 10 full runs
  on `544c3a70`'s tree. Proposed for the board by the owner or the brain; not added by this session.
- A sweep of other web test files for the effect-after-fetch pattern (the guide's cut list).

---

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass / ☐ fail | no new test; two asserts of `web/src/LiveTerm.test.jsx:176` (`await waitFor(() => expect(FakeSocket.last?.url).toBe('ws://localhost:3000/api/term/t9'))`) and `web/src/FlowEditor.test.jsx:112` and `:533` (focus asserts inside `waitFor`) now wait for the effect. The panel, `onWantedAppUsed` and every other assert of both tests are unchanged (`git diff main...HEAD -- web/`: 3 test lines changed, 0 removed asserts). The forcing step is not kept as a named test (guide SC 1 "if cheap"): see P3 1 |
| Verification command run | ☑ pass / ☐ fail | run in pieces: `cd web && npx vitest run` (10 times, below): `Test Files  66 passed (66)`, `Tests  2402 passed (2402)` each time; `npm run build`: `✓ built in 223ms`, exit 0; `python3 scripts/check_static.py`: `check_static: ok`, exit 0; `git status --short` empty after it |
| Negative cases hold | ☑ pass / ☐ fail | forced probe (red then green) and 3 red checks, each page file restored from a copy and `cmp` equal, `git status --short` empty after: see "Red checks" |
| tests | ☑ pass | Supervisor, on `146b4051`'s tree, under the active task: `npx vitest run src/LiveTerm.test.jsx src/FlowEditor.test.jsx`: `Test Files  2 passed (2)`, `Tests  66 passed (66)`; full suite loops above |
| verify | ☑ pass | auto-run by hook, session 11e7bae9-a050-4072-a1de-d872092e7ee2, commit d29b76c282133fbea7b1f52991f0a384bc2f72ed, log .claude/verify-runs/T163-d29b76c28213.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T163.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass / ☐ fail | scope = the 2 test files + the page code each drives: `LiveView.jsx` effect `wantedApp` (about 800-811), `TermPanel.jsx` connection effect (`new WebSocket`), `WorkflowView.jsx` `focusOn` effect (324-328) and its three callers (`ask`, `remove`, `onSaved` / `onCancel`). `web/src/test/*`, `web/package.json`, `web/vite.config.*`, `rust/`, `src/`, `.claude/`: not in the diff. The diff also has `PROJECT_KANBAN.md` (the board row move, Supervisor) and the record |
| Full smoke suite still green (no regression) | ☑ pass / ☐ fail | 10 of 10 full runs `Tests  2402 passed (2402)`, 66 files; no Rust or Python file in the diff, so `cargo` and `pytest` not run |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☑ N/A | not part of the guide's verification command |
| **UI: Visual regression (diff or verdict pasted)** | ☐ pass / ☐ fail / ☑ N/A | test files only; no page file in the diff |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☐ pass / ☐ fail / ☑ N/A | no CSS or page change |
| **UI: Responsiveness at target viewports** | ☐ pass / ☐ fail / ☑ N/A | no page change |

**Forced probe of my own** (`/tmp/claude-1000/s/086351941290/scratchpad/reviewer-T163/probe.test.jsx`, put in `web/src/`, run, removed, `git status --short` empty): a wait that resolves at the earliest MutationObserver callback (right after React's commit, before its passive effects), then today's assert (`REV_FIXED=0`) or the new `waitFor` assert (`REV_FIXED=1`), on `544c3a70`'s page code:

| Case | `REV_FIXED=0` (the old assert) | `REV_FIXED=1` (the new wait) |
|---|---|---|
| LiveTerm wantedApp `term:t9` | `× TypeError: Cannot read properties of undefined (reading 'url')` | passes |
| Save flow, focus on the picked flow | `× expect(element).toHaveFocus()` | passes |
| Delete flow ("asks once before it deletes"), focus on New flow | `× expect(element).toHaveFocus()` | passes |
| Total | `Tests  3 failed (3)` | `Tests  3 passed (3)` |

The cause in the record (the view changes from a fetch answer outside `act`; what the test reads next comes from a passive effect) is thus reproduced by me for all three tests, AC 4's "asks once before it deletes" included. I did not see a natural failure: see "What I could not check".

**Red checks** (the new waits still fail on a broken page; each page file restored from a copy, `cmp` equal, `git status --short` empty):

| # | Change | Result |
|---|--------|--------|
| 1 | `TermPanel.jsx` socket path `/api/term/` to `/api/wrong/` | `× the page asked to open a started terminal session (wantedApp term:<id>)...` 10020 ms (the wait times out; it does not pass on a wrong URL); `Tests  2 failed \| 22 passed (24)` (the other is `opening a terminal session shows the terminal panel and attaches`) |
| 2 | `WorkflowView.jsx` focus effect: `document.querySelector(...)?.focus()` replaced by `void 0` | `× sends the typed flow and the repo map, and picks the new flow` 10358 ms; `× asks once before it deletes`; plus 3 more focus tests (`Cancel writes nothing...`, `Assign to repositories...`, `with no own flows...`); `Tests  5 failed \| 37 passed (42)` |
| 3 | `LiveView.jsx` `onWantedAppUsed?.()` replaced by `void 0` | `× the page asked to open a started terminal session (wantedApp term:<id>)...` 20 ms; `Tests  1 failed \| 23 passed (24)` (the unwaited `onWantedAppUsed` assert still bites) |

**Loops of my own** (script files in my scratch folder, `loop.sh`, `par.sh`, `full.sh`):

- SC 2: `npx vitest run src/LiveTerm.test.jsx` 30 times: **30 of 30** `Tests  24 passed (24)`; `src/FlowEditor.test.jsx` 30 times: **30 of 30** `Tests  42 passed (42)`.
- A loaded machine: both files together, 6 processes at once, 3 rounds (18 runs): `Tests  66 passed (66)` in all 18.
- SC 3: the full `npx vitest run` 10 times in a row (the 10 runs together used about 990 % CPU, i.e. a loaded machine): **10 of 10** `Tests  2402 passed (2402)`, `Test Files  66 passed (66)`; no failing name.

---

## Independent review

**Reviewer**: qa-expert, fresh context, 2026-12-10, alone, from the repo only. **Commit reviewed**: `e48eee5104c5e7461705e8ccaedd72b37dac895f` (`main...e48eee51`: `PROJECT_KANBAN.md`, `tasks/TASK_REVIEW_T163.md`, `web/src/FlowEditor.test.jsx`, `web/src/LiveTerm.test.jsx`; the code change itself is `544c3a70`, 3 lines of 2 test files). The `Skill` tool was not used; `code-review` was followed by hand from `.claude/skills/code-review/SKILL.md`. Risk Low: no `security-review`. Files-must-not-touch: none touched (`.claude/`, `rust/`, `src/`, `web/vite.config.*`, `web/package.json`). Pin-test pre-flight: `web/src/test/*` not in the diff.

**Verdict: PASS.** P0: 0, P1: 0, P2: 0, P3: 2, needs validation: 0. Phase 4 (apply fixes): not done, nothing at P0 or P1.

### Findings

| # | Sev | File:line | Finding | Conf | Action |
|---|-----|-----------|---------|------|--------|
| 1 | P3 | `tasks/TASK_REVIEW_T163.md` (Cause, test-first steps) | Neither the Supervisor nor I saw a natural failure of the two named tests (the Supervisor's 6 baseline runs and 10 loop runs, my 30 + 30 + 18 + 10 runs, also under load). The cause is proven by forcing the timing (my probe fails the old asserts with the TypeError and the focus failure, and passes the new waits), not by catching the flake. The fix is sound by reading (an effect after a commit is not ordered with what the DOM shows) but "0 failures" over these loops would have held before the fix too. The forcing step is not kept as a test, by the guide's "if cheap" (it would pin React's effect scheduling) | 75 | Optional: none, or watch the next full runs of later tickets |
| 2 | P3 | `tasks/TASK_REVIEW_T163.md` (Later ticket) | A third flaky test was found by the Supervisor, `web/src/BrainView.test.jsx:1287` "says when the target is gone at the click, and gives the focus to its heading" (1 failure in 10 full runs; none in my 10). Different cause by the Supervisor's reading (a read landing between the click and the `status` assert), not shown by me. It is listed as a later ticket, as AC 4 allows for other tests, but no board row exists yet | 75 | The owner or the brain adds the board row; not for this ticket |

### Acceptance Criteria

| # | Verdict | Evidence (mine) |
|---|---|---|
| 1 | pass | the record's cause is written; my probe reproduces it for the LiveTerm test and for both focus asserts (3 red on the old asserts, 3 green with the waits); see P3 1 for what is not shown |
| 2 | pass | `LiveTerm.test.jsx:172-176` still asserts the region, `onWantedAppUsed` (red check 3 fails when it is not called) and the URL `ws://localhost:3000/api/term/t9` (red check 1 fails on a wrong path); 30 of 30 plus 18 loaded runs green |
| 3 | pass | the diff changes only the focus assert after Save (to `waitFor`); the earlier focus asserts (Flow name, Step 2 Step name), chips, the two writes, the pick, heading, status and headers are unchanged; red check 2 fails the test when the focus does not move; 30 of 30 |
| 4 | pass | "asks once before it deletes" has the same cause (my probe, "Delete focus") and the same fix (`FlowEditor.test.jsx:533`); the other focus asserts of the file follow a click (`fireEvent`, inside `act`) and are not after a fetch answer; no other `FlowEditor.test.jsx` name failed in my 40 + 18 runs; the BrainView flake is listed, not fixed, with its reason |
| 5 | pass | `git diff main...HEAD -- web/`: no assert removed; two asserts wrapped in `waitFor` with the default timeout, no timeout or retry setting changed, no `web/vite.config.*` / `package.json` change; 10 of 10 full runs `2402 passed` |

### Success Criteria

| # | Verdict | Evidence (mine) |
|---|---|---|
| 1 | pass, by forcing | red on the old asserts and green with the waits, in my own probe (three cases); the Supervisor's probe in the record gives the same; not kept as a named test (P3 1) |
| 2 | pass | 30 of 30 for each file; also 18 of 18 with 6 processes at once |
| 3 | pass | 10 of 10 full runs, `Tests  2402 passed (2402)`. The Supervisor's own count was 9 of 10 with one `BrainView.test.jsx` failure outside this ticket (P3 2); mine was 10 of 10, so that flake is rare, not gone |

### Edge Case Checklist

| Case | Verdict | Evidence |
|---|---|---|
| A test that waits must still fail when the page is really broken | pass | red checks 1 and 2: the wait times out (about 10 s) on a wrong socket path and on no focus move; red check 3 for the hand-off |
| Fake timers with the 2 s polls and `waitFor` | pass (n/a) | no fake timers added; default `waitFor` |
| The fix runs the same alone and in the full suite | pass | alone 30 of 30 and loaded 18 of 18; full 10 of 10 |
| Pin-test pre-flight | pass | `web/src/test/*` and every other test file untouched by the diff |
| Stale references: grep the board and records for "T163" | pass | the hits in T162, T168, T169, T173, T177, T178 records and `TASK_GUIDE_T168.md` are history; the board row names the two tests, unchanged |

### What I could not check

- A natural failure of the two tests before the fix: none came in any run of mine (P3 1). The proof is the forced timing, with a probe of my own.
- The BrainView flake: not seen in my 10 full runs, so its cause is the Supervisor's reading, not mine.
- The `verify` row (the auto verify run, not mine) and `npm run lint` (no such script in `web/package.json`).
- The app itself, the Rust server, `cargo` and `pytest`: not run (page tests only, nothing in the diff outside `web/src/*.test.jsx`).

## Supervisor code-review (`code-review` Skill, after review 1; `main...0be52d78`)

Scope: `web/src/LiveTerm.test.jsx`, `web/src/FlowEditor.test.jsx` (code), plus this record and the board row. `lane: C1, 2 files, 8 lines, FITS`.
Entry point `cd web && npm test`: runs both files. Stale-reference sweep: hits only in T162 and later review records (history) and the T163 board
row (updated at close). Other tests of the two files checked for the same race: the Dock-back tests are deterministic (`FakeChannel` delivers
inside `act`, `web/src/test/fakeChannel.js:14`); line 116 opens by a click (inside `act`). Conditional reviewers: none (no UI, API, security
or new function in the diff). Findings: P0 0, P1 0, P2 0, P3 0 new (review 1's two P3s stand: optional, and the BrainView row is for the
owner or the brain). No fix applied.

## Demonstration

- **BEFORE** (on `c1912ef7`, the base, before `544c3a70`): the forced-timing probe with today's asserts: `TypeError: Cannot read properties
  of undefined (reading 'url')` (LiveTerm) and `expect(element).toHaveFocus()` failed (FlowEditor); `Tests  2 failed (2)`.
- **AFTER** (`544c3a70`): the same probe with the waits as committed: `Tests  2 passed (2)`; each file 30 of 30; full suite 9 of 10
  (Supervisor, the miss in `BrainView.test.jsx`, out of scope) and 10 of 10 (reviewer).
- **DELTA**: 3 asserts now wait for the effect they read (2 in `FlowEditor.test.jsx`, 1 in `LiveTerm.test.jsx`); no assert removed,
  no timeout or config changed, page code unchanged.
- **WITNESS**: review 1 (`0be52d78`), fresh context, its own probe and red checks.

## Auto decisions

Mode: auto

Tag `[admin]`, Risk Low: the Supervisor decides alone, each with its reason.

1. Fix the tests, not the page (no `useLayoutEffect` for the focus or the socket) — RULE: `tasks/TASK_GUIDE_T163.md` § Out of scope (a page change only for a real timing bug; in a browser both effects run right after the paint)
2. Include "asks once before it deletes" in the fix — RULE: `tasks/TASK_GUIDE_T163.md` § Acceptance Criteria, AC 4 (same cause, proven by the reviewer's probe)
3. Do not keep the forcing probe as a named test; keep its text in this record — SAFER OPTION: it would pin React's effect scheduling, not page behaviour; guide SC 1 "keep the forcing step as a named test if it is cheap" ⚠ decided for you — please review
4. Leave the `BrainView.test.jsx:1287` flake to a later ticket, no board row added by this session — RULE: `tasks/TASK_GUIDE_T163.md` § Acceptance Criteria, AC 4, and the owner's "Work only ticket T163"

Checks: `npx vitest run` of the two files 30 of 30 each (Supervisor and reviewer); full web suite 9 of 10 (Supervisor; the miss in out-of-scope `BrainView.test.jsx:1287`) and 10 of 10 (reviewer); `npm run build` ok; `check_static: ok`; forced probe red on the base, green on `544c3a70`; red checks on a broken page; `code-review` (Supervisor) and review 1 PASS on `e48eee51` (0 P0, 0 P1, 0 P2, 2 P3); auto verify pass on `d29b76c2` (log `.claude/verify-runs/T163-d29b76c28213.log`); no real run of the app (test files only), auto-checked, not /verify
Memory: `memory/learnings.md` entry "2026-12-10 — a fetch-driven render runs its effects after `findBy*` may resolve (T163)"
Paused: done not moved — Gate 5: no test run in memory/event-trace/T163.jsonl; report incomplete: decision line; report incomplete: Checks:; report incomplete: Not done:
Not done: merge (admin: after the auto verify pass) — the merge gate refuses `[admin]` merges from a worktree session (memory `admin-merge-gate-worktree-bug`), so the merge is the owner's: `git -C /home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp merge --no-ff T163 -m "Merge branch 'T163'"`; auto verify: pass on `d29b76c2`; readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours); a board row for the `BrainView.test.jsx:1287` flake (yours or the brain's)
