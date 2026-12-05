import { act, fireEvent, render, screen, waitFor } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import LiveView from './LiveView.jsx'
import ReplyBox, { GONE, MAX_CHARS, MARKED_NOTE } from './ReplyBox.jsx'
import { holdSession, replyHold, snapshotOf } from './test/fixtures.js'

// The reply box and *Reply from the app* in the Live view (T112, FR-122). Fixtures only: no request leaves the test.
class FakeEventSource {
  static instances = []
  constructor(url) {
    this.url = url
    this.listeners = {}
    FakeEventSource.instances.push(this)
  }
  addEventListener(type, fn) {
    ;(this.listeners[type] ??= []).push(fn)
  }
  close() {}
  emit(type, data) {
    act(() => (this.listeners[type] ?? []).forEach((fn) => fn({ type, data: JSON.stringify(data), lastEventId: '' })))
  }
}
const stream = () => FakeEventSource.instances.at(-1)

/** `routes`: path -> status number or a function (body) -> status. GET /api/hooks answers `hooks`. Records every request. */
function stubFetch({ routes = {}, hooks = { accounts: [{ id: 1, label: 'Claude work', status: 'on' }] } } = {}) {
  const calls = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url, init = {}) => {
      const body = init.body ? JSON.parse(init.body) : undefined
      calls.push({ url: String(url), method: init.method ?? 'GET', body, headers: init.headers })
      if (url === '/api/hooks') return { ok: true, status: 200, json: async () => hooks }
      const route = routes[url]
      const status = typeof route === 'function' ? route(body) : (route ?? 200)
      const error = { 400: 'the reply is empty or too long', 404: 'no such session', 409: 'no session is waiting for a reply with that id', 500: 'boom' }[status]
      return { ok: status < 400, status, json: async () => (status < 400 ? { ok: true } : { error }) }
    }),
  )
  return calls
}
const posted = (calls, path) => calls.filter((c) => c.url === path)
const box = () => screen.getByRole('textbox', { name: 'Message to Claude' })
const type = (text) => fireEvent.change(box(), { target: { value: text } })
const reply = (over = {}) => replyHold(over)
/** The reply box and the toggle are in the session's panel (T118): the row is opened first. */
const openRow = () => fireEvent.click(document.querySelector('.live-row'))

beforeEach(() => {
  FakeEventSource.instances = []
  window.location.hash = '#secret-token'
  vi.stubGlobal('EventSource', FakeEventSource)
})
afterEach(() => {
  vi.useRealTimers()
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

describe('AC1: the box of a session with pending_reply', () => {
  it('shows the last text as plain text, a message box, Send, Hand back and the time left', () => {
    stubFetch()
    render(<ReplyBox sessionId="s1" reply={reply({ last: 'Done. <b>bold</b>\nNext?' })} />)
    expect(screen.getByText(/Done\. <b>bold<\/b>/)).toBeInTheDocument()
    expect(document.querySelector('.reply-last b')).toBeNull()
    expect(box()).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Send' })).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Hand back to terminal' })).toBeInTheDocument()
    expect(screen.getByText('Claude waits for you: 1m 20s more')).toBeInTheDocument()
  })

  it('counts down each second', () => {
    vi.useFakeTimers()
    stubFetch()
    render(<ReplyBox sessionId="s1" reply={reply({ until: Date.now() / 1000 + 65 })} />)
    expect(screen.getByText('Claude waits for you: 1m 5s more')).toBeInTheDocument()
    act(() => vi.advanceTimersByTime(1000))
    expect(screen.getByText('Claude waits for you: 1m 4s more')).toBeInTheDocument()
    act(() => vi.advanceTimersByTime(10_000))
    expect(screen.getByText('Claude waits for you: 54s more')).toBeInTheDocument()
  })

  it('is drawn in the panel of a session with a hold', () => {
    stubFetch()
    render(<LiveView />)
    stream().emit('snapshot', snapshotOf([holdSession('s1')]))
    openRow()
    expect(screen.getByRole('button', { name: 'Hand back to terminal' })).toBeInTheDocument()
    expect(screen.getByText('Waiting on you for the next step.')).toBeInTheDocument()
  })
})

describe('AC2: keys and limits', () => {
  it('Enter sends, Shift+Enter does not, IME composition (keyCode 229) does not', async () => {
    const calls = stubFetch()
    render(<ReplyBox sessionId="s1" reply={reply()} />)
    type('go on')
    fireEvent.keyDown(box(), { key: 'Enter', shiftKey: true })
    fireEvent.keyDown(box(), { key: 'Enter', keyCode: 229 })
    expect(posted(calls, '/api/reply')).toHaveLength(0)
    fireEvent.keyDown(box(), { key: 'Enter' })
    await waitFor(() => expect(posted(calls, '/api/reply')).toHaveLength(1))
  })

  it('Send is disabled for an empty or blank box and for more than 8,000 characters, and the count shows near the limit', () => {
    stubFetch()
    render(<ReplyBox sessionId="s1" reply={reply()} />)
    const send = screen.getByRole('button', { name: 'Send' })
    expect(send).toBeDisabled()
    type('   ')
    expect(send).toBeDisabled()
    expect(screen.queryByText(/ \/ 8,000/)).toBeNull()
    type('a'.repeat(MAX_CHARS))
    expect(send).toBeEnabled()
    expect(screen.getByText('8,000 / 8,000')).toBeInTheDocument()
    type('a'.repeat(MAX_CHARS + 1))
    expect(send).toBeDisabled()
    expect(screen.getByRole('alert')).toHaveTextContent('8,001 / 8,000')
  })

  it('counts characters as typed: 8,000 emoji are within the limit', () => {
    stubFetch()
    render(<ReplyBox sessionId="s1" reply={reply()} />)
    type('😀'.repeat(MAX_CHARS))
    expect(screen.getByRole('button', { name: 'Send' })).toBeEnabled()
  })
})

describe('AC3: Send', () => {
  it('posts {id, text, confirmed: true} with the token in the header only, then says "sent"', async () => {
    const calls = stubFetch()
    render(<ReplyBox sessionId="s1" reply={reply({ id: 'r9' })} />)
    type('  keep going\nplease ')
    fireEvent.click(screen.getByRole('button', { name: 'Send' }))
    expect(await screen.findByText('sent')).toBeInTheDocument()
    const call = posted(calls, '/api/reply')[0]
    expect(call.body).toEqual({ id: 'r9', text: '  keep going\nplease ', confirmed: true })
    expect(call.headers['X-Dashboard-Token']).toBe('secret-token')
    expect(call.url).not.toContain('secret-token')
    expect(box()).toBeDisabled()
  })

  it('409 says the session is no longer waiting and keeps the text', async () => {
    stubFetch({ routes: { '/api/reply': 409 } })
    render(<ReplyBox sessionId="s1" reply={reply()} />)
    type('hello')
    fireEvent.click(screen.getByRole('button', { name: 'Send' }))
    expect(await screen.findByRole('alert')).toHaveTextContent(GONE)
    expect(GONE).toBe('This session is no longer waiting')
    expect(box()).toHaveValue('hello')
  })

  it('a 400 and a 500 both show the server line, and both keep the text', async () => {
    stubFetch({ routes: { '/api/reply': 400 } })
    render(<ReplyBox sessionId="s1" reply={reply()} />)
    type('hello')
    fireEvent.click(screen.getByRole('button', { name: 'Send' }))
    expect(await screen.findByRole('alert')).toHaveTextContent('the reply is empty or too long')
    expect(box()).toHaveValue('hello')
    vi.mocked(fetch).mockImplementationOnce(async () => ({ ok: false, status: 500, json: async () => ({ error: 'boom' }) }))
    fireEvent.click(screen.getByRole('button', { name: 'Send' }))
    await waitFor(() => expect(screen.getByRole('alert')).toHaveTextContent('boom'))
    expect(box()).toHaveValue('hello')
    expect(fetch).toHaveBeenCalledTimes(2)
  })

  it('text typed while the request is out is not sent and not kept: a 200 clears the box and says "sent"', async () => {
    let release
    const bodies = []
    vi.stubGlobal('fetch', vi.fn((url, init) => {
      bodies.push(JSON.parse(init.body))
      return new Promise((resolve) => (release = () => resolve({ ok: true, status: 200, json: async () => ({ ok: true }) })))
    }))
    render(<ReplyBox sessionId="s1" reply={reply()} />)
    type('first')
    fireEvent.click(screen.getByRole('button', { name: 'Send' }))
    await waitFor(() => expect(release).toBeTypeOf('function'))
    type('first and a late thought') // typed while the request is out
    expect(box()).toHaveValue('first and a late thought')
    await act(async () => release())
    expect(await screen.findByText('sent')).toBeInTheDocument()
    expect(bodies).toEqual([{ id: 'r1', text: 'first', confirmed: true }])
    expect(box()).toHaveValue('')
  })

  it('the box goes away when pending_reply goes away', async () => {
    stubFetch()
    render(<LiveView />)
    stream().emit('snapshot', snapshotOf([holdSession('s1')]))
    openRow()
    type('go')
    fireEvent.click(screen.getByRole('button', { name: 'Send' }))
    expect(await screen.findByText('sent')).toBeInTheDocument()
    stream().emit('snapshot', snapshotOf([holdSession('s1', { pending_reply: undefined })]))
    expect(screen.queryByText('sent')).toBeNull()
    expect(screen.queryByRole('button', { name: 'Send' })).toBeNull()
  })
})

describe('AC4: Hand back to terminal', () => {
  it('posts /api/reply/release {id, confirmed}', async () => {
    const calls = stubFetch()
    render(<ReplyBox sessionId="s1" reply={reply({ id: 'r9' })} />)
    fireEvent.click(screen.getByRole('button', { name: 'Hand back to terminal' }))
    await waitFor(() => expect(posted(calls, '/api/reply/release')).toHaveLength(1))
    expect(posted(calls, '/api/reply/release')[0].body).toEqual({ id: 'r9', confirmed: true })
  })

  it('a 409 (it ended) says the session is no longer waiting', async () => {
    stubFetch({ routes: { '/api/reply/release': 409 } })
    render(<ReplyBox sessionId="s1" reply={reply()} />)
    fireEvent.click(screen.getByRole('button', { name: 'Hand back to terminal' }))
    expect(await screen.findByRole('alert')).toHaveTextContent(GONE)
  })
})

describe('AC5: the watch call', () => {
  const watches = (calls) => posted(calls, '/api/reply/watch')
  let focus
  let visibility
  const page = ({ focused = true, state = 'visible' } = {}) => {
    focus.mockReturnValue(focused)
    visibility.mockReturnValue(state)
  }
  beforeEach(() => {
    focus = vi.spyOn(document, 'hasFocus')
    visibility = vi.spyOn(document, 'visibilityState', 'get')
    page()
  })
  afterEach(() => {
    focus.mockRestore()
    visibility.mockRestore()
  })
  const open = async (session) => {
    vi.useFakeTimers()
    const calls = stubFetch()
    render(<LiveView />)
    stream().emit('snapshot', snapshotOf([session]))
    expect(watches(calls)).toHaveLength(0) // nothing is watched until the panel is open
    openRow()
    await act(async () => {})
    return calls
  }
  const tick = (ms) => act(async () => vi.advanceTimersByTime(ms))
  const emit = (target, type) => act(async () => { target.dispatchEvent(new Event(type)) })
  const idle = (over = {}) => holdSession('s1', { pending_reply: undefined, reply_bridge: true, ...over })
  const held = () => holdSession('s1', { reply_bridge: true })

  it('is sent at once and every 20 s while the panel is open, and stops when it closes', async () => {
    const calls = await open(held())
    expect(watches(calls)).toHaveLength(1)
    expect(watches(calls)[0].body).toEqual({ session_id: 's1', confirmed: true })
    await tick(20_000)
    await tick(40_000)
    expect(watches(calls)).toHaveLength(4)
    fireEvent.click(document.querySelector('.live-row'))
    await tick(60_000)
    expect(watches(calls)).toHaveLength(4)
  })

  it('is sent for a bridged session that holds no reply', async () => {
    const calls = await open(idle())
    expect(watches(calls)).toHaveLength(1)
    await tick(20_000)
    expect(watches(calls)).toHaveLength(2)
  })

  it('is not sent while the page has no focus; focus sends one at once and blur stops it', async () => {
    page({ focused: false })
    const calls = await open(idle())
    await tick(60_000)
    expect(watches(calls)).toHaveLength(0)
    page()
    await emit(window, 'focus')
    expect(watches(calls)).toHaveLength(1)
    page({ focused: false })
    await emit(window, 'blur')
    await tick(60_000)
    expect(watches(calls)).toHaveLength(1)
  })

  it('is not sent while the page is hidden; becoming visible sends one at once', async () => {
    page({ state: 'hidden' })
    const calls = await open(idle())
    await tick(60_000)
    expect(watches(calls)).toHaveLength(0)
    page()
    await emit(document, 'visibilitychange')
    expect(watches(calls)).toHaveLength(1)
    page({ state: 'hidden' })
    await emit(document, 'visibilitychange')
    await tick(60_000)
    expect(watches(calls)).toHaveLength(1)
  })

  it('is not sent for a session whose account has no bridge', async () => {
    const calls = await open(idle({ reply_bridge: undefined }))
    await tick(60_000)
    expect(watches(calls)).toHaveLength(0)
  })

  // T142 (T141 review P2 1, P2 2): the waiting-prompt case, the one-interval guard and the check on each tick.
  it('is not sent, and no toggle is shown, for a bridged session that waits on a prompt', async () => {
    const calls = await open(idle({ pending_answer: { id: 'p2', kind: 'permission', tool: 'Bash', input: 'git status', complete: true } }))
    await tick(60_000)
    expect(watches(calls)).toHaveLength(0)
    expect(screen.queryByRole('button', { name: 'Reply from the app' })).toBeNull()
  })

  it('focus and visibilitychange while attended start no second interval: one call per 20 s, none after close', async () => {
    const calls = await open(idle())
    expect(watches(calls)).toHaveLength(1)
    await emit(window, 'focus')
    await emit(document, 'visibilitychange')
    expect(watches(calls)).toHaveLength(1)
    await tick(20_000)
    expect(watches(calls)).toHaveLength(2)
    await tick(40_000)
    expect(watches(calls)).toHaveLength(4)
    fireEvent.click(document.querySelector('.live-row'))
    await tick(60_000)
    expect(watches(calls)).toHaveLength(4)
  })

  it('focus lost with no event stops the calls at the next tick', async () => {
    const calls = await open(idle())
    expect(watches(calls)).toHaveLength(1)
    page({ focused: false }) // no blur event
    await tick(20_000)
    await tick(60_000)
    expect(watches(calls)).toHaveLength(1)
  })
})

describe('AC6: Reply from the app', () => {
  const idle = (over = {}) => holdSession('s1', { pending_reply: undefined, reply_bridge: true, ...over }) // the server's flag: all three hook entries of its account are on
  const toggle = () => screen.getByRole('button', { name: 'Reply from the app' })

  it('a bridge-enabled session that is not your turn shows the toggle, and a click posts /api/reply/mark', async () => {
    const calls = stubFetch()
    render(<LiveView />)
    stream().emit('snapshot', snapshotOf([idle()]))
    openRow()
    await screen.findByRole('button', { name: 'Reply from the app' })
    expect(toggle()).toHaveAttribute('aria-pressed', 'false')
    fireEvent.click(toggle())
    await waitFor(() => expect(posted(calls, '/api/reply/mark')).toHaveLength(1))
    expect(posted(calls, '/api/reply/mark')[0].body).toEqual({ session_id: 's1', on: true, confirmed: true })
  })

  it('shows what the server says: reply_marked sets aria-pressed and the note; a click then unmarks', async () => {
    const calls = stubFetch()
    render(<LiveView />)
    stream().emit('snapshot', snapshotOf([idle({ reply_marked: true })]))
    openRow()
    await screen.findByRole('button', { name: 'Reply from the app' })
    expect(toggle()).toHaveAttribute('aria-pressed', 'true')
    expect(screen.getByText(MARKED_NOTE)).toBeInTheDocument()
    expect(MARKED_NOTE).toBe('marked: it waits for you at its next turn end')
    fireEvent.click(toggle())
    await waitFor(() => expect(posted(calls, '/api/reply/mark')[0].body.on).toBe(false))
  })

  it('a marked session that has a hold shows the box, not the "marked" note', async () => {
    stubFetch()
    render(<LiveView />)
    stream().emit('snapshot', snapshotOf([holdSession('s1', { reply_marked: true, reply_bridge: true })]))
    openRow()
    await screen.findByRole('button', { name: 'Reply from the app' })
    expect(screen.queryByText(MARKED_NOTE)).toBeNull()
    expect(screen.getByRole('button', { name: 'Send' })).toBeInTheDocument()
  })

  it('no toggle without the server flag reply_bridge, and no /api/hooks read to find out', async () => {
    const calls = stubFetch()
    render(<LiveView />)
    stream().emit('snapshot', snapshotOf([idle({ reply_bridge: undefined })]))
    openRow()
    await act(async () => {})
    expect(screen.queryByRole('button', { name: 'Reply from the app' })).toBeNull()
    expect(calls.filter((c) => c.url === '/api/hooks')).toHaveLength(0)
  })

  it('the toggle follows the flag: it shows when a later snapshot carries reply_bridge', async () => {
    stubFetch()
    render(<LiveView />)
    stream().emit('snapshot', snapshotOf([idle({ reply_bridge: undefined })]))
    openRow()
    expect(screen.queryByRole('button', { name: 'Reply from the app' })).toBeNull()
    stream().emit('snapshot', snapshotOf([idle()]))
    expect(screen.getByRole('button', { name: 'Reply from the app' })).toBeInTheDocument()
  })

  it('a session at your turn shows the toggle too, so an idle session can be marked', async () => {
    stubFetch()
    render(<LiveView />)
    stream().emit('snapshot', snapshotOf([idle({ attention: [{ state: 'your_turn', count: 1 }] })]))
    openRow()
    expect(await screen.findByRole('button', { name: 'Reply from the app' })).toBeInTheDocument()
  })

  it('a refused mark (404) shows the server line', async () => {
    stubFetch({ routes: { '/api/reply/mark': 404 } })
    render(<LiveView />)
    stream().emit('snapshot', snapshotOf([idle()]))
    openRow()
    await screen.findByRole('button', { name: 'Reply from the app' })
    fireEvent.click(toggle())
    expect(await screen.findByRole('alert')).toHaveTextContent('no such session')
  })
})

describe('AC7: nothing kept, token never in a URL', () => {
  it('writes nothing to localStorage and puts the token in no URL', async () => {
    const setItem = vi.spyOn(Storage.prototype, 'setItem')
    const calls = stubFetch()
    render(<LiveView />)
    stream().emit('snapshot', snapshotOf([holdSession('s1')]))
    openRow()
    type('a private request')
    fireEvent.click(screen.getByRole('button', { name: 'Send' }))
    await screen.findByText('sent')
    expect(setItem).not.toHaveBeenCalled()
    expect(JSON.stringify(Object.entries(localStorage))).not.toContain('private')
    for (const c of calls) expect(c.url).not.toContain('secret-token')
  })
})
