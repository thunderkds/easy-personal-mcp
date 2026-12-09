import { useId, useRef, useState } from 'react'

/** Comma or line-break separated text as trimmed, non-empty entries. */
const split = (text) => text.split(/[,\n]/).map((t) => t.trim()).filter(Boolean)

/**
 * T166: a list field you can pick from or type into (WAI-ARIA combobox with a listbox). `values` are the chosen entries, shown as chips in order;
 * `options` the known values, offered when not chosen yet. Enter or a comma adds the typed text, a paste adds every entry, leaving the field adds what is left.
 * `id` goes on the input, so the caller's `<label htmlFor>` names it; `describedBy` (T168) is its `aria-describedby`, the caller's hint.
 */
export default function PickList({ id, describedBy, values, options, onChange }) {
  const uid = useId()
  const input = useRef(null)
  const [text, setText] = useState('')
  const [open, setOpen] = useState(false)
  const [active, setActive] = useState(-1)
  const listId = `${uid}-list`
  const needle = text.trim().toLowerCase()
  const shown = options.filter((o) => !values.includes(o) && o.toLowerCase().includes(needle))
  const at = active < shown.length ? active : -1

  const add = (entries) => {
    const next = [...values]
    for (const e of entries) if (!next.includes(e)) next.push(e)
    if (next.length !== values.length) onChange(next)
  }
  const close = () => {
    setOpen(false)
    setActive(-1)
  }
  const pick = (option) => {
    add([option])
    setText('')
    setActive(-1)
    input.current.focus()
  }
  const remove = (value) => {
    onChange(values.filter((v) => v !== value))
    input.current.focus()
  }

  function change(value) {
    const cut = value.lastIndexOf(',')
    if (cut >= 0) add(split(value.slice(0, cut)))
    setText(cut >= 0 ? value.slice(cut + 1) : value)
    setOpen(true)
    setActive(-1)
  }
  function paste(event) {
    const pasted = event.clipboardData?.getData('text') ?? ''
    if (!/[,\n]/.test(pasted)) return
    event.preventDefault()
    add(split(pasted))
  }
  function keyDown(event) {
    if (event.nativeEvent.isComposing || event.keyCode === 229) return
    switch (event.key) {
      case 'ArrowDown':
        event.preventDefault()
        if (!open) setOpen(true)
        setActive(Math.min(at + 1, shown.length - 1))
        break
      case 'ArrowUp':
        event.preventDefault()
        if (open) setActive(Math.max(at - 1, 0))
        break
      case 'Enter':
        if (open && at >= 0) {
          event.preventDefault()
          pick(shown[at])
        } else if (text.trim()) {
          event.preventDefault()
          add(split(text))
          setText('')
        }
        break
      case 'Escape':
        if (open) {
          event.stopPropagation()
          close()
        }
        break
      case 'Backspace':
        if (text === '' && values.length > 0) onChange(values.slice(0, -1))
        break
    }
  }
  function blur() {
    if (text.trim()) add(split(text))
    setText('')
    close()
  }

  const expanded = open && shown.length > 0
  return (
    <div className="picklist">
      {values.length > 0 && (
        <ul className="chips">
          {values.map((v) => (
            <li key={v} className="chip">
              <span className="chip-text">{v}</span>
              <button type="button" aria-label={`Remove ${v}`} onClick={() => remove(v)}>
                <span aria-hidden="true">×</span>
              </button>
            </li>
          ))}
        </ul>
      )}
      <input
        ref={input}
        id={id}
        role="combobox"
        aria-expanded={expanded}
        aria-controls={listId}
        aria-autocomplete="list"
        aria-describedby={describedBy}
        aria-activedescendant={expanded && at >= 0 ? `${listId}-${at}` : undefined}
        value={text}
        autoComplete="off"
        spellCheck={false}
        onChange={(e) => change(e.target.value)}
        onPaste={paste}
        onKeyDown={keyDown}
        onClick={() => setOpen(true)}
        onBlur={blur}
      />
      <ul id={listId} role="listbox" className="picklist-options" hidden={!expanded}>
        {expanded &&
          shown.map((o, i) => (
            <li
              key={o}
              id={`${listId}-${i}`}
              role="option"
              aria-selected={i === at}
              onMouseDown={(e) => e.preventDefault()} // the input keeps the focus, so its blur adds nothing
              onClick={() => pick(o)}
            >
              {o}
            </li>
          ))}
      </ul>
    </div>
  )
}
