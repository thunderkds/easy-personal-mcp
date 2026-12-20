import { useEffect, useId, useLayoutEffect, useRef, useState } from 'react'
import { addBrainRequest, answerBrainQuestion, brainNext, brainRecords, brainSettings, getJson, runBrain, runBrainChat, runBrainWindow, turnBrain } from './api.js'
import { ChatLog } from './ChatFrame.jsx'
import { HINTS, headLine, helpParts, matching, named as shown, nextParts, parse, plain, questionsParts, readParts, repoTone, reportParts, requestsParts, restartsParts, saidParts, statusParts, used, when, windowOf } from './BrainCommands.js'
import { localTime } from './format.js'
import Loading from './Loading.jsx'
import { Count, GrowingText, isSend } from './ReplyBox.jsx'
import { Message } from './Transcript.jsx'
import './brain.css'

const REFRESH_MS = 30_000
const READ_LIMIT_MS = 20_000 // a read with no answer by then has failed, and the next one can go (T170 P2)
const NEAR_END = 48 // px: as in Transcript.jsx, a log this close to its end follows it

// Why a file gives no data: [short, for a tile; sentence, for a card].
const NO_DATA = {
  missing: ['No data', (file) => `No data: easy-brain has not written ${file} yet.`],
  unsupported: ['Not supported', (file) => `Not supported: ${file} is in a newer format than this app knows. Update Easy Personal.`],
  unreadable: ['Cannot be read', (file) => `Cannot be read: ${file} is damaged, too big, a link, or not your file.`],
}
const why = (status) => NO_DATA[status] ?? NO_DATA.unreadable

/**
 * `GET /api/brain` now and every 30 s, only while the view is open and visible (a page that shows again reads at once).
 * `refresh()` reads now. A failed read keeps the last good `data` and its time: {status: 'loading'|'ready'|'error', data, readAt, message}.
 * A read with no answer in 20 s has failed; its late answer is dropped.
 * `reread(change)` is for after an action: an open read is too old and is dropped, what `change(data)` gives (when known) shows at once, and a new read starts.
 */
function useBrain() {
  const [state, setState] = useState({ status: 'loading' })
  const start = useRef(() => {})
  useEffect(() => {
    let current = true
    let open = null // the read that is going; the answer of any other one is dropped
    let timer = null
    const read = () => {
      if (open) return
      const mine = (open = {})
      const end = (next) => {
        if (open !== mine) return
        open = null
        if (current) setState(next)
      }
      const failed = (message) => end((s) => ({ ...s, status: 'error', message }))
      const limit = setTimeout(() => failed(`no answer in ${READ_LIMIT_MS / 1000} s`), READ_LIMIT_MS)
      getJson('/api/brain')
        .then(
          (data) => end({ status: 'ready', data, readAt: Date.now() }),
          (error) => failed(error.message),
        )
        .finally(() => clearTimeout(limit))
    }
    start.current = (drop = false) => {
      if (drop) open = null
      clearInterval(timer)
      if (document.visibilityState === 'hidden') return
      read()
      timer = setInterval(read, REFRESH_MS)
    }
    start.current()
    const changed = () => start.current()
    document.addEventListener('visibilitychange', changed)
    return () => {
      current = false
      clearInterval(timer)
      document.removeEventListener('visibilitychange', changed)
    }
  }, [])
  const reread = (change) => {
    if (change) setState((s) => ({ ...s, data: { ...s.data, ...change(s.data) } }))
    start.current(true)
  }
  return [state, () => start.current(), reread]
}

/** The loop in one line, for the header (T171: it was a tile). */
function loopLine({ status, at, stopped, running }) {
  if (status !== 'ok') return `Loop: ${why(status)[1]('loop.json')}`
  const windows = running === null ? '' : ` · ${running} running ${running === 1 ? 'window' : 'windows'}`
  const word = stopped === null ? 'Loop unknown' : stopped ? 'Loop stopped' : 'Loop running'
  return `${word} · last turn ${when(at)}${windows}`
}

const NO_PROGRAM = 'easy-brain was not found on the PATH, in ~/.cargo/bin or in ~/.local/bin.'

/** The loop's last turn from loop.json (T184): when, and its last line; null when loop.json gives no data (the Windows card says why). */
function lastTurn({ status, at, stopped, last }) {
  if (status !== 'ok') return null
  const line = last == null ? '' : last.hidden ? ': last line hidden: it looks like it holds a secret' : `: ${last}`
  return stopped ? `The loop has not run since ${when(at)}${line}` : `Last loop turn ${when(at)}${line}`
}

/** Under the header (T184): whether a brain chat runs, as the tab works without one, and the loop's last turn. The page never starts the chat. */
function LoopNow({ data }) {
  const { chat_runs: runs, loop } = data
  const turn = lastTurn(loop)
  const noChat = runs === false && `No brain chat runs — ${loop.status === 'ok' && loop.stopped === false ? 'the loop runs as code' : 'nothing runs the loop'}.`
  if (!noChat && !turn) return null
  return <p className="muted brain-now">{[noChat, turn].filter(Boolean).join(' ')}</p>
}

/** Why the switch cannot be used, or null. */
function noSwitch({ program, config }) {
  if (config.status !== 'ok') return why(config.status)[1]('config.json')
  return program ? null : NO_PROGRAM
}

/**
 * One confirm step. The focus is on its heading, never on the button that acts, and Escape is Cancel. `careful`, for a start or a stop:
 * that button takes no click so soon after the step opened, or after another such click (see TOO_SOON_MS).
 */
function Ask({ title, action, doing, careful = false, busy, onGo, onCancel, children }) {
  const id = useId()
  const heading = useRef(null)
  const clicked = useRef(0)
  useEffect(() => {
    heading.current.focus()
    clicked.current = performance.now()
  }, [])
  const go = () => {
    const now = performance.now()
    const tooSoon = careful && now - clicked.current < TOO_SOON_MS
    clicked.current = now
    if (!tooSoon) onGo()
  }
  return (
    <div
      className="card brain-confirm"
      role="group"
      aria-labelledby={id}
      onKeyDown={(e) => {
        if (e.key === 'Escape' && !busy) onCancel()
      }}
    >
      <h2 id={id} ref={heading} tabIndex={-1}>
        {title}
      </h2>
      {children}
      <div className="actions">
        <button type="button" className="primary" disabled={busy} onClick={go}>
          {busy ? doing : action}
        </button>
        <button type="button" disabled={busy} onClick={onCancel}>
          Cancel
        </button>
      </div>
    </div>
  )
}

/** A failed start or stop in words. With no status, or after the server's own crash, nobody looked at what is there now. */
const notDone = (e, what, did) => (e.status && e.status !== 500 ? `Could not ${what}: ${e.message}` : `It is not known whether ${did}: the app did not answer. Look at its state before you try again.`)

/**
 * A state and the button that changes it. `next`, null for no button: {action, title, text, doing, careful, act, failed}. `act()` makes the one
 * call and gives the change to show at once; `failed(error)` gives its words. What was asked stays what is sent, whatever a refresh brings.
 */
function Control({ state, next, off, reread, children }) {
  const [asked, setAsked] = useState(null) // the `next` of the click, while its confirm is open
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const id = useId()
  const button = useRef(null)
  const wasAsked = useRef(false)
  useEffect(() => {
    if (!asked && wasAsked.current) button.current?.focus()
    wasAsked.current = asked !== null
  }, [asked])

  const go = async () => {
    setBusy(true)
    try {
      reread(await asked.act())
    } catch (e) {
      setError(asked.failed(e))
      reread()
    }
    setBusy(false)
    setAsked(null)
  }

  if (asked) {
    return (
      <Ask {...asked} busy={busy} onGo={go} onCancel={() => setAsked(null)}>
        <p>{asked.text}</p>
      </Ask>
    )
  }
  return (
    <div className="brain-control">
      {state && <strong>{state}</strong>}
      {next && (
        <button
          type="button"
          ref={button}
          disabled={Boolean(off)}
          aria-describedby={off ? id : undefined}
          onClick={() => {
            setError('')
            setAsked(next)
          }}
        >
          {next.action}
        </button>
      )}
      {children}
      {off && (
        <span id={id} className="muted">
          {off}
        </span>
      )}
      {error && (
        <p role="alert" className="field-error">
          {error}
        </p>
      )}
    </div>
  )
}

/** The confirm step of Pause (`on` false) or Resume (`on` true): the header's button and the commands /off and /on ask the same. */
function turnStep(on) {
  return {
    action: on ? 'Resume' : 'Pause',
    title: on ? 'Resume the brain?' : 'Pause the brain?',
    text: on
      ? 'easy-brain may start and send work again. Sessions that are already running keep running.'
      : 'easy-brain stops starting and sending work until you press Resume. Sessions that are already running keep running.',
    doing: on ? 'Resuming…' : 'Pausing…',
    act: async () => {
      const answer = await turnBrain(on)
      return ({ config }) => ({ config: { ...config, state: answer.state } })
    },
    failed: (e) => `Could not ${on ? 'resume' : 'pause'} the brain: ${e.message}`,
  }
}

/**
 * Pause and Resume (T144, FR-144; named so by T150): one confirm, then one call that runs the installed `easy-brain off` or `on`. The
 * state shown is the one easy-brain's file holds: read again after the call, also when it failed. T188: it stands in the header with the
 * line "● brain on · loop … · slots …" as its state.
 */
function Switch({ data, reread }) {
  const { status, state } = data.config
  const { tone, text } = headLine(data)
  const next = status !== 'ok' ? { action: 'Pause or Resume' } : turnStep(state !== 'on')
  const line = (
    <>
      <span aria-hidden="true" className={`brain-pulse brain-pulse-${tone}`}>
        ●
      </span>
      {text}
    </>
  )
  return <Control state={line} next={next} off={noSwitch(data)} reread={reread} />
}

const CHAT_STATE = new Map([[true, 'Chat: running'], [false, 'Chat: not running']])

/** The confirm steps of Start chat and Stop chat (T150): the buttons below and the command /chat ask the same. */
function chatSteps(config) {
  const to = (run) => async () => {
    const answer = await runBrainChat(run)
    return () => ({ chat_runs: answer.runs })
  }
  const paused = config.state === 'off' ? ' The brain is paused: the chat starts no work until you press Resume.' : ''
  return {
    stop: {
      action: 'Stop chat',
      title: 'Stop the brain chat?',
      text: 'The chat ends, with its loop and any helper job it runs. Ticket windows go on, and nobody answers them until the chat starts again.',
      doing: 'Stopping…',
      careful: true,
      act: to(false),
      failed: (e) => notDone(e, 'stop the brain chat', 'the brain chat was stopped'),
    },
    start: {
      action: 'Start chat',
      title: 'Start the brain chat?',
      text: `easy-brain opens the chat in a terminal session of its own, which goes on when this app ends. Its loop then starts and answers work.${paused}`,
      doing: 'Starting…',
      careful: true,
      act: to(true),
      failed: (e) => notDone(e, 'start the brain chat', 'the brain chat was started'),
    },
  }
}

/**
 * The brain chat: opened in Live when it is in the live list (T145, FR-145), and started or stopped (T150, FR-150) by one confirmed call that
 * runs the installed `easy-brain chat --detach` or `chat --stop`. `chat_runs` is what the app sees in the processes, null when it cannot see it.
 */
function Chat({ data, reread, onOpen }) {
  const { chat: id, chat_runs: runs, config, program } = data
  const { stop, start } = chatSteps(config)
  const known = CHAT_STATE.has(runs)
  return (
    <Control state={CHAT_STATE.get(runs) ?? 'Chat: not known'} next={known ? (runs ? stop : start) : null} off={known && !program ? NO_PROGRAM : null} reread={reread}>
      {id && (
        <button type="button" onClick={() => onOpen(id)}>
          Open the brain chat
        </button>
      )}
      {!known && <span className="muted">It cannot be seen whether a brain chat runs: easy-brain&apos;s config.json or this computer&apos;s processes cannot be read.</span>}
      {runs && !id && <span className="muted">Not seen in Live: it has just started, or its Claude account is not one this app follows.</span>}
    </Control>
  )
}

const MAX_CHARS = 8000 // the server's limit, in characters
const REQUEST_STATE = { sent: ['sent', 'chip'], taken: ['picked up', 'chip chip-ok'], done: ['done', 'chip'] }

/** Why no request can be sent, or null. A missing folder: an easy-brain without the command, or an updated one that has not run yet. */
function noBox({ program, requests }) {
  if (requests.status === 'missing') return 'Update easy-brain to send requests. The box turns on by itself once the updated easy-brain has run.'
  if (requests.status !== 'ok') return 'The folder ~/.easy-brain/requests cannot be read: it must be a real folder that you own.'
  return program ? null : NO_PROGRAM
}

/** Why an open request or a sent answer waits, as far as it is known (FR-148). One that was picked up comes back by itself when its chat has ended. */
function waits(state, config, loop, runs) {
  const reasons = []
  if (state === 'sent' && config.state === 'off') reasons.push('The brain is paused: press Resume and it picks this up.')
  if (state !== 'done' && loop.stopped) reasons.push('The loop has stopped, so the brain chat may not be running.')
  if (state !== 'done' && runs === false) reasons.push('Waits for the brain chat.') // T187: the page never starts it
  return reasons.join(' ')
}

/** What happens to a request sent now, when it will not be picked up at once (T171): the brain is paused, or no brain chat runs. */
function ahead({ config, chat_runs: runs }) {
  if (config.status === 'ok' && config.state === 'off') return 'The brain is paused: a request waits until you press Resume.'
  if (runs === false) return 'The brain chat is not running: a request waits until it starts.'
  return null
}

/**
 * One request in the chat (T171, D1 A): its line (id, state, time, why it waits) and the owner's text as a bubble. T187: its answer is an item of
 * its own at its time (`Answer`); a request the brain took and has not answered says *Thinking…* since when it was taken, never a running timer.
 */
function RequestTurn({ item, config, loop, runs }) {
  const { id, status, at, state, text, answer, taken_at: taken } = item
  if (status !== 'ok') {
    return (
      <li className="brain-request" data-item={`request ${id}`}>
        <strong>{id}</strong>
        <p className="muted">{why(status)[1](`requests/${id}.json`)}</p>
      </li>
    )
  }
  const [word, chip] = REQUEST_STATE[state]
  const reason = waits(state, config, loop, runs)
  const thinking = state === 'taken' && answer === null && runs !== false
  return (
    <li className="brain-request" data-item={`request ${id}`}>
      <div className="brain-request-head">
        <strong>{id}</strong>
        <span className={chip}>{word}</span>
        <span className="muted">{when(at)}</span>
      </div>
      {reason && <p className="brain-request-wait">{reason}</p>}
      <ol className="brain-turns">
        {text.hidden ? <li className="muted">Text hidden: it looks like it holds a secret. It was sent as typed.</li> : <Message kind="user" text={text} />}
      </ol>
      {thinking && <p className="muted brain-thinking">{taken ? `Thinking… since ${localTime(taken)}` : 'Thinking…'}</p>}
    </li>
  )
}

/** When an item of the timeline happened, or that it is not known (T187). */
const At = ({ at }) => <span className="muted">{at ? when(at) : 'time not known'}</span>

/** easy-brain's answer to a request, at its own time (T187), with *Follow up* when the owner's text can be quoted. */
function Answer({ item, onFollow }) {
  const { id, text, answer, done_at: at } = item
  return (
    <li className="brain-item" data-item={`answer ${id}`}>
      <div className="brain-request-head">
        <span>{`Answer to ${id}`}</span>
        <At at={at} />
      </div>
      <ol className="brain-turns">
        {answer.hidden ? <li className="muted">Answer hidden: it looks like it holds a secret</li> : <Message kind="assistant" label="Answer:" text={answer} />}
      </ol>
      {!text.hidden && (
        <div className="actions brain-follow">
          <button type="button" aria-label={`Follow up on ${id}`} onClick={() => onFollow(item)}>
            Follow up
          </button>
        </div>
      )}
    </li>
  )
}

/** A question of the brain at its time, and the owner's answer at its own (T187). An open one is answered on its card above the box. */
function QuestionTurn({ q }) {
  return (
    <li className="brain-item" data-item={`question ${q.id}`}>
      <div className="brain-request-head">
        <strong>{q.id}</strong>
        <span>{q.state === 'answered' ? 'question, answered' : 'question'}</span>
        <At at={q.since} />
      </div>
      {q.hidden ? (
        <p className="muted">Question hidden: it looks like it holds a secret</p>
      ) : (
        <ol className="brain-turns">
          <Message kind="assistant" label={`Question ${q.id}:`} text={q.question} />
        </ol>
      )}
      {!q.hidden && q.state === 'open' && <p className="brain-request-wait">Answer it in Asks you.</p>}
    </li>
  )
}

function Answered({ q }) {
  return (
    <li className="brain-item" data-item={`answered ${q.id}`}>
      <div className="brain-request-head">
        <span>{`Your answer to ${q.id}`}</span>
        <At at={q.answered_at} />
      </div>
      <ol className="brain-turns">
        {q.answer?.hidden ? <li className="muted">Answer hidden: it looks like it holds a secret</li> : <Message kind="user" text={q.answer ?? 'Answered'} />}
      </ol>
    </li>
  )
}

const REPORT_CHARS = 300

/** The loop's last turn (`loop.json`) and the last report (`checkpoint.json`) as items of the timeline (T187); the whole report is in *Last report*. */
function LoopItem({ loop }) {
  const { at, last } = loop
  return (
    <li className="brain-item" data-item="loop">
      <div className="brain-request-head">
        <span>Loop turn</span>
        <At at={at} />
      </div>
      {last != null && <p>{last.hidden ? 'Last line hidden: it looks like it holds a secret' : last}</p>}
    </li>
  )
}

function ReportItem({ checkpoint }) {
  const { at, report } = checkpoint
  const chars = Array.from(report.text ?? '')
  return (
    <li className="brain-item" data-item="report">
      <div className="brain-request-head">
        <span>Report</span>
        <At at={at} />
      </div>
      <p>{report.hidden ? 'Report hidden: it looks like it holds a secret' : chars.length > REPORT_CHARS ? `${chars.slice(0, REPORT_CHARS).join('')}…` : report.text}</p>
      <div className="actions">
        <button type="button" onClick={() => jump('brain-report')}>
          Open the last report
        </button>
      </div>
    </li>
  )
}

const NO_TIME = Number.POSITIVE_INFINITY
const timeOf = (at) => {
  const t = at ? Date.parse(at) : Number.NaN
  return Number.isNaN(t) ? NO_TIME : t
}

/**
 * The chat as one list sorted by time, oldest at the top (T187, AC 1): the last report, each request then its answer, each question then the
 * owner's answer, the loop's last turn. The sort is stable, so at one time a request stays before its answer; an item with no time goes last.
 */
function timeline({ requests, questions, loop, checkpoint }) {
  const all = []
  const add = (at, key, kind, value) => all.push({ t: timeOf(at), key, kind, value })
  if (checkpoint.status === 'ok') add(checkpoint.at, 'report', 'report', checkpoint)
  for (const r of requests.status === 'ok' ? [...requests.list].reverse() : []) {
    add(r.status === 'ok' ? r.at : null, `request ${r.id}`, 'request', r)
    if (r.status === 'ok' && r.state === 'done' && r.answer !== null) add(r.done_at, `answer ${r.id}`, 'answer', r)
  }
  for (const q of questions.status === 'ok' ? (questions.list ?? []) : []) {
    add(q.since, `question ${q.id}`, 'question', q)
    if (!q.hidden && q.state === 'answered') add(q.answered_at, `answered ${q.id}`, 'answered', q)
  }
  if (loop.status === 'ok') add(loop.at, 'loop', 'loop', loop)
  return all.sort((a, b) => (a.t === b.t ? 0 : a.t < b.t ? -1 : 1))
}

const FOLLOW_CHARS = 120

/** The fixed first line of a follow-up (T187, owner Q1 2026-12-20): the earlier request's id and its first 120 characters, on one line. */
const followLine = ({ id, text }) => `Follow-up to ${id}: "${Array.from(text.replace(/\s*\n\s*/g, ' ')).slice(0, FOLLOW_CHARS).join('')}"`

const HINT = 'Enter sends, Shift+Enter adds a line. The brain chat takes it as your own words.'

/**
 * The field of the request box: the shared look of BoxField (Live, T157), but its own placeholder and keys, which the command list needs.
 * Enter sends, Shift+Enter adds a line.
 */
function BrainField({ id, hintId, hint, text, onText, onSend, onKeys, off, sendOff, label, placeholder, controls, children }) {
  return (
    <>
      <label className="field" htmlFor={id}>
        <span className="sr-only">{label}</span>
        <GrowingText
          id={id}
          placeholder={placeholder}
          title={hint}
          aria-describedby={hintId}
          aria-controls={controls}
          value={text}
          disabled={off}
          onChange={(e) => onText(e.target.value)}
          onKeyDown={(e) => {
            if (onKeys(e)) return
            if (isSend(e)) {
              e.preventDefault()
              onSend()
            }
          }}
        />
      </label>
      <p id={hintId} className="sr-only">
        {hint}
      </p>
      {children}
      <div className="actions">
        <button type="button" className="primary box-send" aria-label="Send" title="Send" disabled={off || sendOff || text.trim() === ''} onClick={onSend}>
          <svg width="18" height="18" viewBox="0 0 18 18" aria-hidden="true" focusable="false">
            <path d="M9 14.5v-11M4.5 8L9 3.5 13.5 8" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
          </svg>
        </button>
      </div>
    </>
  )
}

/**
 * The request box (T148, FR-148; T171: the shared look of Live): one call that runs `easy-brain request add -`. The text
 * is held in this state only, and leaves the box when the server found the request in easy-brain's own files. `reread` then shows it from there,
 * also after a failure. `off`: why nothing can be sent; `later`: what happens to a request sent now, when it waits.
 * T188: a text that begins with "/" is a command, not a request: `onCommand(text)` runs it. While it is one word, a list of the commands
 * it still can be stands over the box (arrows and Enter or a click pick one, Tab picks the first), and four hint buttons stand under it.
 */
function RequestBox({ off, later, reread, onCommand, quote = null, onUnquote = () => {} }) {
  const [text, setText] = useState('')
  const [busy, setBusy] = useState(false)
  const [sent, setSent] = useState('')
  const [error, setError] = useState('')
  const [active, setActive] = useState(-1) // the command of the list the arrows are on
  const open = useRef(false) // `busy` is a render late for a second Enter
  const id = useId()
  const head = quote ? followLine(quote) : '' // T187: a follow-up starts with this line
  const full = head ? `${head}\n${text}` : text
  const chars = Array.from(full).length
  const ready = !off && !busy && chars <= MAX_CHARS && text.trim() !== ''
  const list = quote ? [] : matching(text)
  useEffect(() => {
    if (quote) document.getElementById(`${id}-text`)?.focus()
  }, [quote, id])

  const type = (value) => {
    setText(value)
    setActive(-1)
    setSent('')
  }
  const pick = (cmd) => {
    type(`${cmd} `)
    document.getElementById(`${id}-text`)?.focus()
  }
  const keys = (e) => {
    if (list.length === 0 || e.nativeEvent.isComposing) return false
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault()
      const step = e.key === 'ArrowDown' ? 1 : -1
      setActive((now) => (now < 0 ? (step > 0 ? 0 : list.length - 1) : (now + step + list.length) % list.length))
      return true
    }
    if (e.key === 'Tab' && !e.shiftKey) {
      e.preventDefault()
      pick(list[Math.max(active, 0)][0])
      return true
    }
    if (e.key === 'Enter' && !e.shiftKey && active >= 0) {
      e.preventDefault()
      pick(list[active][0])
      return true
    }
    if (e.key === 'Escape') {
      type('')
      return true
    }
    return false
  }

  const send = async () => {
    if (!ready || open.current) return
    if (!quote && text.trim().startsWith('/')) {
      onCommand(text)
      type('')
      return
    }
    open.current = true
    setBusy(true)
    setSent('')
    setError('')
    try {
      const answer = await addBrainRequest(full)
      setText((now) => (now === text ? '' : now)) // a text typed while the call was out stays
      setSent(`Sent as ${answer.id}`)
      onUnquote()
    } catch (e) {
      // no status, or the server's own crash: nobody looked at the list
      const known = e.status && e.status !== 500
      setError(known ? `Could not send: ${e.message}` : 'It is not known whether the request is in the list: the app did not answer. Look at the list before you send it again.')
    }
    open.current = false
    setBusy(false)
    reread()
  }
  const line = off ?? later
  return (
    <div className="message-box brain-box">
      {quote && (
        <div className="brain-quote">
          <p className="muted">{head}</p>
          <button type="button" onClick={onUnquote}>
            No follow-up
          </button>
        </div>
      )}
      {list.length > 0 && (
        <div role="listbox" aria-label="Commands" id={`${id}-cmds`} className="brain-cmds">
          {list.map(([cmd, help], i) => (
            <button key={cmd} type="button" role="option" id={`${id}-cmd-${i}`} tabIndex={-1} aria-selected={i === active} className={i === active ? 'brain-cmd brain-cmd-on' : 'brain-cmd'} onMouseDown={(e) => e.preventDefault()} onClick={() => pick(cmd)}>
              <code>{cmd}</code>
              <span className="muted">{help}</span>
            </button>
          ))}
        </div>
      )}
      <BrainField
        id={`${id}-text`}
        hintId={`${id}-note`}
        hint={off ?? (later ? `${later} ${HINT}` : HINT)}
        label="Request to the brain"
        placeholder="Ask the brain, or type / for commands"
        controls={list.length > 0 ? `${id}-cmds` : undefined}
        text={text}
        onText={type}
        onSend={send}
        onKeys={keys}
        off={Boolean(off)}
        sendOff={busy || chars > MAX_CHARS}
      >
        {line && (
          <p className="muted box-line" aria-hidden="true">
            {line}
          </p>
        )}
        <Count count={chars} />
        {error && (
          <p role="alert" className="field-error">
            {error}
          </p>
        )}
        <p role="status" className="muted box-line">
          {busy ? 'Sending…' : sent}
        </p>
      </BrainField>
      <div className="brain-hints">
        {HINTS.map((cmd) => (
          <button key={cmd} type="button" className="brain-hint" onClick={() => onCommand(cmd)}>
            {cmd}
          </button>
        ))}
      </div>
    </div>
  )
}

/** A message of the command output in the chat: the owner's command on their side, the brain's lines on its side. Text only. */
function LocalItem({ item }) {
  const { who, at, parts } = item
  return (
    <li className={who === 'u' ? 'brain-item brain-local brain-mine' : 'brain-item brain-local'} data-item={`command ${who}`}>
      <div className="brain-request-head">
        <span>{who === 'u' ? 'you' : 'brain'}</span>
        <span className="muted">{new Date(at).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}</span>
      </div>
      {parts.map((part, i) =>
        part.k === 'pre' ? (
          <pre key={i} className="plan brain-lines">
            {part.text}
          </pre>
        ) : part.k === 'rl' ? (
          <div key={i} className="brain-rl">
            {part.rows.map(([repo, text], j) => (
              <div key={j} className="brain-rl-row">
                <span className="brain-rl-repo">
                  <span aria-hidden="true" className={`brain-dot ${repoTone(repo)}`} />
                  {repo}
                </span>
                <span>{text}</span>
              </div>
            ))}
          </div>
        ) : (
          <p key={i}>{part.text}</p>
        ),
      )}
    </li>
  )
}

/** The confirm step of a command, in the chat: the same `Ask` the buttons use, with the command it runs and, for a send, the text. */
function CommandAsk({ step, busy, onGo, onCancel }) {
  return (
    <li className="brain-item" data-item="command ask">
      <Ask title={step.title} action={step.action} doing={step.doing} careful={step.careful} busy={busy} onGo={onGo} onCancel={onCancel}>
        {step.command && (
          <p>
            Runs <code>{step.command}</code>
          </p>
        )}
        <p>{step.text}</p>
        {step.preview && <pre className="plan">{step.preview}</pre>}
      </Ask>
    </li>
  )
}

/**
 * The chat with the brain (T171, owner decision D1 A, DDR-0012 files only): the requests, oldest first, as the conversation, then what the
 * commands said (T188); the request box at the bottom. Nothing new is read or stored: it is what `GET /api/brain` gives. The open questions
 * are the card *Asks you* beside it.
 */
function BrainChat({ data, reread, cmd }) {
  const { requests, config, loop, questions, checkpoint } = data
  const list = requests.status === 'ok' ? requests.list : []
  const items = timeline(data)
  const [quote, setQuote] = useState(null) // T187: the done request a follow-up names
  const log = useRef(null)
  const atEnd = useRef(true) // the chat opens at its end, the newest request; one the owner scrolled up stays where it is
  useLayoutEffect(() => {
    if (atEnd.current && log.current) log.current.scrollTop = log.current.scrollHeight
  }, [requests, questions, loop, checkpoint, cmd.items, cmd.step])
  return (
    <section className="card chat-panel brain-chat" aria-labelledby="brain-chat">
      <h2 id="brain-chat">Chat with the brain</h2>
      <ChatLog>
        <ol
          ref={log}
          role="log"
          aria-label="Conversation with the brain"
          className="session-log"
          tabIndex={0}
          onScroll={(e) => {
            const el = e.currentTarget
            atEnd.current = el.scrollHeight - el.scrollTop - el.clientHeight < NEAR_END
          }}
        >
          {requests.total > requests.list?.length && <li className="footnote">{`The newest ${requests.list.length} of ${requests.total} are shown.`}</li>}
          {requests.status === 'ok' && list.length === 0 && (
            <li className="muted">Nothing sent yet. Type a request to the brain below, for example &ldquo;Start T145 when a slot is free&rdquo;, or / for the commands. It stands here with its state and the brain&apos;s answer.</li>
          )}
          {items.map(({ key, kind, value }) =>
            kind === 'request' ? (
              <RequestTurn key={key} item={value} config={config} loop={loop} runs={data.chat_runs} />
            ) : kind === 'answer' ? (
              <Answer key={key} item={value} onFollow={setQuote} />
            ) : kind === 'question' ? (
              <QuestionTurn key={key} q={value} />
            ) : kind === 'answered' ? (
              <Answered key={key} q={value} />
            ) : kind === 'loop' ? (
              <LoopItem key={key} loop={value} />
            ) : (
              <ReportItem key={key} checkpoint={value} />
            ),
          )}
          {cmd.items.map((item) => (
            <LocalItem key={item.key} item={item} />
          ))}
          {cmd.step && <CommandAsk key={cmd.step.key} step={cmd.step} busy={cmd.busy} onGo={cmd.go} onCancel={cmd.cancel} />}
        </ol>
      </ChatLog>
      <div className="composer">
        <RequestBox off={noBox(data)} later={ahead(data)} reread={reread} onCommand={cmd.run} quote={quote} onUnquote={() => setQuote(null)} />
      </div>
    </section>
  )
}

/** One card: its file's data, or why there is none. */
function Card({ id, title, part, file, className, children }) {
  return (
    <section className={className ? `card ${className}` : 'card'} aria-labelledby={id}>
      <h2 id={id} tabIndex={-1}>
        {title}
      </h2>
      {part.status === 'ok' ? children : <p className="muted">{why(part.status)[1](file)}</p>}
    </section>
  )
}

const WAITS = 'waiting for the owner'
const WHOLE = {
  'no change': 'No change: nothing happened in any repo at the last turn.',
  'brain is off': 'The brain was off at the last turn, so it did nothing.',
}

/** The `; ` parts of one repo's text; the part that holds "waiting for the owner:" goes on to the end, whole. */
function split(text) {
  const at = text.indexOf(`${WAITS}:`)
  const before = text.lastIndexOf('; ', at)
  const start = at < 0 ? text.length : before < 0 ? 0 : before + 2
  return [...text.slice(0, start).split('; '), text.slice(start)].map((part) => part.trim()).filter(Boolean)
}

/** [{repo, text}]: `text` cut where a registered name and its ":" stand at the start or right after the two characters `\n`. */
function byName(text, repos) {
  const names = repos.filter(Boolean)
  const found = []
  const add = (at, skip) => {
    const repo = names.find((name) => text.startsWith(`${name}:`, at + skip))
    if (repo !== undefined) found.push({ repo, at, from: at + skip + repo.length + 1 })
  }
  add(0, 0)
  for (let at = text.indexOf('\\n'); at >= 0; at = text.indexOf('\\n', at + 2)) add(at, 2)
  if (found.length === 0) return []
  const before = { repo: null, text: text.slice(0, found[0].at) }
  return [before, ...found.map(({ repo, from }, i) => ({ repo, text: text.slice(from, found[i + 1]?.at) }))]
}

/**
 * The report in blocks, or null when its shape is not known: [{repo, lines}], a repo once, `repo` null for lines of no registered
 * repo. With `lines` (easy-brain's `report_lines`) each entry is one line and nothing is split (FR-146).
 */
function toBlocks({ text, lines }, repos) {
  const pieces = lines?.length
    ? lines.map((line) => {
        const repo = repos.find((name) => name && line.startsWith(`${name}: `)) ?? null
        return { repo, lines: [repo === null ? line : line.slice(repo.length + 2)] }
      })
    : byName(text, repos).map((piece) => ({ repo: piece.repo, lines: split(piece.text) }))
  const blocks = new Map()
  for (const { repo, lines: more } of pieces) if (more.length > 0) blocks.set(repo, [...(blocks.get(repo) ?? []), ...more])
  return blocks.size > 0 ? [...blocks].map(([repo, all]) => ({ repo, lines: all })) : null
}

const FullText = ({ text }) => (
  <div className="brain-report" role="region" aria-label="Report text" tabIndex={0}>
    {text}
  </div>
)

/** The target of a report line, for the Needs me list: its block and its place in it. */
const lineId = (b, i) => `brain-line-${b}-${i}`

/** The report is free text written by a model: drawn as text only, in blocks when its shape is known (FR-146), and whole on request. */
function ReportText({ report, repos }) {
  const sentence = Object.hasOwn(WHOLE, report.text.trim()) ? WHOLE[report.text.trim()] : null
  const blocks = sentence ? null : toBlocks(report, repos)
  return (
    <>
      {sentence && <p>{sentence}</p>}
      {blocks?.map(({ repo, lines }, b) => (
        <div key={repo ?? ''} className="brain-block">
          {repo !== null && <h3>{repo}</h3>}
          <ul>
            {lines.map((line, i) => (
              <li key={i} id={lineId(b, i)} tabIndex={-1}>
                {line}
              </li>
            ))}
          </ul>
        </div>
      ))}
      {sentence || blocks ? (
        <details className="full-table brain-full">
          <summary>Show full text</summary>
          <FullText text={report.text} />
        </details>
      ) : (
        <FullText text={report.text} />
      )}
    </>
  )
}

function Report({ at, report, repos }) {
  return (
    <>
      <p className="muted">Written {when(at)}</p>
      {report.hidden ? (
        <p>Report hidden: it looks like it holds a secret</p>
      ) : report.text.trim() === '' && !report.lines?.length ? (
        <p className="muted">The report is empty.</p>
      ) : (
        <ReportText report={report} repos={repos} />
      )}
      {report.cut && <p className="footnote">Cut: only the first 4,000 characters are shown.</p>}
    </>
  )
}

/** A window, repo or branch name, or the server's mark that it looks like a secret (FR-147). */
const Name = ({ value }) => (value.hidden ? <span className="muted">Name hidden: it looks like it holds a secret</span> : value)

/** The confirm step of one answer, under the buttons: a second click at the place of the first one is never on Send. */
function Confirm({ id, option, permission, draft, busy, onDraft, onSend, onCancel }) {
  const label = useId()
  const first = useRef(null)
  useEffect(() => first.current.focus(), [option]) // never on Send: a held Enter would send
  const chars = Array.from(draft).length
  const ready = option !== null || (chars <= MAX_CHARS && draft.trim() !== '')
  return (
    <div className="brain-answer" role="group" aria-labelledby={label}>
      {option !== null ? (
        <p id={label} ref={first} tabIndex={-1}>{`Send this answer to ${id}?`}</p>
      ) : (
        <>
          <label className="field" id={label}>
            Your answer to {id}
            <textarea ref={first} rows={3} value={draft} disabled={busy} onChange={(e) => onDraft(e.target.value)} />
          </label>
          <p className="muted">
            The brain chat takes it as your own words.{permission && ' It never presses a key in the window.'}
          </p>
          <Count count={chars} />
        </>
      )}
      <div className="actions">
        <button type="button" className="primary" disabled={busy || !ready} onClick={onSend}>
          {busy ? 'Sending…' : option !== null ? `Send: ${option}` : 'Send'}
        </button>
        <button type="button" disabled={busy} onClick={onCancel}>
          Cancel
        </button>
      </div>
    </div>
  )
}

/** The whole command of a permission question, never in a box that hides a part of it, and why there is no Yes. */
function Command({ command, exact }) {
  return (
    <>
      {command !== null && (
        <>
          <p className="muted">The command:</p>
          <pre className="plan">{command}</pre>
        </>
      )}
      {!exact && (
        <p className="brain-request-wait">
          {`There is no Yes here, because the command ${command === null ? 'is not known' : 'is too long or holds a character that cannot be seen'}. Look at the window for a Yes.`}
        </p>
      )}
    </>
  )
}

/** What an open question asks, as buttons. `asked`: {n} of this card's open confirmation (`n` null: the owner's own words), or null. */
function Options({ item, off, asked, busy, onAsk, children }) {
  const { options, recommended } = item
  const mark = useId()
  const sorted = [...options.filter((o) => o.n === recommended), ...options.filter((o) => o.n !== recommended)]
  const opener = useRef(null)
  const wasAsked = useRef(false)
  useEffect(() => {
    // only a focus that was lost comes back: not when the owner went on to another card
    if (!asked && wasAsked.current && document.activeElement === document.body) opener.current?.focus()
    wasAsked.current = asked !== null
  }, [asked])
  const ask = (n) => (e) => {
    opener.current = e.currentTarget
    onAsk(n)
  }
  return (
    <>
      <div className="brain-options">
        {sorted.map(({ n, text }) => (
          <div key={n}>
            <button type="button" data-n={n} disabled={off || busy} aria-describedby={n === recommended ? mark : undefined} onClick={ask(n)}>
              {text}
            </button>
            {n === recommended && (
              <span id={mark} className="chip chip-ok">
                recommended
              </span>
            )}
          </div>
        ))}
        <div>
          <button type="button" disabled={off || busy} onClick={ask(null)}>
            Other answer
          </button>
        </div>
      </div>
      {children}
    </>
  )
}

/** After the answer: no button. The card leaves when easy-brain closes the question. `focus`: its confirmation was just sent. */
function Sent({ answer, reason, focus }) {
  const said = useRef(null)
  useEffect(() => {
    if (focus) said.current.focus()
  }, [focus])
  return (
    <>
      <p ref={said} tabIndex={-1}>
        Sent, the brain acts on it.
      </p>
      {reason && <p className="brain-request-wait">{reason}</p>}
      {answer?.hidden && <p className="muted">Answer hidden: it looks like it holds a secret</p>}
      {answer && !answer.hidden && (
        <div className="brain-request-answer">
          <p className="muted">Your answer:</p>
          <div className="brain-question-text">{answer}</div>
        </div>
      )}
    </>
  )
}

/** One question. Everything in it is text from sessions: drawn as text only. */
function QuestionCard({ item, sent, reason, note, onCancel, children }) {
  const { id, repo, ticket, since, hidden, question, permission, owner_only: byHand, options } = item
  const head = useId()
  return (
    <li
      id={questionId(id)}
      tabIndex={-1}
      className="brain-question"
      aria-labelledby={head}
      onKeyDown={(e) => {
        if (e.key === 'Escape' && !e.nativeEvent.isComposing) onCancel()
      }}
    >
      <div id={head} className="brain-request-head">
        <strong>{id}</strong>{' '}
        <span>
          <Name value={repo} />
          {ticket !== null && (
            <>
              {' · '}
              <Name value={ticket} />
            </>
          )}
        </span>{' '}
        <span className="muted">since {when(since)}</span>
        {byHand && <span className="chip chip-attention">owner only</span>}
      </div>
      {hidden ? (
        <p className="muted">Question hidden: it looks like it holds a secret (a full commit hash looks like one too). Answer it in the brain chat.</p>
      ) : (
        <>
          <div className="brain-question-text">{question}</div>
          {permission && <Command {...item} />}
          {byHand && options.length > 0 && (
            <ul>
              {options.map(({ n, text }) => (
                <li key={n}>{text}</li>
              ))}
            </ul>
          )}
          {byHand && <p className="brain-request-wait">Do this by hand, outside this page. The brain closes the question when it is done.</p>}
        </>
      )}
      {note}
      {!hidden && !byHand && (sent ? <Sent answer={sent.answer ?? item.answer} reason={reason} focus={sent.here} /> : children)}
    </li>
  )
}

/** One sentence about what the last report names and no card shows; "Nothing waits" only when all that can be read says so. */
function Unasked({ questions, loop, checkpoint }) {
  const shown = questions.status === 'ok' ? questions.open + questions.list.filter((q) => q.state === 'answered').length : 0
  const waiting = loop.waiting ?? 0
  const { text, lines, cut, hidden } = checkpoint.report ?? { cut: true }
  const named = [text, ...(lines ?? [])].some((line) => line?.includes(WAITS))
  if (waiting > shown) {
    return (
      <p>{`The last report names ${waiting} ${waiting === 1 ? 'thing that waits' : 'things that wait'} for you. Not all of them have a question here: read the last report below.`}</p>
    )
  }
  if (shown > 0 || questions.status !== 'ok') return null
  if (named) return <p>The last report names something that waits for you, with no question here: read the last report below.</p>
  if (questions.unread > 0) return null
  return <p>{loop.status !== 'ok' || cut || hidden ? 'No open question.' : 'Nothing waits for you.'}</p>
}

const isOpen = (item) => !item.hidden && item.state === 'open'

/** The target of a question card, for the Needs me list. */
const questionId = (id) => `brain-q-${id}`
/** Open, or hidden as a secret (its state is not shown; the header's Needs me count counts it as open). */
const waitsForMe = (q) => q.hidden || q.state === 'open'
const short = (name) => (name?.hidden ? 'hidden' : name)

// "Has no question" (T165, the Supervisor's rule: easy-brain gives no link between a report line and a question): a waiting line is left out
// when an open question has the line's repo and, when the question has a ticket, that ticket stands in the line. A hidden ticket matches no line.
const covered = (repo, line, open) =>
  repo !== null && open.some((q) => q.repo === repo && ((q.ticket ?? null) === null || (typeof q.ticket === 'string' && names(line, q.ticket))))

/** `ticket` stands in `line` as a whole name: no letter, digit, `_` or `-` right before or after it (T1 is not in "T10"). */
function names(line, ticket) {
  const part = /[\w-]/
  for (let at = line.indexOf(ticket); at >= 0; at = line.indexOf(ticket, at + 1)) {
    if (!part.test(line[at - 1] ?? '') && !part.test(line[at + ticket.length] ?? '')) return true
  }
  return false
}

/**
 * What waits for the owner, from the data the page already has: [{key, text, target, home, line?}], `target` the id to go to, `home` the
 * heading when it is gone. Report lines come from `toBlocks`, as *Last report* draws them, so both name the same lines.
 */
function waitingItems({ questions, checkpoint }, repos) {
  const open = questions.status === 'ok' ? (questions.list ?? []).filter(waitsForMe) : []
  const items = open.map((q) => ({
    key: `q ${q.id}`,
    text: [q.id, short(q.repo), ...((q.ticket ?? null) === null ? [] : [short(q.ticket)]), ...(q.hidden ? ['question hidden'] : [])].join(' · '),
    target: questionId(q.id),
    home: 'brain-needs',
  }))
  const report = checkpoint.status === 'ok' ? checkpoint.report : null
  const text = report?.text ?? ''
  const whole = { key: 'report', text: 'The last report names something that waits for you', target: 'brain-report', home: 'brain-report' }
  if (report?.hidden) return [...items, whole]
  if (!report || Object.hasOwn(WHOLE, text.trim()) || (text.trim() === '' && !report.lines?.length)) return items
  const blocks = toBlocks(report, repos)
  if (!blocks) return text.includes(WAITS) ? [...items, whole] : items
  blocks.forEach(({ repo, lines }, b) =>
    lines.forEach((line, i) => {
      if (line.includes(WAITS) && !covered(repo, line, open)) {
        items.push({ key: lineId(b, i), text: repo === null ? line : `${repo}: ${line}`, target: lineId(b, i), home: 'brain-report', line })
      }
    }),
  )
  return items
}

/** All that is not known about what waits, as in *Questions*: "Nothing waits" only when none of it is said. `items`: what `waitingItems` gave. */
function notKnown({ questions, checkpoint, loop }, items) {
  const ok = questions.status === 'ok'
  const more = ok ? questions.open - (questions.list ?? []).filter(waitsForMe).length : 0
  const counted = loop.status === 'ok' ? loop.waiting ?? 0 : 0
  const answered = ok ? (questions.list ?? []).filter((q) => q.state === 'answered').length : 0 // the loop can count these until easy-brain closes them, as in `Unasked`
  return [
    !ok && why(questions.status)[1]('questions/'),
    ok && questions.unread > 0 && `${questions.unread} question ${questions.unread === 1 ? 'file' : 'files'} cannot be read.`,
    more > 0 && `${more} more open ${more === 1 ? 'question is' : 'questions are'} not listed here.`,
    loop.status !== 'ok' && why(loop.status)[1]('loop.json'),
    counted > items.length + answered && `The last report counts ${counted} ${counted === 1 ? 'thing that waits' : 'things that wait'} for you; not all are listed here: read the last report.`,
    checkpoint.status !== 'ok' && why(checkpoint.status)[1]('checkpoint.json'),
    checkpoint.status === 'ok' && checkpoint.report?.cut && 'Only the first 4,000 characters of the last report were read.',
  ].filter(Boolean)
}

/** The Needs me count in words, for the header: "2", "2+" when more may wait, "not known" when nothing is listed and that is not sure. */
function waitingCount(data, repos) {
  const items = waitingItems(data, repos)
  const unsure = notKnown(data, items).length > 0
  if (!unsure) return `${items.length}`
  return items.length > 0 ? `${items.length}+` : 'not known'
}

/**
 * Needs me (T165; T171: right after the first screen, its count in the header): one item for each open question and each line of the last report
 * that waits for the owner with no question. A click or Enter brings its card or line into view and gives it the focus; answers stay in
 * *Questions*. It reads nothing itself.
 */
function NeedsMe({ data, repos }) {
  const [note, setNote] = useState(null)
  const gone = note?.on === data ? note.text : null // the next read ends the note; no effect, so a late effect of the last read cannot end it (T181)
  const items = waitingItems(data, repos)
  const unknown = notKnown(data, items)
  const go = (item) => {
    const found = document.getElementById(item.target)
    const there = found && (item.line === undefined || found.textContent === item.line) ? found : null
    setNote(there ? null : { text: `${item.text} is gone from the page.`, on: data })
    const to = there ?? document.getElementById(item.home)
    to?.scrollIntoView({ block: 'start' }) // never smooth: nothing moves for a reader who asks for less motion
    const area = to?.closest('.session-prompts') // a card in the chat: its own area scrolls to it, the page to the area (T171)
    if (area) {
      area.scrollTop += to.getBoundingClientRect().top - area.getBoundingClientRect().top
      area.scrollIntoView({ block: 'nearest' })
    }
    to?.focus({ preventScroll: true })
  }
  return (
    <section className="card brain-me" aria-labelledby="brain-me">
      <h2 id="brain-me" tabIndex={-1}>
        Needs me
      </h2>
      {gone && <p role="status">{gone}</p>}
      {unknown.map((line) => (
        <p key={line} className="muted">
          {line}
        </p>
      ))}
      {items.length > 0 ? (
        <ul>
          {items.map((item) => (
            <li key={item.key}>
              <button
                type="button"
                onClick={() => go(item)}
                onKeyDown={(e) => {
                  if (e.key !== 'Enter' || e.nativeEvent.isComposing) return
                  e.preventDefault() // the focus moves now: no click after it
                  go(item)
                }}
              >
                {item.text}
              </button>
            </li>
          ))}
        </ul>
      ) : (
        unknown.length === 0 && <p>Nothing waits for you.</p>
      )}
    </section>
  )
}

// A Send takes no click so soon after its confirm step opened, or after another such click: the step moves the page, and the next
// clicks of a double or triple click on an option can land on it.
const TOO_SOON_MS = 700

/** Why the open confirmation `asked` ends, or null: its question must be in the list, open and with the content the owner saw. */
function over({ id, hash }, list) {
  const item = list.find((q) => q.id === id)
  if (!item) return 'is no longer in this list.'
  if (item.state === 'answered') return 'was answered meanwhile.'
  return isOpen(item) && item.hash === hash ? null : 'was changed: read it again.'
}

/**
 * The approval box (T149, FR-149): one card for each open question of easy-brain. A click opens the confirm step of that card, and only
 * its Send makes the one call that runs `easy-brain answer` for that id and that content. One confirm step is open at a time, so there is
 * never a second Send for a click to land on. A read under it never changes what it sends: it ends with a note instead, and a card that
 * is new stands below the others until it is over.
 */
function NeedsYou({ data, reread }) {
  const { questions, config, loop, checkpoint, program } = data
  const list = questions.list ?? []
  const [asked, setAsked] = useState(null) // {id, hash, n, at, order}: `n` null for the owner's own words, `order` the ids as they stood
  const [drafts, setDrafts] = useState({}) // by id: a text that was typed stays until it is sent
  const [sent, setSent] = useState({}) // by id: {hash, answer}, for the time until the next read
  const [note, setNote] = useState(null) // {id, text}
  const [busy, setBusy] = useState(false)
  const going = useRef(false) // `busy` is a render late for a second click
  const clicked = useRef(0) // when the confirm step opened, or its Send was clicked
  const noted = useRef(null)
  const draft = (asked && drafts[asked.id]) ?? ''

  const ended = asked && !busy ? over(asked, list) : null
  useEffect(() => {
    if (!ended) return
    setNote({ id: asked.id, text: `${asked.id} ${ended} Nothing was sent.` })
    setAsked(null)
  }, [ended, asked])
  const answerable = note !== null && list.some((q) => q.id === note.id && isOpen(q))
  useEffect(() => {
    if (note && document.activeElement === document.body) noted.current?.focus() // what had the focus is gone, at once or with the next read
  }, [note, answerable])

  const send = async () => {
    if (going.current) return
    const now = performance.now()
    const tooSoon = now - clicked.current < TOO_SOON_MS
    clicked.current = now
    if (tooSoon) return
    going.current = true
    setBusy(true)
    const { id, hash, n } = asked
    try {
      await answerBrainQuestion(id, hash, n === null ? { text: draft } : { option: n })
      setSent((all) => ({ ...all, [id]: { hash, answer: n === null ? null : optionText(id, n) } }))
      setDrafts(({ [id]: _, ...rest }) => rest)
    } catch (e) {
      // no status, or the server's own crash: nobody looked at the question
      const known = e.status && e.status !== 500
      setNote({ id, text: known ? `Could not send: ${e.message}` : 'It is not known whether the answer was saved: the app did not answer. Look at this card again before you send it again.' })
    }
    going.current = false
    setBusy(false)
    setAsked(null)
    reread()
  }
  const optionText = (id, n) => list.find((q) => q.id === id)?.options?.find((o) => o.n === n)?.text ?? null
  const cancel = () => {
    if (!busy) setAsked(null)
  }

  const place = (id) => (asked?.order.includes(id) ? asked.order.indexOf(id) : Infinity)
  const cards = asked ? [...list].sort((a, b) => (place(a.id) === place(b.id) ? 0 : place(a.id) - place(b.id))) : list
  const more = questions.status === 'ok' ? questions.open - list.filter((q) => q.hidden || q.state === 'open').length : 0
  // a text that was typed is never lost: it is said when its card has no box for it any more
  const lost = note && !answerable && drafts[note.id]?.trim()
  const said = note && (
    <div role="alert" className="field-error" ref={noted} tabIndex={-1}>
      <p>{note.text}</p>
      {lost && <p className="brain-question-text">Your text was: {lost}</p>}
    </div>
  )
  return (
    <section className="card brain-needs" aria-labelledby="brain-needs">
      <h2 id="brain-needs" tabIndex={-1}>
        {questions.status === 'ok' ? `Asks you (${questions.open})` : 'Asks you'}
      </h2>
      {note && !list.some((q) => q.id === note.id) && said}
      {questions.status !== 'ok' && <p className="muted">{why(questions.status)[1]('questions/')}</p>}
      <Unasked questions={questions} loop={loop} checkpoint={checkpoint} />
      {!program && list.some(isOpen) && <p className="muted">{NO_PROGRAM}</p>}
      {cards.length > 0 && (
        <ul className="brain-questions">
          {cards.map((item) => {
            const { id, hash } = item
            const here = sent[id] && sent[id].hash === hash ? sent[id] : null
            const mine = asked?.id === id && !ended ? asked : null
            return (
              <QuestionCard
                key={id}
                item={item}
                sent={here ? { ...here, here: true } : item.state === 'answered' ? {} : null}
                reason={waits('sent', config, loop)}
                note={note?.id === id && said}
                onCancel={cancel}
              >
                {isOpen(item) && (
                  <Options
                    item={item}
                    off={!program}
                    asked={mine}
                    busy={busy}
                    onAsk={(n) => {
                      setNote(null)
                      clicked.current = performance.now()
                      setAsked({ id, hash, n, order: cards.map((q) => q.id) })
                    }}
                  >
                    {mine && (
                      <Confirm
                        id={id}
                        option={mine.n === null ? null : optionText(id, mine.n)}
                        permission={item.permission}
                        draft={draft}
                        busy={busy}
                        onDraft={(text) => setDrafts((all) => ({ ...all, [id]: text }))}
                        onSend={send}
                        onCancel={cancel}
                      />
                    )}
                  </Options>
                )}
              </QuestionCard>
            )
          })}
        </ul>
      )}
      {more > 0 && <p className="footnote">{`${more} more open ${more === 1 ? 'question is' : 'questions are'} not shown.`}</p>}
      {questions.unread > 0 && (
        <p className="footnote">
          {`${questions.unread} question ${questions.unread === 1 ? 'file' : 'files'} cannot be read: damaged, too big, a link, not your file, or in a newer format.`}
        </p>
      )}
    </section>
  )
}

/**
 * One act of easy-brain (T184, FR-161): `run(act, fields)` makes the one call of `POST /api/brain/run`, then `after()`. `said` is what came of
 * it, for `Said`. A second call while one is out does nothing.
 */
function useAct(after) {
  const [busy, setBusy] = useState(false)
  const [said, setSaid] = useState(null) // {answer} or {error}
  const going = useRef(false)
  const run = async (act, fields = {}) => {
    if (going.current) return
    going.current = true
    setBusy(true)
    setSaid(null)
    try {
      setSaid({ answer: await runBrain(act, fields) })
    } catch (e) {
      setSaid({ error: e.status && e.status !== 500 ? `Could not run it: ${e.message}` : 'It is not known whether it ran: the app did not answer. Look at its state before you try again.' })
    }
    going.current = false
    setBusy(false)
    after?.()
  }
  return { busy, said, run, clear: () => setSaid(null) }
}

/** What easy-brain printed for one act, or why it did not run: a live region under the control that ran it. Text only, never stored. */
function Said({ said }) {
  const line = useRef(null)
  useEffect(() => {
    if (said && document.activeElement === document.body) line.current?.focus() // the confirm step had the focus
  }, [said])
  if (!said) return null
  const { answer, error } = said
  const head = error ?? (answer.hidden ? 'What easy-brain printed is hidden: it looks like it holds a secret.' : answer.ok ? 'easy-brain did it' : 'easy-brain did not do it')
  const lines = !error && !answer.hidden && answer.lines?.length > 0 ? answer.lines : null
  return (
    <div ref={line} tabIndex={-1} role="status" className={error || !answer.ok ? 'brain-said field-error' : 'brain-said'}>
      <span>{lines ? `${head}: ` : head === error ? head : `${head}.`}</span>
      {lines && <pre className="plan brain-lines">{lines.join('\n')}</pre>}
      {answer?.cut && <p className="footnote">More lines were printed than are shown.</p>}
    </div>
  )
}

/** `{repo, ticket}` of a window or a ticket row for `runBrain`: no ticket field for a window with none. */
const target = (repo, ticket) => (ticket == null ? { repo } : { repo, ticket })
const named = (...parts) => !parts.some((part) => part?.hidden)
const Title = ({ value }) => (value?.hidden ? <span className="muted">Title hidden: it looks like it holds a secret</span> : value)

/**
 * Ready tickets (T184, FR-161): what `easy-brain next` prints, read when the page opens, after each act and on *Read again*: ready tickets with
 * *Start*, held ones with why, lost ones with *Recover*. Start and Recover ask first. It never starts the brain chat.
 */
function Tickets({ data, reread, onRegister }) {
  const [next, setNext] = useState({ status: 'loading' })
  const [asked, setAsked] = useState(null) // {row} for a start, {recover: true}
  const [first, setFirst] = useState('')
  const read = useRef(null)
  read.current = () => brainNext().then(setNext, (e) => setNext({ status: 'error', message: e.message }))
  useEffect(() => {
    read.current()
  }, [])
  const { busy, said, run, clear } = useAct(() => {
    read.current()
    reread()
  })
  const off = !data.program
  const go = async () => {
    const { row } = asked
    const text = first.trim() === '' ? {} : { text: first }
    setAsked(null)
    setFirst('')
    await (row ? run('start', { ...target(row.repo, row.id), ...text }) : run('recover'))
  }
  const ask = (next) => {
    clear()
    setAsked(next)
  }
  const ok = next.status === 'ok' && Array.isArray(next.ready)
  const { ready = [], held = [], lost = [], errors = [], unread = 0, cut = false } = ok ? next : {}
  return (
    <section className="card brain-tickets" aria-labelledby="brain-tickets">
      <h2 id="brain-tickets" tabIndex={-1}>
        Ready tickets
      </h2>
      {asked && (
        <Ask
          title={asked.row ? `Start ${asked.row.id} in ${asked.row.repo}?` : 'Recover lost windows?'}
          action="Do it"
          doing="Running…"
          busy={busy}
          onGo={go}
          onCancel={() => setAsked(null)}
        >
          {asked.row ? (
            <>
              <p>
                Runs <code>{`easy-brain start --ticket=${asked.row.id} -- ${asked.row.repo}`}</code>: a window opens for the ticket in its own worktree, and the
                window shows in a terminal.
              </p>
              <label className="field">
                First message (optional)
                <textarea rows={2} value={first} onChange={(e) => setFirst(e.target.value)} />
              </label>
            </>
          ) : (
            <p>
              Runs <code>easy-brain recover</code>: it reopens each window the last loop turn saw running and that is lost now, with its session.
            </p>
          )}
        </Ask>
      )}
      <Said said={said} />
      {next.status === 'loading' && <p className="muted">Reading easy-brain next…</p>}
      {next.status === 'no_program' && <p className="muted">{NO_PROGRAM}</p>}
      {Object.hasOwn(NO_DATA, next.status) && <p className="muted">{why(next.status)[1]('config.json')}</p>}
      {!ok && !['loading', 'no_program', ...Object.keys(NO_DATA)].includes(next.status) && (
        <p className="field-error">{`Could not read the ready tickets${next.message ? `: ${next.message}` : '.'}`}</p>
      )}
      {ok && ready.length === 0 && (
        <>
          <p>No ticket is ready. Tickets come from the boards of the registered repos.</p>
          <div className="actions">
            <button type="button" onClick={onRegister}>
              Register a repo
            </button>
          </div>
        </>
      )}
      {ready.length > 0 && (
        <Table
          head={['Ticket', 'Priority', 'Repo', 'Title', 'Action']}
          keys={ready.map((r, i) => (named(r.repo, r.id) ? `${r.repo}/${r.id}` : `#${i}`))}
          rows={ready.map((r) => [
            <Name value={r.id} />,
            r.priority === null ? '—' : `P${r.priority}`,
            <>
              <span aria-hidden="true" className={`brain-dot ${repoTone(r.repo)}`} />
              <Name value={r.repo} />
            </>,
            <Title value={r.title} />,
            named(r.repo, r.id) && (
              <button type="button" aria-label={`Start ${r.id} in ${r.repo}`} title={off ? NO_PROGRAM : undefined} disabled={off || busy} onClick={() => ask({ row: r })}>
                Start
              </button>
            ),
          ])}
        />
      )}
      {held.length > 0 && (
        <>
          <h3>Held</h3>
          <ul className="brain-held">
            {held.map((r, i) => (
              <li key={i}>
                <Name value={r.repo} /> <Name value={r.id} /> <Title value={r.title} />
                {' — '}
                {r.why?.hidden ? <span className="muted">why hidden: it looks like it holds a secret</span> : r.why}
              </li>
            ))}
          </ul>
        </>
      )}
      {lost.length > 0 && (
        <>
          <h3>Lost</h3>
          <p className="muted">In Progress, with no running window.</p>
          <ul className="brain-held">
            {lost.map((r, i) => (
              <li key={i}>
                <Name value={r.repo} /> <Name value={r.id} /> <Title value={r.title} />
              </li>
            ))}
          </ul>
          <div className="actions">
            <button type="button" disabled={off || busy} onClick={() => ask({ recover: true })}>
              Recover
            </button>
          </div>
        </>
      )}
      {errors.map((line, i) => (
        <p key={i} className="muted">
          {line?.hidden ? 'A line of easy-brain hidden: it looks like it holds a secret' : line}
        </p>
      ))}
      {unread > 0 && <p className="footnote">{`${unread} ${unread === 1 ? 'line' : 'lines'} of easy-brain next could not be read.`}</p>}
      {cut && <p className="footnote">easy-brain next printed more than is shown.</p>}
      {ok && (
        <div className="actions">
          <button type="button" disabled={busy} onClick={() => read.current()}>
            Read again
          </button>
        </div>
      )}
    </section>
  )
}

/** easy-brain's command for each part, its empty text, and the owner's name for it (T185, `user-steps.md` section 0). */
const PARTS = {
  memory: { title: 'Memory', command: 'memory', empty: 'The brain chat has saved no memory yet.' },
  decisions: { title: 'Decisions', command: 'decision', empty: 'The brain made no decision for you yet.' },
  learned: { title: 'Learned', command: 'learned', empty: 'Nothing learned yet.' },
}
const Text = ({ value, what }) => (value?.hidden ? <span className="muted">{`${what} hidden: it looks like it holds a secret`}</span> : value)

/** What each record act asks: its title, its button, the command it runs and what that does. */
const RECORD_ASK = {
  memory_forget: ({ name }) => [`Forget ${name}?`, 'Forget', `easy-brain memory forget -- ${name}`, 'The note moves to ~/.easy-brain/forgotten-memory/ and its lines leave MEMORY.md. The brain chat no longer reads it.'],
  learned_accept: ({ id }) => [`Accept ${id}?`, 'Accept', `easy-brain learned accept -- ${id}`, 'The brain chat uses this entry from now on.'],
  learned_reject: ({ id }) => [`Reject ${id}?`, 'Reject', `easy-brain learned reject -- ${id}`, 'The entry is never used, and the same text is not proposed again.'],
  learned_forget: ({ id }) => [`Forget ${id}?`, 'Forget', `easy-brain learned forget -- ${id}`, 'The entry is removed for good.'],
  learning: ({ on }) => [
    on ? 'Turn learning on?' : 'Turn learning off?',
    on ? 'Turn on' : 'Turn off',
    `easy-brain learned ${on ? 'on' : 'off'}`,
    on ? 'The brain chat saves proposals and uses accepted entries again.' : 'No proposal is saved and no entry is used until you turn it on.',
  ],
}
const KNOWN = ['closed', 'loading', 'no_program', 'no_command', 'ok']

/**
 * One part of *Brain records* (T185, FR-161): a disclosure that runs its easy-brain list when it is first opened, after each act and on
 * *Read again*. Forget, Accept, Reject and the learning switch ask first; Open runs at once. It never starts the brain chat.
 */
function RecordPart({ of, off }) {
  const { title, command, empty } = PARTS[of]
  const [list, setList] = useState({ status: 'closed' })
  const [shown, setShown] = useState(false)
  const [asked, setAsked] = useState(null) // {act, fields}
  const body = useId()
  const read = useRef(null)
  read.current = () => brainRecords(of).then(setList, (e) => setList({ status: 'error', message: e.message }))
  const { busy, said, run, clear } = useAct(() => read.current())
  const toggle = () => {
    setShown(!shown)
    if (!shown && list.status === 'closed') {
      setList({ status: 'loading' })
      read.current()
    }
  }
  const ask = (act, fields) => {
    clear()
    setAsked({ act, fields })
  }
  const go = async () => {
    const { act, fields } = asked
    setAsked(null)
    await run(act, fields)
  }
  const ok = list.status === 'ok'
  const { rows = [], groups = [], errors = [], unread = 0, cut = false } = ok || list.status === 'failed' ? list : {}
  const can = !off && !busy
  const [askTitle, askAction, askCommand, askWhat] = asked ? RECORD_ASK[asked.act](asked.fields) : []
  return (
    <div className="brain-part">
      <button type="button" className="brain-part-toggle" aria-expanded={shown} aria-controls={body} onClick={toggle}>
        <span aria-hidden="true">{shown ? '▾ ' : '▸ '}</span>
        {title}
      </button>
      {shown && (
        <div id={body} className="brain-part-body">
          {asked && (
            <Ask title={askTitle} action={askAction} doing="Running…" careful={asked.act.endsWith('forget')} busy={busy} onGo={go} onCancel={() => setAsked(null)}>
              <p>
                Runs <code>{askCommand}</code>. {askWhat}
              </p>
            </Ask>
          )}
          <Said said={said} />
          {list.status === 'loading' && <p className="muted">{`Reading easy-brain ${command} list…`}</p>}
          {list.status === 'no_program' && <p className="muted">{NO_PROGRAM}</p>}
          {list.status === 'no_command' && <p className="muted">{`This easy-brain has no ${command} command: update easy-brain.`}</p>}
          {!KNOWN.includes(list.status) && <p className="field-error">{`Could not read easy-brain ${command} list${list.message ? `: ${list.message}` : '.'}`}</p>}
          {of === 'learned' && ok && (
            <div className="actions">
              <span className="chip">{`Learning: ${list.learning}`}</span>
              {list.learning !== 'unknown' && (
                <button type="button" disabled={!can} onClick={() => ask('learning', { on: list.learning === 'off' })}>
                  {list.learning === 'off' ? 'Turn learning on' : 'Turn learning off'}
                </button>
              )}
            </div>
          )}
          {ok && (of === 'decisions' ? groups.length === 0 : rows.length === 0) && <p>{empty}</p>}
          {of === 'memory' && rows.length > 0 && (
            <Table
              head={['Note', 'Type', 'Description', 'Actions']}
              keys={rows.map((r, i) => (named(r.name) ? r.name : `#${i}`))}
              rows={rows.map((r) => [
                <Name value={r.name} />,
                r.type === null ? '—' : <span className="brain-word"><Text value={r.type} what="Type" /></span>,
                <Text value={r.description} what="Description" />,
                named(r.name) && (
                  <span className="actions">
                    <button type="button" aria-label={`Open ${r.name}`} disabled={!can} onClick={() => run('memory_open', { name: r.name })}>
                      Open
                    </button>
                    <button type="button" aria-label={`Forget ${r.name}`} disabled={!can} onClick={() => ask('memory_forget', { name: r.name })}>
                      Forget
                    </button>
                  </span>
                ),
              ])}
            />
          )}
          {of === 'decisions' &&
            groups.map((group, g) => (
              <div key={g} className="brain-part-body">
                <h3>
                  <Name value={group.repo} />
                </h3>
                <ul className="brain-held">
                  {group.rows.map((r) => (
                    <li key={r.id}>
                      {`${r.id} · ${when(r.at)} · `}
                      {r.ticket != null && (
                        <>
                          <Name value={r.ticket} />
                          {' · '}
                        </>
                      )}
                      <Text value={r.kind} what="Kind" />
                      {r.asked != null && (
                        <>
                          {' · for '}
                          <Text value={r.asked} what="Id" />
                        </>
                      )}
                      {' — '}
                      <Text value={r.chosen} what="Decision" />
                    </li>
                  ))}
                </ul>
              </div>
            ))}
          {of === 'learned' && rows.length > 0 && (
            <Table
              head={['Entry', 'State', 'Kind', 'Text', 'Actions']}
              keys={rows.map((r) => r.id)}
              rows={rows.map((r) => [
                r.id,
                r.unused == null ? (
                  <span className="brain-word">{r.state}</span>
                ) : (
                  <>
                    {`${r.state}, not used: rule `}
                    <Text value={r.unused} what="Rule" />
                  </>
                ),
                <span className="brain-word">
                  <Text value={r.kind} what="Kind" />
                </span>,
                <Text value={r.text} what="Text" />,
                <span className="actions">
                  {r.state === 'proposed' && (
                    <>
                      <button type="button" aria-label={`Accept ${r.id}`} disabled={!can} onClick={() => ask('learned_accept', { id: r.id })}>
                        Accept
                      </button>
                      <button type="button" aria-label={`Reject ${r.id}`} disabled={!can} onClick={() => ask('learned_reject', { id: r.id })}>
                        Reject
                      </button>
                    </>
                  )}
                  <button type="button" aria-label={`Forget ${r.id}`} disabled={!can} onClick={() => ask('learned_forget', { id: r.id })}>
                    Forget
                  </button>
                </span>,
              ])}
            />
          )}
          {errors.map((line, i) => (
            <p key={i} className="muted">
              {line?.hidden ? 'A line of easy-brain hidden: it looks like it holds a secret' : line}
            </p>
          ))}
          {unread > 0 && <p className="footnote">{`${unread} ${unread === 1 ? 'line' : 'lines'} of easy-brain ${command} list could not be read.`}</p>}
          {cut && <p className="footnote">{`easy-brain ${command} list printed more than is shown.`}</p>}
          {ok && (
            <div className="actions">
              <button type="button" disabled={busy} onClick={() => read.current()}>
                Read again
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  )
}

/** *Brain records* (T185, FR-161): the brain's memory notes, its decisions by repo and what it learned, each part read by easy-brain when opened. */
function Records({ data }) {
  return (
    <section className="card brain-records" aria-labelledby="brain-records">
      <h2 id="brain-records" tabIndex={-1}>
        Brain records
      </h2>
      <p className="muted">Each part runs its easy-brain list when you open it.</p>
      {Object.keys(PARTS).map((of) => (
        <RecordPart key={of} of={of} off={!data.program} />
      ))}
    </section>
  )
}

/** The loop intervals easy-brain takes, in minutes (T186). */
const LOOP_MINUTES = [1, 2, 5, 10, 15, 30]
const NEXT_START = 'The chat uses it from its next start.'
const TIMER_WORDS = { on: 'on', off: 'off', unavailable: 'not available — update easy-brain', unknown: 'unknown' }
const shownText = (value) => (value?.hidden ? 'hidden: it looks like it holds a secret' : value)

/**
 * One row of *Settings* (T186): its name, its state, and the controls that `controls(ask, off)` draws. `ask({title, action, command, text,
 * careful, act, fields})` opens the confirm step; its button runs the act, and what easy-brain printed shows under the row.
 */
function SettingRow({ name, state, note, off, after, controls }) {
  const [asked, setAsked] = useState(null)
  const { busy, said, run, clear } = useAct(after)
  const ask = (next) => {
    clear()
    setAsked(next)
  }
  const go = async () => {
    const { act, fields } = asked
    setAsked(null)
    await run(act, fields)
  }
  return (
    <div className="brain-setting">
      <h3>{name}</h3>
      <div className="brain-setting-value">
        {state != null && <strong>{state}</strong>}
        {controls(ask, off || busy)}
        {note && <p className="muted">{note}</p>}
      </div>
      {asked && (
        <Ask title={asked.title} action={asked.action ?? 'Do it'} doing="Running…" careful={asked.careful} busy={busy} onGo={go} onCancel={() => setAsked(null)}>
          <p>
            Runs <code>{asked.command}</code>. {asked.text}
          </p>
        </Ask>
      )}
      <Said said={said} />
    </div>
  )
}

/** A switch's word: on, off, or unknown with no button. */
const flip = (state) => (state === 'on' ? 'off' : state === 'off' ? 'on' : null)

/** The rows of *Settings*, from what easy-brain printed (`s`) and the registered repos of config.json. `want` focuses the folder field. */
function SettingRows({ s, repos, off, after, want }) {
  const choices = Array.isArray(s.profiles) ? s.profiles.filter((p) => !p.name?.hidden && !p.brain) : []
  const [profile, setProfile] = useState(choices[0]?.name ?? '')
  const [path, setPath] = useState('')
  const [minutes, setMinutes] = useState(typeof s.loop_minutes === 'number' ? s.loop_minutes : 5)
  const folder = useRef(null)
  useEffect(() => {
    if (want) folder.current?.focus()
  }, [want])
  const notices = flip(s.notices)
  const remote = flip(s.remote_control)
  const { state: timer = 'unknown', every } = s.timer ?? {}
  return (
    <>
      <SettingRow
        name="Profile"
        state={`Profile: ${shownText(s.profile)}`}
        note={Array.isArray(s.profiles) ? null : 'easy-brain profile --list did not answer.'}
        off={off}
        after={after}
        controls={(ask, no) =>
          choices.length > 0 && (
            <>
              <label className="field">
                Profile to use
                <select value={profile} onChange={(e) => setProfile(e.target.value)}>
                  {choices.map((p) => (
                    <option key={p.name} value={p.name}>
                      {p.name}
                    </option>
                  ))}
                </select>
              </label>
              <button
                type="button"
                disabled={no || !profile}
                onClick={() =>
                  ask({
                    title: `Use profile ${profile}?`,
                    action: 'Use profile',
                    careful: true,
                    command: `easy-brain profile -- ${profile}`,
                    text: 'easy-brain saves this Claude Code profile in its config.json as the account of the brain.',
                    act: 'profile',
                    fields: { name: profile },
                  })
                }
              >
                Use
              </button>
            </>
          )
        }
      />
      <SettingRow
        name="Repos"
        off={off}
        after={after}
        controls={(ask, no) => (
          <>
            {repos.length === 0 ? (
              <p className="muted">No repo is registered.</p>
            ) : (
              <ul className="brain-repos">
                {repos.map((name, i) => (
                  <li key={i}>
                    <Name value={name} />
                  </li>
                ))}
              </ul>
            )}
            <label className="field brain-setting-path">
              Folder of the repo
              <input ref={folder} type="text" value={path} placeholder="/home/you/code/repo" onChange={(e) => setPath(e.target.value)} />
            </label>
            <button
              type="button"
              disabled={no || path.trim() === ''}
              onClick={() =>
                ask({
                  title: `Register ${path.trim()}?`,
                  command: `easy-brain repo add -- ${path.trim()}`,
                  text: 'easy-brain checks that the folder is the main checkout of a git repo, then registers it.',
                  act: 'repo_add',
                  fields: { path: path.trim() },
                })
              }
            >
              Register
            </button>
          </>
        )}
      />
      <SettingRow
        name="Brain folder"
        off={off}
        after={after}
        controls={(ask, no) => (
          <>
            <button
              type="button"
              disabled={no}
              onClick={() =>
                ask({ title: 'Set up the brain folder?', command: 'easy-brain init', text: 'It writes the brain chat’s folder ~/.easy-brain/home/; files that are already there are kept.', act: 'init' })
              }
            >
              Set up
            </button>
            <button
              type="button"
              disabled={no}
              onClick={() =>
                ask({
                  title: 'Update the chat’s instructions?',
                  action: 'Update',
                  careful: true,
                  command: 'easy-brain init --update',
                  text: 'It replaces the chat’s CLAUDE.md with the text of this easy-brain. The old file is saved beside it first, and your own edits in it are kept only there. The chat reads the new text at its next start.',
                  act: 'init_update',
                })
              }
            >
              Update the chat’s instructions
            </button>
          </>
        )}
      />
      <SettingRow
        name="Desktop notices"
        state={`Notices: ${s.notices}`}
        off={off}
        after={after}
        controls={(ask, no) =>
          notices && (
            <button
              type="button"
              disabled={no}
              onClick={() =>
                ask({
                  title: `Turn desktop notices ${notices}?`,
                  command: `easy-brain notify ${notices}`,
                  text: notices === 'on' ? 'easy-brain shows a desktop notice when something waits for you.' : 'The loop goes on; only its desktop notices are not shown.',
                  act: 'notify',
                  fields: { on: notices === 'on' },
                })
              }
            >
              {`Turn notices ${notices}`}
            </button>
          )
        }
      />
      <SettingRow
        name="Claude Desktop"
        off={off}
        after={after}
        controls={(ask, no) => (
          <button
            type="button"
            disabled={no}
            onClick={() =>
              ask({
                title: 'Install the MCP server in Claude Desktop?',
                action: 'Install',
                careful: true,
                command: 'easy-brain mcp --install',
                text: 'It adds easy-brain’s MCP server to Claude Desktop’s config file. Quit Claude Desktop first.',
                act: 'mcp_install',
              })
            }
          >
            Install the MCP server
          </button>
        )}
      />
      <SettingRow
        name="Loop interval"
        state={typeof s.loop_minutes === 'number' ? `Every ${s.loop_minutes} min` : 'Every: unknown'}
        note={NEXT_START}
        off={off}
        after={after}
        controls={(ask, no) => (
          <>
            <label className="field">
              Minutes
              <select value={minutes} onChange={(e) => setMinutes(Number(e.target.value))}>
                {LOOP_MINUTES.map((n) => (
                  <option key={n} value={n}>
                    {n}
                  </option>
                ))}
              </select>
            </label>
            <button
              type="button"
              disabled={no || minutes === s.loop_minutes}
              onClick={() =>
                ask({
                  title: `Loop every ${minutes} minutes?`,
                  command: `easy-brain loop ${minutes}`,
                  text: `It is saved now. ${NEXT_START} This page does not restart it.`,
                  act: 'loop',
                  fields: { minutes },
                })
              }
            >
              Set
            </button>
          </>
        )}
      />
      <SettingRow
        name="Remote Control"
        state={`Remote Control: ${s.remote_control}`}
        note={NEXT_START}
        off={off}
        after={after}
        controls={(ask, no) =>
          remote && (
            <button
              type="button"
              disabled={no}
              onClick={() =>
                ask({
                  title: `Turn Remote Control ${remote}?`,
                  command: `easy-brain remote-control ${remote}`,
                  text: `${remote === 'on' ? 'The brain chat can then be read and driven from claude.ai and the Claude app, signed in to its account. ' : ''}It is saved now. ${NEXT_START} This page does not restart it.`,
                  act: 'remote_control',
                  fields: { on: remote === 'on' },
                })
              }
            >
              {`Turn Remote Control ${remote}`}
            </button>
          )
        }
      />
      <SettingRow
        name="Timer"
        state={`Loop runs as code: ${TIMER_WORDS[timer] ?? TIMER_WORDS.unknown}${timer === 'on' && every ? `, every ${every} min` : ''}`}
        note={timer === 'unavailable' ? 'This easy-brain has no timer: update easy-brain.' : 'A timer of your computer runs the loop, also when no brain chat runs.'}
        off={off}
        after={after}
        controls={(ask, no) =>
          timer === 'on' ? (
            <button
              type="button"
              aria-label="Turn off the loop as code"
              disabled={no}
              onClick={() =>
                ask({
                  title: 'Stop running the loop as code?',
                  action: 'Turn off',
                  careful: true,
                  command: 'easy-brain timer remove',
                  text: 'easy-brain removes its timer. Then the loop runs only while a brain chat runs.',
                  act: 'timer',
                  fields: { on: false },
                })
              }
            >
              Turn off
            </button>
          ) : (
            ['off', 'unavailable'].includes(timer) && (
              <button
                type="button"
                aria-label="Turn on the loop as code"
                disabled={no || timer === 'unavailable'}
                onClick={() =>
                  ask({
                    title: 'Run the loop as code?',
                    action: 'Turn on',
                    command: 'easy-brain timer install',
                    text: 'easy-brain installs a timer of your user that runs one loop turn at the loop interval, with no brain chat.',
                    act: 'timer',
                    fields: { on: true },
                  })
                }
              >
                Turn on
              </button>
            )
          )
        }
      />
    </>
  )
}

/**
 * *Settings* (T186, FR-161): the brain's settings as easy-brain prints them, read when the card is first opened, after each act and on
 * *Read again*; each change runs one fixed easy-brain command after its confirm step. Nothing here starts or stops the brain chat. `want`
 * (a count) opens it at the folder field, for *Register a repo*.
 */
function Settings({ data, reread, want }) {
  const [settings, setSettings] = useState({ status: 'closed' })
  const [shown, setShown] = useState(false)
  const body = useId()
  const read = useRef(null)
  read.current = () => brainSettings().then(setSettings, (e) => setSettings({ status: 'error', message: e.message }))
  const show = () => {
    setShown(true)
    if (settings.status === 'closed') {
      setSettings({ status: 'loading' })
      read.current()
    }
  }
  const asked = useRef(0)
  useEffect(() => {
    if (want === asked.current) return
    asked.current = want
    show()
  })
  const after = () => {
    read.current()
    reread()
  }
  const repos = (data.config.repos ?? []).filter((name) => !name.hidden)
  return (
    <section className="card brain-settings" aria-labelledby="brain-settings">
      <h2 id="brain-settings" tabIndex={-1}>
        Settings
      </h2>
      <p className="muted">easy-brain prints them when you open them.</p>
      <button type="button" className="brain-part-toggle" aria-expanded={shown} aria-controls={body} onClick={() => (shown ? setShown(false) : show())}>
        <span aria-hidden="true">{shown ? '▾ ' : '▸ '}</span>
        {shown ? 'Close settings' : 'Open settings'}
      </button>
      {shown && (
        <div id={body} className="brain-part-body">
          {settings.status === 'loading' && <p className="muted">Reading easy-brain’s settings…</p>}
          {settings.status === 'no_program' && <p className="muted">{NO_PROGRAM}</p>}
          {settings.status === 'error' && <p className="field-error">{`Could not read the settings${settings.message ? `: ${settings.message}` : '.'}`}</p>}
          {settings.status === 'ok' && (
            <>
              <SettingRows s={settings} repos={repos} off={!data.program} after={after} want={want} />
              <div className="actions">
                <button type="button" onClick={() => read.current()}>
                  Read again
                </button>
              </div>
            </>
          )}
        </div>
      )}
    </section>
  )
}

const STATE_CHIP = { running: 'chip chip-ok', lost: 'chip chip-attention' }
const HOW = { resume: 'session resumed', fresh: 'new session', replace: 'window replaced' }

/**
 * `rows`: one list of cells per row, the first names the row. On a narrow screen brain.css stacks each row as label and
 * value lines; the roles keep it a table for a screen reader when its boxes are no table boxes. `keys`: what each row is, when rows can
 * change places while one of them is in use.
 */
function Table({ head, rows, keys }) {
  return (
    <div className="table-wrap table-frame">
      <table role="table">
        <thead role="rowgroup">
          <tr role="row">
            {head.map((name) => (
              <th key={name} scope="col" role="columnheader">
                {name}
              </th>
            ))}
          </tr>
        </thead>
        <tbody role="rowgroup">
          {rows.map(([name, ...cells], i) => (
            <tr key={keys?.[i] ?? i} role="row">
              <th scope="row" role="rowheader" data-label={head[0]}>
                {name}
              </th>
              {cells.map((cell, j) => (
                <td key={j} role="cell" data-label={head[j + 1]}>
                  {cell}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}

const More = ({ shown, total }) => (total > shown ? <p className="footnote">{`The first ${shown} of ${total} are shown.`}</p> : null)

const STATE_WORD = { stopped: 'stopped by you' }

/** What the owner can do with a window, by its state. */
const WINDOW_ACT = {
  running: {
    action: 'Stop',
    run: false,
    doing: 'Stopping…',
    did: 'stopped',
    done: 'is stopped.',
    text: 'The step it works on now is lost. Its files stay, also the uncommitted ones. The brain does not open it again until you press Start.',
  },
  stopped: {
    action: 'Start',
    run: true,
    doing: 'Starting…',
    did: 'started',
    done: 'runs again.',
    text: 'easy-brain opens its session again, with its files as they are now. It needs a free slot.',
  },
}

/** What can be done with this window, or null: never with a hidden name or with no start time (FR-147, FR-150). */
function windowAct({ name, repo, ticket, started, state }) {
  const named = ![name, repo, ticket].some((part) => part?.hidden)
  return named && typeof started === 'number' && Object.hasOwn(WINDOW_ACT, state) ? WINDOW_ACT[state] : null
}

/** Why the open confirmation `asked` ends, or null: its window must be in the list, be the same one, and be in the state the owner saw. */
function windowOver(asked, { status, windows }) {
  if (status !== 'ok') return 'cannot be seen now.'
  const now = windows.find((w) => w.name === asked.name)
  if (!now) return 'is no longer in this list.'
  if (now.started !== asked.started) return 'was replaced meanwhile.'
  if (now.state === asked.state) return null
  return asked.state === 'running' ? 'does not run any more.' : 'is not stopped any more.'
}

/**
 * The windows of the last loop turn, and Stop or Start in the row of one (T150, FR-150): one confirm step at a time, above the table, then one
 * call that runs the installed `easy-brain stop` or `resume` for that window. T184 (FR-161): each named window also has *Send text* (typed, then
 * shown whole in its confirm step), *View* and *Close* (asks first, careful), and *Open in a terminal* has *View chat* and *Shell*.
 */
function Windows({ data, reread }) {
  const { checkpoint, config, program } = data
  const { status, at, windows = [], windows_total: total } = checkpoint
  const [asked, setAsked] = useState(null) // the window as it stood at the click, and `at`
  const [said, setSaid] = useState(null) // {text, bad}: what came of the last one
  const [busy, setBusy] = useState(false)
  const [other, setOther] = useState(null) // T184: {send: w, text, review} or {close: w}
  const acting = useAct(reread)
  const opener = useRef(null)
  const line = useRef(null)
  const typing = useRef(null)
  const id = useId()

  const ended = asked && !busy ? windowOver(asked, checkpoint) : null
  useEffect(() => {
    if (!ended) return
    setSaid({ text: `${asked.name} ${ended} Nothing was done.`, bad: true })
    setAsked(null)
  }, [ended, asked])
  useEffect(() => {
    if (said && document.activeElement === document.body) line.current?.focus() // the confirm step had the focus
  }, [said])
  useEffect(() => {
    if (other?.send && !other.review) typing.current?.focus()
  }, [other])

  const act = asked && WINDOW_ACT[asked.state]
  const go = async () => {
    setBusy(true)
    try {
      await runBrainWindow(asked, act.run)
      setSaid({ text: `${asked.name} ${act.done}` })
    } catch (e) {
      setSaid({ text: notDone(e, `${act.action.toLowerCase()} ${asked.name}`, `${asked.name} was ${act.did}`), bad: true })
    }
    setBusy(false)
    setAsked(null)
    reread()
  }
  const cancel = () => {
    setAsked(null)
    setOther(null)
    opener.current?.focus()
  }
  /** Opens a step of T184 for the button `e.currentTarget`; the last line of either kind goes. */
  const open = (e, step) => {
    opener.current = e.currentTarget
    setSaid(null)
    acting.clear()
    setAsked(null)
    setOther(step)
  }
  const run = (actName, fields) => {
    setSaid(null)
    setOther(null)
    acting.run(actName, fields)
  }

  const acts = windows.map(windowAct)
  const paused = config.state === 'off' && acts.some((a) => a?.run)
  const off = (a) => !program || (a.run && paused)
  const reason = !program ? NO_PROGRAM : paused ? 'The brain is paused: press Resume first.' : null
  const files = (asked && windows.find((w) => w.name === asked.name)) ?? asked
  const named = windows.map((w) => ![w.name, w.repo, w.ticket].some((part) => part?.hidden))
  const anyAction = acts.some(Boolean) || named.some(Boolean)
  const busyAny = busy || acting.busy
  const chars = Array.from(other?.text ?? '').length
  return (
    <section className="card brain-windows" aria-labelledby="brain-windows">
      <h2 id="brain-windows">Windows</h2>
      <p className="muted brain-loop">{loopLine(data.loop)}</p>
      {said && (
        <p ref={line} tabIndex={-1} role={said.bad ? 'alert' : 'status'} className={said.bad ? 'brain-said field-error' : 'brain-said'}>
          {said.text}
        </p>
      )}
      {asked && !ended && (
        <Ask key={`${asked.name} ${asked.started} ${asked.state}`} title={`${act.action} ${asked.name}?`} action={act.action} doing={act.doing} careful busy={busy} onGo={go} onCancel={cancel}>
          <p>{`State: ${STATE_WORD[asked.state] ?? asked.state}. Uncommitted files: ${files.uncommitted ?? 'unknown'}. As of ${when(at ?? asked.at)}.`}</p>
          <p>{act.text}</p>
        </Ask>
      )}
      {other?.close && (
        <Ask title={`Close ${other.close.name}?`} action="Do it" doing="Closing…" careful busy={acting.busy} onGo={() => run('close', target(other.close.repo, other.close.ticket))} onCancel={cancel}>
          <p>
            Runs <code>easy-brain close</code>: the window closes; its files and session stay, and its slot is free. Only <em>Start</em> on a ticket opens it again.
          </p>
        </Ask>
      )}
      {other?.send && !other.review && (
        <div className="card brain-confirm" role="group" aria-labelledby={`${id}-send`} onKeyDown={(e) => e.key === 'Escape' && cancel()}>
          <h2 id={`${id}-send`}>{`Send text to ${other.send.name}`}</h2>
          <label className="field">
            {`Text for ${other.send.name}`}
            <textarea ref={typing} rows={3} value={other.text} onChange={(e) => setOther({ ...other, text: e.target.value })} />
          </label>
          <Count count={chars} />
          <div className="actions">
            <button type="button" className="primary" disabled={other.text.trim() === '' || chars > MAX_CHARS} onClick={() => setOther({ ...other, review: true })}>
              Review
            </button>
            <button type="button" onClick={cancel}>
              Cancel
            </button>
          </div>
        </div>
      )}
      {other?.send && other.review && (
        <Ask title={`Send this text to ${other.send.name}?`} action="Send text" doing="Sending…" careful busy={acting.busy} onGo={() => run('send', { ...target(other.send.repo, other.send.ticket), text: other.text })} onCancel={cancel}>
          <p>{`easy-brain types it into window ${other.send.name}, then Enter. It never goes to the brain chat.`}</p>
          <pre className="plan">{other.text}</pre>
        </Ask>
      )}
      <Said said={acting.said} />
      <div className="brain-terminal">
        <h3>Open in a terminal</h3>
        <p className="muted">Each opens a terminal on this computer. View chat shows easy-brain&apos;s refusal when no brain chat runs.</p>
        <div className="actions">
          <button type="button" disabled={!program || busyAny} onClick={() => run('view_chat')}>
            View chat
          </button>
          <button type="button" disabled={!program || busyAny} onClick={() => run('shell')}>
            Shell
          </button>
        </div>
      </div>
      {status !== 'ok' && <p className="muted">{why(status)[1]('checkpoint.json')}</p>}
      {status === 'ok' && <p className="muted">As of {when(at)}</p>}
      {status === 'ok' && windows.length === 0 && <p className="muted">No session window runs.</p>}
      {reason && anyAction && (
        <p id={id} className="muted">
          {reason}
        </p>
      )}
      {windows.length > 0 && (
        <Table
          head={['Window', 'State', 'Branch', 'Uncommitted files', ...(anyAction ? ['Action'] : [])]}
          keys={windows.map((w, i) => (w.name.hidden ? `#${i}` : w.name))}
          rows={windows.map((w, i) => [
            <Name value={w.name} />,
            <span className={STATE_CHIP[w.state] ?? 'chip'}>{STATE_WORD[w.state] ?? w.state}</span>,
            <Name value={w.branch ?? 'none'} />,
            w.uncommitted ?? 'unknown',
            ...(anyAction
              ? [
                  (acts[i] || named[i]) && (
                  <div className="brain-acts">
                    {acts[i] && (
                      <button
                        type="button"
                        aria-label={`${acts[i].action} ${w.name}`}
                        aria-describedby={off(acts[i]) ? id : undefined}
                        disabled={busyAny || off(acts[i])}
                        onClick={(e) => {
                          opener.current = e.currentTarget
                          setSaid(null)
                          acting.clear()
                          setOther(null)
                          setAsked({ ...w, at })
                        }}
                      >
                        {acts[i].action}
                      </button>
                    )}
                    {named[i] && (
                      <>
                        <button type="button" aria-label={`Send text to ${w.name}`} disabled={!program || busyAny} onClick={(e) => open(e, { send: w, text: '' })}>
                          Send text
                        </button>
                        <button type="button" aria-label={`View ${w.name}`} disabled={!program || busyAny} onClick={() => run('view', target(w.repo, w.ticket))}>
                          View
                        </button>
                        <button type="button" aria-label={`Close ${w.name}`} disabled={!program || busyAny} onClick={(e) => open(e, { close: w })}>
                          Close
                        </button>
                      </>
                    )}
                  </div>
                  ),
                ]
              : []),
          ])}
        />
      )}
      <More shown={windows.length} total={total} />
    </section>
  )
}

function Restarts({ lines }) {
  if (lines.length === 0) return <p className="muted">No restart yet.</p>
  return <Table head={['Window', 'How', 'When']} rows={lines.map((line) => [<Name value={line.window} />, HOW[line.how] ?? line.how, when(line.at)])} />
}

function Repos({ repos, repos_total: total }) {
  if (repos.length === 0) return <p className="muted">No repo is registered.</p>
  return (
    <>
      <ul className="brain-repos">
        {repos.map((name, i) => (
          <li key={i}>
            <Name value={name} />
          </li>
        ))}
      </ul>
      <More shown={repos.length} total={total} />
    </>
  )
}

const RAN_FAILED = (e) => (e.status && e.status !== 500 ? `Could not run it: ${e.message}` : 'It is not known whether it ran: the app did not answer. Look at its state before you try again.')

/** `repo --ticket ID`, `repo/ID` or `ID` (then the ready list says which repo): {repo?, id}, or null. */
function ticketOf(arg) {
  const a = arg.trim()
  const m = a.match(/^(\S+)\s+--ticket[=\s]\s*(\S+)$/i) ?? a.match(/^([^\s/]+)\/(\S+)$/)
  if (m) return { repo: m[1], id: m[2] }
  return /^\S+$/.test(a) ? { id: a } : null
}

/**
 * The slash commands of the chat box (T188). A command only does what a button of this tab does, through the same requests, or shows what
 * the tab has read: `items` are the lines it printed in the chat (the owner's command and the brain's words), `step` the confirm step an action asks
 * first (the same `Ask` as the button, with `go` and `cancel`). `run(text)` runs one command. Nothing here is stored: a reload clears it.
 */
function useCommands(data, reread) {
  const [items, setItems] = useState([])
  const [step, setStep] = useState(null)
  const [busy, setBusy] = useState(false)
  const count = useRef(0)
  const going = useRef(false)
  const latest = useRef(data)
  latest.current = data
  const push = (who, parts) => setItems((all) => [...all, { key: `command-${(count.current += 1)}`, who, at: Date.now(), parts }])
  const say = (text) => push('b', [{ k: 'p', text }])
  const offer = (next) => setStep({ ...next, key: `ask-${(count.current += 1)}` })

  const go = async () => {
    if (going.current) return
    going.current = true
    setBusy(true)
    const gone = step.check?.(latest.current)
    if (gone) {
      say(`${gone} Nothing was done.`)
      reread()
    } else {
      try {
        const result = await step.act()
        reread(typeof result === 'function' ? result : undefined)
        push('b', step.done(result))
      } catch (e) {
        say(step.failed(e))
        reread()
      }
    }
    going.current = false
    setBusy(false)
    setStep(null)
  }
  const cancel = () => {
    if (!busy) setStep(null)
  }

  /** The one window the argument names, or null after saying why not. */
  const windowFor = (d, arg) => {
    if (d.checkpoint.status !== 'ok') {
      say('No window can be seen now: checkpoint.json cannot be read.')
      return null
    }
    if (arg.trim() === '') {
      say('Name a window: <repo>/<ID>.')
      return null
    }
    const found = windowOf(arg, d.checkpoint.windows)
    if (found.window) return found.window
    say(found.many ? `More than one window matches ${arg}: ${found.many.map((w) => w.name).join(', ')}. Use <repo>/<ID>.` : `No window matches ${arg}. /status lists them.`)
    return null
  }
  const ranStep = (title, action, doing, text, act, extra = {}) => ({ title, action, doing, text, act, done: saidParts, failed: RAN_FAILED, ...extra })

  const run = async (raw) => {
    const text = raw.trim()
    if (text === '') return
    const { cmd, arg, rest } = parse(text)
    if (cmd === '/clear') {
      setItems([])
      setStep(null)
      return
    }
    setStep(null)
    push('u', [{ k: 'pre', text }])
    const d = latest.current
    const { config, checkpoint } = d
    switch (cmd) {
      case '/help':
        return push('b', helpParts())
      case '/status':
        return push('b', statusParts(d))
      case '/questions':
        return push('b', questionsParts(d))
      case '/requests':
        return push('b', requestsParts(d))
      case '/report':
        return push('b', reportParts(d))
      case '/restarts':
        return push('b', restartsParts(d, HOW))
      case '/next':
        try {
          return push('b', nextParts(await brainNext()))
        } catch (e) {
          return say(`Could not read the ready tickets: ${e.message}`)
        }
      case '/read': {
        const w = windowFor(d, arg)
        return w && push('b', readParts(w, checkpoint.at))
      }
      case '/off':
      case '/on': {
        const on = cmd === '/on'
        if (config.status !== 'ok') return say(why(config.status)[1]('config.json'))
        if ((config.state === 'on') === on) return say(`brain: already ${on ? 'on' : 'off'}.`)
        return offer({ ...turnStep(on), done: () => [{ k: 'p', text: on ? 'brain: on.' : 'brain: off. No start or send runs until /on. Windows keep working.' }] })
      }
      case '/chat': {
        const which = arg.toLowerCase()
        if (which !== 'start' && which !== 'stop') return say('Use /chat start or /chat stop.')
        if (!CHAT_STATE.has(d.chat_runs)) return say("It cannot be seen whether a brain chat runs: easy-brain's config.json or this computer's processes cannot be read.")
        if (d.chat_runs === (which === 'start')) return say(`The brain chat already ${which === 'start' ? 'runs' : 'is stopped'}.`)
        return offer({ ...chatSteps(config)[which], done: () => [{ k: 'p', text: which === 'start' ? 'Brain chat process started (easy-brain chat --detach).' : 'Brain chat process stopped (easy-brain chat --stop).' }] })
      }
      case '/notify': {
        const which = arg.toLowerCase()
        if (which !== 'on' && which !== 'off') return say('Use /notify on or /notify off.')
        return offer(
          ranStep(
            `Turn desktop notices ${which}?`,
            'Do it',
            'Running…',
            which === 'on' ? 'easy-brain shows a desktop notice when something waits for you.' : 'The loop goes on; only its desktop notices are not shown.',
            () => runBrain('notify', { on: which === 'on' }),
            { command: `easy-brain notify ${which}` },
          ),
        )
      }
      case '/stop': {
        const w = windowFor(d, arg)
        if (!w) return null
        const act = windowAct(w)
        if (w.state !== 'running' || !act) return say(act ? `${w.name} is ${STATE_WORD[w.state] ?? w.state}: there is nothing to stop.` : `${w.name} cannot be stopped from here: its start time is not known.`)
        const asked = { ...w, at: checkpoint.at }
        return offer({
          title: `Stop ${w.name}?`,
          action: act.action,
          doing: act.doing,
          careful: true,
          text: `State: ${w.state}. Uncommitted files: ${w.uncommitted ?? 'unknown'}. ${act.text}`,
          act: () => runBrainWindow(asked, false),
          done: () => [{ k: 'p', text: `Ended ${w.name}. Its slot is free.` }],
          failed: (e) => notDone(e, `stop ${w.name}`, `${w.name} was stopped`),
          check: (now) => {
            const gone = windowOver(asked, now.checkpoint)
            return gone && `${w.name} ${gone}`
          },
        })
      }
      case '/send': {
        const w = windowFor(d, rest[0] ?? '')
        if (!w) return null
        const body = text.replace(/^\S+\s+\S+\s*/, '')
        if (body === '') return say('Nothing to send: /send <repo>/<ID> <text>.')
        if (Array.from(body).length > MAX_CHARS) return say(`Too long to send: ${Array.from(body).length} of ${MAX_CHARS} characters.`)
        return offer(
          ranStep(`Send this text to ${w.name}?`, 'Send text', 'Sending…', `easy-brain types it into window ${w.name}, then Enter. It never goes to the brain chat.`, () => runBrain('send', { ...target(w.repo, w.ticket), text: body }), {
            careful: true,
            preview: body,
          }),
        )
      }
      case '/start': {
        if (arg.trim() === '') return say('Use /start <repo> --ticket <ID>.')
        const known = checkpoint.status === 'ok' ? windowOf(arg, checkpoint.windows) : { none: true }
        if (known.window) {
          const w = known.window
          const act = windowAct(w)
          if (w.state === 'running') return say(`${w.name} already runs.`)
          if (!act?.run) return say(`${w.name} is ${w.state}: it cannot be started from here.`)
          if (config.state === 'off') return say('The brain is paused: press Resume first (/on).')
          const asked = { ...w, at: checkpoint.at }
          return offer({
            title: `Start ${w.name}?`,
            action: act.action,
            doing: act.doing,
            careful: true,
            text: `State: ${STATE_WORD[w.state] ?? w.state}. Uncommitted files: ${w.uncommitted ?? 'unknown'}. ${act.text}`,
            act: () => runBrainWindow(asked, true),
            done: () => [{ k: 'p', text: `${w.name} runs again.` }],
            failed: (e) => notDone(e, `start ${w.name}`, `${w.name} was started`),
            check: (now) => {
              const gone = windowOver(asked, now.checkpoint)
              return gone && `${w.name} ${gone}`
            },
          })
        }
        const t = ticketOf(arg)
        if (!t) return say('Use /start <repo> --ticket <ID>.')
        let { repo } = t
        if (!repo) {
          let next
          try {
            next = await brainNext()
          } catch (e) {
            return say(`Could not read the ready tickets: ${e.message}`)
          }
          const rows = (Array.isArray(next.ready) ? next.ready : []).filter((r) => shown(r) && r.id.toLowerCase() === t.id.toLowerCase())
          if (rows.length === 0) return say('Refused: that ticket is not ready on any board. /next lists the ready ones.')
          if (rows.length > 1) return say(`${t.id} is ready in more than one repo: ${rows.map((r) => r.repo).join(', ')}. Use /start <repo> --ticket <ID>.`)
          repo = rows[0].repo
        }
        return offer(
          ranStep(
            `Start ${t.id} in ${repo}?`,
            'Do it',
            'Running…',
            'A window opens for the ticket in its own worktree, and the window shows in a terminal.',
            () => runBrain('start', target(repo, t.id)),
            { careful: true, command: `easy-brain start --ticket=${t.id} -- ${repo}` },
          ),
        )
      }
      case '/answer': {
        const [id, which] = rest
        if (!id || !/^\d+$/.test(which ?? '')) return say('Use /answer <id> <n>. /questions lists the ids and numbers; for your own words use Other answer under Asks you.')
        const q = (d.questions.status === 'ok' ? d.questions.list ?? [] : []).find((x) => x.id === id)
        if (!q) return say(`No open question ${id}. /questions lists them.`)
        if (q.hidden) return say(`${id} is hidden: it looks like it holds a secret. Answer it in the brain chat.`)
        if (q.state !== 'open') return say(`${id} is not open.`)
        if (q.owner_only) return say(`${id} is owner only: do it by hand, outside this page.`)
        const n = Number(which)
        const option = q.options.find((o) => o.n === n)
        if (!option) return say(`Option ${n} is not on ${id}. It has ${q.options.map((o) => o.n).join(', ') || 'no options'}.`)
        const asked = { id, hash: q.hash }
        return offer({
          title: `Send this answer to ${id}?`,
          action: 'Send',
          doing: 'Sending…',
          careful: true,
          text: `${option.text}. The brain chat takes it as your own words.${q.permission ? ' It never presses a key in the window.' : ''}`,
          act: () => answerBrainQuestion(id, q.hash, { option: n }),
          done: () => [{ k: 'p', text: 'Sent, the brain acts on it.' }],
          failed: (e) => (e.status && e.status !== 500 ? `Could not send: ${e.message}` : 'It is not known whether the answer was saved: the app did not answer. Look at the question again before you send it again.'),
          check: (now) => {
            const gone = over(asked, now.questions.status === 'ok' ? now.questions.list ?? [] : [])
            return gone && `${id} ${gone}`
          },
        })
      }
      default:
        return say(`Unknown command ${cmd}. Try /help.`)
    }
  }
  return { items, step, busy, run, go, cancel }
}

/**
 * Windows, as the prototype draws them (T188): one button per window with its repo color, state and branch; a click is `/read` of it in the chat. The
 * actions of a window (Stop, Send text, View, Close) are in the card *Windows* below. No file tells how many slots there are in all, so the
 * title counts the windows in use.
 */
function WindowsNow({ data, onRead }) {
  const { checkpoint } = data
  const slots = used(data)
  return (
    <section className="card brain-win-now" aria-labelledby="brain-win-now">
      <h2 id="brain-win-now">{`Windows (${slots === null ? 'not known' : `${slots} in use`})`}</h2>
      {checkpoint.status !== 'ok' && <p className="muted">{why(checkpoint.status)[1]('checkpoint.json')}</p>}
      {checkpoint.status === 'ok' && checkpoint.windows.length === 0 && <p className="muted">No session window runs.</p>}
      {checkpoint.status === 'ok' &&
        checkpoint.windows.map((w, i) => (
          <button key={w.name.hidden ? `#${i}` : w.name} type="button" className="brain-win" disabled={!shown(w)} aria-label={shown(w) ? `Read ${w.name}` : undefined} onClick={() => onRead(`/read ${w.name}`)}>
            <span className="brain-win-top">
              <span className="brain-win-name">
                <span aria-hidden="true" className={`brain-dot ${repoTone(w.repo)}`} />
                {plain(w.name)}
              </span>
              <span className={STATE_CHIP[w.state] ?? 'chip'}>{STATE_WORD[w.state] ?? w.state}</span>
            </span>
            <span className="brain-win-last muted">{`${plain(w.branch ?? 'no branch')} · ${w.uncommitted ?? 'unknown'} uncommitted`}</span>
          </button>
        ))}
    </section>
  )
}

/** The two columns of the first screen (T188): the chat; then what waits for the owner, the windows and the ready tickets. */
function Columns({ data, reread, onRegister }) {
  const cmd = useCommands(data, reread)
  return (
    <div className="brain-cols">
      <div className="brain-col brain-left">
        <BrainChat data={data} reread={reread} cmd={cmd} />
      </div>
      <div className="brain-col brain-right">
        <NeedsYou data={data} reread={reread} />
        <WindowsNow data={data} onRead={cmd.run} />
        <Tickets data={data} reread={reread} onRegister={onRegister} />
      </div>
    </div>
  )
}

/** A part of the page into view, with the focus: never a link, so the token in the address stays. */
function jump(id) {
  const to = document.getElementById(id)
  to?.scrollIntoView({ block: 'start' }) // never smooth: nothing moves for a reader who asks for less motion
  to?.focus({ preventScroll: true })
}

/**
 * The brain chat process (T171; T188: under the two columns): the chat with Start/Stop and Open, the Needs me count and the way
 * to windows and the last report. Their rules are T144's and T150's. The switch of the brain is in the page header.
 */
function Status({ data, repos, reread, onOpen }) {
  return (
    <section className="card brain-status" aria-label="Brain">
      <Chat data={data} reread={reread} onOpen={onOpen} />
      <LoopNow data={data} />
      <div className="actions brain-links">
        <button type="button" onClick={() => jump('brain-me')}>{`Needs me: ${waitingCount(data, repos)}`}</button>
        <button type="button" onClick={() => jump('brain-report')}>
          Report and windows
        </button>
      </div>
    </section>
  )
}

/**
 * The page (T171; T188: as the prototype): the header with the state of the brain and its switch, then two columns: the chat, and what waits for
 * the owner, the windows and the ready tickets. Under them stand the parts that have no place in the columns: the chat process, Needs me, the
 * last report, the windows' actions, Brain records, Settings, the restarts and the repos.
 */
function Page({ data, head, reread, onOpenSession }) {
  const { folder, config, checkpoint, restarts } = data
  const [wantRepo, setWantRepo] = useState(0) // a click on *Register a repo* (T186)
  if (folder !== 'ok')
    return (
      <First head={head()}>
        {folder === 'missing' ? <NotSetUp program={data.program} reread={reread} /> : <p className="error">The folder ~/.easy-brain cannot be read: it must be a real folder that you own.</p>}
      </First>
    )
  const repos = (config.repos ?? []).filter((name) => !name.hidden)
  return (
    <>
      <First head={head(<Switch data={data} reread={reread} />)}>
        <Columns data={data} reread={reread} onRegister={() => setWantRepo((n) => n + 1)} />
      </First>
      <Status data={data} repos={repos} reread={reread} onOpen={onOpenSession} />
      <NeedsMe data={data} repos={repos} />
      <Card id="brain-report" title="Last report" part={checkpoint} file="checkpoint.json">
        <Report {...checkpoint} repos={repos} />
      </Card>
      <Windows data={data} reread={reread} />
      <Records data={data} />
      <Settings data={data} reread={reread} want={wantRepo} />
      <Card id="brain-restarts" title="Last 10 restarts" part={restarts} file="restarts.jsonl" className="brain-restarts">
        <Restarts {...restarts} />
      </Card>
      <Card id="brain-repos" title="Registered repos" part={config} file="config.json">
        <Repos {...config} />
      </Card>
    </>
  )
}

/** The first screen: the title row and what stands under it. */
const First = ({ head, children }) => (
  <div className="brain-first">
    {head}
    {children}
  </div>
)

/** easy-brain is not set up: what to do (UX-07), and *Set up the brain folder* (T186), which runs `easy-brain init` after its confirm step and reads the tab again. */
function NotSetUp({ program, reread }) {
  const [asked, setAsked] = useState(false)
  const { busy, said, run } = useAct(() => reread())
  const why = useId()
  const go = async () => {
    setAsked(false)
    await run('init')
  }
  return (
    <section className="card brain-setup">
      <h2>easy-brain is not set up</h2>
      <p className="muted">There is no ~/.easy-brain folder. This page fills when easy-brain is installed and its folder is set up.</p>
      <p>
        To install it, run <code>cargo install --path . --locked</code> in the easy-brain repo. Then set up its folder here: that runs <code>easy-brain init</code>. Its README has the other first steps.
      </p>
      {asked ? (
        <Ask title="Set up the brain folder?" action="Do it" doing="Running…" busy={busy} onGo={go} onCancel={() => setAsked(false)}>
          <p>
            Runs <code>easy-brain init</code>: it writes the brain chat’s folder ~/.easy-brain/home/. It starts no chat.
          </p>
        </Ask>
      ) : (
        <div className="brain-control">
          <button type="button" disabled={!program || busy} aria-describedby={program ? undefined : why} onClick={() => setAsked(true)}>
            Set up the brain folder
          </button>
          {!program && (
            <span id={why} className="muted">
              {NO_PROGRAM}
            </span>
          )}
        </div>
      )}
      <Said said={said} />
    </section>
  )
}

/**
 * The Brain view (T143, FR-143, DDR-0012): what easy-brain's files say, the Needs me list at the top (T165), its on/off switch (T144, FR-144), the way to the brain
 * chat (T145, FR-145), the request box (T148, FR-148), the approval box (T149, FR-149), and a start and a stop of the chat and of one window (T150, FR-150).
 * T171: the header holds the controls, and the requests, questions and box are a chat in the look of Live. `onOpenSession(id)` opens Live on that session. It keeps nothing.
 */
export default function BrainView({ onOpenSession }) {
  const [{ status, data, readAt, message }, refresh, reread] = useBrain()
  const head = (pause = null) => (
    <div className="brain-head">
      <h1>Brain</h1>
      {pause}
      <div className="brain-read">
        <div className="brain-when">
          {readAt && <span className="muted">{`Read at ${new Date(readAt).toLocaleTimeString()}`}</span>}
          {/* in the head, under the time: a failed read never moves the page (T170 P1) */}
          {status === 'error' && data && (
            <span role="alert" className="field-error" title={`Could not load the brain: ${message}`}>
              {`Could not load the brain: ${message}. Below is the last good answer.`}
            </span>
          )}
        </div>
        <button type="button" onClick={refresh}>
          Refresh
        </button>
      </div>
    </div>
  )
  return (
    <main className="brain">
      {data ? (
        <Page data={data} head={head} reread={reread} onOpenSession={onOpenSession} />
      ) : (
        <First head={head()}>
          {status === 'error' && (
            <p role="alert" className="error">
              Could not load the brain: {message}
            </p>
          )}
          {status === 'loading' && <Loading label="Loading the brain" />}
        </First>
      )}
    </main>
  )
}
