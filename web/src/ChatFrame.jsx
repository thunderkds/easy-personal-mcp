import { useEffect, useId, useRef, useState } from 'react'

// The frame of an open chat (T153, FR-153), the same for a live and a past session: a short header, Details (a part of the panel, never a dialog over it) and
// the place of the conversation. The message box and the cards below it are the panel's own.
const NEAR_END = 48 // px: as in Transcript.jsx

/**
 * The header and, while it is open, Details. `where`: project and branch. `state`: the session's state in words (`data`: its colour, `live`: it is said when it
 * changes). `actions`: the buttons after Details. `details(slot)`: what Details holds; `slot` is the place of the sub-agents list (see `children`).
 * `children(list)` draws the rest of the panel; `list` is the element the sub-agents list goes into, or null while Details is closed.
 */
export default function ChatFrame({ title, headingRef, where, state, onBack, backLabel = 'Back to sessions', onChanges, actions, details, children }) {
  const [open, setOpen] = useState(false)
  const [list, setList] = useState(null)
  const id = useId()
  return (
    <>
      <header className="chat-head">
        <button type="button" className="session-back" aria-label={backLabel} onClick={onBack}>
          <svg width="20" height="20" viewBox="0 0 20 20" aria-hidden="true" focusable="false">
            <path d="M12 4l-6 6 6 6" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" />
          </svg>
        </button>
        <div className="chat-name">
          <h2 ref={headingRef} tabIndex={-1} className="session-title" title={title}>
            {title}
          </h2>
          <p className="chat-where">
            <span className="chat-place" title={where}>
              {where}
            </span>
            <span role={state.live ? 'status' : undefined} className="session-state" data-state={state.data} title={state.text}>
              {state.text}
            </span>
          </p>
        </div>
        {onChanges && (
          <button type="button" className="chat-changes" onClick={onChanges}>
            Changes
          </button>
        )}
        <button type="button" aria-expanded={open} aria-controls={id} onClick={() => setOpen((o) => !o)}>
          Details
        </button>
        {actions}
      </header>
      {open && (
        <div id={id} role="group" aria-label="Session details" className="chat-details" tabIndex={0}>
          {details}
          <div ref={setList} />
        </div>
      )}
      {children(list)}
    </>
  )
}

/** The place of the conversation. When it gets lower (a card comes, the box grows, the window shrinks) a log that was at its end stays at its end. */
export function ChatLog({ children }) {
  const box = useRef(null)
  useEffect(() => {
    if (typeof ResizeObserver === 'undefined') return undefined
    let height = box.current.clientHeight
    const watch = new ResizeObserver(() => {
      const el = box.current
      if (!el) return
      const lost = height - el.clientHeight
      height = el.clientHeight
      const log = el.querySelector('.session-log')
      if (log && lost > 0 && log.scrollHeight - log.scrollTop - log.clientHeight - lost < NEAR_END) log.scrollTop = log.scrollHeight
    })
    watch.observe(box.current)
    return () => watch.disconnect()
  }, [])
  return (
    <div ref={box} className="chat-log">
      {children}
    </div>
  )
}
