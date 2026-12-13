import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { LiveProvider } from './LiveView.jsx'
import WorkflowView, { columnsFor, placeSession, takenText, workingAgents } from './WorkflowView.jsx'
import { fakeFetch, ownFlow, workflow } from './test/fixtures.js'

// A hand-driven EventSource: the test decides what the "server" sends (the page's one /api/live stream).
class FakeEventSource {
  static instances = []
  constructor(url) {
    this.url = url
    this.readyState = 0
    this.listeners = {}
    FakeEventSource.instances.push(this)
  }
  addEventListener(type, fn) {
    ;(this.listeners[type] ??= []).push(fn)
  }
  close() {
    this.readyState = 2
  }
  emit(type, data) {
    const event = { type, data: data === undefined ? undefined : JSON.stringify(data) }
    act(() => (this.listeners[type] ?? []).forEach((fn) => fn(event)))
  }
}
const stream = () => FakeEventSource.instances.at(-1)

const session = (id, over = {}) => ({
  session_id: id, account: 'Claude work', project: 'alpha', last_ts: new Date().toISOString(),
  tool_calls: 0, tokens_in: 0, tokens_out: 0, cost_usd: 0, stage: null, stage_skill: null, ...over,
})
const snapshot = (...sessions) => stream().emit('snapshot', { active_window_s: 300, last_id: 0, sessions })
let counter = 0
const ago = (ms) => new Date(Date.now() - ms).toISOString()
const call = (sessionId, over = {}) => ({
  id: ++counter, session_id: sessionId, account: 'Claude work', project: 'alpha', ts: new Date().toISOString(),
  kind: 'tool_use', tool: 'Agent', is_error: false, is_sidechain: true, tokens_in: null, tokens_out: null, cost_usd: null, ...over,
})
// Events reach the page in batches of at most 250 ms and in order. Two last calls, each from a session of its own, show on whichever flow is chosen when the batch before them has been drawn:
// "sentinelkit" is assigned to easy-kit (no stage) and "sentinelplain" goes to plain with a call no step matches: each is listed under the line as "step not known yet".
const SENTINEL = /^step not known yet: .*sentinel(kit|plain)/
const send = async (...events) => {
  const last = [call('sk', { project: 'sentinelkit', tool: 'Zzz', is_sidechain: false }), call('sp', { project: 'sentinelplain', tool: 'Zzz', is_sidechain: false })]
  for (const e of [...events, ...last]) stream().emit('live', e)
  await screen.findByText(SENTINEL)
}
const own = (id, over = {}) => call(id, { tool: 'Edit', is_sidechain: false, ...over }) // a main-thread call


async function renderView({ live = true, ...overrides } = {}) {
  const base = overrides.workflow ?? workflow
  const f = fakeFetch({ ...overrides, workflow: { ...base, projects: { sentinelkit: 'easy-kit', ...base.projects } } })
  vi.stubGlobal('fetch', f)
  render(live ? <LiveProvider><WorkflowView /></LiveProvider> : <WorkflowView />)
  await screen.findByRole('heading', { name: 'Workflow' })
  if (live) {
    stream().readyState = 1
    stream().emit('open')
  }
  return f
}
// One `agents` row of a snapshot session, as the live service sends it (T113): the step it chose on each built-in flow.
const row = (agent, kit, plain, over = {}) => ({ agent, first_ts: ago(60_000), last_ts: new Date().toISOString(), steps: { 'easy-kit': kit, plain }, ...over })
const [KIT, PLAIN] = workflow.flows
const line = () => screen.getByRole('list', { name: 'Steps' })
const graph = () => document.querySelector('.workflow-graph')
const at = (li) => ({ left: parseFloat(li.style.left), top: parseFloat(li.style.top), width: parseFloat(li.style.width), height: parseFloat(li.style.height) })
// Every drawn card in flow order: the start card, the step cards (the Steps list), the end marker. A gate sits inside its source step's card, so its own offsets are relative to it.
const cards = () => [...graph().querySelectorAll('.workflow-start, .workflow-line > li, .workflow-end')]
const absolute = (el) => {
  const b = at(el)
  const host = el.closest('li')
  return host && host !== el ? { ...b, left: b.left + parseFloat(host.style.left), top: b.top + parseFloat(host.style.top) } : b
}
const gate = (text) => within(graph()).getByRole('button', { name: `Gate · ${text}` })
const nodes = () => [...line().querySelectorAll('.workflow-node')]
const nodeNames = () => nodes().map((n) => n.querySelector('.workflow-title')?.textContent ?? n.textContent)
const node = (name) => within(line()).getByRole('button', { name: new RegExp(`^${name}( ·|$)`) })
const pick = (name) => fireEvent.click(screen.getByRole('button', { name }))
const panel = () => screen.queryByRole('region')

beforeEach(() => {
  window.location.hash = '#secret-token'
  FakeEventSource.instances = []
  vi.stubGlobal('EventSource', FakeEventSource)
})
afterEach(() => {
  vi.unstubAllGlobals()
})

describe('placeSession: which flow, and the step the server chose for each agent', () => {
  const flows = workflow.flows
  const s = (over = {}) => ({ session_id: 's1', project: 'alpha', stage: null, ...over })
  const place = (session, projects = {}, seen) => {
    const r = placeSession(session, flows, projects, seen)
    return { flow: r.flow.id, rows: r.rows.map((x) => [x.agent, x.step ? x.step.id : null]) }
  }
  const agents = [row('main session', '4', 'understand'), row('backend-developer', '3', 'change')]

  it('reads each agent\'s step from `agents[].steps[flow.id]`, on the flow of the session', () => {
    expect(place(s({ stage: '4', agents }))).toEqual({ flow: 'easy-kit', rows: [['main session', '4'], ['backend-developer', '3']] })
    expect(place(s({ agents }))).toEqual({ flow: 'plain', rows: [['main session', 'understand'], ['backend-developer', 'change']] })
  })

  it('puts a session with a known stage on easy-kit, else on plain, and a project assigned to a flow on that flow', () => {
    expect(place(s({ stage: '1.5' })).flow).toBe('easy-kit')
    expect(place(s()).flow).toBe('plain')
    expect(place(s({ stage: '3', agents }), { alpha: 'plain' })).toEqual({ flow: 'plain', rows: [['main session', 'understand'], ['backend-developer', 'change']] })
    expect(place(s({ stage: '3' }), { alpha: 'nope' }).flow).toBe('easy-kit') // an unknown flow: the same fallback
    expect(place(s(), { alpha: 'easy-kit' }).flow).toBe('easy-kit')
  })

  it('gives a step id the flow lacks a step of its own, and null no step', () => {
    const r = placeSession(s({ stage: '0.5', agents: [row('main session', '9', null)] }), flows, {})
    expect(r.rows[0].step).toMatchObject({ id: '9', name: 'Stage 9' })
    expect(place(s({ agents: [row('main session', null, null)] })).rows).toEqual([['main session', null]])
  })

  it('draws nothing placed, and does not throw, for a snapshot of an older server (no agents) or a row with no steps', () => {
    expect(place(s({ stage: '4' })).rows).toEqual([])
    expect(place(s({ stage: '4', agents: [{ agent: 'x', first_ts: ago(1000), last_ts: ago(0) }] })).rows).toEqual([['x', null]])
  })

  it('does not place an agent on a flow the server sent no step for (an owner flow)', () => {
    const mine = { id: 'mine', name: 'Mine', steps: [{ id: 'a', name: 'A', signals: {} }], gates: [] }
    const r = placeSession(s({ agents }), [...flows, mine], { alpha: 'mine' })
    expect(r.flow.id).toBe('mine')
    expect(r.rows.map((x) => x.step)).toEqual([null, null])
  })

  it('raises last_ts from the newest live event, never lowers it, and leaves the step alone', () => {
    const rows = (seen) => placeSession(s({ stage: '4', agents: [row('backend-developer', '3', 'change', { first_ts: '2026-11-17T10:00:00Z', last_ts: '2026-11-17T10:05:00Z' })] }), flows, {}, seen).rows[0]
    const newer = rows(new Map([['s1\nbackend-developer', '2026-11-17T10:09:00Z']]))
    expect([newer.last, newer.first, newer.step.id]).toEqual(['2026-11-17T10:09:00Z', '2026-11-17T10:00:00Z', '3'])
    expect(rows(new Map([['s1\nbackend-developer', '2026-11-17T10:01:00Z']])).last).toBe('2026-11-17T10:05:00Z')
    expect(rows(new Map([['s1\nother', '2026-11-17T10:30:00Z']])).last).toBe('2026-11-17T10:05:00Z')
  })
})

describe('workingAgents (AC5, AC6): which agent works on which step, and for how long', () => {
  const NOW = Date.parse('2026-11-17T10:10:00Z')
  const at = (min) => new Date(NOW - min * 60_000).toISOString()
  const sess = (over = {}) => ({ session_id: 's1', project: 'alpha', stage: '3', ...over })
  const rows = (sessions, seen) =>
    workingAgents(sessions.map((x) => placeSession(x, workflow.flows, {}, seen)), NOW)
      .map((r) => [r.project, r.agent, r.flow.id, r.step ? r.step.id : null])
      .sort()

  it('says where each working agent is, the way the server placed it', () => {
    expect(rows([sess({ stage: '4', agents: [row('main session', '4', 'understand', { last_ts: at(1) }), row('backend-developer', '3', 'change', { last_ts: at(1) })] })])).toEqual([
      ['alpha', 'backend-developer', 'easy-kit', '3'],
      ['alpha', 'main session', 'easy-kit', '4'],
    ])
  })

  it('counts an agent as working for a call up to 5 minutes old, not older', () => {
    const one = (min) => rows([sess({ agents: [row('main session', '3', null, { last_ts: at(min) })] })])
    expect(one(5)).toHaveLength(1)
    expect(one(5.1)).toEqual([])
  })

  it('lets a newer live event make an agent work again, and keeps another agent\'s old one out', () => {
    const agents = [row('main session', '3', null, { last_ts: at(30) }), row('qa-expert', '4', null, { last_ts: at(9) })]
    expect(rows([sess({ agents })], new Map([['s1\nmain session', at(1)]]))).toEqual([['alpha', 'main session', 'easy-kit', '3']])
  })

  it('keeps an agent whose step is not known yet, with no step', () => {
    expect(rows([sess({ agents: [row('main session', null, null, { last_ts: at(1) })] })])).toEqual([['alpha', 'main session', 'easy-kit', null]])
  })

  it('says nothing for a session with no agents', () => {
    expect(rows([sess()])).toEqual([])
  })

  it('measures from the agent\'s first_ts to its newest call', () => {
    const [r] = workingAgents([placeSession(sess({ agents: [row('main session', '3', null, { first_ts: at(9), last_ts: at(4) })] }), workflow.flows, {}, new Map([['s1\nmain session', at(2)]]))], NOW)
    expect(Date.parse(r.last) - Date.parse(r.first)).toBe(7 * 60_000)
  })
})

describe('takenText', () => {
  const t = (ms) => takenText('2026-11-17T10:00:00Z', new Date(Date.parse('2026-11-17T10:00:00Z') + ms).toISOString())
  it('reads like the page\'s other durations: seconds under a minute, then 12m, then 1h 5m', () => {
    expect(t(0)).toBe('0s')
    expect(t(45_000)).toBe('45s')
    expect(t(12 * 60_000)).toBe('12m')
    expect(t(65 * 60_000)).toBe('1h 5m')
  })
})

describe('the flow picker and the line (AC4)', () => {
  it('has one button per flow, easy-kit first and pressed, the others not', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    const buttons = within(screen.getByRole('group', { name: 'Built-in' })).getAllByRole('button') // T169: the built-ins have their own group
    expect(buttons.map((b) => b.textContent)).toEqual(['Easy kit', 'Plain prompts (no kit)'])
    expect(buttons.map((b) => b.getAttribute('aria-pressed'))).toEqual(['true', 'false'])
    pick('Plain prompts (no kit)')
    expect(buttons.map((b) => b.getAttribute('aria-pressed'))).toEqual(['false', 'true'])
  })

  it('draws easy-kit as one row of six nodes in the route order, each showing only its step name', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    expect(nodeNames()).toEqual(KIT.steps.map((x) => x.name))
    expect(nodes().every((n) => n.tagName === 'BUTTON')).toBe(true)
    expect(nodes().every((n) => n.closest('.workflow-line') === line())).toBe(true)
  })

  it('shows no parts, agent list, skill or board count on the line, and reads no board', async () => {
    const f = await renderView({ board: { projects: [{ project: 'p', status: 'ok', board: 'linear', last_pull: null, abstained: 0, tasks: [{ id: 'T1', title: 'x', status: 'Todo' }] }] } })
    await screen.findByText('Stage 3 · Execute')
    snapshot(session('s1', { stage: '3', stage_skill: 'tdd' }))
    for (const flow of [KIT.name, PLAIN.name]) {
      pick(flow)
      expect(nodes().map((n) => n.textContent).join(' ')).not.toMatch(/Requirements|Grilling|Environment|Agent team|Supervisor|qa-expert|common-infrastructure|Explore|waiting for|In Progress|Ready for Review|done$/)
      expect(document.body.textContent).not.toMatch(/brainstorming|ideate|map-codebase|craft-agent|grill-with-docs|\btdd\b|bugfix|code-review|delivery-report|migration-safety/)
    }
    expect(f.calls.some((c) => c.url.startsWith('/api/board'))).toBe(false)
  })

  it('draws the plain flow with its own nodes when picked', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    pick('Plain prompts (no kit)')
    expect(nodeNames()).toEqual(['Understand', 'Plan', 'Change', 'Check', 'Ship'])
  })

  it('follows the route: another flow list, an extra field and a gate whose step is unknown', async () => {
    const odd = { flows: [{ id: 'odd', name: 'Odd flow', future: 1, steps: [{ id: 'b', name: 'Build', signals: {} }, { id: 'a', name: 'Ask', parts: ['p'], agents: ['Supervisor'], signals: {} }], gates: [{ after: '9', before: null, text: 'Lost gate' }] }], projects: {}, future: true }
    await renderView({ workflow: odd })
    expect(await screen.findByText('Build')).toBeInTheDocument()
    expect(nodeNames()).toEqual(['Build', 'Ask'])
    expect(screen.getByRole('button', { name: /Lost gate/ })).toBeInTheDocument() // a gate whose step is unknown is kept, at the end
  })

  it('shows an error line, not a blank page, when the route fails', async () => {
    vi.stubGlobal('fetch', vi.fn(async () => ({ ok: false, status: 500, json: async () => ({}) })))
    render(<WorkflowView />)
    expect(await screen.findByRole('alert')).toHaveTextContent('Could not load workflow')
    expect(screen.getByRole('heading', { name: 'Workflow' })).toBeInTheDocument()
  })
})

describe('the drawing (owner reference)', () => {
  const edge = (to) => document.querySelector(`.workflow-edge[data-to="${to}"]`)
  const mid = (b) => b.top + b.height / 2
  const nums = (el) => el.getAttribute('d').match(/-?\d+(?:\.\d+)?/g).map(Number)
  const points = (el) => nums(el).reduce((all, v, i, n) => (i % 2 ? all : [...all, [v, n[i + 1]]]), []) // every coordinate of the path, control points too
  const middle = (b) => b.left + b.width / 2
  // T183: an edge in a row is one straight line from the right-middle of its source to the left-middle of its target. An edge to the next row leaves the bottom-middle of its
  // source and enters the top-middle of its target, and every point of it lies in the gap between the two rows and between the two middles: it never runs behind or beside a card.
  // Returns how many changed row.
  const expectEdges = () => {
    const boxes = cards().map(at)
    const paths = [...document.querySelectorAll('.workflow-edge')]
    expect(paths).toHaveLength(boxes.length - 1)
    let down = 0
    paths.forEach((path, i) => {
      const [a, b] = [boxes[i], boxes[i + 1]]
      const pts = points(path)
      if (b.top < a.top + a.height) {
        expect(pts).toEqual([[a.left + a.width, mid(a)], [b.left, mid(b)]])
        expect(mid(b)).toBe(mid(a))
        return
      }
      down += 1
      expect(pts[0]).toEqual([middle(a), a.top + a.height])
      expect(pts.at(-1)).toEqual([middle(b), b.top])
      for (const [x, y] of pts) {
        expect(y).toBeGreaterThanOrEqual(a.top + a.height)
        expect(y).toBeLessThanOrEqual(b.top)
        expect(x).toBeGreaterThanOrEqual(Math.min(middle(a), middle(b)))
        expect(x).toBeLessThanOrEqual(Math.max(middle(a), middle(b)))
      }
    })
    return down
  }
  const atWidth = async (px, run) => {
    const was = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'clientWidth')
    Object.defineProperty(HTMLElement.prototype, 'clientWidth', { configurable: true, get() { return this.classList?.contains('workflow-canvas') ? px : 0 } })
    try {
      await renderView()
      await screen.findByText('Stage 3 · Execute')
      await run()
    } finally {
      if (was) Object.defineProperty(HTMLElement.prototype, 'clientWidth', was)
      else delete HTMLElement.prototype.clientWidth
    }
  }
  const narrow = (run) => atWidth(339, run)

  it('draws the start card with the count of live sessions placed on the flow, or "no live stream"', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    const start = graph().querySelector('.workflow-start')
    expect(start).toHaveTextContent('Live sessions')
    expect(start).toHaveTextContent('0 live')
    snapshot(session('s1', { stage: '3', stage_skill: 'tdd' }), session('s2', { stage: '1' }), session('s3'))
    expect(graph().querySelector('.workflow-start')).toHaveTextContent('2 live') // s3 has no stage: it is on plain
    pick('Plain prompts (no kit)')
    expect(graph().querySelector('.workflow-start')).toHaveTextContent('1 live')
  })

  it('says "no live stream" on the start card outside a stream provider', async () => {
    await renderView({ live: false })
    await screen.findByText('Stage 3 · Execute')
    expect(graph().querySelector('.workflow-start')).toHaveTextContent('no live stream')
  })

  it('gives the edge into a working node the active class and the edge into an idle node the idle class', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    expect(document.querySelectorAll('.workflow-edge.active')).toHaveLength(0)
    snapshot(session('s1', { stage: '3', stage_skill: 'tdd', agents: [row('main session', '3', 'change')] }))
    await send(own('s1'))
    expect(edge('node:3')).toHaveClass('workflow-edge', 'active')
    expect(edge('node:2')).toHaveClass('workflow-edge', 'idle')
    expect(edge('node:2')).not.toHaveClass('active')
    expect(node('Stage 3 · Execute').closest('li')).toHaveTextContent('1 working')
    expect(node('Stage 2 · Plan').closest('li')).toHaveTextContent('idle')
  })

  it('draws one edge between neighbours, hidden from assistive tech, and the start edge active once any agent works on the flow', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    const edges = () => [...document.querySelectorAll('.workflow-edge')]
    expect(edges()).toHaveLength(cards().length - 1)
    expect(edges().every((p) => p.closest('svg').getAttribute('aria-hidden') === 'true')).toBe(true)
    expect(edge('node:0')).toHaveClass('idle')
    snapshot(session('s1', { stage: '3', stage_skill: 'tdd', agents: [row('main session', '3', 'change')] }))
    await send(own('s1'))
    expect(edge('node:0')).toHaveClass('active')
  })

  it('keeps the start edge idle while the only working agent has no step yet', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    snapshot()
    await send() // the two sentinel sessions work on easy-kit and plain with no step
    await screen.findByText(/step not known yet/)
    expect(edge('node:0')).toHaveClass('idle')
    expect(document.querySelectorAll('.workflow-edge.active')).toHaveLength(0)
    expect(document.querySelectorAll('.workflow-node.working')).toHaveLength(0)
  })

  it('lists only the steps in the Steps list: the start card and the end marker sit outside it', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    expect(line().querySelectorAll(':scope > li')).toHaveLength(KIT.steps.length)
    expect(line().querySelector('.workflow-start, .workflow-end')).toBeNull()
    expect(graph().querySelector('.workflow-start')).not.toBeNull()
    expect(graph().querySelector('.workflow-end')).not.toBeNull()
    expect(within(line()).getAllByRole('listitem')).toHaveLength(KIT.steps.length)
  })

  it('takes the state of its edge: a gate on the edge into a working node is accent, the others idle', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    expect(gate('No TASK_GUIDE, no Stage 3')).toHaveClass('idle')
    snapshot(session('s1', { stage: '3', stage_skill: 'tdd', agents: [row('main session', '3', 'change')] }))
    await send(own('s1'))
    expect(gate('No TASK_GUIDE, no Stage 3')).toHaveClass('active')
    expect(gate('Reviews before verify')).toHaveClass('idle')
  })

  it('draws an edge in a row from the right-middle to the left-middle, and one to the next row from the bottom to the top through the gap between the rows (T183)', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    const boxes = cards().map(at)
    expect(mid(boxes[1])).toBe(mid(boxes[0])) // start and Stage 0 share a row ...
    expect(mid(boxes[2])).toBeGreaterThan(mid(boxes[1])) // ... Stage 1 is on the next one
    expect(expectEdges()).toBeGreaterThan(0)
  })

  it('draws every edge of one column as one straight line down the middle of the cards (T183 W-4)', async () => {
    await narrow(() => {
      const boxes = cards().map(at)
      expect(expectEdges()).toBe(boxes.length - 1)
      for (const path of document.querySelectorAll('.workflow-edge')) {
        const pts = points(path)
        expect(pts).toHaveLength(2)
        expect(pts[0][0]).toBe(middle(boxes[0]))
        expect(pts[1][0]).toBe(middle(boxes[0]))
      }
    })
  })

  it('gives a card a port only where an edge leaves it: right in a row, bottom at a row change, none on the last card (T183 W-5)', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    const sides = (el) => [...el.querySelectorAll('.workflow-port')].map((p) => p.className.replace('workflow-port', '').trim())
    expect(sides(document.querySelector('.workflow-start'))).toEqual(['right']) // start and Stage 0 share a row
    expect(sides(node('Stage 0 · Define'))).toEqual(['bottom']) // Stage 1 is on the next row
    expect(sides(node('Stage 1 · Set up'))).toEqual(['right'])
    expect(sides(node('Stage 5 · Integrate'))).toEqual(['right']) // the edge to the end mark, which carries the last gate
    expect(graph().querySelectorAll('.workflow-port.left, .workflow-port.top')).toHaveLength(0)
    pick('Plain prompts (no kit)')
    await screen.findByText('Ship')
    expect(sides(node('Ship'))).toEqual([]) // no edge leaves the last card of a flow with no gate after it
    expect(sides(node('Check'))).toEqual(['right'])
  })

  it('ends every edge into a card in an arrowhead of the edge\'s own state, and the edge to the end mark in none (T183 W-5)', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    snapshot(session('s1', { stage: '3', agents: [row('main session', '3', 'change')] }))
    await waitFor(() => expect(node('Stage 3 · Execute')).toHaveClass('working'))
    const marker = (path) => {
      const ref = /^url\(#(.+)\)$/.exec(path.getAttribute('marker-end') ?? '')
      return ref ? graph().querySelector(`marker[id="${ref[1]}"]`) : null
    }
    expect(marker(edge('node:3'))).toHaveClass('workflow-arrow', 'active')
    expect(marker(edge('node:4'))).toHaveClass('workflow-arrow', 'idle')
    for (const path of document.querySelectorAll('.workflow-edge:not([data-to="end"])')) expect(marker(path)).not.toBeNull()
    expect(edge('end').hasAttribute('marker-end')).toBe(false)
  })

  it('wraps the row to the canvas width: 700 px gives two columns, the next row starts under the first', async () => {
    expect(columnsFor(700)).toBe(2)
    expect(columnsFor(339)).toBe(1)
    expect(columnsFor(0)).toBe(1)
    expect(columnsFor(1280)).toBe(3) // T183: the gap between two columns holds a pill with room on both sides
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    const boxes = cards().map(at)
    const lefts = [...new Set(boxes.map((b) => b.left))]
    expect(lefts).toHaveLength(2)
    expect(boxes[2].left).toBe(boxes[0].left)
    expect(boxes[2].top).toBeGreaterThan(boxes[0].top)
    expect(parseFloat(graph().style.height)).toBeGreaterThanOrEqual(boxes.at(-1).top + boxes.at(-1).height)
    expect(parseFloat(graph().style.width)).toBeLessThanOrEqual(700)
  })

  it('puts every node in one column on a narrow canvas', async () => {
    await narrow(() => {
      const boxes = cards().map(at)
      expect(new Set(boxes.map(middle)).size).toBe(1) // the end mark is narrower than a card: the middles line up
      expect(boxes.every((b, i) => i === 0 || b.top > boxes[i - 1].top)).toBe(true)
      expect(expectEdges()).toBe(boxes.length - 1) // one column: every edge changes row
    })
  })

  it('shows the whole gate text in its pill (T180 UX-26), and keeps it for assistive tech and the panel', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    const pill = within(graph()).getByRole('button', { name: 'Gate · Ready for Review starts the reviews' })
    expect(pill.textContent).toBe('Ready for Review starts the reviews') // no "Ready for Review starts the…"
    expect(gate('No TASK_GUIDE, no Stage 3')).toHaveTextContent('No TASK_GUIDE, no Stage 3')
    expect(gate('Reviews before verify')).toHaveTextContent('Reviews before verify')
    fireEvent.click(pill)
    expect(panel()).toHaveTextContent('Ready for Review starts the reviews')
  })

  // T180 UX-26: a gate pill on an edge to the next row sat in a 44 px gap with its 52 px height, on the cards above and below it.
  // T183 W-1, W-2: it then sat 4 to 9 px from them, glued to the cards. Now at least 16 px of clear room to every card.
  const ROOM = 16
  const apart = (a, b) => Math.hypot(Math.max(a.left - (b.left + b.width), b.left - (a.left + a.width), 0), Math.max(a.top - (b.top + b.height), b.top - (a.top + a.height), 0))
  const realCards = () => [...graph().querySelectorAll('.workflow-start, .workflow-line > li')].map(at)
  const pillBoxes = () => [...graph().querySelectorAll('.workflow-gate')].map(absolute)
  const expectRoomRoundGates = () => {
    const pills = pillBoxes()
    expect(pills.length).toBeGreaterThan(0)
    for (const p of pills) for (const b of realCards()) expect(apart(p, b)).toBeGreaterThanOrEqual(ROOM)
    expect(parseFloat(graph().style.height)).toBeGreaterThanOrEqual(Math.max(...pills.map((p) => p.top + p.height)))
    expect(Math.min(...pills.map((p) => p.left))).toBeGreaterThanOrEqual(0)
    expect(parseFloat(graph().style.width)).toBeGreaterThanOrEqual(Math.max(...pills.map((p) => p.left + p.width)))
  }
  // The pill of the edge into `to` sits on the middle of that edge: of the line in a row, of the run between two rows, of the line down in one column.
  const expectPillOnEdge = (pill, a, b) => {
    const c = { x: pill.left + pill.width / 2, y: pill.top + pill.height / 2 }
    if (b.top < a.top + a.height) expect(c).toEqual({ x: (a.left + a.width + b.left) / 2, y: mid(a) })
    else expect(c).toEqual({ x: (middle(a) + middle(b)) / 2, y: (a.top + a.height + b.top) / 2 })
  }

  it('keeps at least 16 px of room between a gate pill and every card, at two columns (T183 W-1)', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    expectRoomRoundGates()
    expect(expectEdges()).toBeGreaterThan(0)
  })

  it('centres each gate pill on its edge, in a row and between two rows (T183)', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    const boxes = cards().map(at) // start, Stage 0..5, end
    const [intoThree, intoFour, intoFive, last] = pillBoxes()
    expectPillOnEdge(intoThree, boxes[3], boxes[4]) // Stage 2 -> Stage 3: to the next row
    expectPillOnEdge(intoFour, boxes[4], boxes[5]) // Stage 3 -> Stage 4: in a row
    expectPillOnEdge(intoFive, boxes[5], boxes[6])
    expectPillOnEdge(last, boxes[6], boxes[7]) // Stage 5 -> the end mark
  })

  it('keeps the room and the edges in the gap at three columns, where a row-change edge runs under a whole row (T183)', async () => {
    await atWidth(1100, () => {
      expect(new Set(realCards().map((b) => b.left)).size).toBe(3)
      expectRoomRoundGates()
      expect(expectEdges()).toBe(2) // start, 0, 1 | 2, 3, 4 | 5, end
    })
  })

  it('puts an end mark that starts a row under the last card, on one straight line down, not back at the left edge (T183 W-8)', async () => {
    const short = { flows: [{ id: 'short', name: 'Short flow', steps: [{ id: 'a', name: 'Ask', signals: {} }], gates: [{ after: 'a', before: null, text: 'Done?' }] }], projects: {} }
    await renderView({ workflow: short })
    await screen.findByText('Ask')
    const [start, ask, end] = cards().map(at) // two columns: the end mark is the third node, so it starts the second row
    expect(mid(ask)).toBe(mid(start))
    expect(end.top).toBeGreaterThanOrEqual(ask.top + ask.height)
    expect(middle(end)).toBe(middle(ask))
    expect(points(edge('end'))).toEqual([[middle(ask), ask.top + ask.height], [middle(ask), end.top]])
    expectRoomRoundGates()
    expectPillOnEdge(pillBoxes()[0], ask, end)
  })

  it('keeps the room and centres the pills in one column, where every edge changes row (T183 W-2)', async () => {
    await narrow(() => {
      expectRoomRoundGates()
      expect(expectEdges()).toBe(cards().length - 1)
      const boxes = cards().map(at)
      pillBoxes().forEach((pill, i) => expectPillOnEdge(pill, boxes[3 + i], boxes[4 + i]))
      expect(mid(boxes[2]) - mid(boxes[1])).toBe(mid(boxes[1]) - mid(boxes[0])) // no gate on these edges: their rows keep the old spacing
      expect(mid(boxes[4]) - mid(boxes[3])).toBeGreaterThan(mid(boxes[2]) - mid(boxes[1])) // a gate on the edge into Stage 3: a wider gap
    })
  })
})

describe('gates (AC7)', () => {
  it('puts each gate as a focusable label on the edge after its step, right after that step in the DOM, the last one on a short edge after Stage 5', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    const marks = [...graph().querySelectorAll('.workflow-gate')]
    expect(marks.map((m) => m.getAttribute('aria-label'))).toEqual(KIT.gates.map((g) => `Gate · ${g.text}`))
    expect(marks.every((m) => m.tagName === 'BUTTON')).toBe(true)
    // Tab order follows the flow: a gate comes straight after its source step and before the next step.
    const order = [...graph().querySelectorAll('.workflow-node, .workflow-gate')].map((el) => el.getAttribute('aria-label'))
    expect(order).toEqual([
      'Stage 0 · Define', 'Stage 1 · Set up', 'Stage 2 · Plan', 'Gate · No TASK_GUIDE, no Stage 3', 'Stage 3 · Execute', 'Gate · Ready for Review starts the reviews',
      'Stage 4 · Review', 'Gate · Reviews before verify', 'Stage 5 · Integrate', 'Gate · Verify passes before merge',
    ])
    // The label sits on the middle of the edge between the two cards it sits between.
    const a = at(node('Stage 2 · Plan').closest('li'))
    const b = at(node('Stage 3 · Execute').closest('li'))
    const m = absolute(gate('No TASK_GUIDE, no Stage 3'))
    expect(m.left + m.width / 2).toBeCloseTo((a.left + a.width + b.left) / 2)
    expect(m.top + m.height / 2).toBeCloseTo((a.top + a.height / 2 + b.top + b.height / 2) / 2)
    const last = at(node('Stage 5 · Integrate').closest('li'))
    expect(absolute(gate('Verify passes before merge')).left).toBeGreaterThanOrEqual(last.left) // on the trailing edge, at the end
  })

  it('shows the gate text on hover, on focus and on a tap, and closes it on Escape', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    expect(panel()).toBeNull()
    fireEvent.mouseEnter(gate('Reviews before verify'))
    expect(panel()).toHaveTextContent('Reviews before verify')
    fireEvent.mouseLeave(gate('Reviews before verify'))
    expect(panel()).toBeNull()
    act(() => gate('Reviews before verify').focus())
    expect(panel()).toHaveTextContent('Reviews before verify')
    fireEvent.keyDown(gate('Reviews before verify'), { key: 'Escape' })
    expect(panel()).toBeNull()
    fireEvent.click(gate('Reviews before verify'))
    expect(panel()).toHaveTextContent('Reviews before verify')
  })

  it('says the hint works by tap as well as hover: a phone cannot hover (T180 UX-27)', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    expect(screen.getByText(/A highlighted step has an agent working now/)).toHaveTextContent('Pick a flow. A highlighted step has an agent working now; tap or hover it to see who.')
  })

  it('shows no gate on a flow with none', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    pick('Plain prompts (no kit)')
    expect(graph().querySelectorAll('.workflow-gate')).toHaveLength(0)
  })
})

describe('working nodes and the panel (AC5-AC7)', () => {
  it('highlights the node of a working agent, with its count in the accessible name, and no other', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    snapshot(
      session('s1', { stage: '3', agents: [row('main session', '3', 'change'), row('backend-developer', '3', 'change')] }),
      session('s2', { project: 'beta', stage: '1.5', agents: [row('main session', '1', 'understand')] }),
    )
    await send(own('s1', { tool: 'Edit' }), call('s1', { agent: 'backend-developer' }), own('s2', { tool: 'Read' }))
    expect(node('Stage 3 · Execute')).toHaveAccessibleName('Stage 3 · Execute · 2 working')
    expect(node('Stage 3 · Execute')).toHaveClass('working')
    expect(node('Stage 1 · Set up')).toHaveAccessibleName('Stage 1 · Set up · 1 working')
    expect(node('Stage 2 · Plan')).toHaveAccessibleName('Stage 2 · Plan')
    expect(node('Stage 2 · Plan')).not.toHaveClass('working')
    expect(nodes().filter((n) => n.classList.contains('working'))).toHaveLength(2)
  })

  it('does not highlight a node whose agent last called more than 5 minutes ago', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    snapshot(session('s1', { stage: '3', agents: [row('main session', '3', 'change', { last_ts: ago(6 * 60_000) })] }))
    await send(own('s1', { ts: ago(6 * 60_000) }))
    expect(nodes().filter((n) => n.classList.contains('working'))).toHaveLength(0)
    stream().emit('live', own('s1')) // a newer feed row of the same agent raises its last_ts: it works again (the snapshot only comes when placement changes)
    await waitFor(() => expect(node('Stage 3 · Execute')).toHaveAccessibleName('Stage 3 · Execute · 1 working'))
  })

  it('keeps a quiet agent working after its feed row left the 50 shared rows of the session', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    snapshot(session('s1', { stage: '3', agents: [row('backend-developer', '3', 'change', { last_ts: ago(6 * 60_000) })] }))
    await send(call('s1', { agent: 'backend-developer', ts: ago(60_000) }), ...Array.from({ length: 60 }, () => own('s1', { ts: ago(30_000) })))
    await waitFor(() => expect(node('Stage 3 · Execute')).toHaveAccessibleName('Stage 3 · Execute · 1 working'))
  })

  it('counts a successful result, which the feed does not keep, as activity of its agent', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    snapshot(session('s1', { stage: '3', agents: [row('backend-developer', '3', 'change', { last_ts: ago(6 * 60_000) })] }))
    await send(call('s1', { agent: 'backend-developer', kind: 'tool_result', is_error: false, ts: ago(60_000) }))
    await waitFor(() => expect(node('Stage 3 · Execute')).toHaveAccessibleName('Stage 3 · Execute · 1 working'))
  })

  it('opens the panel on hover, focus and click, with one row per working agent: project, agent, time', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    snapshot(
      session('s1', { project: 'alpha', stage: '3', agents: [row('main session', '3', 'change', { first_ts: ago(4 * 60_000), last_ts: ago(4 * 60_000) }), row('backend-developer', '3', 'change', { first_ts: ago(30_000), last_ts: ago(30_000) })] }),
      session('s2', { project: 'beta', stage: '3', agents: [row('main session', '3', 'change', { first_ts: ago(10_000), last_ts: ago(10_000) })] }),
    )
    await send(
      own('s1', { ts: ago(1 * 60_000) }),
      call('s1', { agent: 'backend-developer', ts: ago(30_000) }),
      own('s2', { ts: ago(10_000) }),
    )
    const build = node('Stage 3 · Execute')
    expect(panel()).toBeNull()
    fireEvent.mouseEnter(build)
    const rows = within(panel()).getAllByRole('listitem').map((li) => li.textContent)
    expect(rows).toEqual(['alpha · backend-developer · 0s', 'alpha · main session · 3m', 'beta · main session · 0s'])
    fireEvent.mouseLeave(build)
    expect(panel()).toBeNull()
    act(() => build.focus())
    expect(within(panel()).getAllByRole('listitem')).toHaveLength(3)
    act(() => build.blur())
    expect(panel()).toBeNull()
    fireEvent.click(build)
    expect(within(panel()).getAllByRole('listitem')).toHaveLength(3)
  })

  it('closes the panel on Escape and when another node opens', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    snapshot(session('s1', { stage: '3' }))
    await send(own('s1'))
    fireEvent.click(node('Stage 3 · Execute'))
    expect(panel()).not.toBeNull()
    fireEvent.keyDown(node('Stage 3 · Execute'), { key: 'Escape' })
    expect(panel()).toBeNull()
    fireEvent.click(node('Stage 3 · Execute'))
    fireEvent.click(node('Stage 4 · Review'))
    expect(panel()).toHaveAccessibleName(/Stage 4 · Review/)
    expect(screen.getAllByRole('region')).toHaveLength(1)
  })

  it('says so in the panel of a node with no agent working', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    fireEvent.mouseEnter(node('Stage 2 · Plan'))
    expect(panel()).toHaveTextContent(/no agent working/i)
    expect(within(panel()).queryAllByRole('listitem')).toHaveLength(0)
  })

  it('opens the panel under its node, clamped inside the stage, so it never widens the page', async () => {
    const rect = (left, top, width, height) => ({ left, top, width, height, right: left + width, bottom: top + height, x: left, y: top, toJSON() {} })
    const spy = vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function box() {
      if (this.classList.contains('workflow-stage')) return rect(10, 100, 343, 400) // a 375 px page: the stage is narrower than the graph
      if (this.dataset?.key === 'node:4') return rect(300, 220, 168, 52) // a node near the right edge, in the stage's second half
      if (this.dataset?.key === 'node:1') return rect(12, 150, 168, 52)
      return rect(0, 0, 0, 0)
    })
    const was = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'offsetWidth')
    Object.defineProperty(HTMLElement.prototype, 'offsetWidth', { configurable: true, get() { return this.classList?.contains('workflow-panel') ? 200 : 0 } })
    try {
      await renderView()
      await screen.findByText('Stage 3 · Execute')
      fireEvent.click(node('Stage 4 · Review'))
      const open = panel()
      expect(parseFloat(open.style.left)).toBe(143) // 343 - 200: inside the stage, not at the node's x of 290
      expect(parseFloat(open.style.top)).toBeGreaterThan(220 - 100 + 52 - 1) // under the node (its bottom is 272, the stage's top is 100) ...
      expect(parseFloat(open.style.top)).toBeLessThan(220 - 100 + 52 + 24) // ... close to it, not under the whole graph
      fireEvent.click(node('Stage 4 · Review'))
      fireEvent.click(node('Stage 1 · Set up'))
      expect(parseFloat(panel().style.left)).toBe(2) // the node's own left (12 - 10) when it fits
    } finally {
      spy.mockRestore()
      if (was) Object.defineProperty(HTMLElement.prototype, 'offsetWidth', was)
      else delete HTMLElement.prototype.offsetWidth
    }
  })

  it('ties the node to its panel with aria-expanded', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    expect(node('Stage 3 · Execute')).toHaveAttribute('aria-expanded', 'false')
    fireEvent.click(node('Stage 3 · Execute'))
    expect(node('Stage 3 · Execute')).toHaveAttribute('aria-expanded', 'true')
  })

  it('puts a plain sub-agent and its session\'s main thread on their own nodes', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    snapshot(session('s1', { project: 'alpha', agents: [row('main session', null, 'change'), row('Explore', null, 'understand')] }))
    pick('Plain prompts (no kit)')
    await send(own('s1', { tool: 'Edit', ts: ago(2000) }), call('s1', { tool: 'Grep', agent: 'Explore', ts: ago(1000) }))
    fireEvent.click(node('Understand'))
    expect(within(panel()).getByText(/^alpha · Explore · /)).toBeInTheDocument()
    fireEvent.click(node('Change'))
    expect(within(panel()).getByText(/^alpha · main session · /)).toBeInTheDocument()
  })

  it('places a session with a sub-agent Edit call that names no type on plain\'s Change', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    snapshot(session('s1', { project: 'alpha', agents: [row('sub-agent', null, 'change')] }))
    pick('Plain prompts (no kit)')
    await send(call('s1', { tool: 'Edit', is_sidechain: true, agent: undefined }))
    expect(node('Change')).toHaveAccessibleName('Change · 1 working')
    fireEvent.click(node('Change'))
    expect(within(panel()).getByText(/^alpha · sub-agent · /)).toBeInTheDocument()
  })

  it('gives a stage id the route lacks its own node at the end of easy-kit', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    snapshot(session('s1', { stage: '6', agents: [row('main session', '6', 'change')] }))
    await send(own('s1'))
    expect(nodeNames().at(-1)).toBe('Stage 6')
    expect(node('Stage 6')).toHaveAccessibleName('Stage 6 · 1 working')
  })

  it('sends a project assigned to a flow to that flow', async () => {
    await renderView({ workflow: { ...workflow, projects: { alpha: 'plain' } } })
    await screen.findByText('Stage 3 · Execute')
    snapshot(session('s1', { project: 'alpha', stage: '3', agents: [row('main session', '3', 'check')] }))
    await send(own('s1', { tool: 'Bash', label: 'cargo' }))
    expect(nodes().filter((n) => n.classList.contains('working'))).toHaveLength(0) // not on easy-kit
    pick('Plain prompts (no kit)')
    expect(node('Check')).toHaveAccessibleName('Check · 1 working')
  })

  it('lists a session with no step under the line, on its own flow only, and nothing when there is none', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    expect(screen.queryByText(/step not known yet/i)).toBeNull()
    snapshot(session('s1', { project: 'beta' }))
    pick('Plain prompts (no kit)')
    expect(await screen.findByText(/^step not known yet: beta$/)).toBeInTheDocument()
    expect(line()).not.toHaveTextContent(/step not known yet/)
    pick('Easy kit')
    expect(screen.queryByText(/step not known yet: beta/)).toBeNull()
  })

  it('shows only labels: no tool, no call label, no path or message text', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    snapshot(session('s1', { stage: '3', agents: [row('backend-developer', '3', 'understand')] }))
    await send(call('s1', { agent: 'backend-developer', tool: 'Read', label: 'SECRET-LABEL', file_path: '/home/me/SECRET-PATH', message: 'SECRET-MESSAGE' }))
    fireEvent.click(node('Stage 3 · Execute'))
    expect(within(panel()).getByText(/^alpha · backend-developer · /)).toBeInTheDocument()
    expect(document.body.textContent).not.toMatch(/SECRET/)
  })

  it('says in one muted line that there is no live layer outside a stream provider', async () => {
    await renderView({ live: false })
    expect(await screen.findByText('Stage 3 · Execute')).toBeInTheDocument()
    expect(screen.getAllByText(/no live stream on this page/i)).toHaveLength(1) // the start card says it too, shorter
  })

  it('keeps the line and says in one muted line that the stream dropped', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    snapshot(session('s1', { stage: '3' }))
    act(() => {
      stream().readyState = 0
      stream().emit('error')
    })
    expect(await screen.findByText(/stream dropped/i)).toBeInTheDocument()
    expect(screen.getAllByText(/stream/i).filter((el) => el.className.includes('muted'))).toHaveLength(1)
    expect(nodeNames()).toHaveLength(KIT.steps.length)
  })
})

describe('the server places the agents (T113, AC 8)', () => {
  it('draws the main session on Stage 4 and its backend-developer on Stage 3', async () => {
    await renderView()
    await screen.findByText('Stage 3 · Execute')
    snapshot(session('s1', { stage: '4', stage_skill: 'code-review', agents: [row('main session', '4', 'understand'), row('backend-developer', '3', 'change')] }))
    await send(own('s1', { tool: 'Skill', label: 'code-review' }), call('s1', { agent: 'backend-developer', tool: 'Edit' }))
    expect(node('Stage 3 · Execute')).toHaveAccessibleName('Stage 3 · Execute · 1 working')
    expect(node('Stage 4 · Review')).toHaveAccessibleName('Stage 4 · Review · 1 working')
    fireEvent.click(node('Stage 3 · Execute'))
    expect(within(panel()).getByText(/^alpha · backend-developer · /)).toBeInTheDocument()
  })
})

describe('own flows on the tab (T109, FR-118, FR-120)', () => {
  const withOwn = (over = {}) => ({ ...workflow, flows: [...workflow.flows, ownFlow], projects: { 'repo-a': 'my-flow' }, ...over })

  it('highlights the node of an own flow where the live service put an agent, and lists it with project, agent and time (T139)', async () => {
    await renderView({ workflow: withOwn() })
    const mine = row('main session', '3', 'change', { steps: { 'easy-kit': '3', plain: 'change', 'my-flow': '2' } })
    snapshot(session('s1', { project: 'repo-a', stage: '3', agents: [mine] }))
    await send()
    pick('My flow')
    expect(screen.queryByText(/built-in flows only/)).toBeNull()
    expect(graph().querySelector('.workflow-start').textContent).toContain('1 live')
    expect(line().querySelectorAll('.working')).toHaveLength(1)
    expect(node('Do')).toHaveAccessibleName('Do · 1 working')
    fireEvent.focus(node('Do'))
    expect(within(panel()).getByText(/^repo-a · main session · 1m$/)).toBeInTheDocument()
    fireEvent.focus(node('Think'))
    expect(panel()).toHaveTextContent('No agent working now.')
    expect(line().textContent).toContain('idle')
    pick('Easy kit') // the session is on its own flow only
    expect(line().querySelectorAll('.working')).toHaveLength(0)
  })

  it('lists a session on an own flow with no step yet as not known, and shows no built-in-only note (T139)', async () => {
    await renderView({ workflow: withOwn() })
    snapshot(session('s1', { project: 'repo-a', stage: '3', agents: [row('main session', '3', 'change')] }))
    await send()
    pick('My flow')
    expect(screen.queryByText(/built-in flows only/)).toBeNull()
    expect(screen.getByText('step not known yet: repo-a')).toBeInTheDocument()
    expect(line().querySelectorAll('.working')).toHaveLength(0)
  })

  it.each(['constructor', 'toString'])('reads no Object.prototype member as the step of an own flow named %s', (id) => {
    const flows = [...workflow.flows, { ...ownFlow, id }]
    const placed = placeSession({ session_id: 's1', project: 'repo-a', stage: null, agents: [row('main session', null, 'change')] }, flows, { 'repo-a': id })
    expect(placed.flow.id).toBe(id)
    expect(placed.rows.map((r) => r.step)).toEqual([null])
  })

  it('numbers the cards of an own flow by position, not by the ids the editor keeps through a reorder', async () => {
    const [think, doIt] = ownFlow.steps
    await renderView({ workflow: withOwn({ flows: [...workflow.flows, { ...ownFlow, steps: [doIt, think, { ...doIt, id: '3', name: 'Ship' }], gates: [] }] }) })
    pick('My flow')
    expect([...line().querySelectorAll('.workflow-tile')].map((t) => t.textContent)).toEqual(['1', '2', '3'])
    pick('Easy kit') // the built-in tiles stay their stage ids
    expect([...line().querySelectorAll('.workflow-tile')].map((t) => t.textContent)).toEqual(KIT.steps.map((s) => s.id))
  })

  it('draws the gates of one edge as one pill that counts them, with every text in its panel', async () => {
    const gates = ['Agree first', 'Tests are green', 'Docs are read'].map((text) => ({ after: '1', before: '2', text }))
    await renderView({ workflow: withOwn({ flows: [...workflow.flows, { ...ownFlow, gates }] }) })
    pick('My flow')
    expect(graph().querySelectorAll('.workflow-gate')).toHaveLength(1)
    const pill = within(graph()).getByRole('button', { name: '3 gates · Agree first · Tests are green · Docs are read' })
    expect(pill).toHaveTextContent('3 gates')
    fireEvent.focus(pill)
    expect(panel()).toHaveAttribute('aria-label', 'Gates')
    expect(within(panel()).getAllByRole('listitem').map((li) => li.textContent)).toEqual(['Agree first', 'Tests are green', 'Docs are read'])
  })

  it('opens the panel of a step whose id holds a colon', async () => {
    const colon = { ...ownFlow, steps: [{ ...ownFlow.steps[0], id: 'a:b' }], gates: [] }
    await renderView({ workflow: withOwn({ flows: [...workflow.flows, colon] }) })
    pick('My flow')
    fireEvent.focus(node('Think'))
    expect(panel()).toHaveAttribute('aria-label', 'Think: agents working')
  })
})
