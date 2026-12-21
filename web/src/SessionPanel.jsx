import { useEffect, useLayoutEffect, useRef, useState } from 'react'
import { answerAppPrompt, closeAppSession, getAppContext, interruptAppSession, setAppEffort, setAppMode, setAppModel, stopAppSession, stopSession } from './api.js'
import { ChatLog } from './ChatFrame.jsx'
import Composer, { why } from './Composer.jsx'
import { ago, compact, fmt } from './format.js'
import { kindOf } from './LiveFilters.jsx'
import { BYPASS, BYPASS_NOTE, EFFORTS, FORK_NOTE, MODELS, MODES } from './NewSession.jsx'
import { PendingAnswer } from './PendingAnswer.jsx'
import PromptCard, { readPrompt } from './PromptCard.jsx'
import SessionName, { titleOf } from './SessionName.jsx'
import Conversation from './SubAgents.jsx'
import { Message, StepWords, Working } from './Transcript.jsx'

// The one panel of the Sessions page (T118, FR-128; T188: the prototype's layout). Top to bottom: name and Rename, the status line, the facts (account, branch, folder,
// tokens · tools · cost), the context meter, the controls (steer, Interrupt, Stop), the prompt cards, then the detail tabs: Conversation (the log, the box, Hand back),
// Sub-agents and Changed files. A tab is drawn only when its content exists for the session; every pane stays mounted, so a typed text and a read log survive a tab change. The text is React text, never HTML; it is held in React state only: nothing is written to
// `localStorage`, a URL or the console, and an app session's text is dropped on the server when an ended session is closed (FR-115, FR-116).
export const STATES = {
  working: 'Working',
  idle: 'Waiting for your message',
  waiting: 'Waiting for you: answer the prompt below',
  stopping: 'Stopping',
  ended: 'Ended',
}
const SETTLED = { answered: 'answered', cancelled: 'closed (the turn or the session ended)', pending: 'waiting for you, below the conversation' }
export const STOP_SENT = 'Asked the session to stop. Claude Code ends it when it can.'
const ID_CHARS = 8

const isEnded = (a) => a.state === 'ended'

/** Claude works in this session now (FR-152): an app session by its state; a terminal session by its process file, unless it waits for the owner. */
function isWorking(s, app) {
  if (app) return app.state === 'working'
  return s.proc?.busy === true && !s.pending && !s.reply && !s.attention.some((a) => a.state === 'waiting' || a.state === 'your_turn')
}

/** The answer fields of a prompt card as the route takes them: a question's answers by its text, else allow or deny with the note. */
export function answerBody(prompt, fields) {
  if (prompt.kind !== 'question')
    return {
      behavior: fields.decision,
      ...(fields.message ? { message: fields.message } : {}),
      ...(Number.isInteger(fields.suggestion) ? { suggestion: fields.suggestion } : {}), // FR-132: the index of a suggestion the card showed
      ...(fields.accept_edits === true ? { accept_edits: true } : {}),
    }
  const answers = {}
  prompt.questions.forEach((q, i) => {
    const { selected, other } = fields.answers[i]
    answers[q.question] = [...selected.map((p) => q.options[p].label), ...(other ? [other] : [])].join(', ')
  })
  return { behavior: 'allow', updatedInput: { answers } }
}

/** One pending prompt card of an app session and the route behind it. Give it `key={prompt.id}`: a new prompt starts with a clean card and no error. */
function AppPrompt({ sessionId, prompt, onChange }) {
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const open = useRef(false) // one request at a time: a second click while one is out is dropped
  const send = async (fields) => {
    if (open.current) return
    open.current = true
    setBusy(true)
    setError('')
    try {
      onChange(await answerAppPrompt(sessionId, prompt.id, answerBody(prompt, fields)))
    } catch (e) {
      setError(why(e, 'Could not send the answer. Try again.'))
    } finally {
      open.current = false
      setBusy(false)
    }
  }
  return <PromptCard prompt={prompt} busy={busy} error={error} onAnswer={send} />
}

/** A pending prompt of an app session, drawn in normal page flow above the composer (the log is a scroll box: the whole input must be in view). */
function PendingPrompt({ item, sessionId, onChange }) {
  const prompt = readPrompt(item)
  return prompt ? <AppPrompt key={prompt.id} sessionId={sessionId} prompt={prompt} onChange={onChange} /> : <p className="prompt-cut">A prompt this page cannot show is waiting. Stop the session to end it.</p>
}

/** One item of an app session's own conversation (shown before its Claude session id is known). A pending prompt is one line here. */
function Turn({ item, working }) {
  if (item.kind === 'user' || item.kind === 'assistant') return <Message kind={item.kind} text={item.text} />
  if (item.kind === 'tool')
    return (
      <li className="turn turn-tool">
        <StepWords e={item} state={item.outcome === 'error' ? 'failed' : item.outcome !== 'running' ? 'finished' : working ? 'running' : 'no result'} />
      </li>
    )
  if (item.kind !== 'prompt') return null
  const what = { question: 'Question', plan: 'Plan', tool: 'Permission request' }[item.type] ?? 'Prompt'
  return (
    <li className="turn turn-tool">
      <span className="muted">{`${what} · ${SETTLED[item.status] ?? 'closed'}`}</span>
    </li>
  )
}

export const STILL_RUNNING = 'Asked to stop, still running.'
export const FORCE_WAIT_MS = 5000 // a Stop that answered 200 and a session still listed after this long: Force stop is offered
const FORCE_NOTE = 'Force stop ends it at once and may leave the last transcript line half written.'

/**
 * Stop of a terminal session: one confirm that names the project and the short id, then the server's checks (SIGTERM). If the session is still
 * listed 5 s after a Stop that was accepted, it says so and offers Force stop, with its own confirm. A refusal shows the server's one line.
 * When the session leaves the list the panel says it is no longer active and Stop goes, which ends the wait (T121).
 */
function StopTerminal({ s }) {
  const [step, setStep] = useState('idle') // idle | confirm | sent | still | force
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const out = useRef(false)
  const id = s.session_id.slice(0, ID_CHARS)
  useEffect(() => {
    if (step !== 'sent') return undefined
    const timer = setTimeout(() => setStep('still'), FORCE_WAIT_MS)
    return () => clearTimeout(timer)
  }, [step])
  const go = async (force) => {
    if (out.current) return
    out.current = true
    setBusy(true)
    setError('')
    try {
      await stopSession(s.session_id, { force })
      setStep('sent')
    } catch (e) {
      setStep(force ? 'force' : 'idle')
      setError(why(e, 'Could not ask the session to stop. Try again.'))
    } finally {
      out.current = false
      setBusy(false)
    }
  }
  return (
    <>
      {step === 'confirm' && (
        <div role="group" aria-label="Confirm stop" className="stop-confirm">
          <p className="prompt-text">{`Stop session ${id} in ${s.project}? Claude Code is asked to end it (SIGTERM); work not yet saved there is lost.`}</p>
          <div className="actions">
            <button type="button" className="danger" disabled={busy} onClick={() => go(false)}>
              {`Stop session ${id}`}
            </button>
            <button type="button" disabled={busy} onClick={() => setStep('idle')}>
              Keep it running
            </button>
          </div>
        </div>
      )}
      {step === 'force' && (
        <div role="group" aria-label="Confirm force stop" className="stop-confirm">
          <p className="prompt-text">{`Force stop session ${id} in ${s.project}? ${FORCE_NOTE}`}</p>
          <div className="actions">
            <button type="button" className="danger" disabled={busy} onClick={() => go(true)}>
              {`Force stop session ${id}`}
            </button>
            <button type="button" disabled={busy} onClick={() => setStep('still')}>
              Keep waiting
            </button>
          </div>
        </div>
      )}
      {(step === 'idle' || step === 'sent') && (
        <button type="button" className="danger" disabled={step === 'sent'} onClick={() => setStep('confirm')}>
          Stop
        </button>
      )}
      {step === 'still' && (
        <button type="button" className="danger" onClick={() => setStep('force')}>
          Force stop
        </button>
      )}
      {step === 'sent' && (
        <p role="status" className="muted">
          {STOP_SENT}
        </p>
      )}
      {step === 'still' && (
        <p role="status" className="muted">
          {STILL_RUNNING}
        </p>
      )}
      {error && (
        <p role="alert" className="field-error">
          {error}
        </p>
      )}
    </>
  )
}

const STEER = {
  model: { label: 'Model', list: MODELS, send: (id, v) => setAppModel(id, v) },
  mode: { label: 'Mode', list: MODES, send: (id, v) => setAppMode(id, v, v === BYPASS) },
  effort: { label: 'Effort', list: EFFORTS, send: (id, v) => setAppEffort(id, v) },
}

/**
 * Model / Mode / Effort of a going app session (T126, FR-131), shown as pickers in its message box (T153). A change is sent at once (bypass only after the
 * second confirm); the picker shows the new value while the CLI answers, then the server's view, or goes back with the CLI's line on a refusal.
 * Effort `default` is the start choice "no flag": it cannot be chosen mid-session.
 */
function Steer({ app, onChange }) {
  const [sending, setSending] = useState(null) // {key, value} while one request is out
  const [bypass, setBypass] = useState(false) // the bypass question is open
  const [sure, setSure] = useState(false)
  const [error, setError] = useState('')
  const send = async (key, value) => {
    setSending({ key, value })
    setError('')
    try {
      onChange(await STEER[key].send(app.id, value))
    } catch (e) {
      setError(`${STEER[key].label} not changed: ${why(e)}`)
    } finally {
      setSending(null)
    }
  }
  const pick = (key) => (e) => {
    const value = e.target.value
    if (value === app[key]) return
    if (key === 'mode' && value === BYPASS) {
      setSure(false)
      setBypass(true)
      return
    }
    send(key, value)
  }
  return (
    <>
      {Object.entries(STEER).map(([key, { label, list }]) => (
        <select key={key} aria-label={label} title={label} value={sending?.key === key ? sending.value : (app[key] ?? 'default')} disabled={sending !== null || bypass} onChange={pick(key)}>
          {list.map((v) => (
            <option key={v} value={v} disabled={key === 'effort' && v === 'default'}>
              {v}
            </option>
          ))}
        </select>
      ))}
      {bypass && (
        <div className="steer-bypass">
          <p className="prompt-cut">{BYPASS_NOTE}</p>
          <label className="check">
            <input type="checkbox" checked={sure} onChange={(e) => setSure(e.target.checked)} />I understand: no tool will ask me first
          </label>
          <span className="actions">
            <button
              type="button"
              className="danger"
              disabled={!sure}
              onClick={() => {
                setBypass(false)
                send('mode', BYPASS)
              }}
            >
              Switch to bypassPermissions
            </button>
            <button type="button" onClick={() => setBypass(false)}>
              Cancel
            </button>
          </span>
        </div>
      )}
      {error && (
        <p role="alert" className="field-error">
          {error}
        </p>
      )}
    </>
  )
}

/** The CLI's context use on request (FR-131): the numbers and a bar of the share used. */
function ContextUse({ app }) {
  const [shown, setShown] = useState(null)
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const n = (v) => (typeof v === 'number' ? v.toLocaleString('en-US') : '?')
  const load = async () => {
    setBusy(true)
    setError('')
    try {
      setShown(await getAppContext(app.id))
    } catch (e) {
      setError(why(e))
    } finally {
      setBusy(false)
    }
  }
  const percent = shown && typeof shown.percent === 'number' ? Math.min(100, Math.max(0, shown.percent)) : null
  return (
    <>
      <button type="button" disabled={busy} aria-expanded={shown !== null} onClick={() => (shown ? setShown(null) : load())}>
        Context
      </button>
      {error && (
        <p role="alert" className="field-error">
          {error}
        </p>
      )}
      {shown && (
        <section aria-label="Context use" className="context-use sess-context">
          <p>
            {n(shown.used)} of {n(shown.limit)} tokens ({n(shown.percent)}%)
          </p>
          {percent !== null && (
            <span className="sess-meter" role="meter" aria-label="Context used" aria-valuemin={0} aria-valuemax={100} aria-valuenow={percent} data-high={percent >= 90 || undefined}>
              <span style={{ width: `${percent}%` }} />
            </span>
          )}
          <ul>
            {(shown.categories ?? []).map((c) => (
              <li key={c.id}>
                {String(c.id).replaceAll('_', ' ')}: <span className="mono">{n(c.tokens)}</span>
              </li>
            ))}
          </ul>
        </section>
      )}
    </>
  )
}

/** The requests of an app session's controls, which stand in the box (Interrupt), the header (Stop) and Details (Close): one at a time over all three. */
function useAct() {
  const [error, setError] = useState({ at: null, text: '' })
  const [busy, setBusy] = useState(false)
  const open = useRef(false)
  const act = async (at, request, done) => {
    if (open.current) return
    open.current = true
    setBusy(true)
    setError({ at: null, text: '' })
    try {
      done(await request())
    } catch (e) {
      setError({ at, text: why(e) })
    } finally {
      open.current = false
      setBusy(false)
    }
  }
  const alertAt = (at) =>
    error.at === at && (
      <p role="alert" className="field-error">
        {error.text}
      </p>
    )
  return { act, busy, alertAt }
}

/** Interrupt, beside Send. With nothing to interrupt it is off and the sheet leaves it out. */
function Interrupt({ app, controls, onChange }) {
  const off = isEnded(app) || app.state === 'stopping' || app.state === 'idle'
  return (
    <>
      <button type="button" className="box-interrupt" aria-label="Interrupt" title="Interrupt" data-off={off || undefined} disabled={controls.busy || off} onClick={() => controls.act('interrupt', () => interruptAppSession(app.id), onChange)}>
        <span>Interrupt</span>
        <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true" focusable="false">
          <rect x="2" y="2" width="10" height="10" rx="2" fill="currentColor" />
        </svg>
      </button>
      {controls.alertAt('interrupt')}
    </>
  )
}

/** Says while it is drawn: the panel's fallback stands where the conversation cannot be read (T157), so the box shows Claude's last text. */
function Shown({ onShown, children }) {
  useLayoutEffect(() => {
    onShown(true)
    return () => onShown(false)
  }, [onShown])
  return children
}

export const folderName = (folder) => String(folder ?? '').split('/').filter(Boolean).pop() ?? String(folder ?? '')

/**
 * `s`: the live session (an app session with no live row yet is built from its own view, `s.appOnly`). `app`: that app session's view, else null.
 * `now`: the clock the times are worked out against. `fallback`: drawn when the conversation cannot be read. `lead`: drawn first of the cards, above the box.
 * `onOpenChanges({session, title})` (T137, FR-141): the Changes view of the session's folder.
 * `onChange(view)` and `onClosed(id)` take an app session's answers; `onEnd` is the terminal prompt's; `onResume({id, project, account, fork})`.
 * `onRenamed(id, name)`: the server's answer to a rename (the owner's name, or null when it was removed).
 * `onBack` closes the panel (Esc and the Back button); the row takes the focus back. `autoFocus`: move the focus to the heading when the panel opens.
 * `gone` (T121, FR-072): the session left the live list; the panel stays with what it last had, says so, and drops its controls and composer.
 * `brain` (T157, FR-156): the session is the brain chat, named "Brain chat" unless the owner named it.
 */
export default function SessionPanel({ s, app, now, notice, fallback, lead, onChange, onClosed, onEnd, onResume, onOpenChanges, onOpenSettings, onRenamed, onBack, backLabel = 'Back to sessions', autoFocus = false, gone = false, brain = false }) {
  const heading = useRef(null)
  useEffect(() => {
    if (autoFocus) heading.current?.focus()
  }, [autoFocus])
  const pending = app ? app.items.filter((item) => item.kind === 'prompt' && item.status === 'pending') : []
  const project = s.appOnly ? folderName(app?.folder) || 'session' : s.project
  const id = s.session_id ?? app?.session_id ?? null
  const title = titleOf({ name: s.name, claudeName: s.proc?.name, project, id, brain }) // the owner's name, else "Brain chat" or Claude's, else the project and short id (FR-127)
  const [unread, setUnread] = useState(false) // the fallback is drawn: the conversation cannot be read (yet)
  const ended = app ? isEnded(app) : false
  const appState = app ? (ended ? `${STATES.ended}${app.reason ? `: ${app.reason}` : ''}` : (STATES[app.state] ?? '')) : ''
  const asks = Boolean(s.pending) || s.attention.some((a) => a.state === 'waiting')
  const termState = asks ? 'waiting for you' : s.attention.some((a) => a.state === 'your_turn') ? 'your turn' : s.proc ? (s.proc.busy ? 'busy' : 'idle') : `last record ${ago(s.last_ts, now)}`
  const branch = app ? (app.worktree ? (app.branch ?? 'not created') : null) : typeof s.branch === 'string' && s.branch ? s.branch : null
  const working = !gone && isWorking(s, app)
  const fork = !app && s.last_ts ? now - Date.parse(s.last_ts) < 120_000 : false // the server's resume check: a record in the last 2 minutes
  const steerable = app && !ended && !gone && app.state !== 'stopping'
  const controls = useAct()
  const state = gone
    ? { text: 'not in the live list', data: 'idle' }
    : app
      ? { text: appState, data: app.state, live: true }
      : { text: termState, data: asks ? 'waiting' : s.proc?.busy ? 'working' : 'idle', live: true }
  const stop = app ? (
    <>
      <button type="button" className="danger" disabled={controls.busy || ended || app.state === 'stopping'} onClick={() => controls.act('stop', () => stopAppSession(app.id), onChange)}>
        Stop
      </button>
      {controls.alertAt('stop')}
    </>
  ) : (
    id && <StopTerminal s={s} />
  )
  const cost = () => (s.unpriced && s.cost === 0 ? 'unknown price' : `$${s.cost.toFixed(2)}${s.unpriced ? ' + unknown price' : ''}`)
  const changed = app && Array.isArray(app.changed_files) ? app.changed_files : []
  const canChanges = Boolean(id && onOpenChanges && !gone)
  const tabs = [
    ['conversation', 'Conversation'],
    ...(id ? [['agents', 'Sub-agents']] : []),
    ...(canChanges || changed.length > 0 || app?.worktree ? [['files', 'Changed files']] : []),
  ]
  const [picked, setPicked] = useState('conversation')
  const tab = tabs.some(([k]) => k === picked) ? picked : 'conversation'
  const [agentsIn, setAgentsIn] = useState(null) // the Sub-agents pane: the list of Conversation is drawn into it
  const facts = (
    <dl className="session-facts sess-facts">
      <dt>Account</dt>
      <dd>{app ? (app.account?.label ?? 'Default Claude Code account') : s.account}</dd>
      {branch !== null && (
        <>
          <dt>Branch</dt>
          <dd className="mono">{branch}</dd>
        </>
      )}
      {app && (
        <>
          <dt>Folder</dt>
          <dd className="mono">{app.folder}</dd>
        </>
      )}
      {!s.appOnly && (
        <>
          <dt>Tokens · tools · cost</dt>
          <dd className="mono">{`${compact(s.tokens_in + s.tokens_out)} · ${fmt(s.tool_calls)} · ${cost()}`}</dd>
        </>
      )}
      <dt>Project</dt>
      <dd>{project}</dd>
      <dt>Kind</dt>
      <dd>{kindOf(s, app)}</dd>
      <dt>Session</dt>
      <dd className="mono">{id ?? 'starting'}</dd>
      {app && !steerable && (
        <>
          <dt>Model</dt>
          <dd>{app.model}</dd>
          <dt>Mode</dt>
          <dd>{app.mode}</dd>
          <dt>Effort</dt>
          <dd>{app.effort ?? 'default'}</dd>
        </>
      )}
      {!s.appOnly && (
        <>
          <dt>Last record</dt>
          <dd>{ago(s.last_ts, now)}</dd>
        </>
      )}
    </dl>
  )
  return (
    <section
      id="live-panel"
      className="card session-panel chat-panel sess-panel"
      aria-label={`Session in ${project}`}
      onKeyDown={(e) => {
        if (e.key !== 'Escape' || e.nativeEvent.isComposing) return
        if (typeof e.target.value === 'string' && e.target.value !== '') return // text in a box: Esc does not throw it away
        onBack()
      }}
    >
      <header className="sess-head">
        <button type="button" className="session-back" aria-label={backLabel} onClick={onBack}>
          <svg width="20" height="20" viewBox="0 0 20 20" aria-hidden="true" focusable="false">
            <path d="M12 4l-6 6 6 6" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" />
          </svg>
        </button>
        <h2 ref={heading} tabIndex={-1} className="session-title sess-title" title={title}>
          {title}
        </h2>
        <SessionName id={id} name={s.name} title={title} onSaved={(name) => id && onRenamed?.(id, name)} />
      </header>
      <p className="sess-status">
        <span role={state.live ? 'status' : undefined} className="session-state" data-state={state.data} title={state.text}>
          {state.text}
        </span>
        <span className="muted">{` · ${project}${branch ? ` · ${branch}` : ''}`}</span>
      </p>
      {facts}
      {steerable && <ContextUse app={app} />}
      {!gone && (
        <div className="sess-controls actions">
          {steerable && <Steer app={app} onChange={onChange} />}
          {app && <Interrupt app={app} controls={controls} onChange={onChange} />}
          {stop}
          {app && ended && (
            <button type="button" disabled={controls.busy} onClick={() => controls.act('close', () => closeAppSession(app.id), () => onClosed(app.id))}>
              Close
            </button>
          )}
          {!app && id && onResume && (
            <button type="button" onClick={() => onResume({ id, project: s.project, account: s.account, fork })}>
              {fork ? 'Fork in app' : 'Resume in app'}
            </button>
          )}
        </div>
      )}
      {!gone && !app && id && onResume && fork && <p className="muted live-fork-note">{FORK_NOTE}</p>}
      <div className="session-prompts">
        {lead}
        {!gone && s.pending && <PendingAnswer key={s.pending.id} sessionId={s.session_id} prompt={s.pending} onEnd={onEnd} />}
        {!gone &&
          pending.map((item, i) => (
            <PendingPrompt key={item.prompt_id ?? `x-${i}`} item={item} sessionId={app.id} onChange={onChange} />
          ))}
        {!gone && notice && (
          <p role="status" className="live-notice">
            {notice}
          </p>
        )}
      </div>
      {gone && (
        <p role="status" className="chat-line session-gone">
          This session is no longer active: it left the live list. Go back to sessions to close this panel.
        </p>
      )}
      {!gone && ended && <p className="chat-line">{`The session has ended${app.reason ? `: ${app.reason}` : ''}. Close it to drop its text from this page.`}</p>}
      {!gone && ended && controls.alertAt('close')}
      {tabs.length > 1 && (
        <div className="periods sess-tabs" role="group" aria-label="Session detail">
          {tabs.map(([key, label]) => (
            <button key={key} type="button" aria-pressed={tab === key} onClick={() => setPicked(key)}>
              {label}
            </button>
          ))}
        </div>
      )}
      <div className="sess-pane" hidden={tab !== 'conversation'}>
        <ChatLog>
          {id ? (
            <Conversation key={id} sessionId={id} working={working} live={!gone && !ended} brain={brain} listIn={agentsIn} onListOpen={() => setPicked('conversation')}>
              <Shown onShown={setUnread}>{fallback}</Shown>
            </Conversation>
          ) : (
            <ol role="log" aria-label="Conversation" className="session-log" tabIndex={0}>
              {(app?.items ?? []).length === 0 && <li className="muted">The conversation shows when Claude starts the session.</li>}
              {(app?.items ?? []).map((item, i) => (
                <Turn key={item.kind === 'prompt' && item.prompt_id ? `p-${item.prompt_id}` : i} item={item} working={working} />
              ))}
              {working && <Working />}
            </ol>
          )}
        </ChatLog>
        {!gone && <Composer s={s} app={app} onChange={onChange} onOpenSettings={onOpenSettings} showLast={!id || unread} brain={brain} />}
      </div>
      {id && <div ref={setAgentsIn} className="sess-pane" hidden={tab !== 'agents'} />}
      {tabs.some(([k]) => k === 'files') && (
        <div className="sess-pane" hidden={tab !== 'files'}>
          {changed.length > 0 ? (
            <ul className="changed-files">
              {changed.map((name) => (
                <li key={name} className="mono">
                  {name}
                </li>
              ))}
            </ul>
          ) : (
            <p className="muted">{app?.worktree ? 'No changed files yet.' : 'The files this session changed are shown in Changes.'}</p>
          )}
          {canChanges && (
            <button type="button" className="chat-changes" onClick={() => onOpenChanges({ session: id, title })}>
              Open in Changes
            </button>
          )}
        </div>
      )}
    </section>
  )
}
