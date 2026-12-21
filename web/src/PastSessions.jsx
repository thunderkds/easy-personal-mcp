import { Fragment, useCallback, useEffect, useRef, useState } from 'react'
import { getPastSessions } from './api.js'
import ChatFrame, { ChatLog } from './ChatFrame.jsx'
import { why } from './Composer.jsx'
import { ago, localTime } from './format.js'
import { FilterFold, isProjectFilter } from './LiveFilters.jsx'
import SessionName, { ID_CHARS, titleOf } from './SessionName.jsx'
import Conversation from './SubAgents.jsx'
import Inside, { InsidePanel } from './Inside.jsx'
import { insideText } from './parents.js'

// The Past switch of the Live view (T119, FR-126, FR-128): sessions from the store's metadata, newest first, 50 a page, with the filters of the Live list that
// fit a past session (project, kind), a date range and Load more. Opening one shows its conversation, read-only, from the same route as a live one (FR-123);
// Resume and Fork start an app session as the Live panel does (FR-112). Names, ids and times are React text. Nothing here is kept in `localStorage`
// but the two shared filters, which LiveView keeps.
export const PAST_KINDS = ['terminal', 'headless'] // the kinds the store records; an app session is stored as a headless run
export const ALL_TIME_FROM = '2000-01-01' // *Show older*: an explicit `from` that lifts the server's 30-day window (T117 debate)
export const WINDOW_NOTE = 'Showing the last 30 days.'
const TYPING_MS = 300 // the project box asks the server this long after the last key

const DAY_MS = 86_400_000
/** The day after a `YYYY-MM-DD` date: the route's `to` is the start of its day, and the owner means the picked day to be in. */
const nextDay = (day) => new Date(Date.parse(`${day}T00:00:00Z`) + DAY_MS).toISOString().slice(0, 10)
const isDay = (v) => /^\d{4}-\d{2}-\d{2}$/.test(v) && !Number.isNaN(Date.parse(`${v}T00:00:00Z`))

const text = (v) => (typeof v === 'string' && v !== '' ? v : null)
/** One session of a page, as far as this page uses it; an entry with no usable id is dropped. */
const readSession = (x) => (x && typeof x === 'object' && typeof x.id === 'string' && x.id !== '' ? { id: x.id, project: text(x.project) ?? '', branch: text(x.branch), first: text(x.first), last: text(x.last), kind: text(x.kind), account: text(x.account) ?? '', model: text(x.model), name: text(x.name), parent: text(x.parent_session), inside: insideText(x.inside && { ...x.inside, agents_running: 0 }) } : null)
const readPage = (page) =>
  page && typeof page === 'object' && Array.isArray(page.sessions)
    ? { sessions: page.sessions.map(readSession).filter(Boolean), next: text(page.next), window: page.window && typeof page.window === 'object' ? page.window : null }
    : null

const BAD_SHAPE = 'The list came in a shape this page cannot read.'
const LOADING = { status: 'loading', sessions: [], next: null, window: null, error: '', more: false, moreError: '' }

/** The pages of the list for one set of query values: the first on any change, the next with the cursor. A reply that belongs to an older query is dropped. */
function usePast(query) {
  const key = JSON.stringify(query)
  const [state, setState] = useState(LOADING)
  const generation = useRef(0)
  const queryRef = useRef(query)
  queryRef.current = query
  const latest = useRef(state)
  latest.current = state
  useEffect(() => {
    const mine = ++generation.current
    if (queryRef.current === null) return setState({ ...LOADING, status: 'ready' }) // no query to ask (the dates are the wrong way round)
    setState((old) => ({ ...old, status: 'loading', next: null, error: '', more: false, moreError: '' })) // the rows stay while the next list loads: an open panel is not torn down
    getPastSessions(queryRef.current)
      .then((raw) => {
        if (mine !== generation.current) return
        const page = readPage(raw)
        setState(page ? { ...LOADING, status: 'ready', ...page } : { ...LOADING, status: 'error', error: BAD_SHAPE })
      })
      .catch((e) => {
        if (mine === generation.current) setState({ ...LOADING, status: 'error', error: why(e, 'The past sessions cannot be listed. Try again.') })
      })
  }, [key])
  const loadMore = useCallback(async () => {
    const mine = generation.current
    const { next: before, more } = latest.current
    if (before === null || more || queryRef.current === null) return
    setState((s) => ({ ...s, more: true, moreError: '' }))
    try {
      const page = readPage(await getPastSessions({ ...queryRef.current, before }))
      if (mine !== generation.current) return
      if (!page) throw new Error(BAD_SHAPE)
      setState((s) => {
        const seen = new Set(s.sessions.map((x) => x.id))
        return { ...s, sessions: [...s.sessions, ...page.sessions.filter((x) => !seen.has(x.id))], next: page.next, more: false, moreError: '' }
      })
    } catch (e) {
      if (mine === generation.current) setState((s) => ({ ...s, more: false, moreError: why(e, 'Could not load more. Try again.') }))
    }
  }, [])
  const rename = useCallback((id, name) => setState((s) => ({ ...s, sessions: s.sessions.map((x) => (x.id === id ? { ...x, name } : x)) })), [])
  return [state, loadMore, rename]
}

/** One row: the short id, the name (else the project), how much is inside it (T196), who started it when that one has no row, the branch, the kind and when it last wrote. */
function PastRow({ s, open, startedBy, onToggle }) {
  return (
    <li className="live-session" data-open={open || undefined}>
      <button type="button" id={`past-row-${s.id}`} className="live-row" aria-expanded={open} aria-current={open ? 'true' : undefined} aria-controls="past-panel" onClick={() => onToggle(s.id)}>
        <span className="live-id" title={s.id}>
          {s.id.slice(0, ID_CHARS)}
        </span>
        {s.inside !== null && (
          <span className="live-arrow" aria-hidden="true">
            {open ? '▾' : '▸'}
          </span>
        )}
        <span className="live-name" title={s.project}>
          {s.name ?? (s.project || 'session')}
        </span>
        {startedBy !== null && (
          <span className="live-from" title={s.parent}>
            {`started by ${startedBy}`}
          </span>
        )}
        {s.inside !== null && <span className="live-inside-count">{s.inside}</span>}
        {s.branch && <span className="live-stage">{s.branch}</span>}
        <span className="count">{`${s.kind ?? 'unknown kind'} · ${s.last ? ago(s.last) : 'no time'}`}</span>
      </button>
    </li>
  )
}

/** The read-only panel of one past session: facts, Resume / Fork, and its conversation. Esc and Back close it. */
function PastPanel({ s, onBack, onResume, onContinue, onRenamed, autoFocus }) {
  const heading = useRef(null)
  useEffect(() => {
    if (autoFocus) heading.current?.focus()
  }, [autoFocus])
  const title = titleOf({ name: s.name, project: s.project, id: s.id })
  const start = (fork) => onResume({ id: s.id, project: s.project, account: s.account, fork })
  return (
    <section
      id="past-panel"
      className="card session-panel chat-panel"
      aria-label={`Past session in ${s.project || 'a project'}`}
      onKeyDown={(e) => {
        if (e.key !== 'Escape' || e.nativeEvent.isComposing) return
        if (typeof e.target.value === 'string' && e.target.value !== '') return
        onBack()
      }}
    >
      <ChatFrame
        title={title}
        headingRef={heading}
        where={[s.project || 'unknown', s.branch].filter(Boolean).join(' · ')}
        state={{ text: 'Past session: read-only', data: 'idle' }}
        onBack={onBack}
        details={
          <>
            <dl className="session-facts">
              <dt>Project</dt>
              <dd>{s.project || 'unknown'}</dd>
              <dt>Kind</dt>
              <dd>{s.kind ?? 'unknown'}</dd>
              <dt>Session</dt>
              <dd className="mono">{s.id}</dd>
              <dt>Account</dt>
              <dd>{s.account || 'unknown'}</dd>
              {s.branch && (
                <>
                  <dt>Branch</dt>
                  <dd className="mono">{s.branch}</dd>
                </>
              )}
              {s.model && (
                <>
                  <dt>Model</dt>
                  <dd>{s.model}</dd>
                </>
              )}
              <dt>First record</dt>
              <dd>{s.first ? localTime(s.first) : 'unknown'}</dd>
              <dt>Last record</dt>
              <dd>{s.last ? localTime(s.last) : 'unknown'}</dd>
            </dl>
            <div className="actions">
              <SessionName id={s.id} name={s.name} title={title} onSaved={(name) => onRenamed(s.id, name)} />
            </div>
          </>
        }
      >
        {(listIn) => (
          <>
            <ChatLog>
              <Conversation key={s.id} sessionId={s.id} listIn={listIn} />
            </ChatLog>
            {onResume && (
              <div className="actions chat-line">
                <button type="button" onClick={() => start(false)}>
                  Resume in app
                </button>
                <button type="button" onClick={() => start(true)}>
                  Fork in app
                </button>
                {onContinue && s.project && (
                  <button type="button" onClick={() => onContinue(s.project)}>
                    Continue folder
                  </button>
                )}
              </div>
            )}
          </>
        )}
      </ChatFrame>
    </section>
  )
}

/**
 * `filters`: the Live view's `{state, project, kind}`; the project and kind of it apply here (a state is a live thing). `onFilters(patch)` changes them.
 * `onResume({id, project, account, fork})`: start an app session in the app's own flow; none when the server has no app sessions.
 * `framed` (T153): an open session may take the window; not while the New session form needs the page. The Sessions page leaves it off (T188).
 * `onContinue(project)` (T188): *Continue folder*, the New session sheet opened to continue the folder of that project.
 * Account and Model (T188) filter the pages already loaded: the server's route has no such query.
 */
export default function PastSessions({ filters, onFilters, onResume, onContinue, framed = true }) {
  const [typed, setTyped] = useState(filters.project)
  const [from, setFrom] = useState('')
  const [to, setTo] = useState('')
  const [older, setOlder] = useState(false)
  const [account, setAccount] = useState('')
  const [model, setModel] = useState('')
  const [openId, setOpenId] = useState(null)
  const [pick, setPick] = useState(null) // the sub-agent or sub-process of the open session that the panel shows instead (T196)
  const [focusPanel, setFocusPanel] = useState(false)
  const [backTo, setBackTo] = useState(null)
  useEffect(() => {
    const clean = typed.trim()
    if (clean === filters.project || !isProjectFilter(clean)) return undefined
    const timer = setTimeout(() => onFilters({ project: clean }), TYPING_MS)
    return () => clearTimeout(timer)
  }, [typed, filters.project, onFilters])
  const kind = PAST_KINDS.includes(filters.kind) ? filters.kind : '' // the kind asked of the store; the Live list's `app` is no kind here
  const backwards = isDay(from) && isDay(to) && from > to
  const query = { project: filters.project, kind, from: isDay(from) ? from : older ? ALL_TIME_FROM : '', to: isDay(to) ? nextDay(to) : '' }
  const [list, loadMore, rename] = usePast(backwards ? null : query)
  const accounts = [...new Set(list.sessions.map((x) => x.account).filter(Boolean))].sort()
  const models = [...new Set(list.sessions.map((x) => x.model).filter(Boolean))].sort()
  const shown = list.sessions.filter((x) => (account === '' || x.account === account) && (model === '' || x.model === model))
  /** Who started it, in the words of that session's row; its short id when it is not on the loaded pages. */
  const starter = (id) => {
    const up = list.sessions.find((x) => x.id === id)
    return up ? (up.name ?? (up.project || 'session')) : id.slice(0, ID_CHARS)
  }
  const listed = openId === null ? null : (list.sessions.find((x) => x.id === openId) ?? null)
  const held = useRef(null) // the open session as last listed: the panel stays up while the next list loads or fails
  if (listed) held.current = listed
  const selected = listed ?? (openId !== null && list.status !== 'ready' && held.current?.id === openId ? held.current : null)
  useEffect(() => {
    if (openId !== null && list.status === 'ready' && !listed) setOpenId(null) // the filters moved on: a list that came back has not the open session
  }, [openId, listed, list.status])
  useEffect(() => {
    if (focusPanel) setFocusPanel(false) // the panel has taken the focus once (its own effect ran first): a later draw of it never takes it again
  }, [focusPanel])
  useEffect(() => {
    if (backTo === null) return
    document.getElementById(`past-row-${backTo}`)?.focus()
    setBackTo(null)
  }, [backTo])
  const onToggle = useCallback((id) => {
    setPick(null)
    setOpenId((now) => {
      if (now === id) {
        setBackTo(id)
        return null
      }
      setFocusPanel(true)
      return id
    })
  }, [])
  const onRow = (id) => (pick !== null && id === openId ? setPick(null) : onToggle(id)) // the row of the open session leads back from what is inside it
  const tree = selected && { sessionId: selected.id, name: selected.name ?? (selected.project || 'session'), picked: pick, onPick: setPick }
  const chat = selected !== null && framed
  const [unfolded, setUnfolded] = useState(false) // the filters beside an open chat are folded until asked for
  const filtered = filters.project !== '' || filters.kind !== '' || from !== '' || to !== '' || older || account !== '' || model !== ''
  const clear = () => {
    setTyped('')
    setFrom('')
    setTo('')
    setOlder(false)
    setAccount('')
    setModel('')
    onFilters({ project: '', kind: '' })
  }
  return (
    <div className="past" aria-label="Past sessions" role="region">
      <div className="live-split" data-open={selected ? 'true' : undefined} data-chat={chat ? 'true' : undefined}>
        <div className="live-sessions" data-filters={unfolded || undefined}>
          {chat && <FilterFold set={[filters.project, filters.kind, from && `from ${from}`, to && `to ${to}`]} open={unfolded} onToggle={() => setUnfolded((o) => !o)} />}
          <div className="live-filters" role="group" aria-label="Past filters">
            <label className="board-filter">
              Project
              <input type="text" value={typed} maxLength={255} placeholder="folder name" onChange={(e) => setTyped(e.target.value)} />
            </label>
            <label className="board-filter">
              Kind
              <select value={filters.kind === 'app' ? 'app' : kind} onChange={(e) => onFilters({ kind: e.target.value })}>
                <option value="">All kinds</option>
                {filters.kind === 'app' && <option value="app">App (kept from the Live list; no filter here)</option>}
                {PAST_KINDS.map((k) => (
                  <option key={k} value={k}>
                    {k}
                  </option>
                ))}
              </select>
            </label>
            <label className="board-filter">
              Account
              <select value={account} onChange={(e) => setAccount(e.target.value)}>
                <option value="">All accounts</option>
                {account !== '' && !accounts.includes(account) && <option value={account}>{account}</option>}
                {accounts.map((a) => (
                  <option key={a} value={a}>
                    {a}
                  </option>
                ))}
              </select>
            </label>
            <label className="board-filter">
              Model
              <select value={model} onChange={(e) => setModel(e.target.value)}>
                <option value="">All models</option>
                {model !== '' && !models.includes(model) && <option value={model}>{model}</option>}
                {models.map((m) => (
                  <option key={m} value={m}>
                    {m}
                  </option>
                ))}
              </select>
            </label>
            <label className="board-filter">
              From
              <input type="date" value={from} onChange={(e) => setFrom(e.target.value)} />
            </label>
            <label className="board-filter">
              To
              <input type="date" value={to} onChange={(e) => setTo(e.target.value)} />
            </label>
            {filtered && (
              <button type="button" className="link-button" onClick={clear}>
                Clear filters
              </button>
            )}
          </div>
          {backwards && (
            <p role="alert" className="field-error">
              From is after To. Change one of the dates.
            </p>
          )}
          {!backwards && list.status === 'ready' && list.window?.default === true && (
            <p role="status" className="muted past-window">
              {to !== '' && isDay(to) ? `Showing the 30 days up to and including ${to}.` : WINDOW_NOTE}{' '}
              <button type="button" className="link-button" onClick={() => setOlder(true)}>
                Show older
              </button>
            </p>
          )}
          {!backwards && older && from === '' && (
            <p role="status" className="muted past-window">
              {`Showing sessions since ${ALL_TIME_FROM}.`}{' '}
              <button type="button" className="link-button" onClick={() => setOlder(false)}>
                Last 30 days
              </button>
            </p>
          )}
          {!backwards && list.status === 'loading' && (
            <p role="status" className="muted">
              Loading past sessions
            </p>
          )}
          {!backwards && list.status === 'error' && (
            <p role="alert" className="field-error">
              {list.error}
            </p>
          )}
          {!backwards && list.status === 'ready' && shown.length === 0 && <p className="muted">No past sessions match.</p>}
          {shown.length > 0 && (
            <ul className="live-list" aria-label="Past sessions, newest first">
              {shown.map((s) => (
                <Fragment key={s.id}>
                  <PastRow s={s} open={s.id === selected?.id} startedBy={s.parent ? starter(s.parent) : null} onToggle={onRow} />
                  {s.id === selected?.id && s.inside !== null && (
                    <li className="live-inside">
                      <Inside {...tree} />
                    </li>
                  )}
                </Fragment>
              ))}
            </ul>
          )}
          {list.next !== null && (
            <button type="button" disabled={list.more} onClick={loadMore}>
              Load more
            </button>
          )}
          {list.moreError && (
            <p role="alert" className="field-error">
              {list.moreError}
            </p>
          )}
        </div>
        {selected && (
          <div className="live-panel-col" data-inside={pick !== null || undefined}>
            {pick ? (
              <InsidePanel key={`${pick.session}/${pick.agent}`} id="past-panel" pick={pick} mainName={tree.name} onBack={() => setPick(null)} />
            ) : (
            <PastPanel key={selected.id} s={selected} onBack={() => onToggle(selected.id)} onResume={onResume} onContinue={onContinue} onRenamed={rename} autoFocus={focusPanel} />
            )}
          </div>
        )}
      </div>
    </div>
  )
}
