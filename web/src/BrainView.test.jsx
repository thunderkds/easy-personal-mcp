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
  ...over,
})
const reply = (body) => ({ ok: true, status: 200, json: async () => body })

function stub(body = brain()) {
  const f = vi.fn(async () => reply(body))
  vi.stubGlobal('fetch', f)
  return f
}
const region = (name) => screen.findByRole('region', { name })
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
const items = () => texts(needs().querySelectorAll('li'))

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
    expect(await region('Brain')).toHaveTextContent('On')
    expect(f).toHaveBeenCalledWith('/api/brain', { headers: { 'X-Dashboard-Token': 'secret-token' } })
    const loop = await region('Loop')
    expect(loop).toHaveTextContent('Loop running')
    expect(loop).toHaveTextContent('Last turn 3 min ago')
    expect(loop).toHaveTextContent('2 running windows')
    expect(await region('Waiting for you')).toHaveTextContent('4')
    expect(await region('Last report')).toHaveTextContent('Written 45 min ago')
    const windows = await region('Windows')
    expect(windows).toHaveTextContent('As of 45 min ago')
    const rows = within(windows).getAllByRole('row').slice(1).map((r) => r.textContent)
    expect(rows).toEqual(['kit/T1runningT1-fix3', 'mcplostnoneunknown'])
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
    expect(labels(await first('Windows'))).toEqual(['Window', 'State', 'Branch', 'Uncommitted files'])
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
    expect(items()).toEqual([`b: ${q}`])
    expect(needs().compareDocumentPosition(document.querySelector('.brain-block'))).toBe(Node.DOCUMENT_POSITION_FOLLOWING)
    expect(screen.queryByText(/Nothing waits/)).toBeNull()
  })

  it('keeps the words of a part that stand before "waiting for the owner:"', async () => {
    await show(withReport({ text: 'a: x; T5 is waiting for the owner: merge; or not?' }))
    expect(blocks()).toEqual([['a', ['x', 'T5 is waiting for the owner: merge; or not?']]])
    expect(items()).toEqual(['a: T5 is waiting for the owner: merge; or not?'])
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
    expect(f).toHaveBeenCalledTimes(1)
    expect(document.querySelector('details')).toBe(details)
    expect(details.open).toBe(true)
  })

  it('draws markup and entities as their characters', async () => {
    await show()
    const part = 'waiting for the owner: a <b>key</b>; now &amp; here?'
    expect(blocks()[1]).toEqual(['easy-personal-mcp', [part]])
    expect(items()).toEqual([`easy-personal-mcp: ${part}`])
    expect(document.querySelector('.brain-block b, .brain-needs b')).toBeNull()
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
    expect(needs()).toBeNull()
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

  it('a waiting part of report_lines is listed from its own start, and its line stays whole', async () => {
    const lines = [`a: merged T1; ${q}`, 'c: waiting for the owner: s']
    await show(withReport({ text: 'x', lines }, { waiting: 2 }))
    expect(blocks()).toEqual([['a', [`merged T1; ${q}`]], [null, ['c: waiting for the owner: s']]])
    expect(items()).toEqual([`a: ${q}`, 'c: waiting for the owner: s'])
  })
})

describe('Needs you with no item', () => {
  const NOTHING = 'Nothing waits for you in this report.'

  it('says that nothing waits', async () => {
    await show(withReport({ text: 'a: x' }))
    expect(needs()).toHaveTextContent(NOTHING)
  })

  it('never says it when the report was cut', async () => {
    await show(withReport({ text: 'a: x', cut: true }))
    expect(needs()).toHaveTextContent('The report was cut, so something that waits for you can be missing here.')
    expect(needs()).not.toHaveTextContent(NOTHING)
  })

  it('also says that a list of a cut report can be short', async () => {
    await show(withReport({ text: 'a: waiting for the owner: p', cut: true }))
    expect(items()).toEqual(['a: waiting for the owner: p'])
    expect(needs()).toHaveTextContent('The report was cut, so something that waits for you can be missing here.')
  })

  it.each([
    ['the last turn counted one', 'a: x', 1],
    ['the text names one in other words', 'a: T5 waiting for the owner (merge)', 0],
    ['plain text names one', 'waiting for the owner: merge', 0],
  ])('never says it when %s', async (_, text, waiting) => {
    await show(withReport({ text }, { waiting }))
    expect(needs()).toHaveTextContent('Something may wait for you: read the full text.')
    expect(needs()).not.toHaveTextContent(NOTHING)
  })
})

describe('states of the brain', () => {
  it('says "Loop stopped" in words with the last time', async () => {
    const at = minutesAgo(25)
    await show(brain({ loop: { status: 'ok', at, stopped: true, running: null, waiting: 0 } }))
    const loop = await region('Loop')
    expect(loop).toHaveTextContent('Loop stopped')
    expect(loop).toHaveTextContent(`Last turn 25 min ago (${localTime(at)})`)
    expect(loop).not.toHaveTextContent('running')
    expect(await region('Waiting for you')).toHaveTextContent('0')
  })

  it('shows the switch off', async () => {
    await show(brain({ config: { status: 'ok', state: 'off', repos: [], repos_total: 0 } }))
    expect(await region('Brain')).toHaveTextContent('Off')
    expect(await region('Registered repos')).toHaveTextContent('No repo is registered.')
  })

  it('never reads a time ahead of the clock as fresh', async () => {
    const at = minutesAgo(-90)
    await show(brain({ loop: { status: 'ok', at, stopped: null, running: 1, waiting: 0 } }))
    const loop = await region('Loop')
    expect(loop).toHaveTextContent('Loop unknown')
    expect(loop).toHaveTextContent("ahead of this computer's clock")
    expect(loop).not.toHaveTextContent('just now')
  })

  it('hides a report that looks like it holds a secret, and nothing else', async () => {
    const base = brain()
    await show(brain({ checkpoint: { ...base.checkpoint, report: { text: null, lines: null, cut: false, hidden: true } } }))
    expect(screen.getByText('Report hidden: it looks like it holds a secret')).toBeInTheDocument()
    expect(document.querySelector('.brain-report')).toBeNull()
    expect(blocks()).toEqual([])
    expect(screen.queryByText('Needs you')).toBeNull()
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
    expect(await region('Loop')).toHaveTextContent('Loop running')
    expect(await region('Last 10 restarts')).toHaveTextContent('kit/T1')
    expect(await region('Registered repos')).toHaveTextContent('easy-kit')
  })

  it('the tiles say it too', async () => {
    await show(brain({ config: { status: 'unsupported' }, loop: { status: 'unreadable' } }))
    expect(await region('Brain')).toHaveTextContent('Not supported')
    expect(await region('Loop')).toHaveTextContent('Cannot be read')
    expect(await region('Waiting for you')).toHaveTextContent('Cannot be read')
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
    expect(f).toHaveBeenCalledTimes(1)
    await tick(29_000)
    expect(f).toHaveBeenCalledTimes(1)
    await tick(1_000)
    expect(f).toHaveBeenCalledTimes(2)
    await turn('hidden')
    await tick(120_000)
    expect(f).toHaveBeenCalledTimes(2)
    await turn('visible')
    expect(f).toHaveBeenCalledTimes(3)
    await tick(30_000)
    expect(f).toHaveBeenCalledTimes(4)
    unmount()
    await tick(60_000)
    await turn('visible')
    expect(f).toHaveBeenCalledTimes(4)
  })

  it('Refresh reads now, and the next read is 30 s later', async () => {
    const f = stub()
    render(<BrainView />)
    await region('Brain')
    await tick(20_000)
    f.mockResolvedValue(reply(brain({ config: { status: 'ok', state: 'off', repos: [], repos_total: 0 } })))
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Refresh' })))
    expect(f).toHaveBeenCalledTimes(2)
    expect(await region('Brain')).toHaveTextContent('Off')
    await tick(29_000)
    expect(f).toHaveBeenCalledTimes(2)
    await tick(1_000)
    expect(f).toHaveBeenCalledTimes(3)
  })

  it('says when it last read, also when nothing changed; a failed read does not count', async () => {
    const f = stub()
    const now = vi.spyOn(Date, 'now')
    const [first, second] = [Date.parse('2026-12-03T03:00:00Z'), Date.parse('2026-12-03T03:00:07Z')]
    now.mockReturnValue(first)
    render(<BrainView />)
    expect(await screen.findByText(`Last read ${localTime(first)}`)).toBeInTheDocument()
    now.mockReturnValue(second)
    const press = () => act(async () => fireEvent.click(screen.getByRole('button', { name: 'Refresh' })))
    await press()
    expect(screen.getByText(`Last read ${localTime(second)}`)).toBeInTheDocument()
    now.mockReturnValue(second + 60_000)
    f.mockResolvedValue({ ok: false, status: 500 })
    await press()
    expect(screen.getByRole('alert')).toBeInTheDocument()
    expect(screen.getByText(`Last read ${localTime(second)}`)).toBeInTheDocument()
  })

  it('a failed read says so and keeps the last good answer', async () => {
    const f = stub()
    render(<BrainView />)
    await region('Brain')
    f.mockResolvedValue({ ok: false, status: 500 })
    await tick(30_000)
    expect(screen.getByRole('alert')).toHaveTextContent('Could not load the brain: /api/brain failed with status 500. Below is the last good answer.')
    expect(await region('Brain')).toHaveTextContent('On')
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
    expect(f).toHaveBeenCalledTimes(1) // the read only
  })

  it('with no chat it says so and gives the command to copy; nothing runs', async () => {
    const f = stub()
    const writeText = vi.fn(async () => {})
    vi.stubGlobal('navigator', { clipboard: { writeText } })
    render(<BrainView onOpenSession={vi.fn()} />)
    expect(await screen.findByText('No brain chat seen in Live')).toBeInTheDocument()
    expect(button()).toBeNull()
    expect(screen.getByText('easy-brain chat')).toBeInTheDocument()
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Copy' })))
    expect(writeText.mock.calls).toEqual([['easy-brain chat']])
    expect(screen.getByText('Copied')).toBeInTheDocument()
    expect(f).toHaveBeenCalledTimes(1)
  })

  it('a blocked clipboard shows the command selected', async () => {
    vi.stubGlobal('navigator', { clipboard: { writeText: async () => Promise.reject(new Error('no')) } })
    await show()
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Copy' })))
    expect(screen.getByRole('textbox', { name: 'Command to copy' })).toHaveValue('easy-brain chat')
    expect(screen.getByRole('textbox', { name: 'Command to copy' })).toHaveFocus()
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
    server.gets = () => f.mock.calls.length - server.posts().length
    return server
  }
  const button = (name) => screen.getByRole('button', { name })
  const click = (name) => act(async () => fireEvent.click(button(name)))
  const open = async () => {
    render(<BrainView />)
    await screen.findByRole('region', { name: 'Brain' })
  }

  it.each([
    ['on', 'Turn the brain off', 'Turn off', false, 'Off'],
    ['off', 'Turn the brain on', 'Turn on', true, 'On'],
  ])('from %s: asks once, sends one confirmed call and shows the state that was read again', async (from, first, confirm, on, shown) => {
    const server = serve(({ on }) => {
      server.state = on ? 'on' : 'off'
      return reply({ state: server.state })
    }, from)
    await open()
    await click(first)
    expect(server.posts()).toHaveLength(0)
    const ask = screen.getByRole('group', { name: `${first}?` })
    expect(ask).toHaveTextContent(on ? 'easy-brain may start and send work again.' : 'easy-brain stops starting and sending work until you turn it on again.')
    expect(ask).toHaveTextContent('Sessions that are already running keep running.')
    expect(screen.getByRole('heading', { name: `${first}?` })).toHaveFocus()
    const gets = server.gets()
    await click(confirm)
    expect(server.posts()).toEqual([
      ['/api/brain/state', { method: 'POST', headers: { 'X-Dashboard-Token': 'secret-token', 'Content-Type': 'application/json' }, body: JSON.stringify({ on, confirmed: true }) }],
    ])
    expect(await region('Brain')).toHaveTextContent(shown)
    expect(server.gets()).toBe(gets + 1)
    expect(screen.queryByRole('group')).toBeNull()
    expect(button(on ? 'Turn the brain off' : 'Turn the brain on')).toHaveFocus()
  })

  it('Cancel sends nothing and gives the focus back', async () => {
    const server = serve()
    await open()
    await click('Turn the brain off')
    await click('Cancel')
    expect(server.posts()).toHaveLength(0)
    expect(screen.queryByRole('group')).toBeNull()
    expect(await region('Brain')).toHaveTextContent('On')
    expect(button('Turn the brain off')).toHaveFocus()
  })

  it('a failure is said in words and the page shows the state that is really there', async () => {
    const server = serve(() => failed(502, 'easy-brain ran, but its state did not change'))
    await open()
    await click('Turn the brain off')
    await click('Turn off')
    expect(screen.getByRole('alert')).toHaveTextContent('Could not turn the brain off: easy-brain ran, but its state did not change')
    expect(await region('Brain')).toHaveTextContent('On')
    // the next try starts clean; this time the run was stopped after it had changed the state
    server.post = () => {
      server.state = 'off'
      return failed(504, 'easy-brain did not finish in time and was stopped')
    }
    await click('Turn the brain off')
    expect(screen.queryByRole('alert')).toBeNull()
    await click('Turn off')
    expect(screen.getByRole('alert')).toHaveTextContent('did not finish in time')
    expect(await region('Brain')).toHaveTextContent('Off')
    expect(button('Turn the brain on')).toBeEnabled()
  })

  it('cannot be pressed twice while the call is open, and says that it works', async () => {
    let end
    const server = serve(() => new Promise((resolve) => (end = resolve)))
    await open()
    await click('Turn the brain off')
    await click('Turn off')
    expect(button('Turning off…')).toBeDisabled()
    expect(button('Cancel')).toBeDisabled()
    await click('Turning off…')
    expect(server.posts()).toHaveLength(1)
    server.state = 'off'
    await act(async () => end(reply({ state: 'off' })))
    expect(await region('Brain')).toHaveTextContent('Off')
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
    await click('Turn the brain off')
    await click('Turn off')
    await act(async () => late(reply(brain({ config: config('on') }))))
    expect(await region('Brain')).toHaveTextContent('Off')
  })

  it.each([
    ['no program', { program: false }, 'Turn the brain off', 'easy-brain was not found'],
    ['no config.json', { config: { status: 'missing' } }, 'Turn the brain on or off', 'easy-brain has not written config.json yet'],
    ['a newer config.json', { config: { status: 'unsupported' } }, 'Turn the brain on or off', 'config.json is in a newer format'],
    ['a damaged config.json', { config: { status: 'unreadable' } }, 'Turn the brain on or off', 'config.json is damaged'],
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
      [NAME_HIDDEN, 'running', 'T1-fix', '3'],
      ['kit/T1', 'running', NAME_HIDDEN, '3'],
      ['mcp', 'lost', 'none', 'unknown'],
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
  const button = () => screen.getByRole('button', { name: /^Send/ })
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

  it('stands between the tiles and the report, with one sentence while nothing was sent', async () => {
    await show()
    const card = await region('Requests')
    expect((await region('Waiting for you')).compareDocumentPosition(card)).toBe(Node.DOCUMENT_POSITION_FOLLOWING)
    expect(card.compareDocumentPosition(needs())).toBe(Node.DOCUMENT_POSITION_FOLLOWING)
    expect(card).toHaveTextContent('Nothing sent yet')
    expect(within(card).queryByRole('list')).toBeNull()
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
    expect(button()).toHaveTextContent('Sending…')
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
    expect(rows()[0]).toMatch(/^R9sent.*<b>x<\/b> &amp;$/)
    expect(rows()[1]).toMatch(/^R8picked up/)
    expect(rows()[2]).toMatch(/^R7done.*Start T40Answer: ?T40 is <i>started<\/i>$/)
    expect(document.querySelector('.brain-request b, .brain-request i')).toBeNull()
  })

  describe('why a request waits', () => {
    const PAUSED = 'The brain is paused: turn it on and it picks this up.'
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
    expect(rows()[0]).toMatch(/^R7done2 min ago/)
    expect(rows()[0]).toContain(`Text hidden: ${SECRET}. It was sent as typed.`)
    expect(rows()[0]).toContain('fine')
    expect(rows()[1]).toContain('Start T40')
    expect(rows()[1]).toContain(`Answer hidden: ${SECRET}`)
  })

  it('a bad file says so in its own row', async () => {
    await show(brain({ requests: { status: 'ok', total: 25, list: [{ id: 'R9', status: 'unreadable' }, { id: 'R8', status: 'unsupported' }, item()] } }))
    expect(rows()[0]).toContain('Cannot be read: requests/R9.json')
    expect(rows()[1]).toContain('Not supported: requests/R8.json')
    expect(rows()[2]).toContain('Start T40')
    expect(await region('Requests')).toHaveTextContent('The newest 3 of 25 are shown.')
  })

  it('a long text can be scrolled with the keyboard, a short one is no stop', async () => {
    await show(brain({ requests: listed(item({ text: 'x '.repeat(4_000) }), item({ id: 'R6' })) }))
    const long = screen.getByRole('region', { name: 'Text of R7' })
    expect(long).toHaveAttribute('tabindex', '0')
    expect(screen.queryByRole('region', { name: 'Text of R6' })).toBeNull()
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
    expect((await region('Requests')).textContent.includes('Nothing sent yet')).toBe(over.requests === undefined)
  })
})
