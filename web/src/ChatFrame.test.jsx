import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import LiveView from './LiveView.jsx'
import { FILTERS_KEY } from './LiveFilters.jsx'
import { FakeEventSource, entryAssistant, entryUser, liveRow, liveServer, page, pastServer, snapshot, stream } from './test/liveStream.js'
import { appServer, appSession as baseSession, termSession, toolPrompt, user } from './test/appSessions.js'
import { FakeResizeObserver, FakeSocket } from './test/fakeXterm.js'

vi.mock('@xterm/xterm', async () => ({ Terminal: (await import('./test/fakeXterm.js')).Terminal }))
vi.mock('@xterm/addon-fit', async () => ({ FitAddon: (await import('./test/fakeXterm.js')).FitAddon }))

// T153 (FR-153): the place of each part of an open chat. T188 moved the live panel to the prototype's layout: the name and Rename, the status line, the facts, the
// controls (model, mode, effort, Interrupt, Stop), the cards, then the detail tabs (Conversation with its box, Sub-agents, Changed files). A past session keeps the
// T153 frame (a short header and Details). What a control sends is tested where it was before.
const A = 'aaaaaaaa-1111-2222'
const B = 'bbbbbbbb-1111-2222'
const app = (over = {}) => baseSession({ session_id: null, ...over })
const panel = () => screen.getByRole('region', { name: /^(Past s|S)ession in / })
const p = () => within(panel())
const split = () => document.querySelector('.live-split')
const head = () => panel().querySelector('.chat-head') // a past session's frame
const top = () => panel().querySelector('.sess-head') // the live panel's name line
const controls = () => panel().querySelector('.sess-controls')
const tab = (name) => fireEvent.click(within(p().getByRole('group', { name: 'Session detail' })).getByRole('button', { name }))
const details = () => p().queryByRole('group', { name: 'Session details' })
const toggleDetails = () => fireEvent.click(p().getByRole('button', { name: 'Details' }))
const composer = () => panel().querySelector('.composer')
const show = (...rows) => act(() => stream().emit('snapshot', snapshot(rows)))
const dd = (name) => p().getByText(name, { selector: 'dt' }).nextSibling
const before = (a, b) => Boolean(a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING)

beforeEach(() => {
  window.location.hash = '#secret-token'
  window.localStorage.clear()
  FakeEventSource.instances = []
  vi.stubGlobal('EventSource', FakeEventSource)
})
afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
})

async function openTerminal(over = {}, { server = liveServer({ pages: [page([entryUser('hello')])] }), props = {} } = {}) {
  vi.stubGlobal('fetch', server)
  render(<LiveView {...props} />)
  show(liveRow(A, over))
  fireEvent.click(document.getElementById(`live-row-${A}`))
  await screen.findByRole('log', { name: 'Conversation' })
  return server
}
async function openApp(session, opts = {}) {
  const server = appServer({ sessions: [session], ...opts })
  vi.stubGlobal('fetch', server)
  render(<LiveView appSessions />)
  show()
  await waitFor(() => expect(document.getElementById('live-row-app:a1')).not.toBeNull())
  fireEvent.click(document.getElementById('live-row-app:a1'))
  return server
}
const withApps = (server) => Object.assign(async (url, init) => (url === '/api/app-sessions' ? { ok: true, status: 200, json: async () => ({ sessions: [] }) } : server(url, init)), server)

describe('the header, the facts and the tabs (AC 2, 3; T188)', () => {
  it('has Back, the name and Rename on top, then the state in words, the facts, the controls and the tabs, and no Details', async () => {
    await openTerminal({ name: 'Fix cart', branch: 'fix/cart', proc: { busy: true } }, { server: withApps(liveServer()), props: { appSessions: true, onOpenChanges: vi.fn() } })
    await p().findByRole('button', { name: 'Changed files' })
    expect(within(top()).getAllByRole('button').map((b) => b.getAttribute('aria-label') ?? b.textContent)).toEqual(['Back to sessions', 'Rename'])
    expect(within(top()).getByRole('heading', { level: 2, name: 'Fix cart' })).toBeInTheDocument()
    expect(panel().querySelector('.sess-status')).toHaveTextContent('busy · alpha · fix/cart')
    expect(within(panel().querySelector('.sess-status')).getByRole('status')).toHaveTextContent('busy')
    expect(dd('Branch')).toHaveTextContent('fix/cart')
    expect(dd('Tokens · tools · cost')).toHaveTextContent('· $')
    expect(within(controls()).getByRole('button', { name: 'Stop' })).toBeInTheDocument()
    expect(p().queryByRole('button', { name: 'Details' })).toBeNull()
    expect(within(p().getByRole('group', { name: 'Session detail' })).getAllByRole('button').map((b) => b.textContent)).toEqual(['Conversation', 'Sub-agents', 'Changed files'])
    expect(before(top(), controls())).toBe(true)
    expect(before(controls(), p().getByRole('group', { name: 'Session detail' }))).toBe(true)
  })

  it.each([
    ['a waiting prompt', { proc: { busy: true }, pending_answer: { id: 'p1', kind: 'permission', tool: 'Bash', input: 'ls', complete: true } }, 'waiting for you'],
    ['a question in its terminal', { proc: { busy: true }, attention: [{ state: 'waiting' }] }, 'waiting for you'],
    ['its turn end', { proc: { busy: false }, attention: [{ state: 'your_turn' }] }, 'your turn'],
    ['no process file', {}, /^last record /],
  ])('says the state in words: %s', async (_, over, words) => {
    await openTerminal(over)
    expect(within(panel().querySelector('.sess-status')).getByRole('status')).toHaveTextContent(words)
  })

  it('shows the facts, Rename and Resume always, and the sub-agents list in its own tab, between the cards and the conversation', async () => {
    const inner = liveServer({ pages: [page([entryUser('hello')])] })
    const server = withApps(async (url, init) => (String(url).endsWith('/agents') ? { ok: true, status: 200, json: async () => ({ agents: [{ id: 'a1', type: 'Explore', parent_call: 't1', depth: 1, finished: true }], total: 1 }) } : inner(url, init)))
    const onResumeInApp = vi.fn()
    await openTerminal({ account: 'Claude work', last_ts: new Date(Date.now() - 600_000).toISOString() }, { server, props: { appSessions: true, onResumeInApp } })
    for (const [name, value] of [['Project', 'alpha'], ['Kind', 'terminal'], ['Session', A], ['Account', 'Claude work']]) expect(dd(name)).toHaveTextContent(value)
    expect(dd('Last record')).toHaveTextContent('ago')
    expect(within(top()).getByRole('button', { name: 'Rename' })).toBeInTheDocument()
    const conversation = p().getByRole('button', { name: 'Conversation' })
    expect(conversation).toHaveAttribute('aria-pressed', 'true')
    expect(p().getByRole('button', { name: 'Sub-agents' })).toHaveAttribute('aria-pressed', 'false')
    expect(screen.queryByRole('region', { name: 'Sub-agents' })).toBeNull() // its pane is hidden
    tab('Sub-agents')
    expect(p().getByRole('button', { name: 'Sub-agents' })).toHaveAttribute('aria-pressed', 'true')
    expect(conversation).toHaveAttribute('aria-pressed', 'false')
    expect(await p().findByRole('heading', { name: 'Sub-agents (1)' })).toBeInTheDocument()
    expect(screen.queryByRole('log')).toBeNull() // the Conversation pane is hidden, but still mounted
    expect(panel().querySelector('.session-log')).not.toBeNull()
    expect(before(p().getByRole('group', { name: 'Session detail' }), p().getByRole('region', { name: 'Sub-agents' }))).toBe(true)
    fireEvent.click(await p().findByRole('button', { name: 'Resume in app' }))
    expect(onResumeInApp).toHaveBeenCalledWith({ id: A, project: 'alpha', account: 'Claude work', fork: false })
    tab('Conversation')
    expect(screen.getByRole('log')).toBeInTheDocument()
  })

  it('a log opened from the Sub-agents tab shows its way back above the conversation', async () => {
    const inner = liveServer({ pages: [page([entryUser('hello')])] })
    const server = async (url, init) => (String(url).endsWith('/agents') ? { ok: true, status: 200, json: async () => ({ agents: [{ id: 'a1', type: 'Explore', parent_call: 't1', depth: 1, finished: true }], total: 1 }) } : inner(url, init))
    await openTerminal({}, { server })
    tab('Sub-agents')
    fireEvent.click(await p().findByRole('button', { name: /^Open log of Explore/ }))
    expect(p().getByRole('button', { name: 'Conversation' })).toHaveAttribute('aria-pressed', 'true') // the log is in the Conversation tab
    const trail = screen.getByRole('navigation', { name: 'Log location' })
    expect(within(trail).getByText('Explore')).toHaveAttribute('aria-current', 'location')
  })

  it('stays open over a refresh, keeps the typed text and the focus of the box, and Esc still closes the panel only when the box is empty', async () => {
    await openTerminal({ reply_bridge: true, proc: { busy: true } })
    const node = screen.getByRole('textbox', { name: 'Message to Claude' })
    fireEvent.change(node, { target: { value: 'typed' } })
    node.focus()
    show(liveRow(A, { reply_bridge: true, proc: { busy: true }, tool_calls: 4 }))
    expect(screen.getByRole('textbox', { name: 'Message to Claude' })).toBe(node)
    expect(node).toHaveValue('typed')
    expect(node).toHaveFocus()
    fireEvent.keyDown(node, { key: 'Escape' })
    expect(document.getElementById('live-panel')).not.toBeNull()
    fireEvent.change(node, { target: { value: '' } })
    fireEvent.keyDown(node, { key: 'Escape' })
    expect(document.getElementById('live-panel')).toBeNull()
    expect(document.getElementById(`live-row-${A}`)).toHaveFocus()
  })

  it('a tab change keeps the typed text (every pane stays mounted)', async () => {
    await openTerminal({ reply_bridge: true, proc: { busy: true } })
    const node = screen.getByRole('textbox', { name: 'Message to Claude' })
    fireEvent.change(node, { target: { value: 'typed' } })
    tab('Sub-agents')
    tab('Conversation')
    expect(screen.getByRole('textbox', { name: 'Message to Claude' })).toBe(node)
    expect(node).toHaveValue('typed')
  })

  it('changing the tab sends nothing that says the owner looks, beyond what the open panel sends (T141)', async () => {
    vi.spyOn(document, 'hasFocus').mockReturnValue(true)
    const server = await openTerminal({ reply_bridge: true, proc: { busy: true } })
    const watches = () => server.posts('/api/reply/watch').length
    const n = watches()
    expect(n).toBeGreaterThan(0)
    tab('Sub-agents')
    tab('Conversation')
    expect(watches()).toBe(n)
  })

  it('a session that leaves the list: the facts stay, the controls and the tabs go, and one line stands in the place of the box', async () => {
    await openTerminal({ reply_bridge: true, proc: { busy: true } })
    show()
    expect(dd('Session')).toHaveTextContent(A)
    expect(p().queryByRole('button', { name: 'Stop' })).toBeNull()
    expect(composer()).toBeNull()
    const line = p().getByText(/no longer active/)
    expect(before(screen.getByRole('log'), line)).toBe(false) // the line stands above the tabs and the conversation
    expect(before(line, screen.getByRole('log'))).toBe(true)
  })
})

describe('the message box of an app session (AC 4, 5)', () => {
  it('the controls row holds model, mode, effort, Interrupt and Stop; the box holds Send; Context is with the facts', async () => {
    await openApp(app({ state: 'working' }))
    for (const name of ['Model', 'Mode', 'Effort']) expect(within(controls()).getByRole('combobox', { name })).toBeInTheDocument()
    expect(within(controls()).getByRole('button', { name: 'Interrupt' })).toBeEnabled()
    expect(within(controls()).getByRole('button', { name: 'Stop' })).toBeEnabled()
    expect(within(composer()).queryByRole('combobox')).toBeNull()
    expect(within(composer()).getByRole('button', { name: 'Send' })).toBeInTheDocument()
    expect(p().getByRole('button', { name: 'Context' })).toBeInTheDocument()
    expect(before(p().getByRole('button', { name: 'Context' }), controls())).toBe(true)
    expect(dd('Folder')).toHaveTextContent('/work/company')
  })

  it('a refused change of the model and a refused Interrupt are said in the controls row', async () => {
    await openApp(app({ state: 'working' }), {
      routes: { 'POST /api/app-sessions/a1/model': () => ({ status: 409, body: { error: 'Model not found' } }), 'POST /api/app-sessions/a1/interrupt': () => ({ status: 409, body: { error: 'nothing to interrupt' } }) },
    })
    fireEvent.change(within(controls()).getByRole('combobox', { name: 'Model' }), { target: { value: 'haiku' } })
    expect(await within(controls()).findByText('Model not changed: Model not found')).toBeInTheDocument()
    fireEvent.click(within(controls()).getByRole('button', { name: 'Interrupt' }))
    expect(await within(controls()).findByText('nothing to interrupt')).toBeInTheDocument()
  })

  it('bypassPermissions asks twice in the controls row', async () => {
    const server = await openApp(app())
    fireEvent.change(within(controls()).getByRole('combobox', { name: 'Mode' }), { target: { value: 'bypassPermissions' } })
    const yes = within(controls()).getByRole('button', { name: 'Switch to bypassPermissions' })
    expect(yes).toBeDisabled()
    expect(server.posts('/mode')).toHaveLength(0)
    fireEvent.click(within(controls()).getByRole('checkbox', { name: /I understand/ }))
    expect(yes).toBeEnabled()
  })

  it('Interrupt and Stop share one request at a time, as before', async () => {
    let release
    const gate = new Promise((r) => (release = r))
    const inner = appServer({ sessions: [app({ state: 'working' })], routes: { 'POST /api/app-sessions/a1/interrupt': () => app({ state: 'idle' }) } })
    const server = Object.assign(async (url, init) => (String(url).endsWith('/interrupt') ? gate.then(() => inner(url, init)) : inner(url, init)), inner)
    vi.stubGlobal('fetch', server)
    render(<LiveView appSessions />)
    show()
    await waitFor(() => expect(document.getElementById('live-row-app:a1')).not.toBeNull())
    fireEvent.click(document.getElementById('live-row-app:a1'))
    fireEvent.click(within(controls()).getByRole('button', { name: 'Interrupt' }))
    expect(within(controls()).getByRole('button', { name: 'Stop' })).toBeDisabled()
    await act(async () => release())
    await waitFor(() => expect(within(controls()).getByRole('button', { name: 'Stop' })).toBeEnabled())
  })

  it('an ended session says so in one line, with its reason and where Close is; Close is in the controls row', async () => {
    await openApp(app({ state: 'ended', reason: 'stopped', model: 'opus' }))
    expect(p().getByText(/^The session has ended: stopped\. Close it to drop/)).toBeInTheDocument()
    expect(within(controls()).queryByRole('combobox')).toBeNull()
    expect(composer().querySelector('.message-box')).toHaveAttribute('data-ended', 'true')
    expect(within(controls()).getByRole('button', { name: 'Close' })).toBeEnabled()
    expect(dd('Model')).toHaveTextContent('opus')
  })
})

// T155: an open chat leaves the page nothing to scroll, so Back brings the list back to where it was when a row of it was clicked. A chat that opens by
// itself has no such place: Back must not use one of an earlier visit to the list. jsdom does not scroll: the place is set and the call is read.
describe('where Back leaves the list (T155)', () => {
  const row = (key) => document.getElementById(`live-row-${key}`)
  const back = () => fireEvent.click(p().getByRole('button', { name: 'Back to sessions' }))
  let props
  let view
  const want = (wish) => view.rerender(<LiveView {...props} {...wish} />)
  /** Live with the terminal sessions A and B and the app session a1, all listed; the page is scrolled to 500. */
  const list = async (wish = {}) => {
    vi.stubGlobal('scrollTo', vi.fn())
    vi.stubGlobal('scrollY', 500)
    vi.stubGlobal('fetch', appServer({ sessions: [app()] }))
    props = { appSessions: true, onWantedUsed: vi.fn(), onWantedAppUsed: vi.fn() }
    view = render(<LiveView {...props} {...wish} />)
    show(liveRow(A), liveRow(B, { project: 'beta' }))
    await waitFor(() => expect(row('app:a1')).not.toBeNull())
  }

  describe.each([
    ['wantedApp', { wantedApp: 'a1' }, 'app:a1'],
    ['wantedId', { wantedId: B }, B],
  ])('a chat opened by %s', (_, wish, key) => {
    it('after an earlier open from the list: Back scrolls nowhere and the focus goes to its row', async () => {
      await list()
      fireEvent.click(row(A))
      back()
      expect(window.scrollTo.mock.calls).toEqual([[0, 500]])
      want(wish)
      expect(row(key)).toHaveAttribute('aria-expanded', 'true')
      back()
      expect(window.scrollTo).toHaveBeenCalledTimes(1)
      expect(row(key)).toHaveFocus()
    })

    it('while another chat is open: Back scrolls to where the list was before that one', async () => {
      await list()
      fireEvent.click(row(A))
      want(wish)
      expect(row(key)).toHaveAttribute('aria-expanded', 'true')
      back()
      expect(window.scrollTo.mock.calls).toEqual([[0, 500]])
      expect(row(key)).toHaveFocus()
    })

    it('as the first thing of the page: Back scrolls nowhere', async () => {
      await list(wish)
      await waitFor(() => expect(row(key)).toHaveAttribute('aria-expanded', 'true')) // it opens in an effect, after its row is drawn
      back()
      expect(window.scrollTo).not.toHaveBeenCalled()
      expect(row(key)).toHaveFocus()
    })

    it('while Past is shown, after an earlier open from the list: Back scrolls nowhere', async () => {
      await list()
      fireEvent.click(row(A))
      back()
      fireEvent.click(screen.getByRole('button', { name: 'Past' }))
      expect(row(key)).toBeNull()
      want(wish)
      await waitFor(() => expect(row(key)).toHaveAttribute('aria-expanded', 'true'))
      back()
      expect(window.scrollTo.mock.calls).toEqual([[0, 500]]) // the first Back only
      expect(row(key)).toHaveFocus()
    })
  })

  it('a chat that went away by Close leaves no place for the next one that opens by itself', async () => {
    await list()
    vi.stubGlobal('fetch', appServer({ sessions: [app({ state: 'ended', reason: 'stopped' })], routes: { 'POST /api/app-sessions/a1/close': () => ({ status: 200, body: { ok: true } }) } }))
    fireEvent.click(row('app:a1'))
    await p().findByText(/^The session has ended/)
    fireEvent.click(within(controls()).getByRole('button', { name: 'Close' }))
    await waitFor(() => expect(document.getElementById('live-panel')).toBeNull())
    want({ wantedId: B })
    back()
    expect(window.scrollTo).not.toHaveBeenCalled()
    expect(row(B)).toHaveFocus()
  })
})

describe('a refused Close (review of 5435a6d6)', () => {
  it('is said at the line of the ended session, above the tabs', async () => {
    await openApp(app({ state: 'ended', reason: 'stopped' }), { routes: { 'POST /api/app-sessions/a1/close': () => ({ status: 409, body: { error: 'still writing' } }) } })
    fireEvent.click(within(controls()).getByRole('button', { name: 'Close' }))
    const alert = await p().findByRole('alert')
    expect(alert).toHaveTextContent('still writing')
    expect(before(p().getByText(/^The session has ended/), alert)).toBe(true)
    expect(before(alert, screen.getByRole('log'))).toBe(true)
  })
})

describe('the cards and the box (AC 6, 7)', () => {
  it('a card comes and goes while the owner types: same box, text and focus; it stands above the tabs, so above the conversation and the box', async () => {
    const card = { pending_answer: { id: 'p1', kind: 'permission', tool: 'Bash', input: 'ls', complete: true } }
    const busy = { reply_bridge: true, proc: { busy: true } }
    await openTerminal(busy)
    const node = screen.getByRole('textbox', { name: 'Message to Claude' })
    node.focus()
    fireEvent.change(node, { target: { value: 'half a thou' } })
    show(liveRow(A, { ...busy, ...card }))
    const region = p().getByRole('region', { name: 'Permission request from a terminal session' })
    expect(before(controls(), region)).toBe(true)
    expect(before(region, p().getByRole('group', { name: 'Session detail' }))).toBe(true)
    expect(before(region, screen.getByRole('log'))).toBe(true)
    expect(before(region, composer())).toBe(true)
    expect(screen.getByRole('textbox', { name: 'Message to Claude' })).toBe(node)
    show(liveRow(A, busy))
    expect(node).toHaveValue('half a thou')
    expect(node).toHaveFocus()
  })

  it('the question a session asks in its terminal stands with the cards, above the tabs and the box', async () => {
    await openTerminal({ reply_bridge: true, proc: { busy: true }, attention: [{ state: 'waiting', questions: ['Which colour?'] }] })
    const question = p().getByText('Which colour?')
    expect(before(question, screen.getByRole('log'))).toBe(true)
    expect(before(question, composer())).toBe(true)
  })

  it('a cut command has no Allow and says why', async () => {
    await openApp(app({ state: 'waiting', items: [user('x'), toolPrompt({ complete: false, input: 'x'.repeat(30) })] }))
    expect(p().queryByRole('button', { name: 'Allow' })).toBeNull()
    expect(p().getByRole('note')).toHaveTextContent('Too long to show in full')
  })
})

describe('the frame (AC 1, 8, 9, 11, 12)', () => {
  it('an open live chat sits beside the list and does not take the window (T188); the typed text stays while the New session form is open', async () => {
    await openApp(app())
    expect(split().dataset.chat).toBeUndefined()
    expect(split().dataset.open).toBe('true')
    const node = within(composer()).getByRole('textbox')
    fireEvent.change(node, { target: { value: 'keep me' } })
    fireEvent.click(screen.getByRole('button', { name: 'New session' }))
    expect(split().dataset.open).toBe('true')
    fireEvent.click(await within(screen.getByRole('group', { name: 'Session form' })).findByRole('button', { name: /^(Close|Cancel)$/ }))
    expect(within(composer()).getByRole('textbox')).toBe(node)
    expect(node).toHaveValue('keep me')
    fireEvent.click(p().getByRole('button', { name: 'Back to sessions' }))
    expect(split().dataset.open).toBeUndefined()
  })

  it('does not mark an open terminal as a chat (T155)', async () => {
    vi.stubGlobal('WebSocket', FakeSocket)
    vi.stubGlobal('ResizeObserver', FakeResizeObserver)
    vi.stubGlobal('fetch', appServer({ sessions: [], terms: [termSession({ id: 't1' })] }))
    render(<LiveView appSessions />)
    show()
    await waitFor(() => expect(document.getElementById('live-row-term:t1')).not.toBeNull())
    fireEvent.click(document.getElementById('live-row-term:t1'))
    await screen.findByRole('region', { name: /^Terminal session in / })
    expect(split().dataset.term).toBe('true')
    expect(split().dataset.chat).toBeUndefined()
  })

  it('a click on another row opens that chat on its Conversation tab; the list is the same element', async () => {
    vi.stubGlobal('fetch', liveServer())
    render(<LiveView />)
    show(liveRow(A), liveRow(B, { project: 'beta' }))
    fireEvent.click(document.getElementById(`live-row-${A}`))
    const list = document.querySelector('.live-sessions')
    tab('Sub-agents')
    fireEvent.click(document.getElementById(`live-row-${B}`))
    expect(panel()).toHaveAccessibleName('Session in beta')
    expect(p().getByRole('button', { name: 'Conversation' })).toHaveAttribute('aria-pressed', 'true')
    expect(document.querySelector('.live-sessions')).toBe(list)
  })

  it('the filters stay in the list beside an open chat: no fold button (T188)', async () => {
    window.localStorage.setItem(FILTERS_KEY, JSON.stringify({ state: 'working', project: 'alpha', kind: 'terminal' }))
    await openTerminal()
    expect(screen.queryByRole('button', { name: /^Filters/ })).toBeNull()
    expect(screen.getByRole('group', { name: 'Filter sessions' })).toBeInTheDocument()
    fireEvent.click(screen.getByRole('button', { name: 'Clear filters' }))
    expect(within(screen.getByRole('group', { name: 'State' })).getByRole('button', { name: 'All (1)' })).toHaveAttribute('aria-pressed', 'true')
  })

  it('a lost stream says so beside an open chat, with Reconnect', async () => {
    await openTerminal()
    const status = document.querySelector('.live-status')
    act(() => stream().emit('open'))
    expect(status.dataset.link).toBe('live')
    stream().readyState = 2
    act(() => stream().emit('error'))
    expect(status.dataset.link).toBe('closed')
    expect(within(status).getByRole('button', { name: 'Reconnect' })).toBeInTheDocument()
  })

  it('a past session has the same frame: header, Details, the conversation, and Resume and Fork in the place of the box', async () => {
    const list = { sessions: [{ id: A, project: 'alpha', branch: 'main', first: '2026-11-18T07:00:00.000000Z', last: '2026-11-18T08:00:00.000000Z', kind: 'terminal', account: 'Claude work', model: 'sonnet', name: 'old one' }], next: null, window: { from: null, to: null, default: true } }
    vi.stubGlobal('fetch', withApps(pastServer({ past: () => list, pages: [page([entryAssistant('done')])] })))
    render(<LiveView appSessions onResumeInApp={vi.fn()} />)
    show()
    fireEvent.click(screen.getByRole('button', { name: 'Past' }))
    await waitFor(() => expect(document.getElementById(`past-row-${A}`)).not.toBeNull())
    expect(split().dataset.chat).toBeUndefined()
    fireEvent.click(document.getElementById(`past-row-${A}`))
    await screen.findByText('done')
    expect(split().dataset.chat).toBeUndefined() // T188: the Sessions page keeps the list beside the open past session
    expect(within(head()).getByText('alpha · main')).toBeInTheDocument()
    expect(within(head()).getByText('Past session: read-only')).toBeInTheDocument()
    const log = screen.getByRole('log')
    expect(before(log, await p().findByRole('button', { name: 'Resume in app' }))).toBe(true)
    expect(before(log, p().getByRole('button', { name: 'Fork in app' }))).toBe(true)
    expect(p().queryByRole('textbox')).toBeNull()
    toggleDetails()
    expect(dd('Model')).toHaveTextContent('sonnet')
    expect(within(details()).getByRole('button', { name: 'Rename' })).toBeInTheDocument()
  })
})

describe('the rules of the frame (T153)', () => {
  const css = readFileSync(resolve(process.cwd(), 'src/appsession.css'), 'utf8')
  const own = css.slice(css.indexOf('/* The chat frame (T153'))
  it('uses the height of the window as it is now, and no colour, font or font size of its own', () => {
    expect(css).toContain('/* The chat frame (T153')
    expect(own).toContain('100dvh')
    expect(own).not.toContain('100vh')
    expect(own).not.toMatch(/#[0-9a-f]{3,8}\b|rgba?\(|animation|transition|font-size:\s*[\d.]/i)
  })
  it('Changes is in the header at every width (criterion 2)', () => {
    const rules = css.replace(/\/\*[\s\S]*?\*\//g, '').match(/[^{}]+\{[^{}]*\}/g).filter((r) => r.includes('.chat-changes'))
    expect(rules.length).toBeGreaterThan(0)
    expect(rules.filter((r) => /display: none|:has\(/.test(r))).toEqual([])
  })
  it('in a very low window the conversation keeps a few lines beside an open Details', () => {
    expect(own.slice(own.indexOf('@media (max-height: 30rem)'))).toMatch(/\.chat-details ~ \.chat-log \{ min-height: \d(\.\d+)?rem; \}/)
  })
  it('a long card scrolls as a whole; no rule of any shape gives the command a height limit of its own (T106, T107)', () => {
    const rules = css.replace(/\/\*[\s\S]*?\*\//g, '').match(/[^{}]+\{[^{}]*\}/g)
    const command = rules.filter((r) => /\.prompt-(summary|card)\b[^,{]*[,{]/.test(r.replace(/:has\([^)]*\)/g, '')))
    expect(command.length).toBeGreaterThan(1)
    expect(command.filter((r) => /max-height|overflow(-y)?:\s*(hidden|auto|scroll)/.test(r))).toEqual([])
    expect(own).toMatch(/\.live-split\[data-chat\] \.session-prompts \{[^}]*overflow-y: auto/)
  })
  it('hides the bars of the list and the right rail only while a chat is open', () => {
    expect(own).toMatch(/\.live-split\[data-chat\] \.live-bars[^{]*\{ display: none; \}/)
    expect(own).toMatch(/\.body:has\(\.live-split\[data-chat\]\) \.rail \{ display: none; \}/)
  })
})
