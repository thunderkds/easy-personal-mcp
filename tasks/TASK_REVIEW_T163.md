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

> Filled by the reviewer.

## Independent review

> Filled by the reviewer.
