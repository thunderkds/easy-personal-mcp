import { act, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import NoteButton from './NoteButton.jsx'

const button = () => screen.getByRole('button', { name: 'Note' })
const box = () => screen.queryByRole('dialog', { name: 'Add a note' })
const area = () => screen.getByRole('textbox', { name: 'Note' })
const type = (text) => fireEvent.change(area(), { target: { value: text } })
const enter = (over = {}) => fireEvent.keyDown(area(), { key: 'Enter', ...over })

// The server: each POST is kept, and answered with `reply` (a status and a body), or never reached when `reply` is null.
let calls
let reply
const answer = (status, body) => (reply = { status, body })
const down = () => (reply = null)
/** The texts sent, each checked to be the one call shape of `POST /api/note`. */
const sent = () =>
  calls.map(([url, init]) => {
    expect([url, init.method, init.headers['X-Dashboard-Token']]).toEqual(['/api/note', 'POST', 'secret-token'])
    const body = JSON.parse(init.body)
    expect(Object.keys(body).sort()).toEqual(['confirmed', 'text'])
    expect(body.confirmed).toBe(true)
    return body.text
  })

/** The next call waits until the returned function is called; then it is answered with `then` (default 200). */
function held(then = { status: 200, body: { saved: true } }) {
  let settle
  const gate = new Promise((resolve) => (settle = resolve))
  reply = { wait: gate, then }
  return () => act(async () => settle())
}

beforeEach(() => {
  window.location.hash = '#secret-token'
  calls = []
  answer(200, { saved: true })
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url, init) => {
      calls.push([url, init])
      if (reply?.wait) await reply.wait
      const r = reply?.wait ? reply.then : reply
      if (r === null) throw new TypeError('Failed to fetch')
      return { ok: r.status < 300, status: r.status, json: async () => r.body }
    }),
  )
})
afterEach(() => {
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

describe('the Note button (T164)', () => {
  it('opens a box with the focus in its text area, and Enter saves: the box empties, closes and says Saved', async () => {
    render(<NoteButton />)
    expect(box()).toBeNull()
    fireEvent.click(button())
    expect(button()).toHaveAttribute('aria-expanded', 'true')
    expect(area()).toHaveFocus()
    type('buy milk #home')
    await act(async () => enter())
    expect(sent()).toEqual(['buy milk #home'])
    expect(box()).toBeNull()
    expect(screen.getByRole('status')).toHaveTextContent('Saved')
    expect(button()).toHaveFocus()
    fireEvent.click(button())
    expect(area()).toHaveValue('')
    expect(screen.getByRole('status')).toHaveTextContent('')
  })

  it('Save sends too', async () => {
    render(<NoteButton />)
    fireEvent.click(button())
    type('by the button')
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Save' })))
    expect(sent()).toEqual(['by the button'])
    expect(box()).toBeNull()
  })

  it('on an error the typed text stays and the server words show under it', async () => {
    answer(502, { error: 'easy-note did not take it. The note was not saved; run easy-note add in a terminal to see why' })
    render(<NoteButton />)
    fireEvent.click(button())
    type('keep me')
    await act(async () => enter())
    expect(box()).not.toBeNull()
    expect(area()).toHaveValue('keep me')
    expect(screen.getByRole('alert')).toHaveTextContent('The note was not saved')
    expect(screen.getByRole('status')).toHaveTextContent('')
  })

  it('the missing program error names easy-note and where it was looked for', async () => {
    answer(503, { error: 'easy-note was not found on the PATH, in ~/.cargo/bin or in ~/.local/bin; install it first. The note was not saved' })
    render(<NoteButton />)
    fireEvent.click(button())
    type('x')
    await act(async () => enter())
    expect(screen.getByRole('alert')).toHaveTextContent('easy-note was not found on the PATH, in ~/.cargo/bin or in ~/.local/bin')
  })

  it('a call with no answer says it is not known', async () => {
    down()
    render(<NoteButton />)
    fireEvent.click(button())
    type('x')
    await act(async () => enter())
    expect(screen.getByRole('alert')).toHaveTextContent('It is not known whether the note was saved')
    expect(area()).toHaveValue('x')
  })

  it('Shift+Enter makes a new line and sends nothing', () => {
    render(<NoteButton />)
    fireEvent.click(button())
    type('one')
    const shift = enter({ shiftKey: true })
    expect(shift).toBe(true) // not prevented: the text area adds the line
    expect(sent()).toEqual([])
  })

  it('an Enter inside an input method composition sends nothing', () => {
    render(<NoteButton />)
    fireEvent.click(button())
    type('かな')
    enter({ isComposing: true })
    enter({ keyCode: 229 })
    expect(sent()).toEqual([])
  })

  it('Escape and Cancel close the box, send nothing, and give the focus back to the button', () => {
    render(<NoteButton />)
    fireEvent.click(button())
    type('changed my mind')
    fireEvent.keyDown(area(), { key: 'Escape' })
    expect(box()).toBeNull()
    expect(button()).toHaveFocus()
    expect(button()).toHaveAttribute('aria-expanded', 'false')
    fireEvent.click(button())
    fireEvent.click(screen.getByRole('button', { name: 'Cancel' }))
    expect(box()).toBeNull()
    expect(button()).toHaveFocus()
    expect(sent()).toEqual([])
  })

  it('Enter twice or a double click sends one call', async () => {
    const done = held()
    render(<NoteButton />)
    fireEvent.click(button())
    type('once')
    enter()
    enter()
    const save = screen.getByRole('button', { name: /Sav/ })
    fireEvent.click(save)
    fireEvent.click(save)
    expect(sent()).toEqual(['once'])
    await done()
    expect(screen.getByRole('status')).toHaveTextContent('Saved')
  })

  it('a save that fails after the box was closed opens it again with the text and the error', async () => {
    const done = held({ status: 502, body: { error: 'easy-note did not take it. The note was not saved' } })
    render(<NoteButton />)
    fireEvent.click(button())
    type('closed too early')
    enter()
    fireEvent.keyDown(area(), { key: 'Escape' })
    expect(box()).toBeNull()
    await done()
    expect(box()).not.toBeNull()
    expect(area()).toHaveValue('closed too early')
    expect(screen.getByRole('alert')).toHaveTextContent('The note was not saved')
  })

  it('closing the box clears an old error', async () => {
    answer(502, { error: 'easy-note did not take it. The note was not saved' })
    render(<NoteButton />)
    fireEvent.click(button())
    type('x')
    await act(async () => enter())
    expect(screen.getByRole('alert')).toBeInTheDocument()
    fireEvent.click(screen.getByRole('button', { name: 'Cancel' }))
    fireEvent.click(button())
    expect(area()).toHaveValue('x')
    expect(screen.queryByRole('alert')).toBeNull()
  })

  it('an empty text or one over 8,000 characters is not sent', () => {
    render(<NoteButton />)
    fireEvent.click(button())
    type('  \n ')
    enter()
    expect(screen.getByRole('button', { name: 'Save' })).toBeDisabled()
    type('😀'.repeat(8_001))
    enter()
    expect(screen.getByRole('button', { name: 'Save' })).toBeDisabled()
    expect(sent()).toEqual([])
    type('😀'.repeat(8_000))
    expect(screen.getByRole('button', { name: 'Save' })).toBeEnabled()
  })
})
