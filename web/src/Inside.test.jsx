import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import LiveView, { runningCount } from './LiveView.jsx'
import { fold, insideText } from './parents.js'
import { FakeEventSource, entryAssistant, liveRow, page, pastServer, snapshot, stream } from './test/liveStream.js'

// T196 (FR-167): the lists show main sessions; what a session started by itself is in the tree of its row, in Live and in Past.
const reply = (status, body) => ({ ok: status < 400, status, json: async () => body })
/** `pastServer` with the two routes of the tree. `agents`, `processes`: session id -> list. */
function treeServer({ agents = {}, processes = {}, ...rest } = {}) {
  const inner = pastServer({ pages: () => page([entryAssistant('hello')]), ...rest })
  const fn = async (url, init) => {
    const [, id, kind] = /sessions\/([^/]+)\/(agents|processes)$/.exec(new URL(String(url), 'http://127.0.0.1').pathname) ?? []
    if (!kind) return inner(url, init)
    const list = { agents, processes }[kind][id] ?? []
    return reply(200, { [kind]: list, total: list.length })
  }
  fn.reads = inner.reads
  return fn
}
let server
const serve = (state) => {
  server = treeServer(state)
  vi.stubGlobal('fetch', server)
}
beforeEach(() => {
  window.location.hash = '#secret-token'
  window.localStorage.clear()
  FakeEventSource.instances = []
  vi.stubGlobal('EventSource', FakeEventSource)
  serve({})
})
afterEach(() => {
  vi.unstubAllGlobals()
})

const at = (sec) => new Date(Date.now() - sec * 1000).toISOString()
const waiting = { state: 'waiting', tool: 'AskUserQuestion', count: null, is_sidechain: false, since: 't', questions: ['Which?'] }
const agent = (id, over = {}) => ({ id, type: 'reviewer', parent_call: 'toolu_1', depth: 1, finished: true, size: 1, modified: at(5), ...over })
const proc = (id, parent, over = {}) => ({ id, parent, project: 'wt-T007', command: '/verify', first: at(90), last: at(60), agents: 0, ...over })
const kid = (id, parent, over = {}) => liveRow(id, { parent_session: parent, finished: false, ...over })
/** The rows of the list, by id. */
const drawn = () => [...document.querySelectorAll('.live-session .live-id')].map((x) => x.textContent)
const row = (id, list = 'live') => document.getElementById(`${list}-row-${id}`)
const words = (id, list) => row(id, list).querySelector('.live-inside-count')?.textContent ?? null
const emit = (sessions) => stream().emit('snapshot', snapshot(sessions))
const mount = (sessions) => {
  const view = render(<LiveView />)
  emit(sessions)
  return view
}
const tree = (name) => screen.findByRole('list', { name: `Inside ${name}` })
/** The lines of a tree as `depth name | kind · state`. */
const lines = (ul) =>
  [...ul.querySelectorAll('.inside-line')].map((b) => {
    let depth = 0
    for (let up = b.closest('.inside-node').parentElement.closest('.inside-node'); up; up = up.parentElement.closest('.inside-node')) depth += 1
    return `${depth} ${b.querySelector('.inside-name').textContent} | ${b.querySelector('.inside-state').textContent}`
  })
const line = (ul, id) => [...ul.querySelectorAll('.inside-line')].find((b) => b.querySelector('.live-id').title === id)
const lastRead = () => `${server.reads().at(-1).path}${server.reads().at(-1).search}`

describe('fold', () => {
  const run = (pairs) => [...fold(pairs, (p) => p[0], (p) => p[1])].map(([e, kids]) => [e[0], ...kids.map((k) => k[0])].join('>'))
  it('puts everything a main session started in it, down to the last one', () => {
    expect(run([['x'], ['kid', 'mum'], ['grandkid', 'kid'], ['mum']])).toEqual(['x', 'mum>kid>grandkid'])
  })
  it('loses nothing: a parent that is not listed, a loop, a missing id', () => {
    expect(run([['kid', 'gone'], ['a', 'b'], ['b', 'a'], ['self', 'self'], [null, null], ['c', 'a']])).toEqual(['kid', 'a', 'b', 'self', '', 'c'])
  })
})

it('insideText counts the tree and says what runs; an empty or odd answer says nothing', () => {
  expect(insideText({ agents: 2, agents_running: 1, processes: 3 }, 1, 1)).toBe('5 inside · 2 running')
  expect(insideText({ agents: 0, agents_running: 0, processes: 1 })).toBe('1 inside')
  expect(insideText(null, 2, 1)).toBe('2 inside · 1 running') // the server has not counted yet
  for (const odd of [null, undefined, {}, { agents: '3', processes: -1 }]) expect(insideText(odd)).toBeNull()
})

it('a sub-process that is done is not counted as running, also when its main session is quiet', () => {
  const s = (id, over = {}) => ({ session_id: id, attention: [], last_ts: at(1), parent: null, finished: null, ...over })
  const all = [s('quiet', { last_ts: at(4000) }), s('runs', { parent: 'quiet', finished: false }), s('done', { parent: 'quiet', finished: true })]
  expect(runningCount({ windowS: 300, sessions: Object.fromEntries(all.map((x) => [x.session_id, x])) }, Date.now())).toBe(1)
})

describe('the Live list', () => {
  it('shows main sessions only, each with how much is inside and how much of it runs', () => {
    mount([
      kid('kid', 'mum', { last_ts: at(1) }),
      kid('done', 'mum', { finished: true }),
      liveRow('other', { last_ts: at(5) }),
      liveRow('mum', { last_ts: at(60), inside: { agents: 1, agents_running: 0, processes: 2 } }),
    ])
    expect(drawn()).toEqual(['mum', 'other']) // the newest record of the family places it
    expect(words('mum')).toBe('3 inside · 1 running')
    expect(row('mum').textContent).toContain('▸')
    expect(words('other')).toBeNull()
    expect(row('other').textContent).not.toContain('▸')
    expect(screen.queryByRole('list', { name: /^Inside/ })).toBeNull()
  })

  it('a click opens the conversation and unfolds the tree, one level further in for each level; another click closes both', async () => {
    serve({
      agents: { mum: [agent('a1')], kid: [agent('b1', { type: 'explorer', finished: false })] },
      processes: { mum: [proc('old', 'mum'), proc('kid', 'mum', { agents: 1 }), proc('deep', 'kid', { command: null })] },
    })
    mount([liveRow('mum', { name: 'my work', inside: { agents: 2, agents_running: 1, processes: 3 } }), kid('kid', 'mum')])
    fireEvent.click(row('mum'))
    const ul = await tree('my work')
    await waitFor(() =>
      expect(lines(ul)).toEqual([
        '0 reviewer | sub-agent · done',
        '0 wt-T007 /verify | sub-process · running',
        '1 explorer | sub-agent · running',
        '1 wt-T007 | sub-process · done',
        '0 wt-T007 /verify | sub-process · done',
      ]),
    )
    expect(await screen.findByText('hello')).toBeTruthy()
    expect(lastRead()).toContain('/mum/')
    fireEvent.click(row('mum'))
    expect(screen.queryByRole('list', { name: /^Inside/ })).toBeNull()
    expect(document.getElementById('live-panel')).toBeNull()
  })

  it('a line opens its own conversation: a running and a finished sub-process, a sub-agent; Back and the main row lead back', async () => {
    serve({ agents: { mum: [agent('a1')] }, processes: { mum: [proc('old', 'mum'), proc('kid', 'mum')] } })
    mount([liveRow('mum', { inside: { agents: 1, agents_running: 0, processes: 2 } }), kid('kid', 'mum')])
    fireEvent.click(row('mum'))
    const ul = await tree('alpha')
    await waitFor(() => expect(lines(ul)).toHaveLength(3))
    for (const [id, want] of [
      ['kid', /\/kid\/transcript/],
      ['old', /\/old\/transcript/],
      ['a1', /\/mum\/transcript.*agent=a1/],
    ]) {
      fireEvent.click(line(ul, id))
      await waitFor(() => expect(lastRead()).toMatch(want))
      expect(line(ul, id).getAttribute('aria-current')).toBe('true')
      expect(drawn()).toEqual(['mum'])
    }
    fireEvent.click(within(document.getElementById('live-panel')).getByRole('button', { name: 'Back to alpha' }))
    await waitFor(() => expect(lastRead()).toMatch(/\/mum\/transcript(?!.*agent)/))
    fireEvent.click(line(ul, 'old'))
    fireEvent.click(row('mum'))
    expect(document.getElementById('live-panel')).not.toBeNull()
    expect(ul.querySelector('[aria-current]')).toBeNull()
  })

  it('something inside that needs the owner shows on the closed row, brings it to the top and passes the Needs me filter', () => {
    mount([liveRow('new', { last_ts: at(1) }), liveRow('mum', { last_ts: at(90) }), kid('kid', 'mum', { attention: [waiting], last_ts: at(80) })])
    expect(drawn()).toEqual(['mum', 'new'])
    expect(within(row('mum')).getByText('inside: waiting for you: question')).toBeTruthy()
    expect(screen.getByText('1 session needs you')).toBeTruthy()
    fireEvent.click(screen.getByRole('button', { name: 'Needs me (1)' }))
    expect(drawn()).toEqual(['mum'])
  })

  it('one whose main session is not listed, or is filtered out, has its own row and says who started it', () => {
    const view = mount([kid('kid', 'abcdefgh-1111', { last_ts: at(1) }), kid('far', 'mum', { project: 'wt-1', last_ts: at(3) }), liveRow('mum', { project: 'beta', last_ts: at(2) })])
    expect(drawn()).toEqual(['kid', 'mum'])
    expect(row('kid').querySelector('.live-from').textContent).toBe('started by abcdefgh')
    view.unmount()
    window.localStorage.setItem('easy-personal-live-filters', JSON.stringify({ state: 'all', project: 'wt-1', kind: '' }))
    mount([kid('far', 'mum', { project: 'wt-1' }), liveRow('mum', { project: 'beta' })])
    expect(drawn()).toEqual(['far'])
    expect(row('far').querySelector('.live-from').textContent).toBe('started by beta')
  })

  it('a sub-process whose parent the answer left out stands at the top of the tree', async () => {
    serve({ processes: { mum: [proc('cut', 'not-in-the-answer')] } })
    mount([liveRow('mum', { inside: { agents: 0, agents_running: 0, processes: 2 } })])
    fireEvent.click(row('mum'))
    const ul = await tree('alpha')
    await waitFor(() => expect(lines(ul)).toEqual(['0 wt-T007 /verify | sub-process · done']))
  })

  it('a session the owner runs from the app is never put inside another one', async () => {
    const inner = server
    vi.stubGlobal('fetch', async (url, init) => (String(url).includes('/api/term-sessions') ? reply(200, { sessions: [{ id: 't1', session_id: 'mine', repo: '/work/alpha', state: 'running', account: null }] }) : inner(url, init)))
    render(<LiveView appSessions />)
    emit([liveRow('mum', { last_ts: at(9) }), kid('mine', 'mum', { last_ts: at(1) })])
    await waitFor(() => expect(drawn()).toEqual(['mine', 'mum']))
  })

  it('a session the app was asked to open that is inside another one opens in the panel of its main session', async () => {
    serve({ processes: { mum: [proc('kid', 'mum')] } })
    render(<LiveView wantedId="kid" />)
    emit([liveRow('mum'), kid('kid', 'mum')])
    expect(drawn()).toEqual(['mum'])
    const ul = await tree('alpha')
    await waitFor(() => expect(line(ul, 'kid')?.getAttribute('aria-current')).toBe('true'))
    await waitFor(() => expect(lastRead()).toContain('/kid/'))
  })

  it('the open sub-process stays in the panel when it leaves the live list', async () => {
    serve({ processes: { mum: [proc('kid', 'mum')] } })
    mount([liveRow('mum'), kid('kid', 'mum')])
    fireEvent.click(row('mum'))
    const ul = await tree('alpha')
    await waitFor(() => expect(line(ul, 'kid')).toBeTruthy())
    fireEvent.click(line(ul, 'kid'))
    const panel = document.getElementById('live-panel')
    emit([liveRow('mum', { inside: { agents: 0, agents_running: 0, processes: 1 } })])
    expect(document.getElementById('live-panel')).toBe(panel)
    expect(lines(ul)).toEqual(['0 wt-T007 /verify | sub-process · done'])
  })

  it('an open terminal hides the list, so its tree is behind a button above it; a line opens beside the list again', async () => {
    serve({ processes: { mum: [proc('kid', 'mum')] } })
    const inner = server
    vi.stubGlobal('fetch', async (url, init) => (String(url).includes('/api/term-sessions') && (init?.method ?? 'GET') === 'GET' ? reply(200, { sessions: [{ id: 't1', session_id: 'mum', repo: '/work/alpha', state: 'running', account: null }] }) : inner(url, init)))
    render(<LiveView appSessions />)
    emit([liveRow('mum'), kid('kid', 'mum')])
    await waitFor(() => expect(row('term:t1')).not.toBeNull())
    fireEvent.click(row('term:t1'))
    const button = await waitFor(() => screen.getByRole('button', { name: '1 inside · 1 running' }))
    expect(document.querySelector('.live-split').hasAttribute('data-term')).toBe(true)
    fireEvent.click(button)
    const ul = document.querySelector('.inside-fold .inside-tree')
    await waitFor(() => expect(line(ul, 'kid')).toBeTruthy())
    fireEvent.click(line(ul, 'kid'))
    expect(document.querySelector('.live-split').hasAttribute('data-term')).toBe(false)
    await waitFor(() => expect(lastRead()).toContain('/kid/'))
  })

  it('an older server without the tree routes shows the rows and an empty tree', async () => {
    vi.stubGlobal('fetch', pastServer({}))
    mount([liveRow('mum'), kid('kid', 'mum')])
    fireEvent.click(row('mum'))
    const ul = await tree('alpha')
    await act(async () => {})
    expect(ul.textContent).toBe('')
  })
})

it('the Past list shows what is inside a session the same way, with when a sub-process last wrote', async () => {
  const past = (id, over = {}) => ({ id, project: 'alpha', branch: 'main', first: at(9000), last: at(8000), kind: 'terminal', account: 'Claude work', model: 'sonnet', name: null, parent_session: null, inside: null, ...over })
  serve({
    past: () => ({ sessions: [past('mum', { inside: { agents: 1, agents_running: 1, processes: 1 } }), past('other'), past('lone', { parent_session: 'abcdefgh-1111' })], next: null, window: null }),
    agents: { mum: [agent('a1', { finished: false })] },
    processes: { mum: [proc('kid', 'mum', { last: at(7200) })] },
  })
  mount([])
  fireEvent.click(screen.getByRole('button', { name: 'Past' }))
  await waitFor(() => expect(drawn()).toEqual(['mum', 'other', 'lone']))
  expect(words('mum', 'past')).toBe('2 inside')
  expect(words('other', 'past')).toBeNull()
  expect(row('lone', 'past').querySelector('.live-from').textContent).toBe('started by abcdefgh')
  fireEvent.click(row('mum', 'past'))
  const ul = await tree('alpha')
  await waitFor(() => expect(lines(ul)).toEqual(['0 reviewer | sub-agent · state unknown', expect.stringMatching(/^0 wt-T007 \/verify \| sub-process · 2 ?h/)]))
  fireEvent.click(line(ul, 'kid'))
  await waitFor(() => expect(lastRead()).toContain('/kid/'))
  const panel = document.getElementById('past-panel')
  expect(within(panel).getByRole('heading', { name: 'wt-T007 /verify' })).toBe(document.activeElement)
  fireEvent.keyDown(panel, { key: 'Escape' })
  await waitFor(() => expect(lastRead()).toContain('/mum/'))
  expect(ul.isConnected).toBe(true)
})
