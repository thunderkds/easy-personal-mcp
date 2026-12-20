import { act, fireEvent, render, screen, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import BrainView from './BrainView.jsx'

// T188: the chat box of the Brain page takes slash commands. A command only does what a button of the tab does, through the same requests, or
// shows what the tab has read. An action asks first, as its button does.
const minutesAgo = (n) => new Date(Date.now() - n * 60_000 - 1000).toISOString()
const question = (over = {}) => ({
  id: 'Q7', hash: 'aaaaaaaaaaaaaaaa', repo: 'kit', ticket: 'T1', since: minutesAgo(5), state: 'open', hidden: false, owner_only: false, permission: false,
  question: 'Merge T1 after review and verify?', options: [{ n: 1, text: 'Wait' }, { n: 2, text: 'Merge it' }], recommended: 2, command: null, exact: false, answer: null, ...over,
})
const win = (over = {}) => ({ name: 'kit/T1', repo: 'kit', ticket: 'T1', branch: 'T1-fix', uncommitted: 3, state: 'running', started: 1_800_000_000, ...over })
const brain = (over = {}) => ({
  folder: 'ok',
  program: true,
  chat: null,
  chat_runs: true,
  config: { status: 'ok', state: 'on', repos: ['kit', 'mcp'], repos_total: 2 },
  loop: { status: 'ok', at: minutesAgo(3), stopped: false, running: 1, waiting: 0, every: 300 },
  checkpoint: {
    status: 'ok',
    at: minutesAgo(45),
    report: { text: String.raw`kit: started T1\nmcp: waiting for the owner: key?`, lines: null, cut: false, hidden: false },
    windows: [win(), win({ name: 'mcp/T9', repo: 'mcp', ticket: 'T9', branch: null, uncommitted: null, state: 'stopped' })],
    windows_total: 2,
  },
  restarts: { status: 'ok', lines: [{ at: minutesAgo(130), window: 'kit/T1', how: 'resume' }] },
  requests: { status: 'ok', list: [{ id: 'R7', status: 'ok', at: minutesAgo(2), state: 'done', text: 'Start T40', answer: 'Started T40', done_at: minutesAgo(1) }], total: 1 },
  questions: { status: 'ok', list: [question()], open: 1, unread: 0 },
  ...over,
})
const NEXT = { status: 'ok', ready: [{ priority: 1, repo: 'kit', id: 'T12', title: 'Fix the thing' }], held: [{ repo: 'kit', id: 'T13', title: 'x', why: 'waits for T12' }], lost: [], errors: [], unread: 0, cut: false }
const json = (body, status = 200) => ({ ok: status < 400, status, json: async () => body })

/** A server: `GET /api/brain`, `GET /api/brain/next`, and every POST answered by `post(path, body)`; `posts()` lists them. */
function serve(data = brain(), post = () => json({ ok: true, lines: ['done line'], cut: false, hidden: false, state: 'off', runs: false })) {
  const f = vi.fn(async (path, options) => {
    if (options?.method === 'POST') return post(path, JSON.parse(options.body))
    return json(path === '/api/brain/next' ? NEXT : data)
  })
  vi.stubGlobal('fetch', f)
  f.posts = () => f.mock.calls.filter(([, options]) => options?.method === 'POST').map(([path, options]) => [path, JSON.parse(options.body)])
  return f
}
const open = async (...args) => {
  const f = serve(...args)
  render(<BrainView />)
  await screen.findByRole('region', { name: 'Brain' })
  return f
}
const box = () => screen.getByRole('textbox', { name: 'Request to the brain' })
const chat = () => screen.getByRole('log', { name: 'Conversation with the brain' })
const type = (value) => fireEvent.change(box(), { target: { value } })
const key = (name, init = {}) => act(async () => fireEvent.keyDown(box(), { key: name, ...init }))
const run = async (text) => {
  type(text)
  await key('Enter')
}
const press = (name) => act(async () => fireEvent.click(screen.getByRole('button', { name })))
const said = () => within(chat()).getAllByText((_, el) => el.matches('[data-item^="command b"]')).at(-1)

beforeEach(() => {
  window.location.hash = '#secret-token'
})
afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

describe('the box and its command list', () => {
  it('says what it takes, and shows four hint buttons', async () => {
    await open()
    expect(box()).toHaveAttribute('placeholder', 'Ask the brain, or type / for commands')
    const hints = [...document.querySelectorAll('.brain-hint')].map((b) => b.textContent)
    expect(hints).toEqual(['/status', '/next', '/report', '/help'])
  })

  it('"/" opens the list of all 17 commands with their help; text that is no command opens none', async () => {
    await open()
    expect(screen.queryByRole('listbox', { name: 'Commands' })).toBeNull()
    type('/')
    const list = screen.getByRole('listbox', { name: 'Commands' })
    expect(within(list).getAllByRole('option').map((o) => o.querySelector('code').textContent)).toEqual([
      '/status', '/next', '/start', '/read', '/send', '/questions', '/answer', '/stop', '/off', '/on', '/notify', '/chat', '/requests', '/report', '/restarts', '/help', '/clear',
    ])
    expect(within(list).getAllByRole('option')[0]).toHaveTextContent('brain, slots, loop, chat and every window')
    type('/status now')
    expect(screen.queryByRole('listbox')).toBeNull() // once there is an argument, the list is done
    type('hello')
    expect(screen.queryByRole('listbox')).toBeNull()
  })

  it('"/re" lists /read, /report, /requests and /restarts', async () => {
    await open()
    type('/re')
    const names = within(screen.getByRole('listbox', { name: 'Commands' })).getAllByRole('option').map((o) => o.querySelector('code').textContent)
    expect(names).toEqual(['/read', '/requests', '/report', '/restarts'])
  })

  it('a click picks a command into the box', async () => {
    await open()
    type('/re')
    fireEvent.click(within(screen.getByRole('listbox')).getByRole('option', { name: /\/restarts/ }))
    expect(box()).toHaveValue('/restarts ')
    expect(screen.queryByRole('listbox')).toBeNull()
  })

  it('the arrow keys move over the list, Enter picks the one they are on, and a second Enter runs it', async () => {
    await open()
    type('/s')
    await key('ArrowDown')
    expect(screen.getAllByRole('option').map((o) => o.getAttribute('aria-selected'))).toEqual(['true', 'false', 'false', 'false']) // /status, /start, /send, /stop
    await key('ArrowDown')
    await key('ArrowUp')
    await key('ArrowUp')
    expect(screen.getAllByRole('option').map((o) => o.getAttribute('aria-selected'))).toEqual(['false', 'false', 'false', 'true']) // up from the first wraps to the last
    await key('Enter')
    expect(box()).toHaveValue('/stop ')
  })

  it('Enter with no command chosen runs what is typed; Tab picks the first; Escape clears', async () => {
    await open()
    await run('/status')
    expect(said()).toHaveTextContent('brain: on')
    type('/n')
    await key('Tab')
    expect(box()).toHaveValue('/next ')
    type('/h')
    await key('Escape')
    expect(box()).toHaveValue('')
  })

  it('a hint button runs its command', async () => {
    await open()
    await press('/help')
    expect(said()).toHaveTextContent('/restarts')
  })
})

describe('commands that show what the tab has read', () => {
  it('/status: the brain, slots, loop, chat and every window, as a brain message after the owner command', async () => {
    await open()
    await run('/status')
    const items = [...chat().querySelectorAll('[data-item^="command"]')]
    expect(items.map((li) => li.dataset.item)).toEqual(['command u', 'command b'])
    expect(items[0]).toHaveTextContent('you')
    expect(items[1]).toHaveTextContent('brain')
    const text = items[1].querySelector('pre').textContent
    expect(text).toContain('brain: on')
    expect(text).toContain('slots: 1 in use')
    expect(text).toContain('chat: running')
    expect(text).toMatch(/kit\/T1\s+running\s+T1-fix · 3 uncommitted/)
    expect(text).toMatch(/mcp\/T9\s+stopped\s+no branch · unknown uncommitted/)
    expect(box()).toHaveValue('')
  })

  it('/next: the rows of easy-brain next, the held and lost ones', async () => {
    const f = await open()
    await run('/next')
    await vi.waitFor(() => expect(said()).toHaveTextContent('T12 Fix the thing · P1'))
    expect(said()).toHaveTextContent('held: kit T13 (waits for T12) · lost: none')
    expect(f.posts()).toEqual([])
  })

  it('/questions: each open question with its numbered options; /answer names them', async () => {
    await open()
    await run('/questions')
    expect(said()).toHaveTextContent('Q7 Merge T1 after review and verify?')
    expect(said()).toHaveTextContent('2) Merge it (recommended)')
    expect(said()).toHaveTextContent('Answer with /answer <id> <n>.')
  })

  it('/requests: each request with its state and its answer', async () => {
    await open()
    await run('/requests')
    expect(said()).toHaveTextContent('R7')
    expect(said()).toHaveTextContent('Start T40 · done')
    expect(said()).toHaveTextContent('answer: Started T40')
  })

  it('/report: the whole last report, line breaks as lines', async () => {
    await open()
    await run('/report')
    const pre = said().querySelector('pre')
    expect(pre.textContent).toBe('kit: started T1\nmcp: waiting for the owner: key?')
    expect(said()).toHaveTextContent('Last report, written 45 min ago')
  })

  it('/restarts: the last restarts and the registered repos', async () => {
    await open()
    await run('/restarts')
    expect(said()).toHaveTextContent('kit/T1 session resumed')
    expect(said()).toHaveTextContent('Registered repos (2): kit, mcp')
  })

  it('/read <repo>/<ID>: state and files of a window; a name that matches none says so', async () => {
    await open()
    await run('/read kit/T1')
    expect(said().querySelector('pre').textContent).toContain('branch: T1-fix')
    expect(said().querySelector('pre').textContent).toContain('uncommitted files: 3')
    await run('/read nothing/T5')
    expect(said()).toHaveTextContent('No window matches nothing/T5')
  })

  it('a window of the card Windows is /read of it', async () => {
    await open()
    await press('Read kit/T1')
    expect(chat().querySelector('[data-item="command u"]')).toHaveTextContent('/read kit/T1')
    expect(said().querySelector('pre').textContent).toContain('state: running')
  })

  it('/help lists the commands, and an unknown one points to it', async () => {
    await open()
    await run('/help')
    expect(said().querySelector('pre').textContent.split('\n')).toHaveLength(17)
    await run('/frobnicate')
    expect(said()).toHaveTextContent('Unknown command /frobnicate. Try /help.')
  })

  it('/clear clears the command output and never the requests', async () => {
    await open()
    await run('/status')
    expect(chat().querySelectorAll('[data-item^="command"]')).toHaveLength(2)
    await run('/clear')
    expect(chat().querySelectorAll('[data-item^="command"]')).toHaveLength(0)
    expect(chat().querySelector('[data-item="request R7"]')).not.toBeNull()
  })
})

describe('commands that act ask first, and then make the one request the tab already makes', () => {
  const ask = (name) => screen.getByRole('group', { name })
  const soon = () => act(async () => { await new Promise((r) => setTimeout(r, 750)) }) // a careful step takes no click so soon after it opened

  it('/off asks as Pause does; Cancel sends nothing', async () => {
    const f = await open()
    await run('/off')
    expect(ask('Pause the brain?')).toHaveTextContent('easy-brain stops starting and sending work until you press Resume.')
    expect(screen.getByRole('heading', { name: 'Pause the brain?' })).toHaveFocus()
    await act(async () => fireEvent.click(within(ask('Pause the brain?')).getByRole('button', { name: 'Cancel' })))
    expect(f.posts()).toEqual([])
    expect(screen.queryByRole('group', { name: 'Pause the brain?' })).toBeNull()
  })

  it('/off, then Pause: one confirmed call to /api/brain/state', async () => {
    const f = await open(brain(), () => json({ state: 'off' }))
    await run('/off')
    await act(async () => fireEvent.click(within(ask('Pause the brain?')).getByRole('button', { name: 'Pause' })))
    expect(f.posts()).toEqual([['/api/brain/state', { on: false, confirmed: true }]])
    expect(said()).toHaveTextContent('brain: off.')
  })

  it('/on says when the brain is already on', async () => {
    const f = await open()
    await run('/on')
    expect(said()).toHaveTextContent('brain: already on.')
    expect(f.posts()).toEqual([])
  })

  it('/chat stop asks, then calls /api/brain/chat; /chat start says it already runs', async () => {
    const f = await open(brain(), () => json({ runs: false }))
    await run('/chat start')
    expect(said()).toHaveTextContent('The brain chat already runs.')
    await run('/chat stop')
    await soon()
    await act(async () => fireEvent.click(within(ask('Stop the brain chat?')).getByRole('button', { name: 'Stop chat' })))
    expect(f.posts()).toEqual([['/api/brain/chat', { run: false, confirmed: true }]])
  })

  it('/notify off asks with the command it runs, then calls the run route', async () => {
    const f = await open()
    await run('/notify off')
    expect(ask('Turn desktop notices off?')).toHaveTextContent('easy-brain notify off')
    await act(async () => fireEvent.click(within(ask('Turn desktop notices off?')).getByRole('button', { name: 'Do it' })))
    expect(f.posts()).toEqual([['/api/brain/run', { act: 'notify', on: false, confirmed: true }]])
    expect(said()).toHaveTextContent('easy-brain did it.')
    expect(said()).toHaveTextContent('done line')
  })

  it('/stop <window> asks with what it costs, then stops that window', async () => {
    const f = await open(brain(), () => json({ state: 'stopped' }))
    await run('/stop kit/T1')
    const group = ask('Stop kit/T1?')
    expect(group).toHaveTextContent('Uncommitted files: 3')
    await soon()
    await act(async () => fireEvent.click(within(group).getByRole('button', { name: 'Stop' })))
    expect(f.posts()).toEqual([['/api/brain/window', { window: 'kit/T1', started: 1_800_000_000, run: false, confirmed: true }]])
  })

  it('/stop of a window that is already stopped sends nothing', async () => {
    const f = await open()
    await run('/stop mcp/T9')
    expect(said()).toHaveTextContent('mcp/T9 is stopped by you: there is nothing to stop.')
    expect(f.posts()).toEqual([])
  })

  it('/start of a stopped window resumes it, after asking', async () => {
    const f = await open(brain(), () => json({ state: 'running' }))
    await run('/start mcp/T9')
    await soon()
    await act(async () => fireEvent.click(within(ask('Start mcp/T9?')).getByRole('button', { name: 'Start' })))
    expect(f.posts()).toEqual([['/api/brain/window', { window: 'mcp/T9', started: 1_800_000_000, run: true, confirmed: true }]])
  })

  it('/start <repo> --ticket <ID> asks with the command, then runs start', async () => {
    const f = await open()
    await run('/start kit --ticket T12')
    expect(ask('Start T12 in kit?')).toHaveTextContent('easy-brain start --ticket=T12 -- kit')
    await soon()
    await act(async () => fireEvent.click(within(ask('Start T12 in kit?')).getByRole('button', { name: 'Do it' })))
    expect(f.posts()).toEqual([['/api/brain/run', { act: 'start', repo: 'kit', ticket: 'T12', confirmed: true }]])
  })

  it('/start T12 finds its repo in the ready list; one that is not ready is refused', async () => {
    const f = await open()
    await run('/start T12')
    await vi.waitFor(() => expect(ask('Start T12 in kit?')).toBeInTheDocument())
    await run('/start T99')
    await vi.waitFor(() => expect(said()).toHaveTextContent('Refused: that ticket is not ready on any board. /next lists the ready ones.'))
    expect(f.posts()).toEqual([])
  })

  it('/send <window> <text> shows the whole text in its confirm step, then sends it', async () => {
    const f = await open()
    await run('/send kit/T1 run the tests please')
    const group = ask('Send this text to kit/T1?')
    expect(group).toHaveTextContent('run the tests please')
    await act(async () => {
      await new Promise((r) => setTimeout(r, 750)) // a send takes no click so soon after its step opened
    })
    await act(async () => fireEvent.click(within(group).getByRole('button', { name: 'Send text' })))
    expect(f.posts()).toEqual([['/api/brain/run', { act: 'send', repo: 'kit', ticket: 'T1', text: 'run the tests please', confirmed: true }]])
  })

  it('/answer <id> <n> asks, then sends that option for that content', async () => {
    const f = await open()
    await run('/answer Q7 2')
    const group = ask('Send this answer to Q7?')
    expect(group).toHaveTextContent('Merge it')
    await act(async () => {
      await new Promise((r) => setTimeout(r, 750))
    })
    await act(async () => fireEvent.click(within(group).getByRole('button', { name: 'Send' })))
    expect(f.posts()).toEqual([['/api/brain/answer', { id: 'Q7', hash: 'aaaaaaaaaaaaaaaa', option: 2, confirmed: true }]])
    expect(said()).toHaveTextContent('Sent, the brain acts on it.')
  })

  it('/answer refuses an owner-only question, an unknown option and an unknown id; nothing is sent', async () => {
    const f = await open(brain({ questions: { status: 'ok', list: [question(), question({ id: 'Q8', owner_only: true })], open: 2, unread: 0 } }))
    await run('/answer Q8 1')
    expect(said()).toHaveTextContent('Q8 is owner only')
    await run('/answer Q7 5')
    expect(said()).toHaveTextContent('Option 5 is not on Q7. It has 1, 2.')
    await run('/answer Q1 1')
    expect(said()).toHaveTextContent('No open question Q1')
    expect(f.posts()).toEqual([])
  })
})

describe('plain text', () => {
  it('is sent as a request, as before; a follow-up still names its request', async () => {
    const f = await open(brain(), () => json({ id: 'R8' }))
    await run('Start T40 when a slot is free')
    expect(f.posts()).toEqual([['/api/brain/request', { text: 'Start T40 when a slot is free', confirmed: true }]])
    expect(chat().querySelectorAll('[data-item^="command"]')).toHaveLength(0)
  })
})
