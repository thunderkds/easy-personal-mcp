import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { act, fireEvent, render, screen, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import BrainView from './BrainView.jsx'
import { localTime } from './format.js'

const minutesAgo = (n) => new Date(Date.now() - n * 60_000 - 1000).toISOString()
const brain = (over = {}) => ({
  folder: 'ok',
  program: true,
  config: { status: 'ok', state: 'on', repos: ['easy-kit', 'easy-personal-mcp'], repos_total: 2 },
  loop: { status: 'ok', at: minutesAgo(3), stopped: false, running: 2, waiting: 4 },
  checkpoint: {
    status: 'ok',
    at: minutesAgo(45),
    report: { text: 'kit: started T1\nmcp: waiting for the owner: a <b>key</b>', cut: false, hidden: false },
    windows: [
      { name: 'kit/T1', repo: 'kit', ticket: 'T1', branch: 'T1-fix', uncommitted: 3, state: 'running' },
      { name: 'mcp', repo: 'mcp', ticket: null, branch: null, uncommitted: null, state: 'lost' },
    ],
    windows_total: 2,
  },
  restarts: { status: 'ok', lines: [{ at: minutesAgo(130), window: 'kit/T1', how: 'resume' }, { at: minutesAgo(200), window: 'mcp', how: 'other' }] },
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

  it('draws the report as text only, in one piece', async () => {
    await show()
    const text = document.querySelector('.brain-report')
    expect(text.textContent).toBe('kit: started T1\nmcp: waiting for the owner: a <b>key</b>')
    expect(text.children).toHaveLength(0)
  })

  it('a long report can be scrolled with the keyboard', async () => {
    await show()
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
      checkpoint: { ...base.checkpoint, report: { text: 'x', cut: true, hidden: false }, windows_total: 101 },
      restarts: { status: 'ok', lines: [] },
    }))
    expect(await region('Last report')).toHaveTextContent('Cut: only the first 4,000 characters are shown.')
    expect(await region('Windows')).toHaveTextContent('The first 2 of 101 are shown.')
    expect(await region('Registered repos')).toHaveTextContent('The first 2 of 150 are shown.')
    expect(await region('Last 10 restarts')).toHaveTextContent('No restart yet.')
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
    await show(brain({ checkpoint: { ...base.checkpoint, report: { text: null, cut: false, hidden: true } } }))
    expect(screen.getByText('Report hidden: it looks like it holds a secret')).toBeInTheDocument()
    expect(document.querySelector('.brain-report')).toBeNull()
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
