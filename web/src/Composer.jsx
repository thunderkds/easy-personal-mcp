import { useEffect, useLayoutEffect, useRef, useState } from 'react'
import { queueReply, sendAppMessage } from './api.js'
import { MAX_BYTES, SIZE_HINT, byteLength } from './NewSession.jsx'
import ReplyBox, { BoxField, Count, MAX_CHARS, ReplyMark, TERM_HINT, useAttending } from './ReplyBox.jsx'

// The one composer of the session panel (T118, FR-128): its action follows the session. An app session sends (FR-110); a terminal session that
// holds a reply replies (FR-122, ReplyBox); one that works or is idle, with the bridge on, queues (FR-125); with the bridge off it says how to
// turn it on. T157 (FR-156): every box is the same field and round Send button (BoxField). Text is React text, held in state only: never HTML, never `localStorage`.
const FAILED = 'That did not go through. Try again.'
// T157 (FR-156): when the text of a terminal session goes in, and what stands in the box's place with the bridge off.
export const WORKS_LINE = 'Sent when Claude finishes this turn'
export const IDLE_LINE = 'Claude is idle: sent at the end of its next turn'
export const QUEUED_NOTE = 'Kept in memory only: lost when the app exits or the session leaves the live list.'
export const OFF_LINE = 'To write to this session from here, turn on answering for its account.'
export const RESTART_LINE = 'A session that runs already must be started again after that.'
export const BRAIN_RESTART = 'Stop chat and Start chat on the Brain page.'
const SEND_HINT = 'Enter sends, Shift+Enter adds a line. Text that starts with / is sent as typed, so slash commands work.'

/** The server's own words for a refused request (400, 404, 409), else the fallback. */
export const why = (error, fallback = FAILED) => ((error.status === 400 || error.status === 404 || error.status === 409) && error.message ? error.message : fallback)

/** The message box of an app session: Enter sends. Text that starts with `/` goes as typed (a slash command). `tools`: the controls before Send (T153). */
export function MessageBox({ session, onChange, text: held, onText, tools }) {
  const [own, setOwn] = useState('')
  const text = held ?? own // T121: the composer holds the text, so a change of state does not throw it away
  const setText = onText ?? setOwn
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const open = useRef(false)
  const off = session.state === 'ended' || session.state === 'stopping'
  const tooBig = byteLength(text) > MAX_BYTES // the server's limit is in bytes (UTF-8), not characters
  const send = async () => {
    if (open.current || off || tooBig || text.trim() === '') return
    const sent = text
    open.current = true
    setBusy(true)
    setError('')
    try {
      onChange(await sendAppMessage(session.id, sent))
      // Clear only what was sent: text typed while the request was out stays.
      setText((now) => (now === sent ? '' : now.startsWith(sent) ? now.slice(sent.length) : now))
    } catch (e) {
      setError(why(e, 'Could not send the message. Try again.'))
    } finally {
      open.current = false
      setBusy(false)
    }
  }
  return (
    <div className="message-box" data-ended={(session.state === 'ended' && text === '') || undefined}>
      <BoxField id={`message-${session.id}`} hintId={`message-hint-${session.id}`} hint={SEND_HINT} text={text} onText={setText} onSend={send} off={off} sendOff={busy || tooBig} tools={tools}>
        {tooBig && (
          <p role="alert" className="field-error">
            {`Too long to send. ${SIZE_HINT}`}
          </p>
        )}
        {error && (
          <p role="alert" className="field-error">
            {error}
          </p>
        )}
      </BoxField>
    </div>
  )
}

const chars = (text) => Array.from(text).length

/**
 * The box of a terminal session that works or is idle (FR-125; T157: the shared field and round Send): one text, kept by the app in memory until the
 * session's next turn end. `queued` is the snapshot's `{text}` or null; `line` says when the text goes in; `tools` are the small controls beside Send.
 * While a text is queued the field is closed, so a second text never replaces it by accident. After a request the box shows the answer at once and
 * goes back to the snapshot when it changes.
 */
export function QueueBox({ sessionId, queued, line, tools, text: held, onText }) {
  const [own, setOwn] = useState('')
  const text = held ?? own
  const setText = onText ?? setOwn
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [local, setLocal] = useState(undefined) // undefined: follow the snapshot; null or a text: what our last request left
  const [editing, setEditing] = useState(false)
  const out = useRef(false)
  const snap = queued?.text ?? null
  useEffect(() => {
    setLocal(undefined) // the server's snapshot is the truth again once it changes
    if (snap === null) setEditing(false) // delivered or gone: no edit of a text that is no longer queued
  }, [snap])
  const shown = local !== undefined ? local : snap
  const tooLong = chars(text) > MAX_CHARS
  const run = async (value, done) => {
    if (out.current) return
    out.current = true
    setBusy(true)
    setError('')
    try {
      await queueReply(sessionId, value)
      setLocal(value)
      done()
    } catch (e) {
      setError(why(e, value === null ? 'Could not cancel the queued text. Try again.' : 'Could not queue the text. Try again.')) // the text stays
    } finally {
      out.current = false
      setBusy(false)
    }
  }
  const send = () => {
    if (tooLong || text.trim() === '') return
    run(text, () => {
      setText('')
      setEditing(false)
    })
  }
  const showBox = shown === null || editing
  return (
    <div className="queue-box">
      {shown !== null && (
        <div className="queue-shown">
          <span className="turn-who">Queued</span>
          <p className="turn-text">{shown}</p>
          <p className="muted queue-note">{QUEUED_NOTE}</p>
          {!editing && (
            <div className="actions">
              <button
                type="button"
                className="box-tool"
                disabled={busy}
                onClick={() => {
                  setText(shown)
                  setEditing(true)
                }}
              >
                Edit
              </button>
              <button type="button" className="box-tool" disabled={busy} onClick={() => run(null, () => setEditing(false))}>
                Cancel queued text
              </button>
              {tools}
            </div>
          )}
        </div>
      )}
      {showBox && (
        <BoxField
          id={`queue-${sessionId}`}
          hintId={`queue-hint-${sessionId}`}
          hint={TERM_HINT}
          text={text}
          onText={setText}
          onSend={send}
          sendOff={busy || tooLong}
          tools={
            <>
              {editing && (
                <button type="button" className="box-tool" disabled={busy} onClick={() => setEditing(false)}>
                  Keep the queued text
                </button>
              )}
              {tools}
            </>
          }
        >
          <p className="muted box-line">{editing ? `${line}. It replaces the queued text.` : line}</p>
          <Count count={chars(text)} />
        </BoxField>
      )}
      {error && (
        <p role="alert" className="field-error">
          {error}
        </p>
      )}
    </div>
  )
}

/** A bridge-enabled terminal session with no waiting prompt: it can be attended and marked *Reply from the app* (FR-122). */
const holdable = (s) => Boolean(s.replyBridge && !s.pending)

/**
 * One composer for either kind. `s` is the live session, `app` the app session's view (or null), `onChange` takes the app session's answer, `tools` is what
 * stands in an app session's box before Send. `showLast`: Claude's last text is not in sight above (the conversation cannot be read). `brain`: the session is
 * the brain chat. `onOpenSettings('answer-bridge')` opens Settings at the bridge's block.
 * A terminal session with no process file is taken as busy unless the server says it waits for you.
 */
export default function Composer({ s, app, tools, onChange, onOpenSettings, showLast = true, brain = false }) {
  // T121 (F5): the text lives here, not in the box of the moment, so working -> idle -> your turn -> working keeps what the owner typed; the focus
  // follows it into the next box (or stays on the composer while no box is shown).
  const [text, setText] = useState('')
  const wrap = useRef(null)
  const mode = useRef(null)
  const hadFocus = useRef(false)
  const yourTurn = s.attention.some((a) => a.state === 'your_turn')
  const busy = s.proc ? s.proc.busy === true : !yourTurn
  const now = app ? 'app' : s.appOnly ? 'none' : s.reply ? 'reply' : !s.replyBridge ? 'off' : busy ? 'queue' : 'idle'
  if (now !== mode.current) {
    hadFocus.current = Boolean(wrap.current && wrap.current.contains(document.activeElement)) // read before the old box leaves the page
    mode.current = now
  }
  useLayoutEffect(() => {
    if (!hadFocus.current) return
    hadFocus.current = false
    const at = document.activeElement
    if (at && at !== document.body && !wrap.current?.contains(at)) return // the owner moved on: never take the focus back
    const box = wrap.current?.querySelector('textarea:not(:disabled)')
    ;(box ?? wrap.current)?.focus()
  }, [now])
  useAttending(s.session_id, !app && !s.appOnly && holdable(s))
  const box = { text, onText: setText }
  let body = null
  if (app) body = <MessageBox session={app} tools={tools} onChange={onChange} {...box} />
  else if (s.appOnly) return null
  else {
    const mark = holdable(s) ? <ReplyMark sessionId={s.session_id} marked={s.replyMarked} hold={s.reply !== null} /> : null
    if (s.reply) body = <ReplyBox key={s.reply.id} sessionId={s.session_id} reply={s.reply} showLast={showLast} tools={mark} {...box} />
    else if (!s.replyBridge)
      body = (
        <div className="composer-off">
          <p>{OFF_LINE}</p>
          {onOpenSettings && (
            <button type="button" onClick={() => onOpenSettings('answer-bridge')}>
              Turn on in Settings
            </button>
          )}
          <p className="muted">{brain ? `${RESTART_LINE} ${BRAIN_RESTART}` : RESTART_LINE}</p>
        </div>
      )
    else body = <QueueBox sessionId={s.session_id} queued={s.queued} line={busy ? WORKS_LINE : IDLE_LINE} tools={mark} {...box} />
  }
  return (
    <div className="composer" ref={wrap} tabIndex={-1}>
      {body}
    </div>
  )
}
