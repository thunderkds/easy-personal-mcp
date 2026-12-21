import { useEffect, useRef, useState } from 'react'
import { getProcesses } from './api.js'
import ChatFrame, { ChatLog } from './ChatFrame.jsx'
import { ago, localTime } from './format.js'
import { ID_CHARS } from './SessionName.jsx'
import Conversation, { AGENTS_POLL_MS, stateOf, treeOf, typeOf, useAgents, useOwners } from './SubAgents.jsx'

// The tree of one main session (T196, FR-167), in the Live and in the Past list: its sub-agents and the sub-processes it started, each with what is inside it
// one level further in. A click on one opens its own conversation. Names, ids, times and the name of a slash command only; no message text.

const isId = (v) => typeof v === 'string' && v !== ''
const known = (list) => (Array.isArray(list) ? list.filter((p) => p && typeof p === 'object' && isId(p.id)) : [])

/** Every sub-process below the session, read now and every 5 s. `status`: loading | ready | error (also a server with no such route: `processes` is empty). */
function useProcesses(sessionId) {
  const [state, setState] = useState({ status: 'loading', processes: [], total: 0 })
  useEffect(() => {
    let current = true
    let out = false
    let timer = null
    const tick = async () => {
      if (out) return
      out = true
      try {
        const body = await getProcesses(sessionId)
        if (!current) return
        const processes = known(body?.processes)
        setState({ status: 'ready', processes, total: Number.isInteger(body?.total) ? body.total : processes.length })
      } catch (e) {
        if (!current) return
        if (e?.status === 404) clearInterval(timer) // an older server: asking again changes nothing
        setState((s) => (s.status === 'ready' ? s : { status: e?.status === 404 ? 'ready' : 'error', processes: [], total: 0 }))
      } finally {
        out = false
      }
    }
    tick()
    timer = setInterval(tick, AGENTS_POLL_MS)
    return () => {
      current = false
      clearInterval(timer)
    }
  }, [sessionId])
  return state
}

const nameOfProcess = (p) => [p.project || 'session', p.command].filter(Boolean).join(' ')

/** One line of the tree and what is under it. */
function Line({ name, id, kind, state, picked, onPick, children }) {
  return (
    <li className="inside-node">
      <button type="button" className="inside-line" aria-current={picked ? 'true' : undefined} onClick={onPick}>
        <span className="inside-name">{name}</span>
        <span className="live-id" title={id}>
          {id.slice(0, ID_CHARS)}
        </span>
        <span className="inside-state" data-state={state.data}>{`${kind} · ${state.text}`}</span>
      </button>
      {children}
    </li>
  )
}

const RUNNING_FIRST = (a, b) => (b.state.data === 'waiting') - (a.state.data === 'waiting') || (b.state.data === 'running') - (a.state.data === 'running')

/** The sub-agents of one session: a sub-agent another one started is one level further in (as in the Sub-agents tab). */
function Agents({ sessionId, live, isPicked, onPick }) {
  const list = useAgents(sessionId)
  const owners = useOwners(sessionId, list.agents)
  const { roots, kids } = treeOf(list.agents, owners)
  const said = (a) => {
    const state = stateOf(a)
    if (state === 'finished') return { text: 'done', data: 'done' }
    return state === 'running' && live ? { text: 'running', data: 'running' } : { text: 'state unknown', data: 'unknown' } // nothing runs in a session that is gone
  }
  const draw = (all) =>
    all
      .map((a) => ({ a, state: said(a) }))
      .sort(RUNNING_FIRST)
      .map(({ a, state }) => {
        const under = kids.get(a.id) ?? []
        const pick = { session: sessionId, agent: a.id, name: typeOf(a), kind: 'sub-agent' }
        return (
          <Line key={a.id} name={pick.name} id={a.id} kind="sub-agent" state={state} picked={isPicked(pick)} onPick={() => onPick(pick)}>
            {under.length > 0 && <ul className="inside-list">{draw(under)}</ul>}
          </Line>
        )
      })
  return (
    <>
      {draw(roots)}
      {list.total > list.agents.length && <li className="muted">{`The newest ${list.agents.length} of ${list.total} sub-agents.`}</li>}
      {list.status === 'error' && <li className="muted">The sub-agents cannot be listed right now.</li>}
    </>
  )
}

/**
 * The tree below the row of the main session `sessionId`. `live`: the session is still there, so its sub-agents can run. `stateOfProcess(id)`: `{text, data}` of a
 * sub-process in the live list, else null: it is done there; left out (Past), the line says when it last wrote. `picked`: `{session, agent}` of the one open in the
 * panel, or null. `onPick(pick)`: `{session, agent, name, kind, process}`; `agent` is null for a sub-process.
 */
export default function Inside({ sessionId, name, live = false, stateOfProcess, picked = null, onPick }) {
  const { status, processes, total } = useProcesses(sessionId)
  const ids = new Set(processes.map((p) => p.id))
  const isPicked = (pick) => picked !== null && picked.session === pick.session && (picked.agent ?? null) === (pick.agent ?? null)
  const under = (id) => processes.filter((p) => p.id !== id && (p.parent === id || (id === sessionId && !ids.has(p.parent)))) // one whose parent is not in the answer (it is cut at 200) stands at the top
  const said = (p) => {
    if (!stateOfProcess) return { text: p.last ? ago(p.last) : 'no time', data: 'past' }
    return stateOfProcess(p.id) ?? { text: 'done', data: 'done' }
  }
  const draw = (id) =>
    under(id)
      .map((p) => ({ p, state: said(p) }))
      .sort(RUNNING_FIRST)
      .map(({ p, state }) => {
        const pick = { session: p.id, agent: null, name: nameOfProcess(p), kind: 'sub-process', process: p }
        const kids = under(p.id)
        return (
          <Line key={p.id} name={pick.name} id={p.id} kind="sub-process" state={state} picked={isPicked(pick)} onPick={() => onPick(pick)}>
            {(p.agents > 0 || kids.length > 0) && (
              <ul className="inside-list">
                {p.agents > 0 && <Agents sessionId={p.id} live={state.data === 'running' || state.data === 'waiting'} isPicked={isPicked} onPick={onPick} />}
                {draw(p.id)}
              </ul>
            )}
          </Line>
        )
      })
  return (
    <ul className="inside-list inside-tree" aria-label={`Inside ${name}`}>
      <Agents sessionId={sessionId} live={live} isPicked={isPicked} onPick={onPick} />
      {draw(sessionId)}
      {total > processes.length && <li className="muted">{`The newest ${processes.length} of ${total} sub-processes.`}</li>}
      {status === 'error' && <li className="muted">The sub-processes cannot be listed right now.</li>}
    </ul>
  )
}

/** The same tree above the panel of a terminal, which hides the list while it is open: closed until asked for. */
export function InsideFold({ words, ...tree }) {
  const [open, setOpen] = useState(false)
  return (
    <div className="inside-fold">
      <button type="button" aria-expanded={open} onClick={() => setOpen((o) => !o)}>
        <span aria-hidden="true">{open ? '▾ ' : '▸ '}</span>
        {words}
      </button>
      {open && <Inside {...tree} />}
    </div>
  )
}

/** The panel of a sub-agent, or of a sub-process that is not in the live list: its conversation, read-only. `live`: its session still runs. Esc and Back go to the main session's. */
export function InsidePanel({ pick, mainName, live = false, id, onBack }) {
  const heading = useRef(null)
  useEffect(() => heading.current?.focus(), [])
  const p = pick.process
  return (
    <section
      id={id}
      className="card session-panel chat-panel"
      aria-label={`${pick.name}, ${pick.kind} of ${mainName}`}
      onKeyDown={(e) => {
        if (e.key === 'Escape' && !e.nativeEvent.isComposing) onBack()
      }}
    >
      <ChatFrame
        title={pick.name}
        headingRef={heading}
        where={`inside ${mainName}`}
        state={{ text: `${pick.kind}: read-only`, data: 'idle' }}
        onBack={onBack}
        backLabel={`Back to ${mainName}`}
        details={
          <dl className="session-facts">
            <dt>{pick.agent ? 'Sub-agent' : 'Session'}</dt>
            <dd className="mono">{pick.agent ?? pick.session}</dd>
            {p && (
              <>
                <dt>First record</dt>
                <dd>{p.first ? localTime(p.first) : 'unknown'}</dd>
                <dt>Last written</dt>
                <dd>{p.last ? localTime(p.last) : 'unknown'}</dd>
              </>
            )}
          </dl>
        }
      >
        {(listIn) => (
          <ChatLog>
            <Conversation sessionId={pick.session} live={live} start={pick.agent ? { id: pick.agent, type: pick.name } : null} listIn={listIn} />
          </ChatLog>
        )}
      </ChatFrame>
    </section>
  )
}
