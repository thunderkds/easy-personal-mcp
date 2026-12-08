import { useEffect, useId, useRef, useState } from 'react'
import { addNote } from './api.js'
import { isSend } from './ReplyBox.jsx'

const MAX_CHARS = 8_000 // the server's limit (T164)

/**
 * The top bar's Note button (T164): a small box whose text the server adds as one note through the owner's own `easy-note add`.
 * The text is held in this state only. It leaves when the note was saved; after an error it stays, with the server's words.
 */
export default function NoteButton() {
  const [open, setOpen] = useState(false)
  const [text, setText] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [saved, setSaved] = useState('')
  const sending = useRef(false) // `busy` is a render late for a second Enter
  const opener = useRef(null)
  const area = useRef(null)
  const id = useId()
  const chars = Array.from(text).length
  const ready = !busy && text.trim() !== '' && chars <= MAX_CHARS

  useEffect(() => {
    if (open) area.current?.focus()
  }, [open])

  const close = () => {
    setOpen(false)
    setError('')
    opener.current?.focus()
  }

  const save = async () => {
    if (!ready || sending.current) return
    sending.current = true
    setBusy(true)
    setError('')
    try {
      await addNote(text)
      setText('')
      setSaved('Saved')
      close()
    } catch (e) {
      // no status: the app did not answer, so nobody knows whether easy-note ran. The box shows it, also when it was closed meanwhile
      setOpen(true)
      setError(e.status ? e.message : 'It is not known whether the note was saved: the app did not answer. Look at your notes before you send it again.')
    }
    sending.current = false
    setBusy(false)
  }

  return (
    <div className="note-control">
      <button
        type="button"
        ref={opener}
        className="note-button"
        aria-expanded={open}
        aria-controls={id}
        onClick={() => {
          setSaved('')
          if (open) close()
          else setOpen(true)
        }}
      >
        Note
      </button>
      <span role="status" className="muted">
        {saved}
      </span>
      {open && (
        <div
          id={id}
          role="dialog"
          aria-label="Add a note"
          className="note-box"
          onKeyDown={(e) => {
            if (e.key === 'Escape') {
              e.stopPropagation()
              close()
            }
          }}
        >
          <label className="field" htmlFor={`${id}-text`}>
            Note
            <textarea
              id={`${id}-text`}
              ref={area}
              rows={4}
              value={text}
              aria-describedby={`${id}-hint`}
              onChange={(e) => setText(e.target.value)}
              onKeyDown={(e) => {
                if (isSend(e)) {
                  e.preventDefault()
                  save()
                }
              }}
            />
          </label>
          <p id={`${id}-hint`} className="muted">
            {chars > MAX_CHARS ? 'At most 8,000 characters.' : 'Enter saves, Shift+Enter adds a line. easy-note keeps it.'}
          </p>
          {error && (
            <p role="alert" className="field-error">
              {error}
            </p>
          )}
          <div className="actions">
            <button type="button" className="primary" disabled={!ready} onClick={save}>
              {busy ? 'Saving…' : 'Save'}
            </button>
            <button type="button" onClick={close}>
              Cancel
            </button>
          </div>
        </div>
      )}
    </div>
  )
}
