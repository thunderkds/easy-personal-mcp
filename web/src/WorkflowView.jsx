import { useContext, useEffect, useId, useLayoutEffect, useMemo, useRef, useState } from 'react'
import { getJson, sendJson } from './api.js'
import FlowEditor from './FlowEditor.jsx'
import { duration } from './format.js'
import { LiveContext } from './LiveView.jsx'
import Loading from './Loading.jsx'
import { useLoad } from './useLoad.js'
import { Title } from './Hosted.jsx'

const WORKING_MS = 5 * 60_000 // an agent whose newest activity is this recent is working (FR-118)
const TICK_MS = 15_000
const KIT = 'easy-kit' // the built-in flow a session with a known stage is put on (FR-118)
const PLAIN = 'plain' // the built-in flow of a session with no kit
const isOwn = (flow) => flow.id !== KIT && flow.id !== PLAIN // the owner's flow (FR-119): editable, its cards numbered by position

// The flows are the route's (FR-117); the page holds no copy of them.
const loadMap = () => getJson('/api/kit/workflow')

const list = (v) => (Array.isArray(v) ? v : [])
const stepsOf = (flow) => list(flow?.steps)

/** The step a flow holds under this id; an id no step holds (a stage the flow lacks) gets a step of its own. `null` while the step is not known yet. */
const stepIn = (flow, id) =>
  id === null || id === undefined ? null : (stepsOf(flow).find((s) => s.id === String(id)) ?? { id: String(id), name: `Stage ${id}`, parts: [], agents: [], signals: {} })

/** The agent a feed row belongs to, as the live service names it: the sub-agent type, "sub-agent" or "main session". An event's `who` is the type, "sub-agent" or "main" (LiveView `whoMade`). */
const agentName = (who) => (who === 'main' ? 'main session' : who)
const seenKey = (sessionId, agent) => `${sessionId}\n${agent}`
const later = (a, b) => (Date.parse(b) > Date.parse(a) || !(Date.parse(a) > 0) ? b : a)

/** The newest live event the page saw for each (session, agent). A snapshot is sent only when placement changes, so this keeps an agent's `last_ts` fresh (the working filter and the panel time, never the step). */
function newestSeen(sessions) {
  const seen = new Map()
  for (const s of sessions) {
    for (const [who, ts] of s.seen ?? []) seen.set(seenKey(s.session_id, agentName(who)), ts)
  }
  return seen
}

/**
 * The flow of one live session and where the live service put each of its agents on it (FR-118). Flow: the one its project is assigned to, else easy-kit when its
 * stage is known, else plain. Each `agents` row of the snapshot carries `steps[flow.id]`, the step id or null; the page decides nothing. `rows` has one entry for each
 * agent: `step` is null while it is not known yet, `first` and `last` its times, `last` raised to the newest live event `seen` holds for it. A session of an older server has no `agents`: no rows.
 */
export function placeSession(session, flows, projects, seen = new Map()) {
  const all = list(flows)
  const byId = (id) => all.find((f) => f.id === id)
  const hasStage = session.stage !== null && session.stage !== undefined
  const flow = byId(projects?.[session.project]) ?? (hasStage ? (byId(KIT) ?? all[0]) : (byId(PLAIN) ?? all[0])) ?? null
  if (!flow) return { session, flow: null, rows: [] }
  const rows = list(session.agents).map((a) => {
    const newest = seen.get(seenKey(session.session_id, a.agent))
    const step = a.steps && Object.hasOwn(a.steps, flow.id) ? a.steps[flow.id] : null // an own flow may be named `constructor`
    return { agent: a.agent, step: stepIn(flow, step), first: a.first_ts, last: newest ? later(a.last_ts, newest) : a.last_ts }
  })
  return { session, flow, rows }
}

/** Who is working where (FR-118): one row for each placed (session, agent) whose newest activity is at most 5 minutes old. */
export function workingAgents(placed, now) {
  return placed.flatMap((p) =>
    p.rows.filter((r) => now - Date.parse(r.last) <= WORKING_MS).map((r) => ({ ...r, session_id: p.session.session_id, project: p.session.project, flow: p.flow })),
  )
}

/** Time taken, as the page's other durations read: "45s" under a minute, then "12m", "1h 5m". */
export function takenText(first, last) {
  const ms = Date.parse(last) - Date.parse(first)
  return ms < 60_000 ? `${Math.max(0, Math.floor(ms / 1000))}s` : duration(first, last)
}

const byWho = (a, b) => a.project.localeCompare(b.project) || a.agent.localeCompare(b.agent)

const LINK = {
  connecting: 'Connecting to the live stream.',
  reconnecting: 'The live stream dropped: showing what we had.',
  closed: 'The live stream closed: showing what we had.',
}

/** The stage ids the stream sends that no step of easy-kit holds: one extra node each, at the end, never dropped. */
function extraSteps(flow, placed) {
  const known = new Set(stepsOf(flow).map((s) => s.id))
  const extra = new Map()
  for (const p of placed) for (const r of p.rows) if (p.flow.id === flow.id && r.step && !known.has(r.step.id)) extra.set(r.step.id, r.step)
  return [...extra.values()].sort((a, b) => a.id.localeCompare(b.id))
}

/** What is open: hovered, focused or pinned by a tap or click. Escape, a blur and a second tap close it. One panel at a time; `key` is `node:<id>` or `gate:<n>`. */
function usePanel() {
  const [state, setState] = useState({ hover: null, focus: null, pinned: null })
  const open = state.pinned ?? state.hover ?? state.focus
  const bind = (key) => ({
    'data-key': key,
    onMouseEnter: () => setState((s) => ({ ...s, hover: key })),
    onMouseLeave: () => setState((s) => ({ ...s, hover: s.hover === key ? null : s.hover })),
    onFocus: () => setState((s) => ({ ...s, focus: key })),
    onBlur: () => setState((s) => ({ hover: s.hover, focus: s.focus === key ? null : s.focus, pinned: s.pinned === key ? null : s.pinned })),
    onClick: () => setState((s) => (s.pinned === key ? { hover: null, focus: null, pinned: null } : { ...s, pinned: key })),
  })
  const close = () => setState({ hover: null, focus: null, pinned: null })
  return { open, bind, close }
}

// The drawing (owner reference 2026-11-17): fixed node sizes, positions computed here so the edges meet the ports. The row wraps to the canvas width so the whole flow shows.
const PAD = 20 // room left and right of the graph
const ROW = 112 // the height of one row
const CARD = { w: 200, h: 68 } // the title wraps to two lines (T121 F13)
const START = { w: CARD.w, h: 64 }
const END = { w: 10, h: 10 } // the end of the trailing edge a last gate sits on
const PILL = { w: 148, h: 52 } // a gate pill shows up to three lines of the gate's text (T121 N6); a longer one is clamped, its panel shows it whole
const PILL_ROOM = 20 // clear room between a gate pill and every card round it (T183: at 4 to 9 px the pill looked glued to the cards)
const GAP = PILL.w + 2 * PILL_ROOM // between two cards of a row; a gate pill sits on the edge in it
const ROW_GATE = CARD.h + PILL.h + 2 * PILL_ROOM // the height of a row whose edge to the next row carries a gate: the pill fits in the gap
const TURN = 12 // the radius of an edge's turn
const PANEL_GAP = 4 // between a node and its panel
const FALLBACK_WIDTH = 700 // the canvas width when it cannot be measured (tests, no layout)

/** How many nodes fit in one row of a canvas `width` px wide (at least one). */
export const columnsFor = (width) => Math.max(1, Math.floor((width - 2 * PAD + GAP) / (CARD.w + GAP)))

/** The icon tile of a step card: on an own flow its position (the editor keeps ids through a reorder), else its id when short ("3", "1.5"), else the first letter of its name. */
const monogram = (step, own, at) => (own ? String(at + 1) : step.id.length <= 3 ? step.id : step.name.charAt(0).toUpperCase())

/**
 * One edge from a node to the next (T183). Within a row it is a straight line from the right-middle of the source to the left-middle of the target. To the next row it
 * leaves the bottom-middle of the source, turns into the gap between the two rows, runs there to above the target and turns down into its top-middle: it never runs
 * behind or beside a card. In one column that is one straight line down.
 */
function curve(a, b) {
  if (b.row === a.row) return `M ${a.x + a.w} ${a.cy} L ${b.x} ${b.cy}`
  const [ax, ay, bx, by] = [a.x + a.w / 2, a.y + a.h, b.x + b.w / 2, b.y]
  if (ax === bx) return `M ${ax} ${ay} L ${bx} ${by}`
  const ym = (ay + by) / 2
  const r = Math.min(TURN, Math.abs(bx - ax) / 2, (by - ay) / 2)
  const dx = Math.sign(bx - ax) * r
  return `M ${ax} ${ay} L ${ax} ${ym - r} Q ${ax} ${ym}, ${ax + dx} ${ym} L ${bx - dx} ${ym} Q ${bx} ${ym}, ${bx} ${ym + r} L ${bx} ${by}`
}

/** The canvas width, kept up to date; `FALLBACK_WIDTH` when it has none. */
function useWidth(ref) {
  const [width, setWidth] = useState(0)
  useLayoutEffect(() => {
    const el = ref.current
    if (!el) return undefined
    const read = () => setWidth(el.clientWidth)
    read()
    if (typeof ResizeObserver === 'undefined') return undefined
    const watch = new ResizeObserver(read)
    watch.observe(el)
    return () => watch.disconnect()
  }, [ref])
  return width || FALLBACK_WIDTH
}

function Line({ flow, placed, working, live, panel, panelId }) {
  const arrow = `arrow-${useId().replace(/[^a-z0-9]/gi, '')}` // the two arrowhead markers of this drawing: `<arrow>-idle`, `<arrow>-active`
  const canvas = useRef(null)
  const width = useWidth(canvas)
  const steps = [...stepsOf(flow), ...(flow.id === KIT ? extraSteps(flow, placed) : [])]
  const gates = list(flow.gates).map((g, n) => ({ ...g, key: `gate:${n}` }))
  const unplaced = gates.filter((g) => !steps.some((s) => s.id === g.after))
  const here = working.filter((r) => r.flow.id === flow.id)
  const count = (step) => here.filter((r) => r.step?.id === step.id).length
  const sessions = placed.filter((p) => p.flow.id === flow.id).length
  // The nodes: the start card, then the step cards. Gates are labels on the edge after their step; the gates after the last step sit on a short edge to an end mark.
  const after = (step, i) => gates.filter((g) => g.after === step.id).concat(i === steps.length - 1 ? unplaced : [])
  const nodes = [{ kind: 'start', key: 'start', ...START, active: false, gates: [] }]
  steps.forEach((step, i) => {
    const n = count(step)
    nodes.push({ kind: 'step', key: `node:${step.id}`, step, n, ...CARD, active: n > 0, gates: [] })
    const g = after(step, i)
    if (i < steps.length - 1) nodes.at(-1).gatesAfter = g
    else if (g.length > 0) nodes.push({ kind: 'end', key: 'end', ...END, active: false, gates: g })
  })
  for (let i = 0; i < nodes.length - 1; i++) nodes[i + 1].gates = nodes[i].gatesAfter ?? nodes[i + 1].gates
  const cols = Math.min(columnsFor(width), nodes.length)
  let top = 0 // of the current row; the gap above a row is wider when the edge into it carries a gate (T180 UX-26)
  nodes.forEach((node, i) => {
    node.row = Math.floor(i / cols)
    if (i > 0 && i % cols === 0) top += node.gates.length > 0 ? ROW_GATE : ROW
    const wrapped = i > 0 && node.row !== nodes[i - 1].row // the edge into this node comes down from the row above
    node.cy = top + ROW / 2
    // The end mark is smaller than a card: in a row it sits at the left of its place, on the line of the cards' middles. When it starts a row it sits under the last card,
    // where a card's top would be, below that card's middle: one line down, not a run back to the first column.
    const col = wrapped && node.kind === 'end' ? (i - 1) % cols : i % cols
    node.x = PAD + col * (CARD.w + GAP) + (wrapped ? (CARD.w - node.w) / 2 : 0)
    node.y = wrapped && node.kind === 'end' ? node.cy - CARD.h / 2 : node.cy - node.h / 2
    if (i > 0) nodes[i - 1].out = wrapped ? 'bottom' : 'right' // the side the edge to the next node leaves from: the only port of a card
  })
  const graphW = 2 * PAD + cols * CARD.w + (cols - 1) * GAP
  const graphH = top + ROW
  const edges = nodes.slice(1).map((node, i) => ({ from: nodes[i], to: node, active: i === 0 ? here.some((r) => r.step) : node.active }))
  const box = (node) => ({ left: node.x, top: node.y, width: node.w, height: node.h })
  const start = nodes[0]
  const end = nodes.find((node) => node.kind === 'end')
  // A gate button sits in the card of its source step, so focus follows the flow; its offsets are relative to that card. The gates of one edge share one pill: a stack
  // would cover the cards around it.
  const gatesOf = (from) =>
    edges
      .filter((e) => e.from === from && e.to.gates.length > 0)
      .map((e) => {
        const all = e.to.gates
        const key = `gate:${all.map((g) => g.key.slice('gate:'.length)).join(',')}`
        // the middle of the edge: of the line in a row, of the run between two rows
        const down = e.to.row !== e.from.row
        const mx = down ? (e.from.x + e.from.w / 2 + e.to.x + e.to.w / 2) / 2 : (e.from.x + e.from.w + e.to.x) / 2
        const my = down ? (e.from.y + e.from.h + e.to.y) / 2 : e.from.cy
        const many = all.length > 1 ? `${all.length} gates` : null
        return (
          <button
            key={key}
            type="button"
            className={`workflow-gate ${e.active ? 'active' : 'idle'}`}
            style={{ left: mx - PILL.w / 2 - from.x, top: my - PILL.h / 2 - from.y, width: PILL.w, height: PILL.h }}
            aria-label={[many ?? 'Gate', ...all.map((g) => g.text)].join(' · ')}
            aria-expanded={panel.open === key}
            aria-controls={panel.open === key ? panelId : undefined}
            {...panel.bind(key)}
          >
            <span aria-hidden="true">{many ?? all[0].text}</span>
          </button>
        )
      })
  return (
    <div className="workflow-canvas" ref={canvas}>
      <div className="workflow-graph" style={{ width: graphW, height: graphH }}>
        <svg className="workflow-edges" width={graphW} height={graphH} aria-hidden="true" focusable="false">
          <defs>
            {['idle', 'active'].map((state) => (
              <marker key={state} id={`${arrow}-${state}`} className={`workflow-arrow ${state}`} viewBox="0 0 8 8" refX="8" refY="4" markerWidth="8" markerHeight="8" markerUnits="userSpaceOnUse" orient="auto">
                <path d="M 0 0.5 L 8 4 L 0 7.5 Z" />
              </marker>
            ))}
          </defs>
          {edges.map((e) => (
            <path
              key={e.to.key}
              className={`workflow-edge ${e.active ? 'active' : 'idle'}`}
              data-to={e.to.key}
              d={curve(e.from, e.to)}
              markerEnd={e.to.kind === 'end' ? undefined : `url(#${arrow}-${e.active ? 'active' : 'idle'})`}
            />
          ))}
        </svg>
        <div className="workflow-start" style={box(start)}>
          <span className="workflow-start-title">Live sessions</span>
          <span className="workflow-sub">{live ? `${sessions} live` : 'no live stream'}</span>
          {start.out && <span className={`workflow-port ${start.out}`} aria-hidden="true" />}
        </div>
        <ol className="workflow-line" aria-label="Steps">
          {nodes
            .filter((node) => node.kind === 'step')
            .map((node, at) => {
              const { step, n } = node
              return (
                <li key={node.key} className="workflow-node-item" style={box(node)}>
                  <button
                    type="button"
                    className={`workflow-node${n > 0 ? ' working' : ''}`}
                    aria-label={n > 0 ? `${step.name} · ${n} working` : step.name}
                    aria-expanded={panel.open === node.key}
                    aria-controls={panel.open === node.key ? panelId : undefined}
                    {...panel.bind(node.key)}
                  >
                    <span className="workflow-tile" aria-hidden="true">{monogram(step, isOwn(flow), at)}</span>
                    <span className="workflow-text" aria-hidden="true">
                      <span className="workflow-title">{step.name}</span>
                      <span className="workflow-sub">{n > 0 ? `${n} working` : 'idle'}</span>
                    </span>
                    {node.out && <span className={`workflow-port ${node.out}`} aria-hidden="true" />}
                  </button>
                  {gatesOf(node)}
                </li>
              )
            })}
        </ol>
        {end && <div className="workflow-end" style={box(end)} aria-hidden="true" />}
      </div>
    </div>
  )
}

/** The panel of the open node or gate: its working agents (project · agent · time), or the gate's text. It sits just under its node, clamped inside the stage so it never widens the page. */
function Panel({ id, open, flow, steps, gates, working, wrap }) {
  const ref = useRef(null)
  useLayoutEffect(() => {
    const anchor = open && wrap.current ? wrap.current.querySelector(`[data-key="${open}"]`) : null
    const el = ref.current
    if (!anchor || !el) return
    const stage = wrap.current.getBoundingClientRect()
    const node = anchor.getBoundingClientRect()
    el.style.left = '0px' // measure at the left edge: a panel pushed to the right shrinks to what is left of the stage
    const at = Math.min(node.left - stage.left, stage.width - el.offsetWidth)
    el.style.left = `${Math.max(0, at)}px`
    el.style.top = `${Math.max(0, node.bottom - stage.top + PANEL_GAP)}px`
  })
  if (!open) return null
  const colon = open.indexOf(':') // a step id may hold a colon of its own
  const [kind, which] = [open.slice(0, colon), open.slice(colon + 1)]
  const step = kind === 'node' ? steps.find((s) => s.id === which) : null
  const held = kind === 'gate' ? which.split(',').map((n) => gates[Number(n)]).filter(Boolean) : [] // one pill holds the gates of its edge
  if (!step && held.length === 0) return null
  const rows = step ? working.filter((r) => r.flow.id === flow.id && r.step?.id === step.id).sort(byWho) : []
  return (
    <div id={id} ref={ref} role="region" aria-label={step ? `${step.name}: agents working` : held.length > 1 ? 'Gates' : 'Gate'} className="workflow-panel">
      {held.length === 1 && <p>{held[0].text}</p>}
      {held.length > 1 && (
        <ul>
          {held.map((g, n) => (
            <li key={n}>{g.text}</li>
          ))}
        </ul>
      )}
      {step && rows.length === 0 && <p className="muted">No agent working now.</p>}
      {step && rows.length > 0 && (
        <ul>
          {rows.map((r) => (
            <li key={`${r.session_id}-${r.agent}`}>{`${r.project} · ${r.agent} · ${takenText(r.first, r.last)}`}</li>
          ))}
        </ul>
      )}
    </div>
  )
}

function Workflow({ loaded, live, now }) {
  const [map, setMap] = useState(loaded) // each write answers the new body of the route
  const flows = useMemo(() => [...list(map.flows)].sort((a, b) => (b.id === KIT) - (a.id === KIT)), [map])
  const [chosen, setChosen] = useState(null)
  const [editing, setEditing] = useState(null) // {mode: 'new' | 'edit' | 'copy', flow, section, back} while the form is open; `back` the button that opened it
  const [asking, setAsking] = useState(false) // the delete confirm
  const [deleting, setDeleting] = useState(false)
  const [note, setNote] = useState({}) // {done} or {error} of the last write
  const [focusOn, setFocusOn] = useState(null)
  const panel = usePanel()
  const panelId = useId()
  const warnId = useId()
  const builtInId = useId()
  const wrap = useRef(null)
  const flow = flows.find((f) => f.id === chosen) ?? flows[0]
  const sessions = useMemo(() => (live ? Object.values(live.state.sessions) : []), [live])
  const seen = useMemo(() => newestSeen(sessions), [sessions])
  const placed = useMemo(() => sessions.map((session) => placeSession(session, flows, map.projects, seen)).filter((p) => p.flow), [sessions, flows, map.projects, seen])
  const working = useMemo(() => workingAgents(placed, now), [placed, now])
  useEffect(() => {
    if (focusOn === null) return
    document.querySelector(`main.workflow ${focusOn}`)?.focus()
    setFocusOn(null)
  }, [focusOn])
  if (!flow) return <p className="muted">The route sent no flow.</p>
  const steps = [...stepsOf(flow), ...(flow.id === KIT ? extraSteps(flow, placed) : [])]
  const lost = [...new Set(placed.filter((p) => p.flow.id === flow.id && !p.rows.some((r) => r.step)).map((p) => p.session.project))].sort()
  const button = (name) => `[data-focus="${name}"]`
  const choose = (id) => {
    setChosen(id)
    setAsking(false)
    setNote({})
  }
  const edit = (mode, back = mode, section) => {
    panel.close()
    setNote({})
    setEditing({ mode, flow: mode === 'new' ? undefined : flow, section, back })
  }
  const ask = (open) => {
    setNote({})
    setAsking(open)
    setFocusOn(button(open ? 'keep' : 'delete'))
  }
  async function remove() {
    setDeleting(true)
    try {
      setMap(await sendJson('DELETE', `/api/kit/flows/${encodeURIComponent(flow.id)}`))
      setChosen(null)
      setNote({ done: 'Flow deleted.' })
      setFocusOn(button('new'))
    } catch (e) {
      setNote({ error: e.message })
      setFocusOn(button('delete'))
    } finally {
      setAsking(false)
      setDeleting(false)
    }
  }
  if (editing)
    return (
      <FlowEditor
        mode={editing.mode}
        flow={editing.flow}
        section={editing.section}
        flows={flows}
        projects={map.projects}
        onWritten={setMap}
        onSaved={(body, id) => {
          setMap(body)
          setChosen(id)
          setEditing(null)
          setNote({ done: 'Flow saved.' })
          setFocusOn('.periods button[aria-pressed="true"]')
        }}
        onCancel={() => {
          setEditing(null)
          setFocusOn(button(editing.back))
        }}
      />
    )
  // with an own file that was refused, a write would be refused too: every write button is off and says why (FR-119). A built-in is changed only through a copy (T169).
  const off = map.own_error ? { disabled: true, 'aria-describedby': warnId } : {}
  const ownOnly = map.own_error ? off : isOwn(flow) ? {} : { disabled: true, 'aria-describedby': builtInId }
  const pick = (f) => (
    <button key={f.id} type="button" aria-pressed={f.id === flow.id} onClick={() => choose(f.id)}>
      {f.name}
    </button>
  )
  const mine = flows.filter(isOwn)
  return (
    <>
      {map.own_error && (
        <p id={warnId} role="alert" className="error">{`Your own flows are not used: ${map.own_error}. Editing is off until the file is fixed.`}</p>
      )}
      <div className="flow-groups" role="group" aria-label="Flow">
        <section className="flow-group" role="group" aria-labelledby={`${builtInId}-built`}>
          <h2 id={`${builtInId}-built`}>Built-in</h2>
          <div className="periods">{flows.filter((f) => !isOwn(f)).map(pick)}</div>
        </section>
        <section className="flow-group" role="group" aria-labelledby={`${builtInId}-mine`}>
          <h2 id={`${builtInId}-mine`}>My flows</h2>
          {mine.length > 0 ? (
            <div className="periods">{mine.map(pick)}</div>
          ) : (
            <div className="flow-empty">
              <p className="muted">No flows of your own yet. An own flow is your list of steps and checks; the live sessions of the repositories you assign to it are drawn on it.</p>
              <button type="button" data-focus="first" onClick={() => edit('new', 'first')} {...off}>
                New flow
              </button>
            </div>
          )}
        </section>
      </div>
      {asking ? (
        <div className="actions" role="group" aria-label="Delete flow">
          <p>{`Delete “${flow.name}”? Its repository assignments go too.`}</p>
          <button type="button" className="danger" disabled={deleting} onClick={remove}>
            Delete flow
          </button>
          <button type="button" data-focus="keep" disabled={deleting} onClick={() => ask(false)}>
            Keep it
          </button>
        </div>
      ) : (
        <div className="actions" role="group" aria-label="Flow actions">
          <button type="button" className="solid" data-focus="new" onClick={() => edit('new')} {...off}>
            New flow
          </button>
          <button type="button" data-focus="copy" onClick={() => edit('copy')} {...off}>
            Copy
          </button>
          <button type="button" data-focus="edit" onClick={() => edit('edit')} {...ownOnly}>
            Edit
          </button>
          <button type="button" data-focus="assign" onClick={() => edit('edit', 'assign', 'repos')} {...ownOnly}>
            Assign to repositories
          </button>
          <button type="button" className="danger" data-focus="delete" onClick={() => ask(true)} {...ownOnly}>
            Delete
          </button>
          {!map.own_error && !isOwn(flow) && (
            <p id={builtInId} className="muted">
              Built-in: copy it to change it.
            </p>
          )}
        </div>
      )}
      {note.done && (
        <p role="status" className="muted">
          {note.done}
        </p>
      )}
      {note.error && (
        <p role="alert" className="error">
          {note.error}
        </p>
      )}
      <h2>{flow.name}</h2>
      <div className="workflow-stage" ref={wrap} onKeyDown={(e) => e.key === 'Escape' && panel.close()}>
        <Line flow={flow} placed={placed} working={working} live={live} panel={panel} panelId={panelId} />
        <Panel id={panelId} open={panel.open} flow={flow} steps={steps} gates={list(flow.gates)} working={working} wrap={wrap} />
      </div>
      {lost.length > 0 && <p className="muted workflow-unknown">{`step not known yet: ${lost.join(', ')}`}</p>}
    </>
  )
}

/** `// kit` › Workflow: a flow picker and the chosen flow (the kit's pipeline, plain prompts, or the owner's) as one line of nodes. A node with an agent working now is highlighted; hover, focus or a tap opens who works there: project, agent, time taken. Metadata only (NFR-002). */
export default function WorkflowView({ nested = false }) {
  const map = useLoad(loadMap, [])
  const live = useContext(LiveContext) // null outside a LiveProvider: no live layer
  const [now, setNow] = useState(Date.now())
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), TICK_MS)
    return () => clearInterval(timer)
  }, [])
  const liveLine = !live ? 'No live stream on this page: sessions and agents are not placed.' : LINK[live.link]
  return (
    <main className="workflow">
      <Title nested={nested}>Workflow</Title>
      <p className="muted">Pick a flow. A highlighted step has an agent working now; tap or hover it to see who.</p>
      {liveLine && <p className="muted">{liveLine}</p>}
      {map.status === 'loading' && <Loading label="Loading workflow" />}
      {map.status === 'error' && (
        <p role="alert" className="error">
          Could not load workflow: {map.message}
        </p>
      )}
      {map.status === 'ready' && <Workflow loaded={map.data} live={live} now={now} />}
    </main>
  )
}
