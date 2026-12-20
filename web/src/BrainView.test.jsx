import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { act, fireEvent, render, screen, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import BrainView from './BrainView.jsx'
import { localTime } from './format.js'

const minutesAgo = (n) => new Date(Date.now() - n * 60_000 - 1000).toISOString()
// easy-brain writes a line break as the two characters `\\n`
const REPORT = String.raw`easy-kit: started T1; finished T2\neasy-personal-mcp: waiting for the owner: a <b>key</b>; now &amp; here?`
const brain = (over = {}) => ({
  folder: 'ok',
  program: true,
  chat: null,
  chat_runs: false,
  config: { status: 'ok', state: 'on', repos: ['easy-kit', 'easy-personal-mcp'], repos_total: 2 },
  loop: { status: 'ok', at: minutesAgo(3), stopped: false, running: 2, waiting: 4 },
  checkpoint: {
    status: 'ok',
    at: minutesAgo(45),
    report: { text: REPORT, lines: null, cut: false, hidden: false },
    windows: [
      { name: 'kit/T1', repo: 'kit', ticket: 'T1', branch: 'T1-fix', uncommitted: 3, state: 'running' },
      { name: 'mcp', repo: 'mcp', ticket: null, branch: null, uncommitted: null, state: 'lost' },
    ],
    windows_total: 2,
  },
  restarts: { status: 'ok', lines: [{ at: minutesAgo(130), window: 'kit/T1', how: 'resume' }, { at: minutesAgo(200), window: 'mcp', how: 'other' }] },
  requests: { status: 'ok', list: [], total: 0 },
  questions: { status: 'ok', list: [], open: 0, unread: 0 },
  ...over,
})
/** The reads of `GET /api/brain` (T184: the page also reads `/api/brain/next` once, which is no read of the files). */
const reads = (f) => f.mock.calls.filter(([path]) => path === '/api/brain').length
const reply = (body) => ({ ok: true, status: 200, json: async () => body })

function stub(body = brain()) {
  const f = vi.fn(async () => reply(body))
  vi.stubGlobal('fetch', f)
  return f
}
const region = (name) => screen.findByRole('region', { name })
/** T188: the title row holds the state of the brain and its switch. */
const head = async () => {
  await screen.findByRole('region', { name: 'Brain' })
  return document.querySelector('.brain-head')
}
const show = async (body) => {
  stub(body)
  render(<BrainView />)
  await screen.findByRole('region', { name: 'Brain' })
}

/** An answer whose report has these fields; `over.repos` and `over.waiting` change the other two files. */
const withReport = (report, { repos = ['a', 'b'], waiting = 0 } = {}) => {
  const base = brain()
  return brain({
    config: { ...base.config, repos, repos_total: repos.length },
    loop: { ...base.loop, waiting },
    checkpoint: { ...base.checkpoint, report: { lines: null, cut: false, hidden: false, ...report } },
  })
}
const texts = (nodes) => [...nodes].map((node) => node.textContent)
/** [[repo or null, its lines], ...] as drawn. */
const blocks = () => [...document.querySelectorAll('.brain-block')].map((b) => [b.querySelector('h3')?.textContent ?? null, texts(b.querySelectorAll('li'))])
const needs = () => document.querySelector('.brain-needs')

beforeEach(() => {
  window.location.hash = '#secret-token'
})
afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

describe('all files good', () => {
  it('asks /api/brain with the token and shows every part', async () => {
    const f = stub()
    render(<BrainView />)
    expect(await head()).toHaveTextContent('● brain on')
    expect(f).toHaveBeenCalledWith('/api/brain', { headers: { 'X-Dashboard-Token': 'secret-token' } })
    const loop = await region('Windows') // T171: the Loop tile is a line of the Windows card, the Waiting tile the header's count
    expect(loop).toHaveTextContent('Loop running')
    expect(loop).toHaveTextContent('last turn 3 min ago')
    expect(loop).toHaveTextContent('2 running windows')
    expect(await region('Brain')).toHaveTextContent('Needs me: 1+')
    expect(await region('Last report')).toHaveTextContent('Written 45 min ago')
    const windows = await region('Windows')
    expect(windows).toHaveTextContent('As of 45 min ago')
    const rows = within(windows).getAllByRole('row').slice(1).map((r) => r.textContent)
    expect(rows).toEqual(['kit/T1runningT1-fix3Send textViewClose', 'mcplostnoneunknownSend textViewClose']) // T184: each named window has Send text, View and Close
    const restarts = within(await region('Last 10 restarts')).getAllByRole('row').slice(1)
    expect(restarts[0]).toHaveTextContent(/^kit\/T1session resumed2 h ago/)
    expect(restarts[1]).toHaveTextContent(/^mcpother3 h ago/)
    expect(within(await region('Registered repos')).getAllByRole('listitem').map((li) => li.textContent)).toEqual(['easy-kit', 'easy-personal-mcp'])
  })

  it('a long report can be scrolled with the keyboard', async () => {
    await show(withReport({ text: 'free text' }))
    const box = screen.getByRole('region', { name: 'Report text' })
    expect(box).toHaveClass('brain-report')
    expect(box).toHaveAttribute('tabindex', '0')
  })

  it('each cell carries its column name, for the stacked rows of a narrow screen', async () => {
    await show()
    const labels = (row) => [...row.children].map((cell) => cell.getAttribute('data-label'))
    const first = async (name) => within(await region(name)).getAllByRole('row')[1]
    expect(labels(await first('Windows'))).toEqual(['Window', 'State', 'Branch', 'Uncommitted files', 'Action']) // T184: the actions of a named window
    expect(labels(await first('Last 10 restarts'))).toEqual(['Window', 'How', 'When'])
  })

  it('says when lists and the report are cut, and when they are empty', async () => {
    const base = brain()
    await show(brain({
      config: { ...base.config, repos_total: 150 },
      checkpoint: { ...base.checkpoint, report: { text: 'x', lines: null, cut: true, hidden: false }, windows_total: 101 },
      restarts: { status: 'ok', lines: [] },
    }))
    expect(await region('Last report')).toHaveTextContent('Cut: only the first 4,000 characters are shown.')
    expect(await region('Windows')).toHaveTextContent('The first 2 of 101 are shown.')
    expect(await region('Registered repos')).toHaveTextContent('The first 2 of 150 are shown.')
    expect(await region('Last 10 restarts')).toHaveTextContent('No restart yet.')
  })
})

describe('the readable report', () => {
  const raw = String.raw
  const q = 'waiting for the owner: p; q or r?'

  it('shows one block for each repo, with a line for each part, and the whole question', async () => {
    await show(withReport({ text: raw`a: x; y\nb: ${q}` }))
    expect(blocks()).toEqual([['a', ['x', 'y']], ['b', [q]]])
  })

  it('keeps the words of a part that stand before "waiting for the owner:"', async () => {
    await show(withReport({ text: 'a: x; T5 is waiting for the owner: merge; or not?' }))
    expect(blocks()).toEqual([['a', ['x', 'T5 is waiting for the owner: merge; or not?']]])
  })

  it('splits at no other \\n, and takes the whole name', async () => {
    await show(withReport({ text: raw`a: the pattern \d\n+ and C:\new` }))
    expect(blocks()).toEqual([['a', [raw`the pattern \d\n+ and C:\new`]]])
  })

  it.each([[['easy', 'easy-kit']], [['easy-kit', 'easy']]])('one name is the start of another: %j', async (repos) => {
    await show(withReport({ text: raw`easy-kit: x\neasy: y\neasy-kit-2: z\neasy : w` }, { repos }))
    expect(blocks()).toEqual([['easy-kit', ['x']], ['easy', [raw`y\neasy-kit-2: z\neasy : w`]]])
  })

  it('puts two lines of one repo in one block, and text before the first repo in a block with no name', async () => {
    await show(withReport({ text: raw`note\na: x\nb: y\na: z` }))
    expect(blocks()).toEqual([[null, ['note']], ['a', ['x', 'z']], ['b', ['y']]])
  })

  it('shows the whole text, exactly, on request, and the refresh does not close it', async () => {
    await show()
    const details = document.querySelector('details')
    expect(details.open).toBe(false)
    fireEvent.click(screen.getByText('Show full text'))
    expect(details.open).toBe(true)
    expect(details.querySelector('.brain-report').textContent).toBe(REPORT)
    expect(details.querySelector('.brain-report').children).toHaveLength(0)
    const f = stub(withReport({ text: raw`a: newer\nb: y` }))
    fireEvent.click(screen.getByRole('button', { name: 'Refresh' }))
    expect(await screen.findByText('newer')).toBeInTheDocument()
    expect(reads(f)).toBe(1)
    expect(document.querySelector('details')).toBe(details)
    expect(details.open).toBe(true)
  })

  it('draws markup and entities as their characters', async () => {
    await show()
    const part = 'waiting for the owner: a <b>key</b>; now &amp; here?'
    expect(blocks()[1]).toEqual(['easy-personal-mcp', [part]])
    expect(document.querySelector('.brain-block b')).toBeNull()
  })

  it.each([
    ['no repo name in it', 'all quiet; nothing to do', ['a', 'b']],
    ['an unregistered repo', 'c: x', ['a', 'b']],
    ['no names, config.json cannot be read', 'a: x; y', null],
  ])('plain text: %s', async (_, text, repos) => {
    const answer = withReport({ text }, { repos: repos ?? [] })
    await show(repos ? answer : { ...answer, config: { status: 'unreadable' } })
    expect(blocks()).toEqual([])
    expect(screen.getByRole('region', { name: 'Report text' }).textContent).toBe(text)
    expect(screen.queryByText('Show full text')).toBeNull()
  })

  it('an empty report keeps its sentence, alone', async () => {
    await show(withReport({ text: '' }))
    expect(screen.getByText('The report is empty.')).toBeInTheDocument()
    expect(screen.queryByText('Show full text')).toBeNull()
  })

  it.each([
    ['no change', 'No change: nothing happened in any repo at the last turn.'],
    ['brain is off', 'The brain was off at the last turn, so it did nothing.'],
  ])('"%s" alone is one plain sentence', async (text, sentence) => {
    await show(withReport({ text, lines: [text] }))
    expect(screen.getByText(sentence)).toBeInTheDocument()
    expect(blocks()).toEqual([])
    expect(document.querySelector('details .brain-report').textContent).toBe(text)
  })

  it('uses report_lines as the lines, by repo, and splits nothing', async () => {
    const lines = ['a: x; y', raw`b: failed: C:\new`, 'a: z', 'no name here', 'c: other']
    await show(withReport({ text: raw`a: other; text\nb: w`, lines }))
    expect(blocks()).toEqual([['a', ['x; y', 'z']], ['b', [raw`failed: C:\new`]], [null, ['no name here', 'c: other']]])
  })

  it('a line of report_lines with a waiting part stays whole', async () => {
    const lines = [`a: merged T1; ${q}`, 'c: waiting for the owner: s']
    await show(withReport({ text: 'x', lines }, { waiting: 2 }))
    expect(blocks()).toEqual([['a', [`merged T1; ${q}`]], [null, ['c: waiting for the owner: s']]])
  })
})

describe('states of the brain', () => {
  it('says "Loop stopped" in words with the last time', async () => {
    const at = minutesAgo(25)
    await show(brain({ loop: { status: 'ok', at, stopped: true, running: null, waiting: 0 } }))
    const loop = document.querySelector('.brain-loop') // T171: the Loop tile is a line of the header
    expect(loop).toHaveTextContent('Loop stopped')
    expect(loop).toHaveTextContent(`last turn 25 min ago (${localTime(at)})`)
    expect(loop).not.toHaveTextContent('running')
  })

  it('shows the switch off', async () => {
    await show(brain({ config: { status: 'ok', state: 'off', repos: [], repos_total: 0 } }))
    expect(await head()).toHaveTextContent('● brain off')
    expect(await region('Registered repos')).toHaveTextContent('No repo is registered.')
  })

  it('never reads a time ahead of the clock as fresh', async () => {
    const at = minutesAgo(-90)
    await show(brain({ loop: { status: 'ok', at, stopped: null, running: 1, waiting: 0 } }))
    const loop = document.querySelector('.brain-loop')
    expect(loop).toHaveTextContent('Loop unknown')
    expect(loop).toHaveTextContent("ahead of this computer's clock")
    expect(loop).not.toHaveTextContent('just now')
  })

  it('hides a report that looks like it holds a secret, and nothing else', async () => {
    const base = brain()
    await show(brain({ checkpoint: { ...base.checkpoint, report: { text: null, lines: null, cut: false, hidden: true } } }))
    expect(within(await region('Last report')).getByText('Report hidden: it looks like it holds a secret')).toBeInTheDocument()
    expect(document.querySelector('[data-item="report"]')).toHaveTextContent('Report hidden: it looks like it holds a secret') // T187: and in the timeline
    expect(document.querySelector('.brain-report')).toBeNull()
    expect(blocks()).toEqual([])
    expect(screen.queryByText('Show full text')).toBeNull()
    expect(screen.queryByText(/Nothing waits/)).toBeNull()
    expect(await region('Windows')).toHaveTextContent('kit/T1')
  })
})

describe('files with no data', () => {
  it('says easy-brain is not set up, with no empty tables', async () => {
    const none = { status: 'missing' }
    stub({ folder: 'missing', config: none, loop: none, checkpoint: none, restarts: none })
    render(<BrainView />)
    expect(await screen.findByRole('heading', { name: 'easy-brain is not set up' })).toBeInTheDocument()
    expect(screen.queryByRole('table')).toBeNull()
    expect(screen.queryByRole('region', { name: 'Loop' })).toBeNull()
  })

  it('says one line for a folder that cannot be read', async () => {
    const bad = { status: 'unreadable' }
    stub({ folder: 'unreadable', config: bad, loop: bad, checkpoint: bad, restarts: bad })
    render(<BrainView />)
    expect(await screen.findByText(/The folder ~\/.easy-brain cannot be read/)).toBeInTheDocument()
    expect(screen.queryByRole('table')).toBeNull()
  })

  it.each([
    ['unsupported', 'Not supported'],
    ['unreadable', 'Cannot be read'],
    ['missing', 'No data'],
  ])('a file that is %s says so in its own blocks; the others show data', async (status, text) => {
    await show(brain({ checkpoint: { status } }))
    expect(await region('Last report')).toHaveTextContent(`${text}: `)
    expect(await region('Windows')).toHaveTextContent('checkpoint.json')
    expect(await region('Windows')).toHaveTextContent('Loop running') // T171: the loop line stands in the Windows card
    expect(await region('Last 10 restarts')).toHaveTextContent('kit/T1')
    expect(await region('Registered repos')).toHaveTextContent('easy-kit')
  })

  it('the header says it too', async () => {
    await show(brain({ config: { status: 'unsupported' }, loop: { status: 'unreadable' }, questions: { status: 'unreadable' } }))
    expect(await head()).toHaveTextContent('Not supported')
    expect(document.querySelector('.brain-loop')).toHaveTextContent('Loop: Cannot be read')
    expect(within(await region('Brain')).getByRole('button', { name: 'Needs me: 1+' })).toBeInTheDocument() // the report's waiting line; more may wait
    expect(await region('Needs me')).toHaveTextContent('Cannot be read: questions/')
    expect(await region('Last report')).toHaveTextContent('started T1')
  })
})

describe('reads', () => {
  let visibility
  beforeEach(() => {
    vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] })
    visibility = vi.spyOn(document, 'visibilityState', 'get').mockReturnValue('visible')
  })
  afterEach(() => {
    vi.useRealTimers()
  })
  const tick = (ms) => act(async () => vi.advanceTimersByTime(ms))
  const turn = (state) =>
    act(async () => {
      visibility.mockReturnValue(state)
      document.dispatchEvent(new Event('visibilitychange'))
    })

  it('reads again every 30 s while visible, at once when shown again, and stops when closed', async () => {
    const f = stub()
    const { unmount } = render(<BrainView />)
    await region('Brain')
    expect(reads(f)).toBe(1)
    await tick(29_000)
    expect(reads(f)).toBe(1)
    await tick(1_000)
    expect(reads(f)).toBe(2)
    await turn('hidden')
    await tick(120_000)
    expect(reads(f)).toBe(2)
    await turn('visible')
    expect(reads(f)).toBe(3)
    await tick(30_000)
    expect(reads(f)).toBe(4)
    unmount()
    await tick(60_000)
    await turn('visible')
    expect(reads(f)).toBe(4)
  })

  it('Refresh reads now, and the next read is 30 s later', async () => {
    const f = stub()
    render(<BrainView />)
    await region('Brain')
    await tick(20_000)
    f.mockResolvedValue(reply(brain({ config: { status: 'ok', state: 'off', repos: [], repos_total: 0 } })))
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Refresh' })))
    expect(reads(f)).toBe(2)
    expect(await head()).toHaveTextContent('● brain off')
    await tick(29_000)
    expect(reads(f)).toBe(2)
    await tick(1_000)
    expect(reads(f)).toBe(3)
  })

  it('says when it last read, also when nothing changed; a failed read does not count', async () => {
    const f = stub()
    const now = vi.spyOn(Date, 'now')
    const [first, second] = [Date.parse('2026-12-03T03:00:00Z'), Date.parse('2026-12-03T03:00:07Z')]
    now.mockReturnValue(first)
    render(<BrainView />)
    expect(await screen.findByText(`Read at ${new Date(first).toLocaleTimeString()}`)).toBeInTheDocument()
    now.mockReturnValue(second)
    const press = () => act(async () => fireEvent.click(screen.getByRole('button', { name: 'Refresh' })))
    await press()
    expect(screen.getByText(`Read at ${new Date(second).toLocaleTimeString()}`)).toBeInTheDocument()
    now.mockReturnValue(second + 60_000)
    f.mockResolvedValue({ ok: false, status: 500 })
    await press()
    expect(screen.getByRole('alert')).toBeInTheDocument()
    expect(screen.getByText(`Read at ${new Date(second).toLocaleTimeString()}`)).toBeInTheDocument()
  })

  it('a failed read says so and keeps the last good answer', async () => {
    const f = stub()
    render(<BrainView />)
    await region('Brain')
    f.mockResolvedValue({ ok: false, status: 500 })
    await tick(30_000)
    expect(screen.getByRole('alert')).toHaveTextContent('Could not load the brain: /api/brain failed with status 500. Below is the last good answer.')
    expect(await head()).toHaveTextContent('● brain on')
  })

  it('a failed read adds nothing between the head and the page: its line stands in the head, and goes with the next good read (T170 P1)', async () => {
    const f = stub()
    render(<BrainView />)
    await region('Brain')
    const main = document.querySelector('main.brain')
    const before = [...main.children]
    f.mockResolvedValue({ ok: false, status: 500 })
    await tick(30_000)
    const line = screen.getByRole('alert')
    expect(line).toHaveTextContent('Could not load the brain: /api/brain failed with status 500. Below is the last good answer.')
    expect(document.querySelector('.brain-head')).toContainElement(line)
    expect([...main.children]).toEqual(before)
    f.mockResolvedValue(reply(brain()))
    await tick(30_000)
    expect(screen.queryByRole('alert')).toBeNull()
    expect([...main.children]).toEqual(before)
  })

  it('a read that does not answer in 20 s counts as failed, and the next read goes (T170 P2)', async () => {
    vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval', 'setTimeout', 'clearTimeout'] })
    const f = stub()
    render(<BrainView />)
    await act(async () => {})
    expect(document.querySelector('.brain-head')).toHaveTextContent('● brain on')
    f.mockImplementation(() => new Promise(() => {})) // the server takes the request and never answers
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Refresh' })))
    expect(reads(f)).toBe(2)
    await tick(19_000)
    expect(screen.queryByRole('alert')).toBeNull()
    await tick(1_000)
    expect(screen.getByRole('alert')).toHaveTextContent('Could not load the brain: no answer in 20 s. Below is the last good answer.')
    f.mockResolvedValue(reply(brain({ config: { status: 'ok', state: 'off', repos: [], repos_total: 0 } })))
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Refresh' })))
    expect(reads(f)).toBe(3)
    expect(document.querySelector('.brain-head')).toHaveTextContent('● brain off')
    expect(screen.queryByRole('alert')).toBeNull()
  })
})

describe('the brain chat (T145, FR-145)', () => {
  const button = () => screen.queryByRole('button', { name: 'Open the brain chat' })

  it('one click on the button asks for exactly that session; nothing is sent', async () => {
    const f = stub(brain({ chat: 'chat-1' }))
    const onOpenSession = vi.fn()
    render(<BrainView onOpenSession={onOpenSession} />)
    await region('Brain')
    expect(screen.queryByText('No brain chat seen in Live')).toBeNull()
    expect(screen.queryByText('easy-brain chat')).toBeNull()
    fireEvent.click(button())
    expect(onOpenSession.mock.calls).toEqual([['chat-1']])
    expect(reads(f)).toBe(1) // the read only
  })

  it.each([[true], [false], [null]])('with no chat in Live (runs: %s) there is no such button, and no command to copy', async (runs) => {
    await show(brain({ chat_runs: runs }))
    expect(button()).toBeNull()
    expect(screen.queryByText('easy-brain chat')).toBeNull()
    expect(screen.queryByRole('button', { name: 'Copy' })).toBeNull()
  })
})

describe('the on/off switch (T144, FR-144)', () => {
  const config = (state) => ({ status: 'ok', state, repos: [], repos_total: 0 })
  const failed = (status, error) => ({ ok: false, status, json: async () => ({ error }) })
  /** A server whose `GET` answers the state in `server.state`; `server.post` answers the switch. */
  const serve = (post, state = 'on') => {
    const server = { state, post }
    const f = vi.fn(async (path, options) => (options?.method === 'POST' ? server.post(JSON.parse(options.body)) : reply(brain({ config: config(server.state) }))))
    vi.stubGlobal('fetch', f)
    server.posts = () => f.mock.calls.filter(([, options]) => options?.method === 'POST')
    server.gets = () => reads(f)
    return server
  }
  const button = (name) => screen.getByRole('button', { name })
  const click = (name) => act(async () => fireEvent.click(button(name)))
  const open = async () => {
    render(<BrainView />)
    await screen.findByRole('region', { name: 'Brain' })
  }

  it.each([
    ['on', 'Pause', 'Pause', false, '● brain off'],
    ['off', 'Resume', 'Resume', true, '● brain on'],
  ])('from %s: asks once, sends one confirmed call and shows the state that was read again', async (from, first, confirm, on, shown) => {
    const server = serve(({ on }) => {
      server.state = on ? 'on' : 'off'
      return reply({ state: server.state })
    }, from)
    await open()
    await click(first)
    expect(server.posts()).toHaveLength(0)
    const ask = screen.getByRole('group', { name: `${first} the brain?` })
    expect(ask).toHaveTextContent(on ? 'easy-brain may start and send work again.' : 'easy-brain stops starting and sending work until you press Resume.')
    expect(ask).toHaveTextContent('Sessions that are already running keep running.')
    expect(screen.getByRole('heading', { name: `${first} the brain?` })).toHaveFocus()
    const gets = server.gets()
    await click(confirm)
    expect(server.posts()).toEqual([
      ['/api/brain/state', { method: 'POST', headers: { 'X-Dashboard-Token': 'secret-token', 'Content-Type': 'application/json' }, body: JSON.stringify({ on, confirmed: true }) }],
    ])
    expect(await head()).toHaveTextContent(shown)
    expect(server.gets()).toBe(gets + 1)
    expect(screen.queryByRole('group')).toBeNull()
    expect(button(on ? 'Pause' : 'Resume')).toHaveFocus()
  })

  it('Cancel sends nothing and gives the focus back', async () => {
    const server = serve()
    await open()
    await click('Pause')
    await click('Cancel')
    expect(server.posts()).toHaveLength(0)
    expect(screen.queryByRole('group')).toBeNull()
    expect(await head()).toHaveTextContent('● brain on')
    expect(button('Pause')).toHaveFocus()
  })

  it('a failure is said in words and the page shows the state that is really there', async () => {
    const server = serve(() => failed(502, 'easy-brain ran, but its state did not change'))
    await open()
    await click('Pause')
    await click('Pause')
    expect(screen.getByRole('alert')).toHaveTextContent('Could not pause the brain: easy-brain ran, but its state did not change')
    expect(await head()).toHaveTextContent('● brain on')
    // the next try starts clean; this time the run was stopped after it had changed the state
    server.post = () => {
      server.state = 'off'
      return failed(504, 'easy-brain did not finish in time and was stopped')
    }
    await click('Pause')
    expect(screen.queryByRole('alert')).toBeNull()
    await click('Pause')
    expect(screen.getByRole('alert')).toHaveTextContent('did not finish in time')
    expect(await head()).toHaveTextContent('● brain off')
    expect(button('Resume')).toBeEnabled()
  })

  it('cannot be pressed twice while the call is open, and says that it works', async () => {
    let end
    const server = serve(() => new Promise((resolve) => (end = resolve)))
    await open()
    await click('Pause')
    await click('Pause')
    expect(button('Pausing…')).toBeDisabled()
    expect(button('Cancel')).toBeDisabled()
    await click('Pausing…')
    expect(server.posts()).toHaveLength(1)
    server.state = 'off'
    await act(async () => end(reply({ state: 'off' })))
    expect(await head()).toHaveTextContent('● brain off')
  })

  it('an older read that ends after the switch never puts the old state back', async () => {
    const server = serve(() => {
      server.state = 'off'
      return reply({ state: 'off' })
    })
    await open()
    const fetchNow = globalThis.fetch
    let late
    vi.stubGlobal('fetch', vi.fn(() => new Promise((resolve) => (late = resolve))))
    await click('Refresh')
    vi.stubGlobal('fetch', fetchNow)
    await click('Pause')
    await click('Pause')
    await act(async () => late(reply(brain({ config: config('on') }))))
    expect(await head()).toHaveTextContent('● brain off')
  })

  it.each([
    ['no program', { program: false }, 'Pause', 'easy-brain was not found'],
    ['no config.json', { config: { status: 'missing' } }, 'Pause or Resume', 'easy-brain has not written config.json yet'],
    ['a newer config.json', { config: { status: 'unsupported' } }, 'Pause or Resume', 'config.json is in a newer format'],
    ['a damaged config.json', { config: { status: 'unreadable' } }, 'Pause or Resume', 'config.json is damaged'],
  ])('%s: the switch is disabled, with the reason beside it', async (_, over, name, reason) => {
    await show(brain(over))
    expect(button(name)).toBeDisabled()
    expect(button(name)).toHaveAccessibleDescription(expect.stringContaining(reason))
  })
})

it('styles the view with tokens only', () => {
  const css = readFileSync(resolve(process.cwd(), 'src/brain.css'), 'utf8')
  expect(css).not.toMatch(/#[0-9a-f]{3,8}\b|rgba?\(|hsla?\(/i)
  expect(css).not.toMatch(/font-size:\s*[\d.]+px/)
})

describe('names that look like a secret (T147, FR-147)', () => {
  const NAME_HIDDEN = 'Name hidden: it looks like it holds a secret'
  const hidden = { hidden: true }
  const rows = async (name) => [...(await region(name)).querySelectorAll('tbody tr')].map((row) => texts(row.children))

  it('the sentence stands in the place of each hidden name, and the rest of each row still shows', async () => {
    const base = brain()
    const [first, second] = base.checkpoint.windows
    const windows = [{ ...first, name: hidden }, { ...first, branch: hidden }, { ...second, repo: hidden, ticket: hidden }]
    await show(
      brain({
        config: { ...base.config, repos: [hidden, 'easy-kit'] },
        checkpoint: { ...base.checkpoint, windows, windows_total: 3 },
        restarts: { status: 'ok', lines: [{ ...base.restarts.lines[0], window: hidden }, base.restarts.lines[1]] },
      }),
    )
    expect(await rows('Windows')).toEqual([
      [NAME_HIDDEN, 'running', 'T1-fix', '3', ''], // T184: no action with a hidden name
      ['kit/T1', 'running', NAME_HIDDEN, '3', 'Send textViewClose'],
      ['mcp', 'lost', 'none', 'unknown', ''], // its repo is hidden
    ])
    expect((await rows('Last 10 restarts')).map((row) => row.slice(0, 2))).toEqual([
      [NAME_HIDDEN, 'session resumed'],
      ['mcp', 'other'],
    ])
    expect(texts((await region('Registered repos')).querySelectorAll('li'))).toEqual([NAME_HIDDEN, 'easy-kit'])
  })

  it.each([
    ['report', null, [['a', [String.raw`x\n[object Object]: z`]], ['b', ['y']]]],
    ['report_lines', ['a: x', '[object Object]: z', 'b: y'], [['a', ['x']], [null, ['[object Object]: z']], ['b', ['y']]]],
  ])('a hidden repo is no name to split the %s at', async (_, lines, want) => {
    await show(withReport({ text: String.raw`a: x\n[object Object]: z\nb: y`, lines }, { repos: [hidden, 'a', 'b'] }))
    expect(blocks()).toEqual(want)
  })
})

describe('the request box (T148, FR-148)', () => {
  const SECRET = 'it looks like it holds a secret'
  const item = (over = {}) => ({ id: 'R7', status: 'ok', at: minutesAgo(2), state: 'sent', text: 'Start T40', answer: null, ...over })
  const listed = (...list) => ({ status: 'ok', list, total: list.length })
  const failed = (status, error) => ({ ok: false, status, json: async () => ({ error }) })
  const box = () => screen.getByRole('textbox', { name: 'Request to the brain' })
  const button = () => screen.getByRole('button', { name: 'Send' }) // T184: exact, as a window row has *Send text*
  const rows = () => [...document.querySelectorAll('.brain-request')].map((row) => row.textContent)
  const type = (value) => fireEvent.change(box(), { target: { value } })
  const enter = (over) => act(async () => fireEvent.keyDown(box(), { key: 'Enter', ...over }))
  /** A server whose `GET` answers `server.list`; `server.post` answers the send. */
  const serve = async (post, list = []) => {
    const server = { list, post }
    const f = vi.fn(async (path, options) => (options?.method === 'POST' ? server.post(JSON.parse(options.body)) : reply(brain({ requests: listed(...server.list) }))))
    vi.stubGlobal('fetch', f)
    server.posts = () => f.mock.calls.filter(([, options]) => options?.method === 'POST').map(([path, { body }]) => [path, JSON.parse(body)])
    render(<BrainView />)
    await region('Brain')
    return server
  }
  const saves = (server, id = 'R7') => (server.post = ({ text }) => {
    server.list = [item({ id, text: `${text} (as saved)` }), ...server.list]
    return reply({ id })
  })

  it('stands between the header and the report, with one sentence while nothing was sent', async () => {
    await show()
    const card = await region('Chat with the brain') // T171: the requests are the chat
    expect((await head()).compareDocumentPosition(card)).toBe(Node.DOCUMENT_POSITION_FOLLOWING) // T188: the title row, then the columns
    expect(card.compareDocumentPosition(await region('Last report'))).toBe(Node.DOCUMENT_POSITION_FOLLOWING)
    expect(card).toHaveTextContent('Nothing sent yet')
    expect(card.querySelectorAll('.brain-request')).toHaveLength(0)
    expect(button()).toBeDisabled()
  })

  it("Send sends the text once, confirmed, and shows easy-brain's own text with its state and time", async () => {
    const server = await serve()
    saves(server)
    type('Start T40\nthen T41')
    await act(async () => fireEvent.click(button()))
    expect(server.posts()).toEqual([['/api/brain/request', { text: 'Start T40\nthen T41', confirmed: true }]])
    expect(rows()).toHaveLength(1)
    expect(rows()[0]).toContain('Start T40\nthen T41 (as saved)')
    expect(rows()[0]).toMatch(/^R7sent2 min ago \(/)
    expect(box()).toHaveValue('')
    expect(screen.getByRole('status')).toHaveTextContent('Sent as R7')
    type('n')
    expect(screen.queryByText('Sent as R7')).toBeNull()
  })

  it('Enter sends; Shift+Enter and an Enter that ends a composition do not', async () => {
    const server = await serve()
    saves(server)
    type('   ')
    await enter()
    type('hello')
    await enter({ shiftKey: true })
    await enter({ isComposing: true })
    await enter({ keyCode: 229 })
    expect(server.posts()).toEqual([])
    expect(fireEvent.keyDown(box(), { key: 'Enter', shiftKey: true })).toBe(true) // not prevented: the browser adds the line
    await enter()
    expect(server.posts()).toHaveLength(1)
  })

  it('Enter twice or a double click sends one request, and a text typed meanwhile stays', async () => {
    let end
    const server = await serve(() => new Promise((resolve) => (end = resolve)))
    type('hello')
    await act(async () => {
      fireEvent.keyDown(box(), { key: 'Enter' })
      fireEvent.keyDown(box(), { key: 'Enter' })
      fireEvent.click(button())
    })
    await enter()
    expect(server.posts()).toHaveLength(1)
    expect(button()).toBeDisabled()
    expect(screen.getByRole('status')).toHaveTextContent('Sending…') // T171: the round Send shows an arrow only
    type('a new one')
    await act(async () => end(reply({ id: 'R1' })))
    expect(box()).toHaveValue('a new one')
    expect(button()).toBeEnabled()
  })

  it.each([
    [409, 'easy-brain is already running for this page. The request is not in the list', 'Could not send: easy-brain is already running for this page. The request is not in the list'],
    [502, 'It is not known whether the request is in the list', 'Could not send: It is not known whether the request is in the list'],
    [500, 'internal error', 'It is not known whether the request is in the list: the app did not answer. Look at the list before you send it again.'],
  ])('a failure (%s) keeps the text and says whether the request is in the list', async (status, error, said) => {
    const server = await serve(() => failed(status, error))
    type('hello')
    await enter()
    expect(screen.getByRole('alert')).toHaveTextContent(said)
    expect(box()).toHaveValue('hello')
    saves(server)
    await enter()
    expect(screen.queryByRole('alert')).toBeNull()
    expect(box()).toHaveValue('')
  })

  it('no answer from the app at all: the text stays, and the list is read again', async () => {
    const server = await serve(() => {
      server.list = [item({ text: 'hello' })]
      throw new TypeError('Failed to fetch')
    })
    type('hello')
    await enter()
    expect(screen.getByRole('alert')).toHaveTextContent('It is not known whether the request is in the list')
    expect(box()).toHaveValue('hello')
    expect(rows()).toHaveLength(1)
  })

  it('counts near the limit and refuses a longer text, in characters', async () => {
    const server = await serve()
    type('😀'.repeat(8_000))
    expect(button()).toBeEnabled()
    expect(screen.getByText('8,000 / 8,000')).toBeInTheDocument()
    type('😀'.repeat(8_001))
    expect(button()).toBeDisabled()
    expect(screen.getByRole('alert')).toHaveTextContent('Too long to send: 8,001 / 8,000')
    await enter()
    expect(server.posts()).toEqual([])
  })

  it('a refresh keeps the typed text and the focus', async () => {
    const server = await serve()
    type('half a tho')
    box().focus()
    const node = box()
    server.list = [item({ text: 'newer' })]
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Refresh' })))
    expect(rows()[0]).toContain('newer')
    expect(box()).toBe(node)
    expect(box()).toHaveValue('half a tho')
    expect(box()).toHaveFocus()
  })

  it('shows sent, picked up, and done with the answer, as text only', async () => {
    await show(brain({ requests: listed(
      item({ id: 'R9', text: '<b>x</b> &amp;' }),
      item({ id: 'R8', state: 'taken' }),
      item({ id: 'R7', state: 'done', answer: 'T40 is <i>started</i>' }),
    ) }))
    expect(rows()[2]).toMatch(/^R9sent.*<b>x<\/b> &amp;$/) // T171: oldest first, as a chat
    expect(rows()[1]).toMatch(/^R8picked up/)
    expect(rows()[0]).toMatch(/^R7done.*Start T40$/)
    const answer = document.querySelector('[data-item="answer R7"]') // T187: the answer is an item of its own
    expect(answer.textContent).toMatch(/^Answer to R7time not known.*Answer: ?T40 is <i>started<\/i>Follow up$/)
    expect(document.querySelector('.brain-request b, .brain-request i, .brain-item b, .brain-item i')).toBeNull()
  })

  describe('why a request waits', () => {
    const PAUSED = 'The brain is paused: press Resume and it picks this up.'
    const STOPPED = 'The loop has stopped, so the brain chat may not be running.'
    const config = { ...brain().config, state: 'off' }
    const loop = (stopped) => ({ ...brain().loop, stopped })
    it.each([
      ['sent, the brain is paused', 'sent', { config }, [PAUSED]],
      ['sent, the loop has stopped', 'sent', { loop: loop(true) }, [STOPPED]],
      ['sent, both', 'sent', { config, loop: loop(true) }, [PAUSED, STOPPED]],
      ['sent, both fine', 'sent', {}, []],
      ['sent, the loop is not known', 'sent', { loop: loop(null) }, []],
      ['sent, no files', 'sent', { config: { status: 'missing' }, loop: { status: 'unreadable' } }, []],
      ['picked up, the loop has stopped', 'taken', { loop: loop(true) }, [STOPPED]],
      ['picked up, the brain is paused', 'taken', { config }, []],
      ['done', 'done', { config, loop: loop(true) }, []],
    ])('%s', async (_, state, over, want) => {
      await show(brain({ ...over, requests: listed(item({ state, answer: state === 'done' ? 'ok' : null })) }))
      expect([PAUSED, STOPPED].filter((reason) => rows()[0].includes(reason))).toEqual(want)
    })
  })

  it('says it for a hidden text and a hidden answer; the rest of the row shows', async () => {
    const hidden = { hidden: true }
    await show(brain({ requests: listed(item({ text: hidden, state: 'done', answer: 'fine' }), item({ id: 'R6', state: 'done', answer: hidden })) }))
    expect(rows()[1]).toMatch(/^R7done2 min ago/) // T171: oldest first
    expect(rows()[1]).toContain(`Text hidden: ${SECRET}. It was sent as typed.`)
    expect(document.querySelector('[data-item="answer R7"]')).toHaveTextContent('fine') // T187: each answer is an item of its own
    expect(rows()[0]).toContain('Start T40')
    expect(document.querySelector('[data-item="answer R6"]')).toHaveTextContent(`Answer hidden: ${SECRET}`)
  })

  it('a bad file says so in its own row', async () => {
    await show(brain({ requests: { status: 'ok', total: 25, list: [{ id: 'R9', status: 'unreadable' }, { id: 'R8', status: 'unsupported' }, item()] } }))
    expect(rows()[2]).toContain('Cannot be read: requests/R9.json') // T171: oldest first
    expect(rows()[1]).toContain('Not supported: requests/R8.json')
    expect(rows()[0]).toContain('Start T40')
    expect(await region('Chat with the brain')).toHaveTextContent('The newest 3 of 25 are shown.')
  })

  it('a long text is read in the log, which the keyboard scrolls; no box in a bubble is a stop', async () => {
    await show(brain({ requests: listed(item({ text: 'x '.repeat(4_000) }), item({ id: 'R6' })) }))
    const log = screen.getByRole('log', { name: 'Conversation with the brain' }) // T171: as in Live, the log scrolls, not each text
    expect(log).toHaveAttribute('tabindex', '0')
    expect(log.querySelectorAll('[tabindex]')).toHaveLength(0)
  })

  it.each([
    ['an old easy-brain', { requests: { status: 'missing' } }, 'Update easy-brain to send requests. The box turns on by itself once the updated easy-brain has run.'],
    ['a requests folder that is a link', { requests: { status: 'unreadable' } }, 'The folder ~/.easy-brain/requests cannot be read'],
    ['no program', { program: false }, 'easy-brain was not found'],
  ])('%s: the box is off, with the reason', async (_, over, reason) => {
    await show(brain(over))
    expect(box()).toBeDisabled()
    expect(button()).toBeDisabled()
    expect(box()).toHaveAccessibleDescription(expect.stringContaining(reason))
    expect((await region('Chat with the brain')).textContent.includes('Nothing sent yet')).toBe(over.requests === undefined)
  })
})

describe('the approval box (T149, FR-149)', () => {
  const SECRET = 'it looks like it holds a secret'
  const item = (over = {}) => ({
    id: 'Q7', hash: 'aaaaaaaaaaaaaaaa', repo: 'kit', ticket: 'T1', since: minutesAgo(5), state: 'open', hidden: false, owner_only: false, permission: false,
    question: 'Merge T1?', options: [{ n: 1, text: 'Wait' }, { n: 2, text: 'Merge it' }], recommended: 2, command: null, exact: false, answer: null, ...over,
  })
  const permission = (over = {}) =>
    item({ permission: true, question: 'kit/T1 asks to run this command. Run it?', options: [{ n: 1, text: 'Yes, run it this once' }, { n: 2, text: 'No, do not run it' }], recommended: null, command: 'ls', exact: true, ...over })
  const listed = (list, over = {}) => ({ status: 'ok', list, open: list.filter((q) => q.hidden || q.state === 'open').length, unread: 0, ...over })
  const failed = (status, error) => ({ ok: false, status, json: async () => ({ error }) })
  const card = (id = 'Q7') => screen.getByRole('listitem', { name: new RegExp(`^${id} `) })
  const cards = () => [...document.querySelectorAll('.brain-question')].map((q) => q.querySelector('strong').textContent)
  const names = (node) => within(node).queryAllByRole('button').map((b) => b.textContent)
  let late = 0 // a Send takes no click right after its confirm step opened: this clock stands still, and goes on before each one
  beforeEach(() => {
    vi.spyOn(performance, 'now').mockImplementation(() => late)
  })
  afterEach(() => vi.mocked(performance.now).mockRestore())
  const press = (name, id) => {
    if (name.startsWith('Send')) late += 1000
    return act(async () => fireEvent.click(within(card(id)).getByRole('button', { name })))
  }
  const refresh = () => act(async () => fireEvent.click(screen.getByRole('button', { name: 'Refresh' })))
  /** A server whose `GET` answers `server.list`; `server.post` answers the send. */
  const serve = async (list, post, over = {}) => {
    const server = { list, post, over }
    const f = vi.fn(async (path, options) => (options?.method === 'POST' ? server.post(JSON.parse(options.body)) : reply(brain({ questions: listed(server.list), ...server.over }))))
    vi.stubGlobal('fetch', f)
    server.posts = () => f.mock.calls.filter(([, options]) => options?.method === 'POST').map(([path, { body }]) => [path, JSON.parse(body)])
    render(<BrainView />)
    await region('Brain')
    return server
  }
  const saves = (server) => (server.post = ({ id, option, text }) => {
    server.list = server.list.map((q) => (q.id === id ? { ...q, state: 'answered', answer: text ?? q.options.find((o) => o.n === option).text } : q))
    return reply({ id })
  })

  describe('the cards', () => {
    it('stand between the requests and the report, in the order of the server, and are counted', async () => {
      await show(brain({ questions: listed([item(), item({ id: 'Q8', state: 'answered', answer: 'Wait' }), item({ id: 'Q10' }), item({ id: 'Q2' })]) }))
      expect(cards()).toEqual(['Q7', 'Q8', 'Q10', 'Q2'])
      expect(screen.getByRole('heading', { name: 'Asks you (3)' })).toBeInTheDocument() // T171 (UX-21): one name, Needs me, for the waiting list
      expect(within(await region('Brain')).getByRole('button', { name: 'Needs me: 4' })).toBeInTheDocument() // the 3 open cards and the report's waiting line
      expect(screen.getByRole('log', { name: 'Conversation with the brain' }).compareDocumentPosition(needs())).toBe(Node.DOCUMENT_POSITION_FOLLOWING)
      expect(needs().compareDocumentPosition(await region('Last report'))).toBe(Node.DOCUMENT_POSITION_FOLLOWING)
    })

    it("show repo, ticket, question and since when, and the options in their own words, the recommended one first and marked", async () => {
      await show(brain({ questions: listed([item({ question: '<b>Merge</b> &amp;\nnow?' }), item({ id: 'Q8', ticket: null, recommended: null })]) }))
      expect(card()).toHaveTextContent(/^Q7 kit · T1 since 5 min ago \(/)
      expect(card().querySelector('.brain-question-text').textContent).toBe('<b>Merge</b> &amp;\nnow?')
      expect(document.querySelector('.brain-question b')).toBeNull()
      expect(names(card())).toEqual(['Merge it', 'Wait', 'Other answer'])
      expect(within(card()).getByRole('button', { name: 'Merge it' })).toHaveAccessibleDescription('recommended')
      expect(within(card()).getAllByText('recommended')).toHaveLength(1)
      expect(card('Q8')).toHaveTextContent(/^Q8 kit since/)
      expect(names(card('Q8'))).toEqual(['Wait', 'Merge it', 'Other answer'])
      expect(within(card('Q8')).queryByText('recommended')).toBeNull()
    })

    it('with no options there is only Other answer', async () => {
      await show(brain({ questions: listed([item({ options: [], recommended: null })]) }))
      expect(names(card())).toEqual(['Other answer'])
    })

    it('one for the owner to do by hand has no button', async () => {
      await show(brain({ questions: listed([item({ owner_only: true, question: 'Add this hook', options: [{ n: 1, text: 'the first way' }] })]) }))
      expect(names(card())).toEqual([])
      expect(card()).toHaveTextContent('Add this hook')
      expect(card()).toHaveTextContent('the first way')
      expect(card()).toHaveTextContent('Do this by hand')
    })

    it('a permission question shows its whole command before the buttons', async () => {
      const command = 'cargo test \\\n\t--workspace  '.repeat(300)
      await show(brain({ questions: listed([permission({ command })]) }))
      const shown = card().querySelector('pre')
      expect(shown.textContent).toBe(command)
      expect(names(card())).toEqual(['Yes, run it this once', 'No, do not run it', 'Other answer'])
      expect(shown.compareDocumentPosition(within(card()).getByRole('button', { name: /^Yes/ }))).toBe(Node.DOCUMENT_POSITION_FOLLOWING)
      expect(card()).not.toHaveTextContent('There is no Yes here')
      await press('Other answer')
      expect(card()).toHaveTextContent('It never presses a key in the window')
    })

    it.each([
      ['is not known', null, 'There is no Yes here, because the command is not known'],
      ['is not shown as it is', 'ls \\u{202e}x', 'There is no Yes here, because the command is too long or holds a character that cannot be seen'],
    ])('a permission question whose command %s says why there is no Yes', async (_, command, said) => {
      await show(brain({ questions: listed([permission({ command, exact: false, options: [{ n: 2, text: 'No, do not run it' }] })]) }))
      expect(card()).toHaveTextContent(said)
      expect(names(card())).toEqual(['No, do not run it', 'Other answer'])
    })

    it('a hidden one shows its place and time only, with no button', async () => {
      await show(brain({ questions: listed([{ id: 'Q7', repo: 'kit', ticket: { hidden: true }, since: minutesAgo(5), hidden: true }]) }))
      expect(card()).toHaveTextContent(`Question hidden: ${SECRET}`)
      expect(card()).toHaveTextContent('Answer it in the brain chat')
      expect(card()).toHaveTextContent('Name hidden')
      expect(names(card())).toEqual([])
      expect(within(await region('Brain')).getByRole('button', { name: 'Needs me: 2+' })).toBeInTheDocument() // T171: the tile's count is in the header: the card, the report's line, and the loop counts more
    })

    it('says how many are not shown and how many cannot be read', async () => {
      await show(brain({ questions: listed([item(), item({ id: 'Q8', state: 'answered', answer: 'Wait' })], { open: 4, unread: 1 }) }))
      expect(needs()).toHaveTextContent('3 more open questions are not shown.')
      expect(needs()).toHaveTextContent('1 question file cannot be read')
      expect(cards()).toEqual(['Q7', 'Q8'])
    })

    it.each([
      ['missing', 'No data'],
      ['unreadable', 'Cannot be read'],
    ])('a folder that is %s says so, in the box and the header', async (status, text) => {
      await show(brain({ questions: { status } }))
      expect(needs()).toHaveTextContent(text)
      expect(needs()).not.toHaveTextContent('Nothing waits')
      expect(await region('Needs me')).toHaveTextContent(text) // T171: no tile; the header's count says more may wait
      expect(within(await region('Brain')).getByRole('button', { name: 'Needs me: 1+' })).toBeInTheDocument()
    })

    it('with no program the buttons are off, with the reason', async () => {
      await show(brain({ program: false, questions: listed([item()]) }))
      expect(within(card()).getByRole('button', { name: 'Merge it' })).toBeDisabled()
      expect(within(card()).getByRole('button', { name: 'Other answer' })).toBeDisabled()
      expect(needs()).toHaveTextContent('easy-brain was not found')
    })
  })

  describe('no open question', () => {
    const NOTHING = 'Nothing waits for you.'
    const NAMES = /^Asks you \(0\)The last report names/
    it('says that nothing waits only when the last report names nothing either', async () => {
      await show(withReport({ text: 'a: x' }))
      expect(needs()).toHaveTextContent(`Asks you (0)${NOTHING}`)
    })

    it.each([
      ['counted', withReport({ text: 'a: x' }, { waiting: 2 }), 'names 2 things that wait for you. Not all of them have a question here'],
      ['counted one', withReport({ text: 'a: x' }, { waiting: 1 }), 'names 1 thing that waits for you'],
      ['named in words', withReport({ text: 'a: T5 waiting for the owner (merge)' }), 'names something that waits for you'],
    ])('never says it when the last turn %s', async (_, answer, said) => {
      await show(answer)
      expect(needs()).toHaveTextContent(NAMES)
      expect(needs()).toHaveTextContent(said)
    })

    it.each([
      ['the loop cannot be read', { ...withReport({ text: 'a: x' }), loop: { status: 'unreadable' } }],
      ['there is no report', { loop: { ...brain().loop, waiting: 0 }, checkpoint: { status: 'missing' } }],
      ['the report was cut', withReport({ text: 'a: x', cut: true })],
      ['the report is hidden', withReport({ text: null, hidden: true })],
    ])('never says it when %s', async (_, over) => {
      await show(brain(over))
      expect(needs()).toHaveTextContent('Asks you (0)No open question.')
    })

    it('the report can name more than the questions here', async () => {
      const base = withReport({ text: 'a: x' }, { waiting: 3 })
      await show({ ...base, questions: listed([item(), item({ id: 'Q8', state: 'answered', answer: 'Wait' })]) })
      expect(needs()).toHaveTextContent('names 3 things that wait for you. Not all of them have a question here')
      await act(async () => stub({ ...base, questions: listed([item(), item({ id: 'Q8' }), item({ id: 'Q9' })]) }))
      await refresh()
      expect(needs()).not.toHaveTextContent('The last report names')
    })
  })

  describe('an answer', () => {
    it('is sent by the second click only, for that question and its content', async () => {
      const server = await serve([item(), item({ id: 'Q8' })])
      saves(server)
      await press('Merge it')
      expect(server.posts()).toEqual([])
      expect(names(card())).toEqual(['Merge it', 'Wait', 'Other answer', 'Send: Merge it', 'Cancel'])
      expect(names(card('Q8'))).toEqual(['Merge it', 'Wait', 'Other answer'])
      expect(within(card()).getByText('Send this answer to Q7?')).toHaveFocus() // not the button: a held Enter must not send
      await press('Send: Merge it')
      expect(server.posts()).toEqual([['/api/brain/answer', { id: 'Q7', hash: 'aaaaaaaaaaaaaaaa', option: 2, confirmed: true }]])
      expect(card()).toHaveTextContent('Sent, the brain acts on it.')
      expect(card()).toHaveTextContent('Your answer:Merge it')
      expect(names(card())).toEqual([])
      expect(within(card()).getByText('Sent, the brain acts on it.')).toHaveFocus()
      expect(names(card('Q8'))).toEqual(['Merge it', 'Wait', 'Other answer'])
      server.list = server.list.slice(1) // easy-brain closed it
      await refresh()
      expect(cards()).toEqual(['Q8'])
    })

    it('says it is sent at once, also before the next read', async () => {
      const server = await serve([item()], () => reply({ id: 'Q7' }))
      await press('Merge it')
      const before = globalThis.fetch
      vi.stubGlobal('fetch', (path, options) => (options?.method === 'POST' ? before(path, options) : new Promise(() => {})))
      await press('Send: Merge it')
      expect(card()).toHaveTextContent('Sent, the brain acts on it.')
      expect(names(card())).toEqual([])
      expect(server.posts()).toHaveLength(1)
    })

    it("in the owner's own words goes out as text", async () => {
      const server = await serve([item()])
      saves(server)
      await press('Other answer')
      const box = within(card()).getByRole('textbox', { name: 'Your answer to Q7' })
      expect(box).toHaveFocus()
      expect(names(card()).slice(-2)).toEqual(['Send', 'Cancel'])
      expect(within(card()).getByRole('button', { name: 'Send' })).toBeDisabled()
      const type = (value) => fireEvent.change(box, { target: { value } })
      type('  \n')
      expect(within(card()).getByRole('button', { name: 'Send' })).toBeDisabled()
      type('😀'.repeat(8_001))
      expect(within(card()).getByRole('button', { name: 'Send' })).toBeDisabled()
      expect(within(card()).getByRole('alert')).toHaveTextContent('Too long to send: 8,001 / 8,000')
      type('neither,\nwait')
      await act(async () => fireEvent.keyDown(box, { key: 'Enter' }))
      expect(server.posts()).toEqual([])
      await press('Send')
      expect(server.posts()).toEqual([['/api/brain/answer', { id: 'Q7', hash: 'aaaaaaaaaaaaaaaa', text: 'neither,\nwait', confirmed: true }]])
      expect(card()).toHaveTextContent('Your answer:neither, wait')
    })

    it('a run of fast clicks on an option sends nothing, also when the page moved and the next ones land on Send', async () => {
      const server = await serve([item(), item({ id: 'Q8' })])
      saves(server)
      await press('Merge it')
      await press('Wait', 'Q8') // the step of Q7 closes, so Q8 moves up under the pointer
      const send = within(card('Q8')).getByRole('button', { name: 'Send: Wait' })
      await act(async () => fireEvent.click(send))
      for (let n = 0; n < 4; n++) {
        late += 600
        await act(async () => fireEvent.click(send))
      }
      expect(server.posts()).toEqual([])
      late += 700
      await act(async () => fireEvent.click(send))
      expect(server.posts().map(([, body]) => [body.id, body.option])).toEqual([['Q8', 1]])
    })

    it('two fast clicks on Send make one call', async () => {
      let end
      const server = await serve([item()], () => new Promise((resolve) => (end = resolve)))
      await press('Merge it')
      const send = within(card()).getByRole('button', { name: 'Send: Merge it' })
      late += 1000
      await act(async () => {
        send.click()
        send.click()
      })
      expect(send).toBeDisabled()
      expect(within(card()).getByRole('button', { name: 'Cancel' })).toBeDisabled()
      await act(async () => fireEvent.keyDown(send, { key: 'Escape' }))
      expect(card()).toHaveTextContent('Send this answer to Q7?')
      expect(server.posts()).toHaveLength(1)
      await act(async () => end(reply({ id: 'Q7' })))
      expect(card()).toHaveTextContent('Sent, the brain acts on it.')
    })

    it.each([
      ['Escape', () => act(async () => fireEvent.keyDown(document.activeElement, { key: 'Escape' }))],
      ['Cancel', () => press('Cancel')],
    ])('%s sends nothing and gives the focus back to the button', async (_, cancel) => {
      const server = await serve([item()])
      for (const name of ['Wait', 'Other answer']) {
        await press(name)
        await cancel()
        expect(names(card())).toEqual(['Merge it', 'Wait', 'Other answer'])
        expect(within(card()).getByRole('button', { name })).toHaveFocus()
      }
      expect(server.posts()).toEqual([])
    })

    it('only one confirmation is open, and a text that was typed is kept', async () => {
      await serve([item(), item({ id: 'Q8' })])
      await press('Other answer')
      fireEvent.change(screen.getByRole('textbox', { name: 'Your answer to Q7' }), { target: { value: 'half a tho' } })
      await press('Wait', 'Q8')
      expect(names(card())).toEqual(['Merge it', 'Wait', 'Other answer'])
      expect(screen.getAllByRole('button', { name: /^Send:/ })).toHaveLength(1)
      expect(within(card('Q8')).getByText('Send this answer to Q8?')).toHaveFocus()
      await press('Other answer')
      expect(screen.getByRole('textbox', { name: 'Your answer to Q7' })).toHaveValue('half a tho')
    })

    it.each([
      [409, 'this question is already answered. Nothing was sent', 'Could not send: this question is already answered. Nothing was sent'],
      [502, 'easy-brain did not take it. The answer was not saved', 'Could not send: easy-brain did not take it. The answer was not saved'],
      [500, 'internal error', 'It is not known whether the answer was saved: the app did not answer.'],
    ])('a failure (%s) is said on that card', async (status, error, said) => {
      const server = await serve([item({ id: 'Q6' }), item()], () => failed(status, error))
      await press('Merge it')
      await press('Send: Merge it')
      expect(within(card()).getByRole('alert')).toHaveTextContent(said)
      expect(within(card('Q6')).queryByRole('alert')).toBeNull()
      expect(names(card())).toEqual(['Merge it', 'Wait', 'Other answer'])
      saves(server)
      await press('Merge it')
      expect(screen.queryByRole('alert')).toBeNull()
      await press('Send: Merge it')
      expect(card()).toHaveTextContent('Sent, the brain acts on it.')
    })

    it.each([
      ['the brain is paused', { config: { ...brain().config, state: 'off' } }, 'The brain is paused: press Resume and it picks this up.'],
      ['the loop has stopped', { loop: { ...brain().loop, stopped: true } }, 'The loop has stopped, so the brain chat may not be running.'],
    ])('says why it waits when %s', async (_, over, said) => {
      await show(brain({ ...over, questions: listed([item({ state: 'answered', answer: 'Wait' }), item({ id: 'Q8' })]) }))
      expect(card()).toHaveTextContent(said)
      expect(card('Q8')).not.toHaveTextContent(said)
    })

    it('a saved text that looks like a secret is not shown', async () => {
      await show(brain({ questions: listed([item({ state: 'answered', answer: { hidden: true } })]) }))
      expect(card()).toHaveTextContent(`Answer hidden: ${SECRET}`)
    })
  })

  describe('a refresh under an open confirmation', () => {
    const open = async (button = 'Merge it') => {
      const server = await serve([item({ id: 'Q5' }), item(), item({ id: 'Q9' })])
      await press(button)
      return server
    }

    it.each([
      ['gone', () => [], 'Q7 is no longer in this list. Nothing was sent.'],
      ['changed', (q) => [{ ...q, hash: 'bbbbbbbbbbbbbbbb', question: 'Delete T1?' }], 'Q7 was changed: read it again. Nothing was sent.'],
      ['answered', (q) => [{ ...q, state: 'answered', answer: 'Wait' }], 'Q7 was answered meanwhile. Nothing was sent.'],
      ['hidden', ({ id, repo, ticket, since }) => [{ id, repo, ticket, since, hidden: true }], 'Q7 was changed: read it again. Nothing was sent.'],
    ])('closes it with a note when the question is %s', async (_, next, said) => {
      const server = await open()
      server.list = [server.list[0], ...next(server.list[1]), server.list[2]]
      await refresh()
      expect(screen.getByRole('alert')).toHaveTextContent(said)
      expect(screen.queryByRole('button', { name: /^Send:/ })).toBeNull()
      expect(server.posts()).toEqual([])
      expect(document.body).not.toHaveFocus()
    })

    it('gives a typed text back when its question is gone', async () => {
      const server = await open('Other answer')
      fireEvent.change(screen.getByRole('textbox', { name: 'Your answer to Q7' }), { target: { value: 'my long thought' } })
      server.list = []
      await refresh()
      expect(screen.getByRole('alert')).toHaveTextContent('Your text was: my long thought')
    })

    it('gives a typed text back when the send was refused and its question is gone', async () => {
      const server = await open('Other answer')
      fireEvent.change(screen.getByRole('textbox', { name: 'Your answer to Q7' }), { target: { value: 'my long thought' } })
      server.post = () => {
        server.list = []
        return failed(409, 'this question is no longer there. Nothing was sent')
      }
      await press('Send')
      expect(screen.getByRole('alert')).toHaveTextContent(/^Could not send: this question is no longer there. Nothing was sent.*Your text was: my long thought$/)
    })

    it('keeps the focus in the box when the send was refused and the read after it takes the buttons away', async () => {
      const server = await open()
      server.post = () => {
        server.list = server.list.map((q) => (q.id === 'Q7' ? { ...q, state: 'answered', answer: 'Wait' } : q))
        return failed(409, 'this question is already answered. Nothing was sent')
      }
      let read
      const before = globalThis.fetch
      vi.stubGlobal('fetch', async (path, options) => {
        if (options?.method !== 'POST') await new Promise((resolve) => (read = resolve))
        return before(path, options)
      })
      await press('Send: Merge it')
      expect(within(card()).getByRole('button', { name: 'Merge it' })).toHaveFocus()
      await act(async () => read())
      expect(names(card())).toEqual([])
      expect(screen.getByRole('alert')).toHaveFocus()
    })

    it('stays on its question when an older one came: the same button, and nothing new above it', async () => {
      const server = await open()
      const send = within(card()).getByRole('button', { name: 'Send: Merge it' })
      server.list = [item({ id: 'Q3' }), ...server.list]
      await refresh()
      expect(cards()).toEqual(['Q5', 'Q7', 'Q9', 'Q3'])
      expect(within(card()).getByRole('button', { name: 'Send: Merge it' })).toBe(send)
      saves(server)
      late += 1000
      await act(async () => send.click())
      expect(server.posts().map(([, body]) => body.id)).toEqual(['Q7'])
      expect(cards()).toEqual(['Q3', 'Q5', 'Q7', 'Q9'])
    })

    it('keeps a typed text and the focus', async () => {
      const server = await open('Other answer')
      const box = screen.getByRole('textbox', { name: 'Your answer to Q7' })
      fireEvent.change(box, { target: { value: 'half' } })
      server.list = [...server.list, item({ id: 'Q11' })]
      await refresh()
      expect(screen.getByRole('textbox', { name: 'Your answer to Q7' })).toBe(box)
      expect(box).toHaveValue('half')
      expect(box).toHaveFocus()
    })
  })

  describe('the Needs me list (T165)', () => {
    const me = () => screen.getByRole('region', { name: 'Needs me' })
    const items = () => within(me()).queryAllByRole('button').map((b) => b.textContent)
    const line = (text) => [...document.querySelectorAll('.brain-block li')].find((li) => li.textContent === text)
    const MCP = 'easy-personal-mcp: waiting for the owner: a <b>key</b>; now &amp; here?' // the waiting line of the default REPORT, as text
    const scrolled = vi.fn()
    beforeEach(() => {
      scrolled.mockClear()
      Element.prototype.scrollIntoView = scrolled // jsdom has none
    })
    afterEach(() => delete Element.prototype.scrollIntoView)
    /** Questions `list` and a report of `lines` (or of `text` when `lines` is null) for repos a, b and c. */
    const answer = (list, report) => ({ ...withReport({ lines: null, ...report }, { repos: ['a', 'b', 'c'] }), questions: listed(list) })

    it('stands first after the chat, with one item per open or hidden question in the order of the cards', async () => {
      const hidden = { id: 'Q4', repo: 'kit', ticket: { hidden: true }, since: minutesAgo(5), hidden: true }
      await show(brain({ questions: listed([item(), item({ id: 'Q8', state: 'answered', answer: 'Wait' }), item({ id: 'Q9', ticket: null }), hidden]) }))
      expect(document.querySelector('main.brain > .brain-first').nextElementSibling.nextElementSibling).toBe(me()) // T188: after the two columns and the chat process row
      expect((await region('Chat with the brain')).compareDocumentPosition(me())).toBe(Node.DOCUMENT_POSITION_FOLLOWING)
      expect(items()).toEqual(['Q7 · kit · T1', 'Q9 · kit', 'Q4 · kit · hidden · question hidden', MCP])
      expect(me()).not.toHaveTextContent('Merge T1?')
      expect(me().querySelector('b')).toBeNull()
    })

    it.each([
      ['report_lines', { text: 'x', lines: ['a: T5 is waiting for the owner: merge?', 'c: waiting for the owner: key?', 'a: done T4', 'b: T6 waiting for the owner: go?', 'c: waiting for the owner: key?'] }],
      ['free text', { text: String.raw`a: T5 is waiting for the owner: merge?\nc: waiting for the owner: key?\nb: T6 waiting for the owner: go?` }],
    ])('lists each waiting line of the report (%s) that no open question names, each to its own line', async (_, report) => {
      await show(answer([item({ id: 'Q1', repo: 'a', ticket: 'T5' }), item({ id: 'Q2', repo: 'b', ticket: null, state: 'answered' })], report))
      const c = ['c: waiting for the owner: key?', ...(report.lines ? ['c: waiting for the owner: key?'] : [])]
      expect(items()).toEqual(['Q1 · a · T5', ...c, 'b: T6 waiting for the owner: go?']) // the report's blocks: a, c, b
    })

    it('a question with no ticket covers every waiting line of its repo; one of another ticket does not', async () => {
      await show(answer([item({ id: 'Q1', repo: 'b', ticket: null }), item({ id: 'Q2', repo: 'c', ticket: 'T9' })], { text: 'x', lines: ['b: T6 waiting for the owner: go?', 'c: T5 waiting for the owner: s'] }))
      expect(items()).toEqual(['Q1 · b', 'Q2 · c · T9', 'c: T5 waiting for the owner: s'])
    })

    it('a ticket covers a line only as a whole name: T1 is not T10, T16 is not T165', async () => {
      const lines = ['a: T10 waiting for the owner: go?', 'b: T165 waiting for the owner: s', 'a: T1 waiting for the owner: merge?', 'b: (T16) waiting for the owner: t']
      await show(answer([item({ id: 'Q1', repo: 'a', ticket: 'T1' }), item({ id: 'Q2', repo: 'b', ticket: 'T16' })], { text: 'x', lines }))
      expect(items()).toEqual(['Q1 · a · T1', 'Q2 · b · T16', 'a: T10 waiting for the owner: go?', 'b: T165 waiting for the owner: s'])
    })

    it('an answered question the loop still counts is no reason to say that not all are listed', async () => {
      await show({ ...withReport({ text: 'a: x' }, { waiting: 1 }), questions: listed([item({ state: 'answered', answer: 'Wait' })]) })
      expect(me()).not.toHaveTextContent('not all are listed')
    })

    it.each([
      ['hidden', { text: null, hidden: true }],
      ['of a shape that is not known', { text: 'free text, T5 waiting for the owner: s' }],
    ])('a report that is %s gives one item that leads to the report', async (_, report) => {
      await show(answer([], report))
      expect(items()).toEqual(['The last report names something that waits for you'])
      await act(async () => fireEvent.click(within(me()).getByRole('button')))
      expect(document.getElementById('brain-report')).toHaveFocus()
    })

    it('a click or an Enter brings the card or the line into view and gives it the focus', async () => {
      await show(answer([item({ id: 'Q1', repo: 'a', ticket: 'T5' })], { text: 'x', lines: ['c: waiting for the owner: key?'] }))
      await act(async () => fireEvent.click(within(me()).getByRole('button', { name: 'Q1 · a · T5' })))
      expect(card('Q1')).toHaveFocus()
      expect(scrolled.mock.contexts.slice(-1)).toEqual([card('Q1')]) // T188: the card stands in the column Asks you, which is no scroll area of its own
      const go = within(me()).getByRole('button', { name: 'c: waiting for the owner: key?' })
      go.focus()
      await act(async () => fireEvent.keyDown(go, { key: 'Enter' }))
      expect(line('waiting for the owner: key?')).toHaveFocus()
      expect(scrolled.mock.contexts.at(-1)).toBe(line('waiting for the owner: key?'))
      expect(scrolled).toHaveBeenCalledTimes(2)
    })

    it('says when the target is gone at the click, and gives the focus to its heading', async () => {
      await show(answer([item({ id: 'Q1', repo: 'a', ticket: 'T5' })], { text: 'x', lines: [] }))
      const real = document.getElementById.bind(document)
      const go = within(me()).getByRole('button', { name: 'Q1 · a · T5' })
      const found = vi.spyOn(document, 'getElementById').mockImplementation((id) => (id === 'brain-q-Q1' ? null : real(id))) // a read under the click took the card
      await act(async () => fireEvent.click(go))
      found.mockRestore()
      expect(within(me()).getByRole('status')).toHaveTextContent('Q1 · a · T5 is gone from the page.')
      expect(screen.getByRole('heading', { name: /^Asks you/ })).toHaveFocus()
      await act(async () => stub(answer([item({ id: 'Q1', repo: 'a', ticket: 'T5' })], { text: 'x', lines: [] }))) // a new answer, as each real read gives
      await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Refresh' })))
      expect(within(me()).queryByRole('status')).toBeNull() // the next read ends the note
    })

    it('keeps the note of a click made right after a read, before that read is done drawing (T181)', async () => {
      stub(answer([item({ id: 'Q1', repo: 'a', ticket: 'T5' })], { text: 'x', lines: [] }))
      render(<BrainView />)
      // the earliest moment the list shows: a MutationObserver callback, after the read's commit and before its effects (a loaded full run's timing)
      const go = await new Promise((resolve, reject) => {
        const find = () => {
          const button = document.querySelector('.brain-me button')
          if (button) (watch.disconnect(), resolve(button))
        }
        const watch = new MutationObserver(find)
        watch.observe(document.body, { childList: true, subtree: true })
        setTimeout(() => (watch.disconnect(), reject(new Error('no item in 5 s'))), 5000)
      })
      const real = document.getElementById.bind(document)
      const found = vi.spyOn(document, 'getElementById').mockImplementation((id) => (id === 'brain-q-Q1' ? null : real(id)))
      await act(async () => fireEvent.click(go))
      found.mockRestore()
      expect(within(me()).getByRole('status')).toHaveTextContent('Q1 · a · T5 is gone from the page.')
    })

    it('says "Nothing waits for you." only when all can be read and nothing waits', async () => {
      await show(answer([item({ state: 'answered' })], { text: 'a: x' }))
      expect(me()).toHaveTextContent(/^Needs meNothing waits for you\.$/)
      expect(items()).toEqual([])
    })

    const quiet = withReport({ text: 'a: x' }) // a report that names nothing that waits
    it.each([
      ['questions/', { ...quiet, questions: { status: 'missing' } }, 'No data: easy-brain has not written questions/ yet.'],
      ['a question file', { ...quiet, questions: listed([], { unread: 1 }) }, '1 question file cannot be read.'],
      ['the questions not listed', { ...quiet, questions: listed([], { open: 2 }) }, '2 more open questions are not listed here.'],
      ['loop.json', { ...quiet, loop: { status: 'unreadable' } }, 'Cannot be read: loop.json is damaged'],
      ['what the loop counted', withReport({ text: 'a: x' }, { waiting: 2 }), 'The last report counts 2 things that wait for you; not all are listed here: read the last report.'],
      ['checkpoint.json', { checkpoint: { status: 'unreadable' } }, 'Cannot be read: checkpoint.json is damaged'],
      ['the cut report', { checkpoint: { ...brain().checkpoint, report: { text: 'a: x', lines: null, cut: true, hidden: false } } }, 'Only the first 4,000 characters of the last report were read.'],
    ])('says what is not known when %s cannot be read whole', async (_, over, said) => {
      await show(brain(over))
      expect(me()).toHaveTextContent(said)
      expect(me()).not.toHaveTextContent('Nothing waits')
    })

    it('a refresh updates the list and keeps an open confirm step and the focus in its text box', async () => {
      const server = await serve([item()])
      await press('Other answer')
      const box = screen.getByRole('textbox', { name: 'Your answer to Q7' })
      box.focus()
      fireEvent.change(box, { target: { value: 'half' } })
      server.list = [...server.list, item({ id: 'Q11' })]
      await refresh()
      expect(items()).toEqual(['Q7 · kit · T1', 'Q11 · kit · T1', MCP])
      expect(screen.getByRole('textbox', { name: 'Your answer to Q7' })).toBe(box)
      expect(box).toHaveFocus()
      expect(scrolled).not.toHaveBeenCalled()
    })
  })
})

describe('start and stop (T150, FR-150)', () => {
  const failed = (status, error) => ({ ok: false, status, json: async () => ({ error }) })
  const one = (over = {}) => ({ name: 'kit/T1', repo: 'kit', ticket: 'T1', branch: 'T1-fix', uncommitted: 3, state: 'running', started: 1764800000, ...over })
  const mcp = (over = {}) => one({ name: 'mcp', repo: 'mcp', ticket: null, ...over })
  const config = (state) => ({ status: 'ok', state, repos: [], repos_total: 0 })
  let late = 0 // as in the approval box: this clock stands still, and goes on before each click that acts
  beforeEach(() => {
    vi.spyOn(performance, 'now').mockImplementation(() => late)
  })
  afterEach(() => vi.mocked(performance.now).mockRestore())

  const answer = (over, windows) => {
    const base = brain()
    return brain({ checkpoint: { ...base.checkpoint, windows, windows_total: windows.length }, ...over })
  }
  /** A server whose `GET` answers `server.over` and `server.windows`; `server.post` answers a start or a stop. */
  const serve = async (over, post = () => reply({}), windows = [one()]) => {
    const server = { over, windows, post }
    const f = vi.fn(async (path, options) => (options?.method === 'POST' ? server.post(JSON.parse(options.body)) : reply(answer(server.over, server.windows))))
    vi.stubGlobal('fetch', f)
    server.posts = () => f.mock.calls.filter(([, options]) => options?.method === 'POST').map(([path, { body }]) => [path, JSON.parse(body)])
    render(<BrainView onOpenSession={vi.fn()} />)
    await region('Brain')
    return server
  }
  const button = (name) => screen.getByRole('button', { name })
  const press = (name) => act(async () => fireEvent.click(button(name)))
  const confirm = (name) => {
    late += 1000
    return press(name)
  }
  const refresh = () => press('Refresh')
  const ask = (name) => screen.getByRole('group', { name })
  const asks = () => [...document.querySelectorAll('.brain-confirm')]
  const row = (name) => within(screen.getByRole('region', { name: 'Windows' })).getByRole('row', { name })
  const escape = () => act(async () => fireEvent.keyDown(document.activeElement, { key: 'Escape' }))

  describe('the three controls', () => {
    it('stand apart, each beside its state, and there is no button for everything', async () => {
      await serve({ chat_runs: true })
      expect(document.querySelector('.brain-head .brain-control')).toContainElement(button('Pause'))
      expect(document.querySelector('.brain-head')).toHaveTextContent('● brain on')
      expect(screen.getByText('Chat: running').parentElement).toContainElement(button('Stop chat'))
      expect(screen.queryByRole('button', { name: 'Start chat' })).toBeNull()
      expect(screen.queryByRole('button', { name: /everything|\ball\b/i })).toBeNull()
    })

    it('say a paused brain and no chat', async () => {
      await serve({ chat_runs: false, config: config('off') })
      expect(document.querySelector('.brain-head .brain-control')).toContainElement(button('Resume'))
      expect(document.querySelector('.brain-head')).toHaveTextContent('● brain off')
      expect(screen.getByText('Chat: not running').parentElement).toContainElement(button('Start chat'))
      expect(screen.queryByRole('button', { name: 'Stop chat' })).toBeNull()
    })
  })

  describe('the brain chat', () => {
    it('is stopped after one confirmation that says what ends and what goes on', async () => {
      const server = await serve({ chat_runs: true, chat: 'chat-1' }, () => {
        server.over = { chat_runs: false }
        return reply({ runs: false })
      })
      expect(button('Open the brain chat')).toBeEnabled()
      await press('Stop chat')
      expect(server.posts()).toEqual([])
      const card = ask('Stop the brain chat?')
      expect(card).toHaveTextContent('The chat ends, with its loop and any helper job it runs. Ticket windows go on, and nobody answers them until the chat starts again.')
      expect(within(card).getByRole('heading')).toHaveFocus()
      await confirm('Stop chat')
      expect(server.posts()).toEqual([['/api/brain/chat', { run: false, confirmed: true }]])
      expect(screen.getByText('Chat: not running')).toBeInTheDocument()
      expect(button('Start chat')).toHaveFocus()
    })

    it('is started after one confirmation', async () => {
      const server = await serve({ chat_runs: false }, () => {
        server.over = { chat_runs: true }
        return reply({ runs: true })
      })
      await press('Start chat')
      expect(ask('Start the brain chat?')).toHaveTextContent('goes on when this app ends')
      await confirm('Start chat')
      expect(server.posts()).toEqual([['/api/brain/chat', { run: true, confirmed: true }]])
      expect(screen.getByText('Chat: running').parentElement).toHaveTextContent('Not seen in Live')
      expect(button('Stop chat')).toHaveFocus()
    })

    it('a chat that ends under an open Stop confirmation never turns it into a Start', async () => {
      const server = await serve({ chat_runs: true }, () => reply({ runs: false }))
      await press('Stop chat')
      server.over = { chat_runs: false }
      await refresh()
      await confirm('Stop chat')
      expect(server.posts()).toEqual([['/api/brain/chat', { run: false, confirmed: true }]])
    })

    it.each([
      ['Cancel', () => press('Cancel')],
      ['Escape', escape],
    ])('%s sends nothing and gives the focus back', async (_, cancel) => {
      const server = await serve({ chat_runs: true })
      await press('Stop chat')
      await cancel()
      expect(asks()).toEqual([])
      expect(button('Stop chat')).toHaveFocus()
      expect(server.posts()).toEqual([])
    })

    it('a run of fast clicks stops nothing', async () => {
      const server = await serve({ chat_runs: true })
      await press('Stop chat')
      for (let n = 0; n < 4; n++) {
        late += 600
        await press('Stop chat')
      }
      expect(server.posts()).toEqual([])
      await confirm('Stop chat')
      expect(server.posts()).toHaveLength(1)
    })

    it('says a failure in words, and shows the state that is really there', async () => {
      const server = await serve({ chat_runs: true }, () => failed(502, 'easy-brain did not do it. A brain chat still runs'))
      await press('Stop chat')
      await confirm('Stop chat')
      expect(screen.getByRole('alert')).toHaveTextContent('Could not stop the brain chat: easy-brain did not do it. A brain chat still runs')
      expect(screen.getByText('Chat: running')).toBeInTheDocument()
      server.post = () => Promise.reject(new TypeError('Failed to fetch'))
      await press('Stop chat')
      expect(screen.queryByRole('alert')).toBeNull()
      await confirm('Stop chat')
      expect(screen.getByRole('alert')).toHaveTextContent('It is not known whether the brain chat was stopped: the app did not answer.')
    })

    it('not known: no Start and no Stop, and why', async () => {
      await serve({ chat_runs: null })
      expect(screen.getByText('Chat: not known').parentElement).toHaveTextContent("easy-brain's config.json or this computer's processes cannot be read")
      expect(screen.queryByRole('button', { name: /^(Start chat|Stop chat|Open the brain chat)$/ })).toBeNull() // T184: View chat is no start
    })

    it('with no program the button is off, with the reason', async () => {
      await serve({ chat_runs: false, program: false })
      expect(button('Start chat')).toBeDisabled()
      expect(button('Start chat')).toHaveAccessibleDescription(expect.stringContaining('easy-brain was not found'))
    })
  })

  describe('one window', () => {
    it('is stopped after a confirmation that names it, its state, its files and their time', async () => {
      const server = await serve(
        {},
        () => {
          server.windows = [mcp(), one({ state: 'stopped' })] // easy-brain puts it last
          return reply({ state: 'stopped' })
        },
        [one(), mcp()],
      )
      await press('Stop kit/T1')
      expect(server.posts()).toEqual([])
      const card = ask('Stop kit/T1?')
      expect(card).toHaveTextContent(/State: running\. Uncommitted files: 3\. As of 45 min ago \(/)
      expect(card).toHaveTextContent('The step it works on now is lost. Its files stay, also the uncommitted ones. The brain does not open it again until you press Start.')
      expect(within(card).getByRole('heading')).toHaveFocus()
      await confirm('Stop')
      expect(server.posts()).toEqual([['/api/brain/window', { window: 'kit/T1', started: 1764800000, run: false, confirmed: true }]])
      expect(screen.getByText('kit/T1 is stopped.')).toHaveFocus()
      expect(row(/kit\/T1/)).toHaveTextContent('stopped by you')
      expect(within(row(/kit\/T1/)).getByRole('button', { name: /^(Start|Stop) / })).toHaveAccessibleName('Start kit/T1') // T184: Send text, View and Close stand beside it
    })

    it('that was stopped goes on after a confirmation', async () => {
      const server = await serve(
        {},
        () => {
          server.windows = [one({ started: 1764800060 })]
          return reply({ state: 'running' })
        },
        [one({ state: 'stopped' })],
      )
      await press('Start kit/T1')
      expect(ask('Start kit/T1?')).toHaveTextContent('It needs a free slot.')
      await confirm('Start')
      expect(server.posts()).toEqual([['/api/brain/window', { window: 'kit/T1', started: 1764800000, run: true, confirmed: true }]])
      expect(screen.getByText('kit/T1 runs again.')).toHaveFocus()
      expect(button('Stop kit/T1')).toBeEnabled()
    })

    it('says "unknown" for files that are not known, never 0', async () => {
      await serve({}, undefined, [one({ uncommitted: null })])
      await press('Stop kit/T1')
      expect(ask('Stop kit/T1?')).toHaveTextContent('Uncommitted files: unknown.')
    })

    it.each([
      ['Cancel', () => press('Cancel')],
      ['Escape', escape],
    ])('%s sends nothing and gives the focus back', async (_, cancel) => {
      const server = await serve({})
      await press('Stop kit/T1')
      await cancel()
      expect(asks()).toEqual([])
      expect(button('Stop kit/T1')).toHaveFocus()
      expect(server.posts()).toEqual([])
    })

    it('a run of fast clicks stops nothing, also when it goes over two rows', async () => {
      const server = await serve({}, undefined, [one(), mcp()])
      await press('Stop kit/T1')
      late += 600
      await press('Stop mcp')
      expect(asks()).toEqual([ask('Stop mcp?')])
      expect(within(ask('Stop mcp?')).getByRole('heading')).toHaveFocus()
      late += 600
      await press('Stop')
      late += 600
      await press('Stop')
      expect(server.posts()).toEqual([])
      await confirm('Stop')
      expect(server.posts().map(([, body]) => body.window)).toEqual(['mcp'])
    })

    it.each([
      ['replaced', [one({ started: 1764800001 })], 'kit/T1 was replaced meanwhile. Nothing was done.'],
      ['gone', [], 'kit/T1 is no longer in this list. Nothing was done.'],
      ['ended', [one({ state: 'ended' })], 'kit/T1 does not run any more. Nothing was done.'],
    ])('a refresh that finds it %s closes the open confirmation with a note', async (_, windows, note) => {
      const server = await serve({})
      await press('Stop kit/T1')
      server.windows = windows
      await refresh()
      expect(asks()).toEqual([])
      expect(screen.getByText(note)).toHaveFocus()
      expect(server.posts()).toEqual([])
    })

    it('a refresh that changes nothing about it keeps the confirmation, with the new count of files', async () => {
      const server = await serve({})
      await press('Stop kit/T1')
      server.windows = [one({ uncommitted: 4 })]
      await refresh()
      expect(ask('Stop kit/T1?')).toHaveTextContent('Uncommitted files: 4.')
    })

    it('has no Stop and no Start with a hidden name, with no start time, or when it is lost or ended', async () => {
      const hidden = { hidden: true }
      await serve({}, undefined, [
        one({ name: hidden, repo: hidden }),
        one({ ticket: hidden }),
        one({ name: 'kit/T2', started: null }),
        one({ name: 'kit/T3', state: 'lost' }),
        one({ name: 'kit/T4', state: 'ended' }),
        one({ name: 'kit/T5', state: 'stopped', started: null }),
      ])
      expect(within(await region('Windows')).queryByRole('button', { name: /^(Stop|Start) / })).toBeNull() // T184: Send text, View and Close stand there too
    })

    it('is not started while the brain is paused, with the reason; it can still be stopped', async () => {
      await serve({ config: config('off') }, undefined, [one({ state: 'stopped' }), mcp()])
      expect(button('Start kit/T1')).toBeDisabled()
      expect(button('Start kit/T1')).toHaveAccessibleDescription('The brain is paused: press Resume first.')
      expect(button('Stop mcp')).toBeEnabled()
    })

    it.each([
      [409, 'there is no free slot for it now: wait until a session has ended, then start it again. The session was not started', 'Could not start kit/T1: there is no free slot for it now'],
      [409, 'the brain is paused: resume it first. Nothing was done', 'Could not start kit/T1: the brain is paused'],
      [504, 'easy-brain did not finish in time and was stopped. The session was not started', 'Could not start kit/T1: easy-brain did not finish in time'],
      [500, 'internal error', 'It is not known whether kit/T1 was started: the app did not answer.'],
    ])('a failure (%s) is said in words and the row shows the real state', async (status, error, said) => {
      await serve({}, () => failed(status, error), [one({ state: 'stopped' })])
      await press('Start kit/T1')
      await confirm('Start')
      expect(screen.getByRole('alert')).toHaveTextContent(said)
      expect(row(/kit\/T1/)).toHaveTextContent('stopped by you')
    })

    it('a failure stays in words also when the file cannot be read after it', async () => {
      const server = await serve({}, () => {
        server.over = { checkpoint: { status: 'unreadable' } }
        return failed(502, 'It is not known whether the session was started or stopped; look at its window')
      })
      await press('Stop kit/T1')
      await confirm('Stop')
      expect(screen.getByRole('alert')).toHaveTextContent('It is not known whether the session was started or stopped')
      expect(await region('Windows')).toHaveTextContent('checkpoint.json is damaged')
    })

    it('one call goes out for two fast clicks, and nothing else can be pressed meanwhile', async () => {
      let end
      const server = await serve({}, () => new Promise((resolve) => (end = resolve)), [one(), mcp()])
      await press('Stop kit/T1')
      late += 1000
      const stop = button('Stop')
      await act(async () => {
        stop.click()
        stop.click()
      })
      expect(button('Stopping…')).toBeDisabled()
      expect(button('Cancel')).toBeDisabled()
      expect(button('Stop mcp')).toBeDisabled()
      await act(async () => fireEvent.keyDown(stop, { key: 'Escape' }))
      expect(ask('Stop kit/T1?')).toBeInTheDocument()
      await act(async () => end(reply({ state: 'stopped' })))
      expect(server.posts()).toHaveLength(1)
    })
  })
})

describe('ready tickets and window actions (T184, FR-161)', () => {
  const NEXT = {
    status: 'ok',
    ready: [
      { priority: 1, repo: 'r', id: 'T12', title: 'Brain records' },
      { priority: null, repo: 'r', id: 'T13', title: { hidden: true } },
    ],
    held: [{ repo: 'r', id: 'T20', title: 'Sync', why: 'waits: T19 is In Progress' }],
    lost: [{ repo: 'r', id: 'T30', title: 'Live' }],
    errors: ['other: board cannot be read'],
    unread: 1,
    cut: false,
  }
  const EMPTY = { status: 'ok', ready: [], held: [], lost: [], errors: [], unread: 0, cut: false }
  const DID = { ok: true, lines: ['did it'], cut: false, hidden: false }
  let late = 0
  beforeEach(() => {
    vi.spyOn(performance, 'now').mockImplementation(() => late)
  })
  afterEach(() => vi.mocked(performance.now).mockRestore())

  /** A server: `GET /api/brain` answers `server.body`, `GET /api/brain/next` `server.next`, a `POST` `server.post(body)`. */
  const serve = async (body = brain(), next = NEXT, post = () => reply(DID)) => {
    const server = { body, next, post }
    const f = vi.fn(async (path, options) => {
      if (options?.method === 'POST') return server.post(JSON.parse(options.body))
      return reply(path === '/api/brain/next' ? server.next : server.body)
    })
    vi.stubGlobal('fetch', f)
    server.f = f
    server.posts = () => f.mock.calls.filter(([, o]) => o?.method === 'POST').map(([path, { body: b }]) => [path, JSON.parse(b)])
    render(<BrainView onOpenSession={vi.fn()} />)
    await region('Brain')
    await act(async () => {})
    return server
  }
  const button = (name) => screen.getByRole('button', { name })
  const press = (name) => act(async () => fireEvent.click(button(name)))
  const confirm = (name) => {
    late += 1000
    return press(name)
  }
  const tickets = () => screen.getByRole('region', { name: 'Ready tickets' })
  const windows = () => screen.getByRole('region', { name: 'Windows' })

  it('lists the ready, held and lost tickets of easy-brain next, and what could not be read', async () => {
    const server = await serve()
    expect(server.f).toHaveBeenCalledWith('/api/brain/next', { headers: { 'X-Dashboard-Token': 'secret-token' } })
    const rows = within(tickets()).getAllByRole('row').slice(1).map((r) => r.textContent)
    expect(rows[0]).toBe('T12P1rBrain recordsStart')
    expect(rows[1]).toMatch(/^T13—rTitle hidden: it looks like it holds a secretStart/)
    expect(tickets()).toHaveTextContent('Held')
    expect(tickets()).toHaveTextContent('waits: T19 is In Progress')
    expect(tickets()).toHaveTextContent('Lost')
    expect(tickets()).toHaveTextContent('other: board cannot be read')
    expect(tickets()).toHaveTextContent('1 line of easy-brain next could not be read.')
    expect(button('Recover')).toBeEnabled()
  })

  it('reads in the order header, the columns (Ready tickets), Needs me, last report, windows', async () => {
    await serve()
    const order = [...document.querySelectorAll('main.brain h2')].map((h) => h.textContent.replace(/\d+$/, '').trim())
    const at = (name) => order.indexOf(name)
    expect(at('Ready tickets')).toBeLessThan(at('Needs me')) // T188: the tickets stand in the right column, over the rest of the page
    expect(at('Needs me')).toBeLessThan(at('Last report'))
    expect(at('Last report')).toBeLessThan(at('Windows'))
  })

  it('Start asks first, names the command, and runs it with an optional first message; the printed lines show under it', async () => {
    const server = await serve()
    await press('Start T12 in r')
    expect(server.posts()).toEqual([])
    const ask = screen.getByRole('group', { name: 'Start T12 in r?' })
    expect(ask).toHaveTextContent('easy-brain start --ticket=T12 -- r')
    fireEvent.change(within(ask).getByLabelText('First message (optional)'), { target: { value: 'go on' } })
    await confirm('Do it')
    expect(server.posts()).toEqual([['/api/brain/run', { act: 'start', repo: 'r', ticket: 'T12', text: 'go on', confirmed: true }]])
    expect(within(tickets()).getByRole('status')).toHaveTextContent('did it')
    expect(server.f.mock.calls.filter(([p]) => p === '/api/brain/next')).toHaveLength(2) // read again after it
  })

  it('Start with no first message sends no text', async () => {
    const server = await serve()
    await press('Start T12 in r')
    await confirm('Do it')
    expect(server.posts()).toEqual([['/api/brain/run', { act: 'start', repo: 'r', ticket: 'T12', confirmed: true }]])
  })

  it('Send text: the confirm step shows the window and the whole text', async () => {
    const server = await serve()
    await press('Send text to kit/T1')
    const box = screen.getByRole('group', { name: 'Send text to kit/T1' })
    expect(within(box).getByRole('button', { name: 'Review' })).toBeDisabled()
    fireEvent.change(within(box).getByLabelText('Text for kit/T1'), { target: { value: 'go on\nand on' } })
    await press('Review')
    expect(server.posts()).toEqual([])
    const ask = screen.getByRole('group', { name: 'Send this text to kit/T1?' })
    expect(ask.querySelector('pre')).toHaveTextContent('go on and on')
    expect(ask).toHaveTextContent('easy-brain types it into window kit/T1')
    await confirm('Send text')
    expect(server.posts()).toEqual([['/api/brain/run', { act: 'send', repo: 'kit', ticket: 'T1', text: 'go on\nand on', confirmed: true }]])
    expect(within(windows()).getByRole('status')).toHaveTextContent('did it')
  })

  it('Close asks carefully and says the files and the session stay', async () => {
    const server = await serve()
    await press('Close mcp')
    const ask = screen.getByRole('group', { name: 'Close mcp?' })
    expect(ask).toHaveTextContent('the window closes; its files and session stay')
    await press('Do it') // too soon after the step opened
    expect(server.posts()).toEqual([])
    await confirm('Do it')
    expect(server.posts()).toEqual([['/api/brain/run', { act: 'close', repo: 'mcp', confirmed: true }]])
  })

  it('Recover asks first and runs easy-brain recover', async () => {
    const server = await serve()
    await press('Recover')
    expect(screen.getByRole('group', { name: 'Recover lost windows?' })).toHaveTextContent('easy-brain recover')
    await confirm('Do it')
    expect(server.posts()).toEqual([['/api/brain/run', { act: 'recover', confirmed: true }]])
  })

  it("View, View chat and Shell open a terminal on this computer, and easy-brain's refusal shows", async () => {
    const server = await serve(brain(), NEXT, (body) => reply(body.act === 'view_chat' ? { ok: false, lines: ['error: no brain chat runs'], cut: false, hidden: false } : DID))
    expect(windows()).toHaveTextContent('Each opens a terminal on this computer.')
    await press('View kit/T1')
    await press('View chat')
    expect(within(windows()).getByRole('status')).toHaveTextContent('easy-brain did not do it: error: no brain chat runs')
    await press('Shell')
    expect(server.posts().map(([, b]) => b)).toEqual([
      { act: 'view', repo: 'kit', ticket: 'T1', confirmed: true },
      { act: 'view_chat', confirmed: true },
      { act: 'shell', confirmed: true },
    ])
  })

  it('lines hidden as a secret, and a refused call, are said in words', async () => {
    await serve(brain(), NEXT, (body) =>
      body.act === 'shell' ? { ok: false, status: 409, json: async () => ({ error: 'easy-brain has no registered repo of this name. Nothing was done' }) } : reply({ ok: true, lines: null, cut: false, hidden: true }),
    )
    await press('View chat')
    expect(within(windows()).getByRole('status')).toHaveTextContent('What easy-brain printed is hidden: it looks like it holds a secret')
    await press('Shell')
    expect(within(windows()).getByRole('status')).toHaveTextContent('Could not run it: easy-brain has no registered repo of this name. Nothing was done')
  })

  it('with no brain chat running: the header says so with the last loop turn, and no control starts the chat', async () => {
    const base = brain()
    const server = await serve(brain({ chat_runs: false, loop: { ...base.loop, last: 'r: finished T1', every: 300 } }))
    expect(await region('Brain')).toHaveTextContent('No brain chat runs — the loop runs as code')
    expect(await region('Brain')).toHaveTextContent('Last loop turn 3 min ago')
    expect(await region('Brain')).toHaveTextContent('r: finished T1')
    for (const name of ['View kit/T1', 'View chat', 'Shell']) await press(name)
    for (const [open, go] of [['Start T12 in r', 'Do it'], ['Close kit/T1', 'Do it'], ['Recover', 'Do it']]) {
      await press(open)
      await confirm(go)
    }
    await press('Send text to kit/T1')
    fireEvent.change(screen.getByLabelText('Text for kit/T1'), { target: { value: 'x' } })
    await press('Review')
    await confirm('Send text')
    expect(server.posts()).toHaveLength(7)
    expect(server.f.mock.calls.some(([p]) => p === '/api/brain/chat')).toBe(false)
  })

  it('a stale loop says when it last ran, and a hidden last line is not shown', async () => {
    const base = brain()
    await serve(brain({ chat_runs: false, loop: { ...base.loop, at: minutesAgo(30), stopped: true, last: { hidden: true } } }))
    expect(await region('Brain')).toHaveTextContent('No brain chat runs — nothing runs the loop')
    expect(await region('Brain')).toHaveTextContent('The loop has not run since 30 min ago')
    expect(await region('Brain')).toHaveTextContent('last line hidden: it looks like it holds a secret')
  })

  it('empty lists say what is empty and the next step', async () => {
    const base = brain()
    await serve(brain({ checkpoint: { ...base.checkpoint, windows: [], windows_total: 0 } }), EMPTY)
    expect(tickets()).toHaveTextContent('No ticket is ready. Tickets come from the boards of the registered repos.')
    expect(within(tickets()).getByRole('button', { name: 'Register a repo' })).toBeInTheDocument() // T186: the next step is a button, no longer a command to type
    expect(screen.queryByRole('button', { name: 'Recover' })).toBeNull()
    expect(windows()).toHaveTextContent('No session window runs.')
  })

  it('with no program every button of it is off with the reason', async () => {
    await serve(brain({ program: false }), { status: 'no_program' })
    expect(tickets()).toHaveTextContent('easy-brain was not found')
    for (const name of ['View chat', 'Shell', 'View kit/T1', 'Close kit/T1', 'Send text to kit/T1']) expect(button(name)).toBeDisabled()
  })
})

describe('brain records (T185, FR-161)', () => {
  const LISTS = {
    memory: {
      status: 'ok',
      rows: [
        { name: 'a.md', type: 'feedback', description: 'Prefer small tickets' },
        { name: 'k.md', type: null, description: { hidden: true } },
      ],
      errors: ['c.md  unreadable: Permission denied'],
      unread: 0,
      cut: false,
    },
    decisions: {
      status: 'ok',
      groups: [
        { repo: 'web', rows: [{ id: 'D2', at: '2026-12-03T09:00:00Z', ticket: 'T9', kind: 'design', asked: null, chosen: 'Use the card' }] },
        {
          repo: 'kit',
          rows: [
            { id: 'D3', at: '2026-12-02T08:00:00Z', ticket: null, kind: 'order', asked: null, chosen: 'Do T4 first' },
            { id: 'D1', at: '2026-12-01T10:00:00Z', ticket: null, kind: 'scope', asked: 'Q3', chosen: 'Keep the API' },
          ],
        },
      ],
      errors: [],
      unread: 0,
      cut: false,
    },
    learned: {
      status: 'ok',
      learning: 'off',
      rows: [
        { id: 'L1', state: 'proposed', unused: null, kind: 'rule', sources: 'Q1', text: 'Ask before a refactor' },
        { id: 'L2', state: 'accepted', unused: 'x', kind: 'rule', sources: 'R2', text: 'Run the tests' },
      ],
      errors: [],
      unread: 0,
      cut: false,
    },
  }
  const DID = { ok: true, lines: ['forgot a.md'], cut: false, hidden: false }
  let late = 0
  beforeEach(() => {
    vi.spyOn(performance, 'now').mockImplementation(() => late)
  })
  afterEach(() => vi.mocked(performance.now).mockRestore())

  /** A server: `GET /api/brain/records?of=<part>` answers `server.lists[part]`, `/api/brain/next` nothing ready, a `POST` `DID`. */
  const serve = async (lists = LISTS, body = brain()) => {
    const server = { lists }
    const f = vi.fn(async (path, options) => {
      if (options?.method === 'POST') return reply(DID)
      const of = path.match(/^\/api\/brain\/records\?of=(\w+)$/)?.[1]
      if (of) return reply(server.lists[of])
      if (path === '/api/brain/next') return reply({ status: 'ok', ready: [], held: [], lost: [], errors: [], unread: 0, cut: false })
      return reply(body)
    })
    vi.stubGlobal('fetch', f)
    server.f = f
    server.posts = () => f.mock.calls.filter(([, o]) => o?.method === 'POST').map(([path, { body: b }]) => [path, JSON.parse(b)])
    server.read = (of) => f.mock.calls.filter(([p]) => p === `/api/brain/records?of=${of}`).length
    render(<BrainView onOpenSession={vi.fn()} />)
    await region('Brain')
    await act(async () => {})
    return server
  }
  const records = () => screen.getByRole('region', { name: 'Brain records' })
  /** Opens the part `name` and gives its body. */
  const open = async (name) => {
    const toggle = within(records()).getByRole('button', { name })
    await act(async () => fireEvent.click(toggle))
    expect(toggle).toHaveAttribute('aria-expanded', 'true')
    return document.getElementById(toggle.getAttribute('aria-controls'))
  }
  const button = (name) => screen.getByRole('button', { name })
  const press = (name) => act(async () => fireEvent.click(button(name)))
  const confirm = (name) => {
    late += 1000
    return press(name)
  }

  it('reads no list until a part is opened; Memory shows each note, a hidden description, and what could not be read', async () => {
    const server = await serve()
    expect(['memory', 'decisions', 'learned'].map(server.read)).toEqual([0, 0, 0])
    const part = await open('Memory')
    expect(server.read('memory')).toBe(1)
    const rows = within(part).getAllByRole('row').slice(1).map((r) => r.textContent)
    expect(rows[0]).toBe('a.mdfeedbackPrefer small ticketsOpenForget')
    expect(rows[1]).toBe('k.md—Description hidden: it looks like it holds a secretOpenForget')
    expect(part).toHaveTextContent('c.md unreadable: Permission denied')
  })

  it('Open runs memory edit at once; Forget asks carefully, says where the note goes, runs it and reads the list again', async () => {
    const server = await serve()
    await open('Memory')
    await press('Open a.md')
    expect(server.posts()).toEqual([['/api/brain/run', { act: 'memory_open', name: 'a.md', confirmed: true }]])
    await press('Forget a.md')
    const ask = screen.getByRole('group', { name: 'Forget a.md?' })
    expect(ask).toHaveTextContent('easy-brain memory forget -- a.md')
    expect(ask).toHaveTextContent('~/.easy-brain/forgotten-memory/')
    expect(server.posts()).toHaveLength(1)
    await confirm('Forget')
    expect(server.posts()[1]).toEqual(['/api/brain/run', { act: 'memory_forget', name: 'a.md', confirmed: true }])
    expect(within(records()).getAllByRole('status').at(-1)).toHaveTextContent('forgot a.md')
    expect(server.read('memory')).toBe(3) // after each act
  })

  it('Decisions: one group per repo in the order easy-brain gave, newest first, with what each answers', async () => {
    await serve()
    const part = await open('Decisions')
    const heads = within(part).getAllByRole('heading').map((h) => h.textContent)
    expect(heads).toEqual(['web', 'kit'])
    const items = within(part).getAllByRole('listitem').map((li) => li.textContent)
    expect(items[0]).toMatch(/^D2 .*T9 · design — Use the card$/)
    expect(items[2]).toMatch(/^D1 .*scope · for Q3 — Keep the API$/)
  })

  it('Learned: Accept and Reject only on a proposed entry, each asks first; the switch shows the state and turns it', async () => {
    const server = await serve()
    const part = await open('Learned')
    expect(part).toHaveTextContent('Learning: off')
    expect(screen.queryByRole('button', { name: 'Accept L2' })).toBeNull()
    expect(part).toHaveTextContent('accepted, not used: rule x')
    await press('Accept L1')
    expect(screen.getByRole('group', { name: 'Accept L1?' })).toHaveTextContent('easy-brain learned accept -- L1')
    await confirm('Accept')
    await press('Reject L1')
    await confirm('Reject')
    await press('Forget L2')
    expect(screen.getByRole('group', { name: 'Forget L2?' })).toHaveTextContent('removed for good')
    await confirm('Forget')
    await press('Turn learning on')
    await confirm('Turn on')
    expect(server.posts().map(([, b]) => b)).toEqual([
      { act: 'learned_accept', id: 'L1', confirmed: true },
      { act: 'learned_reject', id: 'L1', confirmed: true },
      { act: 'learned_forget', id: 'L2', confirmed: true },
      { act: 'learning', on: true, confirmed: true },
    ])
  })

  it('empty lists say what is empty, and an easy-brain with no such command says to update it', async () => {
    const empty = { status: 'ok', rows: [], errors: [], unread: 0, cut: false }
    await serve({ memory: empty, decisions: { ...empty, rows: undefined, groups: [] }, learned: { status: 'no_command' } })
    expect(await open('Memory')).toHaveTextContent('The brain chat has saved no memory yet.')
    expect(await open('Decisions')).toHaveTextContent('The brain made no decision for you yet.')
    expect(await open('Learned')).toHaveTextContent('This easy-brain has no learned command: update easy-brain.')
  })

  it('with no program each part says so and has no action', async () => {
    await serve({ memory: { status: 'no_program' }, decisions: { status: 'no_program' }, learned: { status: 'no_program' } }, brain({ program: false }))
    expect(await open('Memory')).toHaveTextContent('easy-brain was not found on the PATH')
    expect(screen.queryByRole('button', { name: /^Forget/ })).toBeNull()
  })

  it('with no brain chat running every record act works and none of them starts the chat', async () => {
    const server = await serve(LISTS, brain({ chat_runs: false }))
    await open('Memory')
    await press('Open a.md')
    await open('Learned')
    await press('Accept L1')
    await confirm('Accept')
    expect(server.posts().map(([p]) => p)).toEqual(['/api/brain/run', '/api/brain/run'])
    expect(server.f.mock.calls.some(([p]) => p === '/api/brain/chat')).toBe(false)
  })
})

describe('settings (T186, FR-161)', () => {
  const SETTINGS = {
    status: 'ok',
    profile: '/h/.claude-b (config.json)',
    profiles: [
      { name: 'claude', path: '/h/.claude', brain: false },
      { name: 'claude-b', path: '/h/.claude-b', brain: true },
    ],
    notices: 'off',
    loop_minutes: 10,
    remote_control: 'on',
    timer: { state: 'on', every: 10 },
  }
  const DID = { ok: true, lines: ['done'], cut: false, hidden: false }
  let late = 0
  beforeEach(() => {
    vi.spyOn(performance, 'now').mockImplementation(() => late)
  })
  afterEach(() => vi.mocked(performance.now).mockRestore())

  /** A server: `GET /api/brain/settings` answers `server.settings`, `/api/brain/next` nothing ready, a `POST` `server.post(body)`. */
  const serve = async (settings = SETTINGS, body = brain(), post = () => reply(DID)) => {
    const server = { settings, body, post }
    const f = vi.fn(async (path, options) => {
      if (options?.method === 'POST') return server.post(JSON.parse(options.body))
      if (path === '/api/brain/settings') return reply(server.settings)
      if (path === '/api/brain/next') return reply({ status: 'ok', ready: [], held: [], lost: [], errors: [], unread: 0, cut: false })
      return reply(server.body)
    })
    vi.stubGlobal('fetch', f)
    server.f = f
    server.posts = () => f.mock.calls.filter(([, o]) => o?.method === 'POST').map(([path, { body: b }]) => [path, JSON.parse(b)])
    server.reads = () => f.mock.calls.filter(([p]) => p === '/api/brain/settings').length
    render(<BrainView onOpenSession={vi.fn()} />)
    await screen.findByRole('heading', { level: 1, name: 'Brain' })
    await act(async () => {})
    return server
  }
  const card = () => screen.getByRole('region', { name: 'Settings' })
  const open = async () => {
    const toggle = within(card()).getByRole('button', { name: /settings$/ })
    await act(async () => fireEvent.click(toggle))
    expect(toggle).toHaveAttribute('aria-expanded', 'true')
  }
  /** The row of `name`: its heading's group. */
  const row = (name) => screen.getByRole('heading', { level: 3, name }).closest('.brain-setting')
  const button = (name) => screen.getByRole('button', { name })
  const press = (name) => act(async () => fireEvent.click(button(name)))
  const confirm = (name) => {
    late += 1000
    return press(name)
  }

  it('reads nothing until opened; then one row per setting with its state', async () => {
    const server = await serve()
    expect(server.reads()).toBe(0)
    await open()
    expect(server.reads()).toBe(1)
    const heads = within(card()).getAllByRole('heading', { level: 3 }).map((h) => h.textContent)
    expect(heads).toEqual(['Profile', 'Repos', 'Brain folder', 'Desktop notices', 'Claude Desktop', 'Loop interval', 'Remote Control', 'Timer'])
    expect(row('Profile')).toHaveTextContent('/h/.claude-b (config.json)')
    expect(row('Repos')).toHaveTextContent('easy-kit')
    expect(row('Desktop notices')).toHaveTextContent('Notices: off')
    expect(row('Loop interval')).toHaveTextContent('Every 10 min')
    expect(row('Loop interval')).toHaveTextContent('The chat uses it from its next start.')
    expect(row('Remote Control')).toHaveTextContent('Remote Control: on')
    expect(row('Remote Control')).toHaveTextContent('The chat uses it from its next start.')
    expect(row('Timer')).toHaveTextContent('Loop runs as code: on, every 10 min')
  })

  it('Use profile asks carefully, names the command, runs it and reads the settings again', async () => {
    const server = await serve()
    await open()
    fireEvent.change(within(row('Profile')).getByRole('combobox', { name: 'Profile to use' }), { target: { value: 'claude' } })
    await press('Use')
    const ask = screen.getByRole('group', { name: 'Use profile claude?' })
    expect(ask).toHaveTextContent('easy-brain profile -- claude')
    await press('Use profile') // too soon: the careful box takes no click yet
    expect(server.posts()).toEqual([])
    await confirm('Use profile')
    expect(server.posts()).toEqual([['/api/brain/run', { act: 'profile', name: 'claude', confirmed: true }]])
    expect(within(row('Profile')).getByRole('status')).toHaveTextContent('done')
    expect(server.reads()).toBe(2)
  })

  it('the brain profile cannot be chosen again, and an unknown list says so', async () => {
    await serve({ ...SETTINGS, profiles: 'unknown', profile: 'unknown' })
    await open()
    expect(row('Profile')).toHaveTextContent('Profile: unknown')
    expect(row('Profile')).toHaveTextContent('easy-brain profile --list did not answer.')
    expect(within(row('Profile')).queryByRole('button', { name: 'Use' })).toBeNull()
  })

  it('init --update, MCP install and timer remove ask carefully; init and timer install ask plainly', async () => {
    const server = await serve()
    await open()
    await press('Update the chat’s instructions')
    expect(screen.getByRole('group', { name: 'Update the chat’s instructions?' })).toHaveTextContent('easy-brain init --update')
    await press('Update')
    expect(server.posts()).toEqual([])
    await confirm('Update')
    await press('Install the MCP server')
    expect(screen.getByRole('group', { name: 'Install the MCP server in Claude Desktop?' })).toHaveTextContent('Quit Claude Desktop first')
    await press('Install')
    expect(server.posts()).toHaveLength(1)
    await confirm('Install')
    await press('Turn off the loop as code')
    expect(screen.getByRole('group', { name: 'Stop running the loop as code?' })).toHaveTextContent('easy-brain timer remove')
    await press('Turn off')
    expect(server.posts()).toHaveLength(2)
    await confirm('Turn off')
    await press('Set up')
    expect(screen.getByRole('group', { name: 'Set up the brain folder?' })).toHaveTextContent('easy-brain init')
    await press('Do it')
    expect(server.posts().map(([, b]) => b)).toEqual([
      { act: 'init_update', confirmed: true },
      { act: 'mcp_install', confirmed: true },
      { act: 'timer', on: false, confirmed: true },
      { act: 'init', confirmed: true },
    ])
  })

  it('notices, loop interval and Remote Control each ask, then run their one command', async () => {
    const server = await serve()
    await open()
    await press('Turn notices on')
    expect(screen.getByRole('group', { name: 'Turn desktop notices on?' })).toHaveTextContent('easy-brain notify on')
    await press('Do it')
    fireEvent.change(within(row('Loop interval')).getByRole('combobox', { name: 'Minutes' }), { target: { value: '2' } })
    await press('Set')
    const ask = screen.getByRole('group', { name: 'Loop every 2 minutes?' })
    expect(ask).toHaveTextContent('easy-brain loop 2')
    expect(ask).toHaveTextContent('The chat uses it from its next start')
    await press('Do it')
    await press('Turn Remote Control off')
    expect(screen.getByRole('group', { name: 'Turn Remote Control off?' })).toHaveTextContent('easy-brain remote-control off')
    await press('Do it')
    expect(server.posts().map(([, b]) => b)).toEqual([
      { act: 'notify', on: true, confirmed: true },
      { act: 'loop', minutes: 2, confirmed: true },
      { act: 'remote_control', on: false, confirmed: true },
    ])
  })

  it.each([
    [{ state: 'off', every: null }, 'Loop runs as code: off', 'Turn on the loop as code', false],
    [{ state: 'unavailable', every: null }, 'Loop runs as code: not available — update easy-brain', 'Turn on the loop as code', true],
    [{ state: 'unknown', every: null }, 'Loop runs as code: unknown', null, true],
  ])('the timer %o reads "%s"', async (timer, text, name, off) => {
    const server = await serve({ ...SETTINGS, timer })
    await open()
    expect(row('Timer')).toHaveTextContent(text)
    if (name) expect(button(name)).toHaveProperty('disabled', off)
    if (timer.state === 'unavailable') expect(row('Timer')).toHaveTextContent('This easy-brain has no timer: update easy-brain.')
    if (timer.state === 'off') {
      await press(name)
      expect(screen.getByRole('group', { name: 'Run the loop as code?' })).toHaveTextContent('easy-brain timer install')
      await press('Turn on')
      expect(server.posts()).toEqual([['/api/brain/run', { act: 'timer', on: true, confirmed: true }]])
    }
  })

  it('Register a repo asks with the path, and easy-brain’s refusal shows under it', async () => {
    const no = { ok: false, lines: ['/srv/x y: not the main checkout of a git repo'], cut: false, hidden: false }
    const server = await serve(SETTINGS, brain(), () => reply(no))
    await open()
    expect(button('Register')).toBeDisabled()
    fireEvent.change(within(row('Repos')).getByRole('textbox', { name: 'Folder of the repo' }), { target: { value: '/srv/x y' } })
    await press('Register')
    expect(screen.getByRole('group', { name: 'Register /srv/x y?' })).toHaveTextContent('easy-brain repo add -- /srv/x y')
    await press('Do it')
    expect(server.posts()).toEqual([['/api/brain/run', { act: 'repo_add', path: '/srv/x y', confirmed: true }]])
    expect(within(row('Repos')).getByRole('status')).toHaveTextContent('easy-brain did not do it: /srv/x y: not the main checkout of a git repo')
  })

  it('Register a repo on an empty ticket list opens Settings at the folder field', async () => {
    await serve()
    await press('Register a repo')
    const field = within(row('Repos')).getByRole('textbox', { name: 'Folder of the repo' })
    expect(document.activeElement).toBe(field)
  })

  it('with no program each row says so and no button acts', async () => {
    await serve({ status: 'no_program' }, brain({ program: false }))
    await open()
    expect(card()).toHaveTextContent('easy-brain was not found')
    expect(within(card()).queryByRole('heading', { level: 3 })).toBeNull()
  })

  it('no settings control starts or stops the brain chat', async () => {
    const server = await serve(SETTINGS, brain({ chat_runs: true }))
    await open()
    await press('Turn Remote Control off')
    await press('Do it')
    fireEvent.change(within(row('Loop interval')).getByRole('combobox', { name: 'Minutes' }), { target: { value: '5' } })
    await press('Set')
    await press('Do it')
    expect(server.posts().map(([p]) => p)).toEqual(['/api/brain/run', '/api/brain/run'])
    expect(server.f.mock.calls.some(([p]) => p === '/api/brain/chat')).toBe(false)
  })

  it('first run: the not-set-up screen offers Set up the brain folder, runs easy-brain init and reads the tab again', async () => {
    const none = { status: 'missing' }
    const server = await serve(SETTINGS, { folder: 'missing', program: true, config: none, loop: none, checkpoint: none, restarts: none })
    const reads = server.f.mock.calls.filter(([p]) => p === '/api/brain').length
    await press('Set up the brain folder')
    expect(screen.getByRole('group', { name: 'Set up the brain folder?' })).toHaveTextContent('easy-brain init')
    server.body = brain()
    await press('Do it')
    expect(server.posts()).toEqual([['/api/brain/run', { act: 'init', confirmed: true }]])
    await act(async () => {})
    expect(server.f.mock.calls.filter(([p]) => p === '/api/brain').length).toBeGreaterThan(reads)
    expect(await screen.findByRole('region', { name: 'Settings' })).toBeInTheDocument()
  })

  it('first run with no program: the button is off with the reason', async () => {
    const none = { status: 'missing' }
    await serve(SETTINGS, { folder: 'missing', program: false, config: none, loop: none, checkpoint: none, restarts: none })
    expect(button('Set up the brain folder')).toBeDisabled()
    expect(screen.getByText(/easy-brain was not found/)).toBeInTheDocument()
  })
})
