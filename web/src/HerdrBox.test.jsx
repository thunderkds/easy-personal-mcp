import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import LiveView from './LiveView.jsx'
import { PANE_ASKS, PANE_BUSY, PANE_IDLE } from './Composer.jsx'
import { NO_COMMANDS } from './ReplyBox.jsx'
import { FakeEventSource, liveRow, liveServer, snapshot, stream } from './test/liveStream.js'

// T198 (FR-168): the box of a session that runs in a herdr pane sends into Claude's own prompt, with the bridge on or off. The routes are fakes.
const SID = 'aaaaaaaa-1111-2222'
const PATH = `/api/live/sessions/${SID}/send`
const composer = () => document.querySelector('.composer')
const field = () => within(composer()).getByRole('textbox', { name: 'Message to Claude' })
const type = (value) => fireEvent.change(field(), { target: { value } })
const enter = () => fireEvent.keyDown(field(), { key: 'Enter' })
const HERDR = (over = {}) => ({ proc: { busy: false, herdr: true }, ...over })

function server(answer = () => ({ status: 200, body: { ok: true } })) {
  const inner = liveServer({})
  const sent = []
  const other = []
  const fn = async (url, init = {}) => {
    const path = new URL(String(url), 'http://127.0.0.1').pathname
    if (path === PATH) {
      sent.push(JSON.parse(init.body))
      const a = await answer()
      return { ok: a.status < 400, status: a.status, json: async () => a.body }
    }
    if (path.startsWith('/api/reply')) {
      other.push(path)
      return { ok: true, status: 200, json: async () => ({ ok: true }) }
    }
    return inner(url, init)
  }
  return Object.assign(fn, { sent, other })
}
async function open(fn, over) {
  vi.stubGlobal('fetch', fn)
  render(<LiveView />)
  show(over)
  fireEvent.click(document.getElementById(`live-row-${SID}`))
  await screen.findByRole('log', { name: 'Conversation' })
}
const show = (over) => act(() => stream().emit('snapshot', snapshot([liveRow(SID, over)])))

beforeEach(() => {
  window.location.hash = '#secret-token'
  window.localStorage.clear()
  FakeEventSource.instances = []
  vi.stubGlobal('EventSource', FakeEventSource)
})
afterEach(() => vi.unstubAllGlobals())

describe('the box of a session in a herdr pane', () => {
  it('sends a command as typed, says so and clears; the bridge is off and nothing asks to turn it on', async () => {
    const fn = server()
    await open(fn, HERDR())
    expect(composer()).toHaveTextContent(PANE_IDLE)
    expect(within(composer()).queryByRole('button', { name: 'Turn on in Settings' })).toBeNull()
    type('/wake now')
    expect(composer()).not.toHaveTextContent(NO_COMMANDS)
    enter()
    await waitFor(() => expect(composer()).toHaveTextContent('Sent'))
    expect(fn.sent).toEqual([{ text: '/wake now', confirmed: true }])
    expect(field()).toHaveValue('')
  })

  it('is the same box while Claude works, and says when the text is read', async () => {
    await open(server(), HERDR({ reply_bridge: true, proc: { busy: true, herdr: true } }))
    expect(composer()).toHaveTextContent(PANE_BUSY)
    expect(within(composer()).queryByRole('button', { name: 'Reply from the app' })).toBeNull()
  })

  it('never asks the server to hold the session', async () => {
    const focus = vi.spyOn(document, 'hasFocus').mockReturnValue(true)
    const fn = server()
    await open(fn, HERDR({ reply_bridge: true }))
    expect(fn.other).toEqual([])
    focus.mockRestore()
  })

  it('says to answer first while Claude asks, and keeps a refused text with the reason', async () => {
    const why = 'Claude asks something in that pane: answer it first. Nothing was sent'
    await open(server(() => ({ status: 409, body: { error: why } })), HERDR({ attention: [{ state: 'waiting', count: 1 }] }))
    expect(composer()).toHaveTextContent(PANE_ASKS)
    type('go on')
    enter()
    expect(await within(composer()).findByRole('alert')).toHaveTextContent(why)
    expect(field()).toHaveValue('go on')
  })

  it('a second Enter while the request is out sends nothing more, and text typed meanwhile stays', async () => {
    let done
    const fn = server(() => new Promise((r) => (done = () => r({ status: 200, body: { ok: true } }))))
    await open(fn, HERDR())
    type('one')
    enter()
    enter()
    type('one two')
    await act(async () => done())
    await waitFor(() => expect(field()).toHaveValue(' two'))
    expect(fn.sent).toHaveLength(1)
  })

  it('a lost answer says it is not known, and keeps the text', async () => {
    const fn = server(() => Promise.reject(new TypeError('gone')))
    await open(fn, HERDR())
    type('go on')
    enter()
    expect(await within(composer()).findByRole('alert')).toHaveTextContent('It is not known whether the text arrived')
    expect(field()).toHaveValue('go on')
  })

  it('a text of more than 8,000 characters is not sent', async () => {
    const fn = server()
    await open(fn, HERDR())
    type('x'.repeat(8001))
    enter()
    expect(within(composer()).getByRole('alert')).toHaveTextContent('Too long to send')
    expect(fn.sent).toEqual([])
    type('x'.repeat(8000))
    enter()
    await waitFor(() => expect(fn.sent).toHaveLength(1))
  })

  it('a text queued before is still shown, so it can be cancelled', async () => {
    await open(server(), HERDR({ reply_bridge: true, queued: { text: 'later' } }))
    expect(within(composer()).getByRole('button', { name: 'Cancel queued text' })).toBeInTheDocument()
  })
})

describe('outside herdr', () => {
  it('a text that starts with / says that commands do not run from here', async () => {
    await open(server(), { reply_bridge: true, proc: { busy: false } })
    type('hello')
    expect(composer()).not.toHaveTextContent(NO_COMMANDS)
    type('/wake')
    expect(composer()).toHaveTextContent(NO_COMMANDS)
  })
  it('the reply box of a session held for the app says the same', async () => {
    await open(server(), { reply_bridge: true, proc: { busy: false }, pending_reply: { id: 'r1', until: Date.now() / 1000 + 300, marked: true, last: '' } })
    type('/wake')
    expect(composer()).toHaveTextContent(NO_COMMANDS)
  })
})
