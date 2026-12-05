import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import LiveView from './LiveView.jsx'
import { FILTERS_KEY } from './LiveFilters.jsx'
import { FakeEventSource, entryAssistant, entryAuto, entryUser, liveRow, page, snapshot, stream } from './test/liveStream.js'
import { FakeResizeObserver, FakeSocket, resetFakes } from './test/fakeXterm.js'
import { appServer, appSession, termSession } from './test/appSessions.js'
import { FakeChannel, resetChannels } from './test/fakeChannel.js'

vi.mock('@xterm/xterm', async () => ({ Terminal: (await import('./test/fakeXterm.js')).Terminal }))
vi.mock('@xterm/addon-fit', async () => ({ FitAddon: (await import('./test/fakeXterm.js')).FitAddon }))

// T154 (FR-154): the brain chat, the session that `chat` of `GET /api/brain` names, has a section of its own at the top of the Live list.
const CHAT = 'cccccccc-1111'
const WORK = 'wwwwwwww-2222'
const HOME = 'hhhhhhhh-3333'
const ts = (secondsAgo) => new Date(Date.now() - secondsAgo * 1000).toISOString()
const rowOf = (key) => document.getElementById(`live-row-${key}`)
const keys = (root) => [...root.querySelectorAll('.live-row')].map((b) => b.id.replace('live-row-', ''))
const place = () => screen.queryByRole('region', { name: 'Brain chat' })
const groups = () => document.querySelector('.live-rows')
const account = (name) => screen.queryByRole('region', { name })
const show = (...list) => stream().emit('snapshot', snapshot(list))
const tick = (ms = 0) => act(async () => void (await vi.advanceTimersByTimeAsync(ms)))
const chatRow = (over = {}) => liveRow(CHAT, { project: 'home', account: 'Claude personal', last_ts: ts(30), ...over })
const workRow = (over = {}) => liveRow(WORK, { last_ts: ts(20), ...over })
const homeRow = (over = {}) => liveRow(HOME, { project: 'home', last_ts: ts(10), ...over })

/** `brain.answer`: what `GET /api/brain` says next: a body, `{status, body}` or a promise of a body. */
let brain
let server
beforeEach(() => {
  vi.useFakeTimers()
  resetFakes()
  resetChannels()
  window.location.hash = '#secret-token'
  window.localStorage.clear()
  FakeEventSource.instances = []
  vi.stubGlobal('EventSource', FakeEventSource)
  vi.stubGlobal('BroadcastChannel', FakeChannel)
  vi.stubGlobal('WebSocket', FakeSocket)
  vi.stubGlobal('ResizeObserver', FakeResizeObserver)
  brain = { answer: { chat: CHAT } }
  install()
})
afterEach(() => {
  vi.restoreAllMocks()
  vi.useRealTimers()
  vi.unstubAllGlobals()
})
function install(opts = {}) {
  server = appServer({ ...opts, routes: { 'GET /api/brain': () => brain.answer } })
  vi.stubGlobal('fetch', server)
}
const reads = () => server.calls.filter((c) => c.path === '/api/brain').length
/** Live with these rows, after the first answers. */
async function open(rows = [workRow(), chatRow(), homeRow()], props = {}) {
  const view = render(<LiveView appSessions {...props} />)
  show(...rows)
  await tick()
  return view
}
/** jsdom has no input modality: every focus is the keyboard's. */
function keyboard() {
  const matches = Element.prototype.matches
  vi.spyOn(Element.prototype, 'matches').mockImplementation(function (q) {
    return q === ':focus-visible' ? this === document.activeElement : matches.call(this, q)
  })
}

describe('the place (criteria 1 to 4, 11, 12)', () => {
  it('the chat has a region of its own, first in the list, with one row; the others stay in their groups', async () => {
    await open()
    expect(keys(place())).toEqual([CHAT])
    expect(within(place()).getByRole('heading', { level: 2, name: 'Brain chat' })).toBeInTheDocument()
    expect(document.querySelector('.live-sessions').firstElementChild).toBe(place())
    expect(place().compareDocumentPosition(screen.getByRole('group', { name: 'Filter sessions' })) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    expect(keys(groups())).toEqual([HOME, WORK])
    expect(document.querySelectorAll('.live-session')).toHaveLength(3)
  })

  it('its account stands in the place; an account with no other session has no group', async () => {
    await open()
    expect(within(place()).getByText('Claude personal')).toBeInTheDocument()
    expect(account('Claude personal')).toBeNull()
    expect(keys(account('Claude work'))).toEqual([HOME, WORK])
  })

  it('an account that has another session too keeps its group, with that one only', async () => {
    await open([chatRow({ account: 'Claude work' }), workRow()])
    expect(keys(account('Claude work'))).toEqual([WORK])
    expect(keys(place())).toEqual([CHAT])
  })

  it('the row is the same row: id, name, stage, state, question and bars', async () => {
    await open([chatRow({ name: 'My brain', stage: 3, stage_skill: 'tdd', tool_calls: 7, attention: [{ state: 'waiting', questions: ['Merge it?'] }] }), workRow()])
    const row = within(place())
    expect(row.getByText('cccccccc')).toBeInTheDocument()
    expect(row.getByText('My brain')).toBeInTheDocument()
    expect(row.getByText('Stage 3 · tdd')).toBeInTheDocument()
    expect(row.getByText('waiting for you: question')).toBeInTheDocument()
    expect(row.getByText('Merge it?')).toBeInTheDocument()
    expect(row.getByRole('img', { name: 'tool calls 7' })).toBeInTheDocument()
    expect(place().querySelector('.live-session')).toHaveAttribute('data-state', 'waiting')
  })

  it('a session of a project named home that `chat` does not name stays in its group', async () => {
    brain.answer = { chat: null }
    await open()
    expect(place()).toBeNull()
    expect(keys(groups())).toContain(CHAT)
    expect(keys(groups())).toContain(HOME)
  })

  it('a chat id that is not listed changes nothing until its row is there', async () => {
    await open([workRow()])
    expect(place()).toBeNull()
    show(workRow(), chatRow())
    await tick()
    expect(keys(place())).toEqual([CHAT])
  })

  it('text of the session is text, never HTML', async () => {
    await open([chatRow({ name: '<img src=x onerror=alert(1)>', account: '<b>acc</b>' })])
    expect(place().querySelector('img, b')).toBeNull()
    expect(within(place()).getByText('<b>acc</b>')).toBeInTheDocument()
  })
})

describe('the answer of GET /api/brain (criterion 3)', () => {
  const ODD = [
    ['null', { chat: null }],
    ['an empty text', { chat: '' }],
    ['a number', { chat: 7 }],
    ['an object', { chat: { id: CHAT } }],
    ['missing', { folder: 'ok' }],
    ['a 404', { status: 404, body: { error: 'no such route' } }],
    ['a 500', { status: 500, body: {} }],
    ['a body that is a text', 'cccccccc-1111'],
    ['a body that is null', null],
  ]
  it.each(ODD)('%s: no region, the groups as before, no alert, no console error', async (_, answer) => {
    const error = vi.spyOn(console, 'error')
    brain.answer = answer
    await open()
    expect(place()).toBeNull()
    expect(screen.queryByRole('heading', { name: 'Brain chat' })).toBeNull()
    expect(keys(groups())).toHaveLength(3)
    expect(document.querySelector('.live-sessions').firstElementChild).toBe(screen.getByRole('group', { name: 'Filter sessions' }))
    expect(screen.queryByRole('alert')).toBeNull()
    expect(error).not.toHaveBeenCalled()
  })

  it.each(ODD)('%s after a good answer keeps the id the page has', async (_, answer) => {
    await open()
    brain.answer = answer
    await tick(5000)
    expect(reads()).toBeGreaterThan(1)
    expect(keys(place())).toEqual([CHAT])
  })

  it('when the session leaves the list the region goes, and comes back with it', async () => {
    await open()
    brain.answer = { chat: null }
    show(workRow())
    await tick()
    expect(place()).toBeNull()
    expect(keys(groups())).toEqual([WORK])
    show(workRow(), chatRow())
    expect(keys(place())).toEqual([CHAT])
  })

  it('a chat started anew takes the place and the old one goes to its group', async () => {
    await open()
    brain.answer = { chat: HOME }
    await tick(5000)
    expect(keys(place())).toEqual([HOME])
    expect(keys(account('Claude personal'))).toEqual([CHAT])
    expect(document.querySelectorAll('.live-session')).toHaveLength(3)
  })

  it('is read at once, at once for a new session id, and every 5 s', async () => {
    render(<LiveView appSessions />)
    expect(reads()).toBe(1)
    show(workRow())
    await tick()
    const before = reads()
    show(workRow({ tool_calls: 5 })) // the same sessions: no read
    await tick()
    expect(reads()).toBe(before)
    show(workRow(), chatRow())
    expect(reads()).toBe(before + 1)
    await tick(5000)
    expect(reads()).toBe(before + 2)
  })

  it('never reads twice at the same time; an id that came during a read is asked for right after it', async () => {
    let answerIt
    brain.answer = new Promise((done) => {
      answerIt = done
    })
    render(<LiveView appSessions />)
    show(workRow(), chatRow())
    await tick(20_000)
    expect(reads()).toBe(1)
    expect(keys(groups())).toEqual([CHAT, WORK]) // the list does not wait
    brain.answer = { chat: CHAT }
    await act(async () => answerIt({ chat: null }))
    await tick()
    expect(reads()).toBe(2)
    expect(keys(place())).toEqual([CHAT])
  })

  it('reads nothing without app sessions, and nothing more after Live is left', async () => {
    const error = vi.spyOn(console, 'error')
    const plain = render(<LiveView />)
    show(workRow())
    await tick(10_000)
    expect(reads()).toBe(0)
    plain.unmount()
    let answerIt
    brain.answer = new Promise((done) => {
      answerIt = done
    })
    const view = render(<LiveView appSessions />)
    show(workRow())
    view.unmount()
    await act(async () => answerIt({ chat: CHAT }))
    await tick(20_000)
    expect(reads()).toBe(1)
    expect(error).not.toHaveBeenCalled()
  })

  it('keeps nothing of the answer in the browser store or the address', async () => {
    const url = window.location.href
    await open()
    expect(keys(place())).toEqual([CHAT])
    expect(JSON.stringify({ ...window.localStorage })).not.toContain('cccc')
    expect(window.location.href).toBe(url)
  })
})

describe('filters and counts (criteria 6 to 8)', () => {
  it('a filter never hides the chat and never counts it; the head and the totals do', async () => {
    window.localStorage.setItem(FILTERS_KEY, JSON.stringify({ state: 'working', project: '', kind: '' }))
    await open([chatRow({ attention: [{ state: 'your_turn' }], tool_calls: 10 }), workRow({ tool_calls: 5 })])
    expect(keys(place())).toEqual([CHAT])
    expect(keys(groups())).toEqual([WORK])
    expect(screen.getByRole('button', { name: 'Needs me (0)' })).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Working (1)' })).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Terminal (1)' })).toBeInTheDocument()
    expect(screen.queryByRole('option', { name: /^home/ })).toBeNull()
    expect(screen.getByText('1 session needs you')).toBeInTheDocument()
    const totals = within(screen.getByRole('region', { name: 'All sessions' }))
    expect(totals.getByText('Tool calls').nextSibling).toHaveTextContent('15')
    const fill = (key) => rowOf(key).closest('li').querySelectorAll('.live-bar')[2].querySelector('.live-bar-fill').style.width
    expect([fill(CHAT), fill(WORK)]).toEqual(['100%', '50%'])
  })

  it('a filter that matches no other session says so below the place', async () => {
    window.localStorage.setItem(FILTERS_KEY, JSON.stringify({ state: 'needs', project: '', kind: '' }))
    await open([chatRow({ attention: [{ state: 'your_turn' }] }), workRow()])
    expect(keys(place())).toEqual([CHAT])
    expect(screen.getByText('No sessions match these filters.')).toBeInTheDocument()
    expect(screen.queryByText('No other sessions.')).toBeNull()
  })

  it.each([['all'], ['needs']])('the only session (filter %s): "No other sessions."', async (state) => {
    window.localStorage.setItem(FILTERS_KEY, JSON.stringify({ state, project: '', kind: '' }))
    await open([chatRow()])
    expect(keys(place())).toEqual([CHAT])
    expect(screen.getByText('No other sessions.')).toBeInTheDocument()
    expect(screen.queryByText('No sessions match these filters.')).toBeNull()
    show()
    await tick()
    expect(place()).toBeNull()
    expect(screen.getByText(/^No active sessions\./)).toBeInTheDocument()
    expect(screen.queryByText('No other sessions.')).toBeNull()
  })

  it('a chat that starts to need the owner stays where it is, as the same element', async () => {
    await open()
    const row = rowOf(CHAT)
    show(chatRow({ attention: [{ state: 'your_turn' }] }), workRow(), homeRow())
    expect(rowOf(CHAT)).toBe(row)
    expect(keys(place())).toEqual([CHAT])
    expect(document.querySelectorAll('.live-session')).toHaveLength(3)
  })
})

describe('nothing moves under the pointer or the focus (criterion 9)', () => {
  it('the pointer is on the groups when the first answer comes: the row goes to the place when it leaves', async () => {
    render(<LiveView appSessions />)
    show(workRow(), chatRow(), homeRow())
    fireEvent.pointerEnter(groups())
    const row = rowOf(CHAT)
    await tick(5000)
    expect(place()).toBeNull()
    expect(rowOf(CHAT)).toBe(row)
    fireEvent.pointerLeave(groups())
    expect(keys(place())).toEqual([CHAT])
    expect(keys(groups())).toEqual([HOME, WORK])
  })

  it('the pointer is on the groups when another chat is named: both rows stay until it leaves', async () => {
    await open()
    fireEvent.pointerEnter(groups())
    brain.answer = { chat: HOME }
    await tick(5000)
    expect(keys(place())).toEqual([CHAT])
    expect(keys(groups())).toEqual([HOME, WORK])
    fireEvent.pointerLeave(groups())
    expect(keys(place())).toEqual([HOME])
  })

  it('the keyboard focus on the chat row itself: it keeps the focus and its place until the owner moves on', async () => {
    keyboard()
    render(<LiveView appSessions />)
    show(workRow(), chatRow(), homeRow())
    const row = rowOf(CHAT)
    act(() => row.focus())
    await tick(5000)
    expect(row).toHaveFocus()
    expect(groups().contains(row)).toBe(true)
    const filter = screen.getByRole('button', { name: /^Idle/ })
    act(() => filter.focus())
    expect(keys(place())).toEqual([CHAT])
    expect(filter).toHaveFocus()
  })

  it('a focus that holds nothing (after Back) goes with the row, and holds nothing in its new place', async () => {
    keyboard()
    render(<LiveView appSessions />)
    brain.answer = { chat: null }
    show(workRow(), chatRow(), homeRow())
    await tick()
    fireEvent.click(rowOf(CHAT))
    fireEvent.click(within(document.getElementById('live-panel')).getByRole('button', { name: 'Back to sessions' }))
    expect(rowOf(CHAT)).toHaveFocus()
    brain.answer = { chat: CHAT }
    await tick(5000)
    expect(keys(place())).toEqual([CHAT])
    expect(rowOf(CHAT)).toHaveFocus()
    brain.answer = { chat: WORK } // and from the place to its group
    await tick(5000)
    expect(keys(place())).toEqual([WORK])
    expect(rowOf(CHAT)).toHaveFocus()
    show(workRow(), chatRow({ account: 'Claude work', last_ts: ts(0) }), homeRow())
    expect(keys(groups())).toEqual([CHAT, HOME]) // the newest is first: the order is not held
  })

  it('a focus elsewhere is left alone when the row moves', async () => {
    render(<LiveView appSessions />)
    const past = screen.getByRole('button', { name: 'Past' })
    show(workRow(), chatRow())
    act(() => past.focus())
    await tick()
    expect(keys(place())).toEqual([CHAT])
    expect(past).toHaveFocus()
  })
})

describe('the panel (criteria 5, 10, 13)', () => {
  it('a click opens the same panel; Back and Esc close it and the focus goes back to the row', async () => {
    await open()
    for (const close of [() => fireEvent.click(screen.getByRole('button', { name: 'Back to sessions' })), () => fireEvent.keyDown(rowOf(CHAT), { key: 'Escape' })]) {
      fireEvent.click(rowOf(CHAT))
      expect(document.getElementById('live-panel')).not.toBeNull()
      expect(rowOf(CHAT)).toHaveAttribute('aria-current', 'true')
      close()
      expect(document.getElementById('live-panel')).toBeNull()
      expect(rowOf(CHAT)).toHaveFocus()
      expect(keys(place())).toEqual([CHAT])
    }
  })

  it('the panel and the typed text stay when the first answer comes', async () => {
    const session = appSession({ id: 'a1', session_id: CHAT, folder: '/h/.easy-brain/home' })
    install({ sessions: [session] })
    let answerIt
    brain.answer = new Promise((done) => {
      answerIt = done
    })
    render(<LiveView appSessions />)
    show(workRow(), chatRow())
    await tick()
    fireEvent.click(rowOf('app:a1'))
    const panel = document.getElementById('live-panel')
    const box = within(panel).getByLabelText('Message to Claude')
    fireEvent.change(box, { target: { value: 'keep me' } })
    act(() => box.focus())
    brain.answer = { chat: CHAT }
    await act(async () => answerIt({ chat: CHAT }))
    await tick()
    expect(keys(place())).toEqual(['app:a1'])
    expect(document.getElementById('live-panel')).toBe(panel)
    expect(box).toHaveValue('keep me')
    expect(box).toHaveFocus()
  })

  it('an app session and a terminal session of the app are the chat too, and open their own panels', async () => {
    install({ sessions: [appSession({ id: 'a1', session_id: CHAT })] })
    const first = await open([workRow(), chatRow()])
    expect(keys(place())).toEqual(['app:a1'])
    fireEvent.click(rowOf('app:a1'))
    expect(screen.getByLabelText('Message to Claude')).toBeInTheDocument()
    first.unmount()

    install({ terms: [termSession({ id: 't1', session_id: CHAT, repo: '/h/.easy-brain/home' })] })
    await open([workRow(), chatRow()])
    expect(keys(place())).toEqual(['term:t1'])
    vi.useRealTimers() // the terminal panel is loaded when it is first opened
    fireEvent.click(rowOf('term:t1'))
    await waitFor(() => expect(screen.getByRole('region', { name: 'Terminal session in home' })).toBeInTheDocument())
  })

  it('a wanted session (the address, the Brain page) is marked and brought into view in the place', async () => {
    const seen = []
    Element.prototype.scrollIntoView = function () {
      seen.push(this)
    }
    try {
      await open([workRow(), chatRow()], { wantedId: CHAT, onWantedUsed: () => {} })
      expect(rowOf(CHAT)).toHaveAttribute('aria-current', 'true')
      expect(place().contains(rowOf(CHAT))).toBe(true)
      expect(seen.at(-1)).toBe(rowOf(CHAT).closest('li'))
    } finally {
      delete Element.prototype.scrollIntoView
    }
  })
})

describe('the look', () => {
  const css = readFileSync(resolve(process.cwd(), 'src/app.css'), 'utf8')
  it('a thin line and space below, tokens only, and no width or bars rule of its own (T153 narrows the list)', () => {
    const rules = css.match(/^\.live-brain[^{]*\{[^}]*\}/gm)
    expect(rules.join('\n')).toMatch(/\.live-brain \{[^}]*border-bottom: 1px solid var\(--color-divider\);/)
    expect(rules.join('\n')).not.toMatch(/#[0-9a-f]{3,8}\b|rgb|font-family|width|live-bar|font-size: (?!var\()/i)
  })
})

describe('T157: the name "Brain chat" (criteria 9, 10)', () => {
  const panelEl = () => document.getElementById('live-panel')
  const title = () => within(panelEl()).getByRole('heading', { level: 2 }).textContent
  const rowName = (key) => rowOf(key).querySelector('.live-name').textContent

  for (const [what, over] of [
    ['no name', {}],
    ['Claude\'s name', { proc: { busy: false, name: 'brain work' } }],
  ])
    it(`the chat with ${what} is "Brain chat" in its row and in the panel's title`, async () => {
      await open([workRow(), chatRow(over)])
      expect(rowName(CHAT)).toBe('Brain chat')
      fireEvent.click(rowOf(CHAT))
      expect(title()).toBe('Brain chat')
    })

  it('the owner\'s own name wins over it', async () => {
    await open([workRow(), chatRow({ name: 'My brain' })])
    expect(rowName(CHAT)).toBe('My brain')
    fireEvent.click(rowOf(CHAT))
    expect(title()).toBe('My brain')
  })

  it('with no chat named, the session keeps today\'s title', async () => {
    brain.answer = { chat: null }
    await open([workRow(), chatRow()])
    expect(rowName(CHAT)).toBe('home')
    fireEvent.click(rowOf(CHAT))
    expect(title()).toBe('home cccccccc')
  })

  it('Details still has the project and the session id', async () => {
    await open([workRow(), chatRow()])
    fireEvent.click(rowOf(CHAT))
    fireEvent.click(within(panelEl()).getByRole('button', { name: 'Details' }))
    expect(within(panelEl()).getByText('Project', { selector: 'dt' }).nextSibling).toHaveTextContent('home')
    expect(within(panelEl()).getByText('Session', { selector: 'dt' }).nextSibling).toHaveTextContent(CHAT)
  })

  it('the title stays when GET /api/brain fails later', async () => {
    await open([workRow(), chatRow()])
    fireEvent.click(rowOf(CHAT))
    brain.answer = { status: 500, body: {} }
    await tick(5000)
    await tick(5000)
    expect(title()).toBe('Brain chat')
    expect(rowName(CHAT)).toBe('Brain chat')
  })

  it('a project named home that `chat` does not name keeps its title', async () => {
    await open()
    expect(rowName(HOME)).toBe('home')
    fireEvent.click(rowOf(HOME))
    expect(title()).toBe('home hhhhhhhh')
  })

  it('is seen once in the list: the heading of the place is for screen readers only, the account stays in sight', async () => {
    await open()
    const heading = within(place()).getByRole('heading', { level: 2, name: 'Brain chat' })
    expect(heading).toHaveClass('sr-only')
    expect(within(place()).getByText('Claude personal')).not.toHaveClass('sr-only')
  })
})

describe('T161: answers to automatic messages fold in the brain chat only (criterion 1)', () => {
  const said = [entryAuto('tick'), entryAssistant('checked the board'), entryUser('mine'), entryAssistant('answer to mine')]
  const folds = () => [...screen.getByRole('log', { name: 'Conversation' }).querySelectorAll('button[aria-expanded]')].map((b) => b.textContent)
  beforeEach(() => {
    server = appServer({
      routes: {
        'GET /api/brain': () => brain.answer,
        [`GET /api/live/sessions/${CHAT}/transcript`]: () => page(said),
        [`GET /api/live/sessions/${WORK}/transcript`]: () => page(said),
      },
    })
    vi.stubGlobal('fetch', server)
  })

  it('the brain chat folds its answers; another session draws as before', async () => {
    await open()
    fireEvent.click(rowOf(CHAT))
    await tick()
    expect(folds()).toEqual(['1 automatic update · 1 answer'])
    expect(screen.queryByText('checked the board')).toBeNull()
    fireEvent.click(screen.getByRole('button', { name: 'Back to sessions' }))
    fireEvent.click(rowOf(WORK))
    await tick()
    expect(folds()).toEqual(['1 automatic update'])
    expect(screen.getByText('checked the board')).toBeInTheDocument()
  })

  it('with no chat named, nothing folds and nothing fails', async () => {
    brain.answer = { status: 500, body: {} }
    await open()
    fireEvent.click(rowOf(CHAT))
    await tick()
    expect(folds()).toEqual(['1 automatic update'])
    expect(screen.getByText('checked the board')).toBeInTheDocument()
  })
})
