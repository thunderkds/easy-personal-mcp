import { useContext, useEffect, useState } from 'react'
import { getJson } from './api.js'
import { isIdle, LiveContext, statesOf } from './LiveView.jsx'
import { PendingAnswer } from './PendingAnswer.jsx'
import { useLoad } from './useLoad.js'

const TICK_MS = 15_000 // "running" is worked out again this often, as in the top bar
const ID_CHARS = 8

/** A session waits for the owner: a state that asks (question, permission, your turn, failing) or a prompt the answer bridge holds. */
export const waitsForYou = (s) => statesOf(s).length > 0 || Boolean(s.pending)

/** The brain's open questions and its switch, from GET /api/brain; null while unknown or when easy-brain is not set up. */
export function brainSummary(data) {
  if (!data || data.folder !== 'ok') return null
  const open = (data.questions?.list ?? []).filter((q) => !q.hidden && q.state === 'open')
  return { open: open.length, paused: data.config?.state === 'off' }
}

/** The highest 5-hour percentage among the confirmed Claude accounts, or null. */
export function fiveHour(accounts) {
  const pcts = (accounts ?? [])
    .map((a) => a.status_line?.limits?.five_hour)
    .filter((w) => w && !w.stale && typeof w.used_percentage === 'number')
    .map((w) => Math.round(w.used_percentage))
  return pcts.length === 0 ? null : Math.max(...pcts)
}

/** The question a waiting session asks, as plain text, or the kind of wait when it carries none. */
function askOf(s) {
  const question = statesOf(s).flatMap((a) => (a.state === 'waiting' && Array.isArray(a.questions) ? a.questions.filter((q) => typeof q === 'string' && q.trim()) : []))[0]
  if (question) return question
  if (s.pending) return s.pending.kind === 'question' ? 'A question waits for your answer.' : `Permission asked${s.pending.tool ? ` for ${s.pending.tool}` : ''}.`
  const a = statesOf(s)[0]
  if (!a) return ''
  if (a.state === 'failing') return a.tool ? `${a.tool} fails, ${a.count} times in a row.` : `${a.count} tool calls failed in a row.`
  if (a.state === 'your_turn') return 'Claude finished and waits for your next message.'
  return `It may wait for a permission${a.tool ? ` for ${a.tool}` : ''}.`
}

function kindOf(s) {
  if (s.pending) return s.pending.kind === 'question' ? 'question' : 'permission'
  return statesOf(s)[0]?.state.replace('_', ' ') ?? ''
}

function Tile({ verb, what, stat, tone, where, onGo }) {
  return (
    <button type="button" className="card today-tile" onClick={onGo}>
      <span className="today-tile-top">
        <span className="today-tile-verb">{verb}</span>
        <span className="today-tile-stat mono" data-tone={tone}>
          {stat}
        </span>
      </span>
      <span className="today-tile-what">{what}</span>
      <span className="today-tile-where mono">{`${where} →`}</span>
    </button>
  )
}

/**
 * Today (T188): the start page. What needs the owner first (the top waiting session, answerable here when its prompt came through the answer bridge,
 * then the brain's open questions), and one tile per page with a live count. Reads the page's one live stream and GET /api/brain once; writes nothing.
 * T193: `labs` false (Labs off) draws nothing that names Sessions, Brain, Kit or Scheduled jobs, except a waiting session's own row; the default is on so a bare TodayView shows everything.
 * `go(page, tab)` opens a page; `onOpenSession(id)` opens Sessions on one session; `onBrain(summary)` hands the brain's count to the sidebar badge.
 */
export default function TodayView({ steps, accounts, labs = true, go = () => {}, onOpenSession = () => {}, onNewSession = () => {}, onBrain = () => {} }) {
  const live = useContext(LiveContext)
  const [now, setNow] = useState(Date.now())
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), TICK_MS)
    return () => clearInterval(timer)
  }, [])
  const brainRead = useLoad(() => getJson('/api/brain'), [])
  const brain = labs && brainRead.status === 'ready' ? brainSummary(brainRead.data) : null
  useEffect(() => {
    if (brainRead.status === 'ready') onBrain(brain)
  }, [brainRead.status, brain?.open, brain?.paused]) // eslint-disable-line react-hooks/exhaustive-deps

  const known = Boolean(live?.loaded)
  const sessions = known ? Object.values(live.state.sessions) : []
  const waiting = sessions.filter(waitsForYou).sort((a, b) => Date.parse(b.last_ts) - Date.parse(a.last_ts))
  const running = sessions.filter((s) => !isIdle(s, now, live.state.windowS)).length
  const brainAsks = brain?.open ?? 0
  const need = waiting.length + brainAsks
  const five = fiveHour(accounts)
  const left = Array.isArray(steps) ? steps.filter((s) => !s.done).length : null
  const count = (n) => (known ? String(n) : '…')

  const line = [
    `${count(running)} running`,
    `${known ? need : '…'} need you`,
    `5h limit ${five === null ? 'no data' : `${five}%`}`,
    brain ? `brain ${brain.paused ? 'paused' : 'on'}` : null,
  ]
    .filter(Boolean)
    .join(' · ')

  const top = waiting[0]
  const more = need - (top ? 1 : brainAsks > 0 ? 1 : 0)

  return (
    <main className="today">
      <div className="today-head">
        <p className="today-kicker mono">&gt; start here</p>
        <h1>Today</h1>
        <p className="today-line mono">{line}</p>
      </div>

      <section className="card today-first" aria-labelledby="today-first" data-need={need > 0 || undefined}>
        <h2 id="today-first">{need > 0 ? 'Do this first' : 'All clear'}</h2>
        {!known && <p className="muted">Reading the live sessions…</p>}
        {known && need === 0 && <p className="muted">{labs ? 'Nothing waits for you. Sessions and the brain run on their own.' : 'Nothing waits for you.'}</p>}
        {top && (
          <div className="today-ask">
            <p>
              <span className="mono muted">{`${top.project ?? 'session'} · ${top.name || (top.session_id ?? '').slice(0, ID_CHARS)}`}</span>{' '}
              <span className="mono today-kind">{kindOf(top)}</span>
            </p>
            <p className="today-question">{askOf(top)}</p>
            {top.pending && <PendingAnswer key={top.pending.id} sessionId={top.session_id} prompt={top.pending} onEnd={() => {}} />}
            <button type="button" className="link-button" onClick={() => onOpenSession(top.session_id)}>
              Open session →
            </button>
          </div>
        )}
        {!top && brainAsks > 0 && (
          <div className="today-brain">
            <p>
              <span className="mono today-kind">brain asks</span>{' '}
              {brainAsks === 1 ? '1 question waits for your answer.' : `${brainAsks} questions wait for your answer.`}
            </p>
            <button type="button" className="solid" onClick={() => go('brain')}>
              Answer the brain
            </button>
          </div>
        )}
        {more > 0 && (
          <button type="button" className="link-button" onClick={() => (waiting.length > 1 ? go('sessions') : go('brain'))}>
            {`${more} more need${more === 1 ? 's' : ''} you →`}
          </button>
        )}
      </section>

      <section className="today-do" aria-labelledby="today-do">
        <h2 id="today-do">What you can do here</h2>
        <div className="today-tiles">
          {labs && (
            <>
              <Tile verb="Start a session" what="New, continue or resume Claude in any repo, with account, model and mode." stat={`${count(running)} running`} where="Sessions › New session" onGo={onNewSession} />
              <Tile
                verb="Watch and answer sessions"
                what="Live chats, prompts, terminal, sub-agents, changed files and past runs."
                stat={`${count(waiting.length)} wait for you`}
                tone={waiting.length > 0 ? 'amber' : 'faint'}
                where="Sessions"
                onGo={() => go('sessions')}
              />
              <Tile
                verb="Ask the brain"
                what="Type a request or a slash command. The brain starts and watches windows across repos."
                stat={brain ? `brain ${brain.paused ? 'paused' : 'on'} · ${brainAsks} asks` : brainRead.status === 'loading' ? '…' : 'not set up'}
                tone={brain && !brain.paused ? 'accent' : 'faint'}
                where="Brain"
                onGo={() => go('brain')}
              />
            </>
          )}
          <Tile verb="Check usage and limits" what="Tokens, cost, plan limits, this machine and the fix plan." stat={`5h limit ${five === null ? 'no data' : `${five}%`}`} tone={five !== null && five >= 70 ? 'amber' : undefined} where="Usage" onGo={() => go('usage', 'overview')} />
          {labs && <Tile verb="Follow the kit work" what="Ticket board, workflow, changes and kit memory per repo." stat="board · changes" tone="faint" where="Kit" onGo={() => go('kit', 'board')} />}
          <Tile
            verb="Set up and settings"
            what={labs ? 'First run, workspaces, agents, scheduled jobs and settings.' : 'First run, workspaces, agents and settings.'}
            stat={left === null ? 'first run' : `${steps.length - left} of ${steps.length} first-run steps`}
            tone={left === null ? 'faint' : left > 0 ? 'amber' : 'accent'}
            where="Setup"
            onGo={() => go('setup', 'start')}
          />
        </div>
      </section>
    </main>
  )
}
