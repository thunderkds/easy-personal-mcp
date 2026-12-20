import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import App from './App.jsx'
import { labsOn } from './test/pages.js'
import LiveView from './LiveView.jsx'
import { IDLE_LINE, OFF_LINE, QUEUED_NOTE, RESTART_LINE, WORKS_LINE } from './Composer.jsx'
import { agentRunOn, fakeFetch } from './test/fixtures.js'
import { FakeEventSource, entryAssistant, liveRow, liveServer, page, snapshot, stream } from './test/liveStream.js'

// T157 (FR-156): the message box of a terminal session is the box of an app session: one field, one round Send button, a line that says when the
// text goes in. With the bridge off, one sentence and *Turn on in Settings*. The routes are fakes; no request leaves the test.
const SID = 'aaaaaaaa-1111-2222'
const SHORT = SID.slice(0, 8)
const panel = () => screen.getByRole('region', { name: /^Session in / })
const composer = () => panel().querySelector('.composer')
const field = () => within(composer()).getByRole('textbox', { name: 'Message to Claude' })
const send = () => within(composer()).getByRole('button', { name: 'Send' })
const hold = (over = {}) => ({ id: 'r1', until: Date.now() / 1000 + 80, marked: false, last: 'Anything else?', ...over })
const WORKS = { reply_bridge: true, proc: { busy: true } }
const IDLE = { reply_bridge: true, proc: { busy: false } }
// T162: a waiting session is made when a test opens or shows it, never when the file loads: its hold's `until` is the test's own clock
const WAITS = () => ({ reply_bridge: true, pending_reply: hold(), attention: [{ state: 'your_turn', count: 1 }] })
/** A session's fields: `over`, or what `over()` makes now. */
const at = (over) => (typeof over === 'function' ? over() : over)

/** `liveServer` and the reply routes: `reply(body)` answers `POST /api/reply` (a body or `{status, body}`). */
function server({ reply = () => ({ ok: true }), ...rest } = {}) {
  const inner = liveServer(rest)
  const fn = async (url, init = {}) => {
    const path = new URL(String(url), 'http://127.0.0.1').pathname
    const body = init.body ? JSON.parse(init.body) : undefined
    const method = init.method ?? 'GET'
    if (method === 'POST' && ['/api/reply', '/api/reply/watch', '/api/reply/mark', '/api/reply/release'].includes(path)) {
      inner.state.calls.push({ method, path, url: String(url), init, body })
      const a = path === '/api/reply' ? reply(body) : { ok: true }
      return a && typeof a.status === 'number' ? { ok: a.status < 400, status: a.status, json: async () => a.body } : { ok: true, status: 200, json: async () => a }
    }
    return inner(url, init)
  }
  Object.assign(fn, { state: inner.state, calls: inner.calls, posts: inner.posts })
  return fn
}
const posts = (fn, path) => fn.calls.filter((c) => c.method === 'POST' && c.path === path)

async function open(fn, over = {}, props = {}) {
  vi.stubGlobal('fetch', fn)
  render(<LiveView {...props} />)
  stream().emit('snapshot', snapshot([liveRow(SID, at(over))]))
  fireEvent.click(document.getElementById(`live-row-${SID}`))
  if (!fn.state.transcriptStatus) await screen.findByRole('log', { name: 'Conversation' })
}
const show = (over) => act(() => stream().emit('snapshot', snapshot([liveRow(SID, at(over))])))

beforeEach(() => {
  window.location.hash = '#secret-token'
  window.localStorage.clear()
  labsOn() // these tests click Sessions, Brain, Kit or Scheduled jobs in the rail (T193)
  FakeEventSource.instances = []
  vi.stubGlobal('EventSource', FakeEventSource)
})
afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
})

describe('one box in each state (criteria 1, 2)', () => {
  for (const [name, over, line] of [
    ['works', WORKS, WORKS_LINE],
    ['waits', WAITS, 'Claude waits for you: 1m 20s more'],
    ['is idle', IDLE, IDLE_LINE],
  ])
    it(`a session that ${name}: the field "Message to Claude", one round Send and the line "${line}"`, async () => {
      vi.useFakeTimers({ toFake: ['Date'] })
      vi.setSystemTime(Date.now() + 2000) // T162: a slow run, 2 s between the file's load and this test; the clock then stands still, so the countdown line is exact
      const fn = server()
      await open(fn, over)
      expect(field()).toHaveAttribute('placeholder', 'Message to Claude')
      expect(within(composer()).getAllByRole('textbox')).toHaveLength(1)
      expect(send()).toHaveClass('box-send')
      expect(within(composer()).queryByRole('button', { name: /^(Queue|Replace queued text)$/ })).toBeNull()
      expect(within(composer()).getByText(line)).toBeInTheDocument()
      expect(within(composer()).queryByText(/^sent$/)).toBeNull() // nothing says "sent" before the server took the text
    })

  it('no model, mode, effort or Interrupt in a terminal session\'s box', async () => {
    await open(server(), WORKS)
    expect(within(composer()).queryByRole('combobox')).toBeNull()
    expect(within(composer()).queryByRole('button', { name: 'Interrupt' })).toBeNull()
  })
})

describe('the requests (criteria 3, 12)', () => {
  it('waits: Enter posts /api/reply {id, text, confirmed: true}; the field is empty only after the answer', async () => {
    let answer
    const fn = server({ reply: () => new Promise((r) => (answer = r)) })
    await open(fn, WAITS)
    fireEvent.change(field(), { target: { value: 'go on' } })
    fireEvent.keyDown(field(), { key: 'Enter' })
    await waitFor(() => expect(posts(fn, '/api/reply')).toHaveLength(1))
    expect(posts(fn, '/api/reply')[0].body).toEqual({ id: 'r1', text: 'go on', confirmed: true })
    expect(field()).toHaveValue('go on')
    await act(async () => answer({ ok: true }))
    await waitFor(() => expect(field()).toHaveValue(''))
  })

  for (const [name, over] of [
    ['works', WORKS],
    ['is idle', IDLE],
  ])
    it(`${name}: the round Send posts /api/reply/queue {session_id, text, confirmed: true}`, async () => {
      const fn = server()
      await open(fn, over)
      fireEvent.change(field(), { target: { value: 'then the linter' } })
      fireEvent.click(send())
      await waitFor(() => expect(posts(fn, '/api/reply/queue')).toHaveLength(1))
      expect(posts(fn, '/api/reply/queue')[0].body).toEqual({ session_id: SID, text: 'then the linter', confirmed: true })
      expect(posts(fn, '/api/reply')).toHaveLength(0)
    })

  it('a refusal keeps the text and shows the server\'s words (409 of a reply, 400 of a queue) or the fallback', async () => {
    const fn = server({ reply: () => ({ status: 409, body: { error: 'gone' } }), queue: () => ({ status: 400, body: { error: 'the text is empty or too long' } }) })
    await open(fn, WAITS)
    fireEvent.change(field(), { target: { value: 'keep me' } })
    fireEvent.click(send())
    expect(await within(composer()).findByRole('alert')).toHaveTextContent('This session is no longer waiting')
    expect(field()).toHaveValue('keep me')
    show(WORKS)
    fireEvent.click(send())
    expect(await within(composer()).findByText('the text is empty or too long')).toBeInTheDocument()
    expect(field()).toHaveValue('keep me')
  })

  it('the limit of 8,000 characters and the count from 7,000 stay', async () => {
    await open(server(), WORKS)
    fireEvent.change(field(), { target: { value: 'a'.repeat(7000) } })
    expect(within(composer()).getByText('7,000 / 8,000')).toBeInTheDocument()
    fireEvent.change(field(), { target: { value: 'a'.repeat(8001) } })
    expect(within(composer()).getByRole('alert')).toHaveTextContent('Too long to send')
    expect(send()).toBeDisabled()
  })

  it('a half-typed text and the focus survive works, idle, waits, works', async () => {
    await open(server(), WORKS)
    field().focus()
    fireEvent.change(field(), { target: { value: 'half a tho' } })
    for (const over of [IDLE, WAITS, WORKS]) {
      show(over)
      expect(field()).toHaveValue('half a tho')
      expect(document.activeElement).toBe(field())
    }
  })
})

describe('a queued text (criterion 4)', () => {
  it('stands above the box with Edit and Cancel queued text, says it is in memory only; the field is closed while it is queued', async () => {
    const fn = server()
    await open(fn, { ...WORKS, queued: { text: 'wait for me' } })
    const shown = composer().querySelector('.queue-shown')
    expect(within(shown).getByText('wait for me')).toBeInTheDocument()
    expect(within(shown).getByText(QUEUED_NOTE)).toBeInTheDocument()
    expect(within(composer()).queryByRole('textbox')).toBeNull()
    fireEvent.click(within(shown).getByRole('button', { name: 'Edit' }))
    expect(field()).toHaveValue('wait for me')
    fireEvent.change(field(), { target: { value: 'wait, then merge' } })
    fireEvent.click(send())
    await waitFor(() => expect(posts(fn, '/api/reply/queue')).toHaveLength(1))
    expect(posts(fn, '/api/reply/queue')[0].body.text).toBe('wait, then merge')
    fireEvent.click(within(composer()).getByRole('button', { name: 'Cancel queued text' }))
    await waitFor(() => expect(posts(fn, '/api/reply/queue')).toHaveLength(2))
    expect(posts(fn, '/api/reply/queue')[1].body).toEqual({ session_id: SID, text: null, confirmed: true })
  })

  it('a queue delivered at the turn end leaves the box\'s place, and the text is in the conversation', async () => {
    const fn = server({ pages: [page([entryAssistant('ok')])] })
    await open(fn, { ...IDLE, queued: { text: 'run the tests' } })
    fn.state.pages = [page([entryAssistant('ok'), { kind: 'reply', text: 'run the tests' }])]
    show(IDLE)
    expect(composer().querySelector('.queue-shown')).toBeNull()
    expect(field()).toBeInTheDocument()
    expect(await screen.findByText('run the tests', { selector: '.session-log *' }, { timeout: 4000 })).toBeInTheDocument()
  })
})

describe('the small controls (criterion 5)', () => {
  it('Hand back and Reply from the app stand in the row of the Send button, before it', async () => {
    await open(server(), WAITS)
    const row = send().parentElement
    const back = within(row).getByRole('button', { name: 'Hand back to terminal' })
    const mark = within(row).getByRole('button', { name: 'Reply from the app' })
    for (const b of [back, mark]) expect(b.compareDocumentPosition(send()) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
  })

  it('a session that works has Reply from the app beside Send, and no Hand back', async () => {
    await open(server(), WORKS)
    expect(within(send().parentElement).getByRole('button', { name: 'Reply from the app' })).toBeInTheDocument()
    expect(within(composer()).queryByRole('button', { name: 'Hand back to terminal' })).toBeNull()
  })

  it('Hand back posts /api/reply/release as today', async () => {
    const fn = server()
    await open(fn, WAITS)
    fireEvent.click(within(composer()).getByRole('button', { name: 'Hand back to terminal' }))
    await waitFor(() => expect(posts(fn, '/api/reply/release')).toHaveLength(1))
    expect(posts(fn, '/api/reply/release')[0].body).toEqual({ id: 'r1', confirmed: true })
  })
})

describe('T162: a phone (375 px)', () => {
  const css = readFileSync(resolve(process.cwd(), 'src/appsession.css'), 'utf8').replace(/\/\*[\s\S]*?\*\//g, '')
  const phone = css.split('@media (max-width: 39.999rem)').slice(1).map((m) => m.slice(0, m.indexOf('\n}')))
  const wide = (() => { // the rules outside every @media block
    let out = ''
    let skip = -1 // the depth an @media block opened at, or -1
    let depth = 0
    for (let i = 0; i < css.length; i += 1) {
      if (skip < 0 && css.startsWith('@media', i)) skip = depth
      if (css[i] === '{') depth += 1
      if (css[i] === '}') depth -= 1
      if (skip < 0) out += css[i]
      else if (css[i] === '}' && depth === skip) skip = -1
    }
    return out
  })()
  const rule = (blocks, selector) => blocks.flatMap((b) => b.match(/[^{}]+\{[^{}]*\}/g) ?? []).filter((r) => r.split('{')[0].split(',').some((x) => x.trim() === selector))

  it('Hand back keeps its full name; its visible words past "Hand back" are left out below 40rem, so the row holds Send', async () => {
    await open(server(), WAITS)
    const back = within(composer()).getByRole('button', { name: 'Hand back to terminal' })
    expect(back).toHaveTextContent('Hand back to terminal') // as before from 40rem
    const more = back.querySelector('.box-more')
    expect(more).toHaveTextContent('to terminal')
    expect(rule(phone, '.box-more').some((r) => /display: none/.test(r))).toBe(true)
    expect(rule([wide], '.box-more')).toEqual([]) // shown from 40rem
  })

  it('the line under the field and the queue hint are 16 px (--fs-note) below 40rem, 14 px from 40rem', () => {
    for (const selector of ['.box-line', '.chat-panel .queue-box > .muted']) {
      expect(rule(phone, selector).some((r) => /font-size: var\(--fs-note\)/.test(r))).toBe(true)
      expect(rule([wide], selector).some((r) => /font-size: var\(--fs-label\)/.test(r))).toBe(true)
    }
  })
})

describe('Claude\'s last text (criterion 6)', () => {
  it('is not repeated in the box when the conversation is shown above it', async () => {
    await open(server({ pages: [page([entryAssistant('Anything else?')])] }), WAITS)
    await screen.findByText('Anything else?', { selector: '.session-log *' })
    expect(within(composer()).queryByText('Anything else?')).toBeNull()
  })

  it('is there when the conversation cannot be read', async () => {
    await open(server({ transcriptStatus: { status: 404, body: { error: 'no such session' } } }), WAITS)
    expect(await within(composer()).findByText('Anything else?')).toBeInTheDocument()
  })
})

describe('the bridge off (criteria 7, 8)', () => {
  it('no field; one sentence, Turn on in Settings, and the restart line; the click asks for the bridge block', async () => {
    const onOpenSettings = vi.fn()
    await open(server(), { proc: { busy: true } }, { onOpenSettings })
    expect(within(composer()).queryByRole('textbox')).toBeNull()
    expect(within(composer()).getByText(OFF_LINE)).toBeInTheDocument()
    expect(within(composer()).getByText(RESTART_LINE)).toBeInTheDocument()
    fireEvent.click(within(composer()).getByRole('button', { name: 'Turn on in Settings' }))
    expect(onOpenSettings).toHaveBeenCalledWith('answer-bridge')
  })
})

describe('no session id in the box (criterion 11)', () => {
  for (const [name, over] of [
    ['works', WORKS],
    ['waits', WAITS],
    ['is idle', IDLE],
    ['has the bridge off', { proc: { busy: true } }],
    ['has a queued text', { ...WORKS, queued: { text: 'x' } }],
  ])
    it(`a session that ${name}: no label or text shows the short id`, async () => {
      await open(server(), over, { onOpenSettings: () => {} })
      expect(composer().textContent).not.toContain(SHORT)
      for (const el of composer().querySelectorAll('[aria-label], [title], [placeholder]'))
        for (const a of ['aria-label', 'title', 'placeholder']) expect(el.getAttribute(a) ?? '').not.toContain(SHORT)
    })
})

describe('Turn on in Settings over the app (criterion 7)', () => {
  it('opens Settings with the block in view and its heading focused; nothing that changes anything is sent', async () => {
    const base = fakeFetch({ agentRun: agentRunOn() })
    const live = server()
    const fn = async (url, init = {}) => {
      const path = new URL(String(url), 'http://127.0.0.1').pathname
      if (path === '/api/hooks') return { ok: true, status: 200, json: async () => ({ accounts: [{ id: 1, label: 'Claude work', status: 'off' }] }) }
      if (path.startsWith('/api/live/') || path.startsWith('/api/reply')) return live(url, init)
      return base(url, init)
    }
    const scrolled = vi.fn()
    Element.prototype.scrollIntoView = scrolled
    vi.stubGlobal('fetch', vi.fn(fn))
    render(<App />)
    fireEvent.click(within(screen.getByRole('navigation', { name: 'Views' })).getByRole('button', { name: 'Sessions' }))
    await screen.findByRole('heading', { name: 'Sessions' })
    await waitFor(() => expect(FakeEventSource.instances.length).toBeGreaterThan(0))
    stream().emit('snapshot', snapshot([liveRow(SID, { proc: { busy: true } })]))
    fireEvent.click(document.getElementById(`live-row-${SID}`))
    fireEvent.click(await screen.findByRole('button', { name: 'Turn on in Settings' }))
    const heading = await screen.findByRole('heading', { name: 'Answer terminal sessions from the app' })
    await waitFor(() => expect(document.activeElement).toBe(heading))
    expect(scrolled).toHaveBeenCalled()
    for (const c of fetch.mock.calls) expect(c[1]?.method ?? 'GET').toBe('GET')
    delete Element.prototype.scrollIntoView
  })

  it('Settings opened from the menu after that does not take the focus to the block', async () => {
    const fn = fakeFetch({ agentRun: agentRunOn() })
    vi.stubGlobal('fetch', async (url, init = {}) => (new URL(String(url), 'http://127.0.0.1').pathname === '/api/hooks' ? { ok: true, status: 200, json: async () => ({ accounts: [] }) } : fn(url, init)))
    render(<App />)
    fireEvent.click(within(screen.getByRole('navigation', { name: 'Views' })).getByRole('button', { name: 'Setup' })) // T188: Settings is a tab of Setup
    fireEvent.click(within(screen.getByRole('group', { name: 'Setup view' })).getByRole('button', { name: 'Settings' }))
    const heading = await screen.findByRole('heading', { name: 'Answer terminal sessions from the app' })
    expect(document.activeElement).not.toBe(heading)
  })
})
