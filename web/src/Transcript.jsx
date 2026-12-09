import { memo, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react'
import { getTranscript } from './api.js'
import Markdown from './Markdown.jsx'
import { groupSteps, isName, isSpawn, labelText, readTodos, stepState, stepWords, summary, turnWords } from './steps.js'

// The conversation of one open session (T118, FR-123, FR-128): read from the server on demand, every 2 s while this component is on the page, and
// held in React state only. Nothing of it goes to `localStorage`, a URL or the console (DDR-0007). Every text is React text, never HTML.
export const TRANSCRIPT_POLL_MS = 2000
export const CUT_NOTE = 'Cut at 16,000 characters'
const NEAR_BOTTOM = 48 // px: a log scrolled further up than this is not pulled down by a new entry

const textOf = (v) => (typeof v === 'string' ? v : '')

const keep = (a, b) => (b === null || b === undefined ? a : b)
/** A tool entry merged with the one already listed under its id, field by field: a null never replaces a value (a result may come before its call, or alone). */
function joinTool(old, e) {
  const out = { ...old, ...e }
  for (const f of ['name', 'label', 'input', 'result']) out[f] = keep(old[f], e[f])
  out.orphan = old.orphan === true && e.orphan === true // the call was seen: no longer an orphan
  out.cut = old.cut === true || e.cut === true
  out.is_error = old.is_error === true || e.is_error === true
  // The entry sits where its call is: the smaller offset of the two, so a trim at it (and Load earlier from it) never starts after the call.
  const offsets = [old.offset, e.offset].filter((o) => typeof o === 'number')
  if (offsets.length > 0) out.offset = Math.min(...offsets)
  return out
}

/**
 * New entries into the list. A tool entry whose id is already listed is merged in place, in either order of call and result. A message the owner typed while
 * Claude worked can come again as a record of its own, with the same id at another offset: it is listed once (T156). One record's blocks share both.
 */
function merge(old, incoming, tag, front) {
  if (incoming.length === 0) return old
  const list = [...old]
  const typed = new Map(list.filter((e) => e.kind === 'user' && isName(e.id)).map((e) => [e.id, e.offset])) // message id -> where its record is
  const again = (e) => {
    if (e.kind !== 'user' || !isName(e.id)) return false
    if (!typed.has(e.id)) typed.set(e.id, e.offset)
    return typed.get(e.id) !== e.offset
  }
  const fresh = []
  let at = null // tool id -> index in `list`, built once and only when a tool entry comes
  const byId = new Map() // tool id -> index in `fresh`
  for (const e of incoming) {
    if (again(e)) continue
    if (e.kind !== 'tool' || !isName(e.id)) {
      fresh.push({ ...e, k: tag() })
      continue
    }
    if (at === null) {
      at = new Map()
      list.forEach((x, i) => x.kind === 'tool' && isName(x.id) && at.set(x.id, i))
    }
    if (at.has(e.id)) {
      const i = at.get(e.id)
      list[i] = { ...joinTool(list[i], e), k: list[i].k }
    } else if (byId.has(e.id)) {
      const i = byId.get(e.id)
      fresh[i] = { ...joinTool(fresh[i], e), k: fresh[i].k }
    } else {
      byId.set(e.id, fresh.length)
      fresh.push({ ...e, k: tag() })
    }
  }
  return front ? [...fresh, ...list] : [...list, ...fresh]
}

export const MAX_KEPT = 2000 // the newest entries kept on the page; Load earlier reaches the rest from `start`
/** The newest MAX_KEPT entries, cut at an entry that says its offset, and that offset: the new `start`. Without one the list is kept whole. */
function trim(list) {
  if (list.length <= MAX_KEPT) return null
  for (let i = list.length - MAX_KEPT; i < list.length; i += 1) if (typeof list[i].offset === 'number') return { list: list.slice(i), start: list[i].offset }
  return null
}

/** Where the page starts in the file: the answer's `start`, else the first entry's `offset`; null when neither is a number. */
const startOf = (page) => (typeof page.start === 'number' ? page.start : typeof page.entries[0]?.offset === 'number' ? page.entries[0].offset : null)
const readPage = (page) => (page && typeof page === 'object' && Array.isArray(page.entries) ? page : null)

/** `agent`: one sub-agent's log of the session (FR-130) instead of the main thread. Offsets belong to one file, so a new `agent` starts from nothing. */
function useTranscript(sessionId, agent) {
  const [state, setState] = useState({ status: 'loading', entries: [], start: null, message: '', stale: false, earlier: false })
  const next = useRef(null) // the offset to poll from
  const counter = useRef(0)
  const tag = () => ++counter.current
  const earlierOut = useRef(false)
  const startRef = useRef(null)
  const listRef = useRef([]) // the entries as last drawn
  const loadedEarlier = useRef(false) // the owner asked for older entries: they are not trimmed away behind them
  useEffect(() => {
    let current = true
    let out = false
    let timer = null
    // a different file: nothing of the last one (offset, start, entries) is kept; a first mount is already clean and sets no state
    next.current = null
    startRef.current = null
    listRef.current = []
    loadedEarlier.current = false
    setState((s) => (s.status === 'loading' && s.entries.length === 0 ? s : { status: 'loading', entries: [], start: null, message: '', stale: false, earlier: false }))
    const fail = (e) => {
      if (e?.status === 404 && timer !== null) clearInterval(timer) // the file is gone: asking again changes nothing; a network error is retried
      setState((s) => (s.status === 'ready' ? { ...s, stale: true } : { ...s, status: 'error', message: e?.message || 'The conversation cannot be read.' }))
    }
    const tick = async () => {
      if (out) return
      out = true
      try {
        const first = next.current === null
        const page = readPage(await getTranscript(sessionId, first ? { agent } : { after: next.current, agent }))
        if (!current) return
        if (!page) return fail(new Error('The conversation came in a shape this page cannot read.'))
        if (typeof page.next === 'number') next.current = page.next
        if (first) startRef.current = startOf(page)
        if (!first && page.entries.length === 0) {
          // nothing new: the drawn state stays as it is (no new array, no new draw); only a stale note is cleared
          setState((s) => (s.status === 'ready' && !s.stale ? s : { ...s, status: 'ready', message: '', stale: false }))
          return
        }
        let list = first ? merge([], page.entries, tag, false) : merge(listRef.current, page.entries, tag, false)
        const cut = loadedEarlier.current ? null : trim(list)
        if (cut) {
          list = cut.list
          startRef.current = cut.start
        }
        listRef.current = list
        setState((s) => ({ status: 'ready', message: '', stale: false, entries: list, start: startRef.current, earlier: s.earlier }))
      } catch (e) {
        if (current) fail(e)
      } finally {
        out = false
      }
    }
    tick()
    timer = setInterval(tick, TRANSCRIPT_POLL_MS)
    return () => {
      current = false
      clearInterval(timer)
    }
  }, [sessionId, agent])
  /** *Load earlier*: the entries before the first one shown. Offered only when the server said where the page starts. */
  const loadEarlier = useCallback(async () => {
    if (earlierOut.current || startRef.current === null) return
    earlierOut.current = true
    setState((s) => ({ ...s, earlier: true }))
    try {
      const page = readPage(await getTranscript(sessionId, { before: startRef.current, agent }))
      if (!page) throw new Error('The earlier part came in a shape this page cannot read.')
      const s = startOf(page)
      startRef.current = s !== null && s < startRef.current ? s : null
      loadedEarlier.current = true
      listRef.current = merge(listRef.current, page.entries, tag, true)
      setState((old) => ({ ...old, entries: listRef.current, start: startRef.current, earlier: false, stale: false }))
    } catch {
      setState((s) => ({ ...s, earlier: false, stale: true }))
    } finally {
      earlierOut.current = false
    }
  }, [sessionId, agent])
  return [state, loadEarlier]
}

/** A text block of one tool call: pre-wrapped React text that scrolls inside itself. */
function Block({ text, label }) {
  return (
    <pre className="turn-pre" tabIndex={0} aria-label={label}>
      {text}
    </pre>
  )
}

const ICON = {
  read: <path d="M4 1.8h5l3 3v9.4H4zM9 1.8v3h3" />,
  edit: <path d="M3 13l.6-2.8 7.2-7.2 2.2 2.2-7.2 7.2z" />,
  command: <path d="M2.5 4l4 4-4 4M8 12.5h5.5" />,
  search: <path d="M11 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0zM10 10l3.5 3.5" />,
  other: <path d="M8 5.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z" />,
}
ICON.agent = ICON.other
const Icon = ({ kind }) => (
  <svg className="turn-icon" viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" strokeWidth="1.4" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
    {ICON[kind]}
  </svg>
)
const Arrow = () => (
  <svg className="turn-arrow" viewBox="0 0 12 12" width="12" height="12" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
    <path d="M4 2.5L7.5 6 4 9.5" />
  </svg>
)

/** A call in words (FR-152): what moves while it runs, the words, and its state when the words do not say it. `e`: a tool entry, or an app session's own tool item. */
export function StepWords({ e, state }) {
  const { kind, text, name } = stepWords(e, state)
  return (
    <>
      {state === 'running' ? <span className="spinner" aria-hidden="true" /> : <Icon kind={kind} />}
      <span className="turn-words">
        {text}
        {name && <> <span className="turn-name">{name}</span></>}
      </span>
      {(kind === 'agent' || state === 'failed' || state === 'no result') && <> <span className="turn-state" data-state={state}>{state}</span></>}
    </>
  )
}

/** The end of the conversation while its session, or the sub-agent whose log it is, works. */
export const Working = () => (
  <li className="turn turn-working">
    <span className="turn-dots" aria-hidden="true">
      <i />
      <i />
      <i />
    </span>
    Claude is working
  </li>
)

const TODO_MARK = { pending: ['○', 'pending'], in_progress: ['◐', 'in progress'], completed: ['●', 'done'] }

/**
 * One tool call: a closed line in words; a click opens its tool name, its input and its result. A TodoWrite call with a readable list shows it as a checklist,
 * always. A sub-agent's call is a card with *Open log* when its log is known. `grouped`: it is a step of an open group.
 */
const Tool = memo(function Tool({ e, state, open, grouped, log, onToggle, onOpenLog }) {
  const todos = readTodos(e.name, e.input)
  const label = e.orphan === true && !isName(e.name) ? 'result of an earlier call' : [isName(e.name) ? e.name : 'a tool', labelText(e.label)].filter(Boolean).join(' · ')
  const input = textOf(e.input)
  const result = textOf(e.result)
  return (
    <li className={`turn turn-tool-call${isSpawn(e) ? ' turn-agent' : ''}`} data-grouped={grouped || undefined}>
      <button type="button" className="turn-fold" data-k={e.k} aria-expanded={open} onClick={() => onToggle(e.k, grouped)}>
        <StepWords e={e} state={state} />
        <Arrow />
      </button>
      {log && (
        <button type="button" className="turn-open" onClick={() => onOpenLog(log)}>
          Open log
        </button>
      )}
      {todos && (
        <ul className="turn-todos" aria-label="Todo list">
          {todos.length === 0 && <li className="muted">The list is empty.</li>}
          {todos.map((t, i) => (
            <li key={i} data-status={t.status}>
              <span className="turn-todo-mark" role="img" aria-label={TODO_MARK[t.status][1]}>
                {TODO_MARK[t.status][0]}
              </span>
              <span className="turn-todo-text">{t.content}</span>
            </li>
          ))}
        </ul>
      )}
      {open && (
        <div className="turn-detail">
          <span className="turn-tool-name">{label}</span>
          {!todos && (
            <>
              <span className="turn-who">{e.name === 'Bash' ? 'Command' : 'Input'}</span>
              {input ? <Block text={input} label={`Input of ${label}`} /> : <span className="muted">No input.</span>}
            </>
          )}
          <span className="turn-who">Result</span>
          {result ? <Block text={result} label={`Result of ${label}`} /> : <span className="muted">{e.result !== null && e.result !== undefined ? 'Empty result.' : state === 'running' ? 'No result yet.' : 'No result.'}</span>}
          {e.cut === true && <span className="muted turn-cut">{CUT_NOTE}</span>}
        </div>
      )}
    </li>
  )
})

/** Two or more finished calls in a row as one line. The steps of an open one are the next items of the log, so a step keeps its place on the page when it joins. */
const Group = memo(function Group({ group, open, grouped, onToggle }) {
  return (
    <li className="turn turn-group" data-grouped={grouped || undefined}>
      <button type="button" className="turn-fold" data-group={group.key} aria-expanded={open} onClick={() => onToggle(group.steps, open)}>
        <Icon kind={stepWords(group.steps[0], 'finished').kind} />
        <span className="turn-words">{summary(group.steps)}</span>
        <Arrow />
      </button>
    </li>
  )
})

/**
 * Automatic messages in a row as one line (T156, FR-155). Those of an open one are the next items of the log, as the steps of a group are. In the brain chat the
 * line is a whole automatic turn and names its answers and steps too (T161, FR-157).
 */
const Autos = memo(function Autos({ group, open, onToggle }) {
  return (
    <li className="turn turn-autos">
      <button type="button" className="turn-fold" data-group={group.key} aria-expanded={open} onClick={() => onToggle(group.autos, open)}>
        <Icon kind="other" />
        <span className="turn-words">{turnWords(group)}</span>
        <Arrow />
      </button>
    </li>
  )
})

/** What the owner opened, by the entries' own keys `k`: steps that show their input, and the steps or automatic messages whose line shows them. A line is open when one of its members is in `groups`. */
function useOpened() {
  const [opened, setOpened] = useState({ steps: new Set(), groups: new Set() })
  const change = (edit) =>
    setOpened((old) => {
      const next = { steps: new Set(old.steps), groups: new Set(old.groups) }
      edit(next)
      return next
    })
  const onStep = useCallback(
    (k, grouped) =>
      change(({ steps, groups }) => {
        if (!steps.delete(k)) {
          steps.add(k)
          groups.add(k) // when this step joins a group later, the group is open round it
        } else if (!grouped) groups.delete(k)
      }),
    [],
  )
  const onGroup = useCallback((list, open) => change(({ groups }) => list.forEach((e) => (open ? groups.delete(e.k) : groups.add(e.k)))), [])
  return [opened, onStep, onGroup]
}

const WHO = { user: 'You', reply: 'Reply from the app', assistant: 'Claude', prompt: 'Prompt' }

/**
 * One text of the conversation (T151, FR-151): the owner's message or reply is a bubble with the characters as typed, Claude's text is drawn with its formatting.
 * "You" and "Claude" are said to a screen reader only: the look says it to the eye. `prompted`: a sub-agent's log, where the owner wrote no message.
 * `label`: another name for the writer, said to a screen reader (T171: "Answer:" before the brain's reply in the Brain chat).
 */
export function Message({ kind, text, cut, prompted, label }) {
  const who = prompted && kind === 'user' ? 'prompt' : kind
  return (
    <li className={`turn turn-${kind}`}>
      <span className={who === 'user' || who === 'assistant' ? 'turn-who sr-only' : 'turn-who'}>{label ?? WHO[who]}</span>
      {kind === 'assistant' ? (
        <div className="turn-text">
          <Markdown text={textOf(text)} />
        </div>
      ) : (
        <p className="turn-text">{textOf(text)}</p>
      )}
      {cut === true && <span className="muted turn-cut">{CUT_NOTE}</span>}
    </li>
  )
}

/** A message a program wrote, in its open line (`auto`), or one whose writer is not certain (`note`): always the characters as sent. */
const Other = ({ e }) => (
  <li className={`turn turn-${e.kind}`} data-grouped={e.kind === 'auto' || undefined}>
    {e.kind === 'note' && <span className="turn-who">{e.hook === true ? 'Stop hook feedback' : 'Not typed in this chat, or not known'}</span>}
    <p className="turn-text">{textOf(e.text)}</p>
    {e.cut === true && <span className="muted turn-cut">{CUT_NOTE}</span>}
  </li>
)

const KINDS = ['user', 'reply', 'auto', 'note', 'assistant', 'tool', 'skipped'] // the entry kinds the route gives (`kind`, FR-123); any other draws nothing
export const undrawable = (n, m) => `${n} of ${m} entries cannot be shown on this page.` // AC 5: entries whose kind this page does not know

const Entry = memo(function Entry({ e, prompted, grouped }) {
  if (e.kind === 'user' || e.kind === 'reply' || e.kind === 'assistant') return <Message kind={e.kind} text={e.text} cut={e.cut} prompted={prompted} />
  if (e.kind === 'auto' || e.kind === 'note') return <Other e={e} />
  if (e.kind === 'skipped') {
    const n = Number.isInteger(e.count) && e.count > 0 ? e.count : 1
    return <li className="turn muted turn-skipped" data-grouped={grouped || undefined}>{n === 1 ? '1 other record' : `${n} other records`}</li>
  }
  return null // a kind this page does not know shows nothing
})

/**
 * The log of one session. `children` is drawn while the conversation loads and when it cannot be read (a gone file, an older server): the panel gives the tool
 * calls seen since the page opened. Give it `key={sessionId}`.
 * `agent` (FR-130): the id of the sub-agent whose log this is, none for the main thread. `subs`: a Map from a call id to the sub-agent `{id, state}` that call
 * started; an `Agent` / `Task` entry whose id is in it says that state and gets *Open log*, which calls `onOpenLog(agent id)`.
 * `working` (FR-152): whoever writes this log works now; a call with no result is running only then.
 * `brain` (T161, FR-157): the main log of the live brain chat; Claude's answers to automatic messages fold into their line too.
 */
export default function Transcript({ sessionId, agent, subs, working = false, brain = false, onOpenLog, children }) {
  const [t, loadEarlier] = useTranscript(sessionId, agent)
  const [opened, onStep, onGroup] = useOpened()
  const lines = useMemo(() => groupSteps(t.entries, { brain, working }), [t.entries, brain, working])
  const focused = useRef(null) // the closed or open line of a step that has the focus
  const log = useRef(null)
  const stick = useRef(true) // a log at the bottom follows new entries; one scrolled up stays where the owner left it
  const last = t.entries.at(-1)?.k
  const unknown = t.entries.filter((e) => !KINDS.includes(e.kind)).length
  useEffect(() => {
    const el = log.current
    if (el && stick.current) el.scrollTop = el.scrollHeight
  }, [last, working])
  const follow = (el) => {
    stick.current = el.scrollHeight - el.scrollTop - el.clientHeight < NEAR_BOTTOM
  }
  useLayoutEffect(() => {
    if (log.current) follow(log.current) // a line opened at the bottom is being read: the next entry does not pull it away
  }, [opened])
  useLayoutEffect(() => {
    const el = focused.current
    if (!el || el.isConnected) return
    focused.current = null
    // the closed line it went into: a group of steps, or an automatic turn (T161), or a group inside an open turn
    const holder = (list) => {
      const x = list.find((l) => !l.entry && l.entries.some((e) => String(e.k) === el.dataset.k))
      return x?.turn && x.autos.some((e) => opened.groups.has(e.k)) ? (holder(x.inner) ?? x) : x
    }
    const group = holder(lines)
    if (group && document.activeElement === document.body) log.current?.querySelector(`[data-group="${group.key}"]`)?.focus({ preventScroll: true })
  }, [lines, opened])
  if (t.status === 'loading')
    return (
      <>
        <p role="status" className="muted">Loading the conversation</p>
        {children}
      </>
    )
  if (t.status === 'error')
    return (
      <>
        <p role="status" className="muted">{`The conversation cannot be shown: ${t.message}`}</p>
        {children}
      </>
    )
  const draw = (e, grouped) => {
    if (e.kind !== 'tool') return <Entry key={e.k} e={e} prompted={isName(agent)} grouped={grouped} />
    const sub = isSpawn(e) && isName(e.id) ? subs?.get(e.id) : undefined
    const state = isSpawn(e) && e.is_error !== true ? (sub?.state ?? 'state unknown') : stepState(e, working)
    return <Tool key={e.k} e={e} state={state} open={opened.steps.has(e.k)} grouped={grouped} log={sub?.id} onToggle={onStep} onOpenLog={onOpenLog} />
  }
  // one flat list: a step that joins a group stays the same item of the page, with its focus and its scroll place
  const drawLine = (line, grouped) => {
    if (line.entry) return draw(line.entry, grouped)
    const open = (line.steps ?? line.autos).some((e) => opened.groups.has(e.k))
    const Line = line.steps ? Group : Autos
    const head = <Line key={line.key} group={line} open={open} grouped={grouped} onToggle={onGroup} />
    if (line.turn) return [head, ...(open ? line.inner.flatMap((x) => drawLine(x, true)) : line.kept.map((e) => draw(e, false)))] // T161: what is kept stays in view
    return [head, ...(open ? line.entries.map((e) => draw(e, true)) : [])]
  }
  return (
    <>
      {t.stale && <p role="status" className="muted">Cannot refresh the conversation right now. Showing the last answer.</p>}
      <ol
        ref={log}
        role="log"
        aria-label="Conversation"
        className="session-log"
        tabIndex={0}
        onScroll={(ev) => follow(ev.currentTarget)}
        onFocus={(ev) => {
          focused.current = ev.target.dataset.k ? ev.target : null
        }}
        onBlur={() => {
          focused.current = null
        }}
      >
        {t.start !== null && t.start > 0 && (
          <li className="turn-earlier">
            <button type="button" disabled={t.earlier} onClick={loadEarlier}>
              Load earlier
            </button>
          </li>
        )}
        {t.entries.length === 0 && <li className="muted">Nothing yet.</li>}
        {unknown > 0 && <li className="muted">{undrawable(unknown, t.entries.length)}</li>}
        {lines.flatMap((line) => drawLine(line, false))}
        {working && <Working />}
      </ol>
    </>
  )
}
