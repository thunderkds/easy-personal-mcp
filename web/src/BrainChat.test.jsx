import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import BrainView from './BrainView.jsx'
import { localTime } from './format.js'

// T171 (owner D1 = A): the Brain page as a chat. Requests are the owner's messages, each request's answer is the brain's reply, questions are cards.
const minutesAgo = (n) => new Date(Date.now() - n * 60_000 - 1000).toISOString()
const request = (over = {}) => ({ id: 'R7', status: 'ok', at: minutesAgo(2), state: 'sent', text: 'Start T40', answer: null, ...over })
const question = (over = {}) => ({
  id: 'Q7', hash: 'aaaaaaaaaaaaaaaa', repo: 'kit', ticket: 'T1', since: minutesAgo(5), state: 'open', hidden: false, owner_only: false, permission: false,
  question: 'Merge T1 after review and verify?', options: [{ n: 1, text: 'Wait' }, { n: 2, text: 'Merge it after review and verify' }], recommended: 2, command: null, exact: false, answer: null, ...over,
})
const brain = (over = {}) => ({
  folder: 'ok',
  program: true,
  chat: null,
  chat_runs: false,
  config: { status: 'ok', state: 'on', repos: ['kit'], repos_total: 1 },
  loop: { status: 'ok', at: minutesAgo(3), stopped: false, running: 2, waiting: 0 },
  checkpoint: { status: 'ok', at: minutesAgo(45), report: { text: 'kit: started T1', lines: null, cut: false, hidden: false }, windows: [], windows_total: 0 },
  restarts: { status: 'ok', lines: [{ at: minutesAgo(130), window: 'demo-app/T002', how: 'resume' }] },
  requests: { status: 'ok', list: [], total: 0 },
  questions: { status: 'ok', list: [], open: 0, unread: 0 },
  ...over,
})
const reply = (body) => ({ ok: true, status: 200, json: async () => body })
const listed = (...list) => ({ status: 'ok', list, total: list.length })
const asked = (...list) => ({ status: 'ok', list, open: list.filter((q) => q.state === 'open').length, unread: 0 })
const css = readFileSync(resolve(__dirname, 'brain.css'), 'utf8')

const show = async (body = brain()) => {
  const f = vi.fn(async () => reply(body))
  vi.stubGlobal('fetch', f)
  render(<BrainView />)
  await screen.findByRole('region', { name: 'Brain' })
  return f
}
const chat = () => screen.getByRole('region', { name: 'Chat with the brain' })
const box = () => screen.getByRole('textbox', { name: 'Request to the brain' })

beforeEach(() => {
  window.location.hash = '#secret-token'
})
afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

describe('criterion 1: the Live chat frame and its parts', () => {
  it('the requests are the owner bubbles, oldest first, and each answer is the brain reply drawn by Markdown.jsx', async () => {
    await show(brain({ requests: listed(request({ id: 'R9', text: 'Why is T400 slow?', state: 'taken' }), request({ state: 'done', answer: '**Started** T40\n\n- one\n- two' })) }))
    const panel = chat()
    expect(panel).toHaveClass('card', 'chat-panel', 'brain-chat')
    const log = within(panel).getByRole('log', { name: 'Conversation with the brain' })
    expect(log).toHaveClass('session-log')
    expect(panel.querySelector('.chat-log')).toContainElement(log)
    const bubbles = [...log.querySelectorAll('.turn-user .turn-text')].map((b) => b.textContent)
    expect(bubbles).toEqual(['Start T40', 'Why is T400 slow?'])
    const answer = log.querySelector('.turn-assistant .md')
    expect(answer.querySelector('strong')).toHaveTextContent('Started')
    expect(within(answer).getAllByRole('listitem').map((li) => li.textContent)).toEqual(['one', 'two'])
  })

  it('the owner text stays the characters as typed: no markup in a bubble', async () => {
    await show(brain({ requests: listed(request({ text: '**bold** <b>x</b>' })) }))
    const bubble = chat().querySelector('.turn-user .turn-text')
    expect(bubble).toHaveTextContent('**bold** <b>x</b>')
    expect(bubble.querySelector('strong, b')).toBeNull()
  })

  it('the message box is the shared one: a growing field and the round Send at the bottom of the chat', async () => {
    await show()
    const field = box()
    expect(field.closest('.grow')).not.toBeNull()
    expect(field.closest('.message-box').parentElement).toHaveClass('composer')
    expect(screen.getByRole('button', { name: 'Send' })).toHaveClass('box-send')
    const parts = [...chat().children].map((el) => el.className)
    expect(parts.at(-1)).toContain('composer')
    expect(parts.indexOf('chat-log')).toBeLessThan(parts.findIndex((c) => c.includes('session-prompts')))
  })

  it('opens at its end, the newest request, and a read keeps it there; a log scrolled up stays where it is', async () => {
    const tall = vi.spyOn(HTMLElement.prototype, 'scrollHeight', 'get').mockReturnValue(900)
    vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockReturnValue(300)
    const f = await show(brain({ requests: listed(request()) }))
    const log = within(chat()).getByRole('log')
    expect(log.scrollTop).toBe(900)
    log.scrollTop = 100
    fireEvent.scroll(log)
    tall.mockReturnValue(1200)
    f.mockResolvedValue(reply(brain({ requests: listed(request({ id: 'R8' }), request()) })))
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Refresh' })))
    expect(log.scrollTop).toBe(100)
    log.scrollTop = 900
    fireEvent.scroll(log)
    f.mockResolvedValue(reply(brain({ requests: listed(request({ id: 'R9' }), request({ id: 'R8' }), request()) })))
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Refresh' })))
    expect(log.scrollTop).toBe(1200)
  })

  it('an empty chat says what to type, with one example', async () => {
    await show()
    const log = within(chat()).getByRole('log')
    expect(log).toHaveTextContent('Nothing sent yet. Type a request to the brain below')
    expect(log).toHaveTextContent('for example')
  })
})

describe('criteria 2 and 3: question cards in the chat keep their rules', () => {
  it('stand in the chat, above the box, with their options as easy-brain words them and no other button', async () => {
    await show(brain({ questions: asked(question()) }))
    const cards = chat().querySelector('.session-prompts')
    expect(cards).toContainElement(document.querySelector('.brain-needs'))
    const card = within(cards).getByRole('listitem', { name: /^Q7 / })
    expect(within(card).getAllByRole('button').map((b) => b.textContent)).toEqual(['Merge it after review and verify', 'Wait', 'Other answer'])
    expect(screen.queryAllByRole('button', { name: /merge/i }).map((b) => b.textContent)).toEqual(['Merge it after review and verify'])
  })

  it('one for the owner to do by hand has no button, also in the chat', async () => {
    await show(brain({ questions: asked(question({ owner_only: true, question: 'Change the hooks?' })) }))
    const card = within(chat()).getByRole('listitem', { name: /^Q7 / })
    expect(within(card).queryAllByRole('button')).toEqual([])
  })
})

describe('criterion 4: one header with the controls', () => {
  it('holds the switch, the chat, the Needs me count and the way to windows and the last report; no tiles', async () => {
    await show(brain({ questions: asked(question(), question({ id: 'Q8' })) }))
    const head = screen.getByRole('region', { name: 'Brain' })
    expect(head).toHaveClass('card', 'brain-status')
    expect(within(head).getByText('Brain: ON')).toBeInTheDocument()
    expect(within(head).getByRole('button', { name: 'Pause' })).toBeInTheDocument()
    expect(within(head).getByText('Chat: not running')).toBeInTheDocument()
    expect(within(head).getByRole('button', { name: 'Start chat' })).toBeInTheDocument()
    expect(within(head).getByRole('button', { name: 'Needs me: 2' })).toBeInTheDocument()
    expect(within(head).getAllByRole('button').map((b) => b.textContent)).toEqual(['Pause', 'Start chat', 'Needs me: 2', 'Report and windows'])
    expect(screen.getByRole('region', { name: 'Windows' })).toHaveTextContent('Loop running · last turn 3 min ago') // the loop beside the windows it runs
    expect(screen.queryByRole('region', { name: 'Loop' })).toBeNull()
    expect(screen.queryByRole('region', { name: 'Waiting for you' })).toBeNull()
    expect(document.querySelector('.kpi-strip')).toBeNull()
  })

  it('the count never says 0 when the questions cannot be read', async () => {
    await show(brain({ questions: { status: 'unreadable' } }))
    expect(within(screen.getByRole('region', { name: 'Brain' })).getByRole('button', { name: 'Needs me: not known' })).toBeInTheDocument()
  })

  it.each([
    ['Needs me: 0', 'Needs me'],
    ['Report and windows', 'Last report'],
  ])('%s brings its part into view and gives it the focus', async (name, heading) => {
    Element.prototype.scrollIntoView = vi.fn()
    await show()
    await act(async () => fireEvent.click(within(screen.getByRole('region', { name: 'Brain' })).getByRole('button', { name })))
    expect(screen.getByRole('heading', { name: heading })).toHaveFocus()
    expect(window.location.hash).toBe('#secret-token') // never a link: the token stays
  })
})

describe('criterion 5: the typed text survives a refresh and an error', () => {
  it('a failed read and the next good one keep the text and the focus', async () => {
    const f = await show()
    fireEvent.change(box(), { target: { value: 'half a tho' } })
    box().focus()
    f.mockResolvedValue({ ok: false, status: 500 })
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Refresh' })))
    expect(screen.getByRole('alert')).toHaveTextContent('Could not load the brain')
    expect(box()).toHaveValue('half a tho')
    f.mockResolvedValue(reply(brain()))
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Refresh' })))
    expect(box()).toHaveValue('half a tho')
    expect(box()).toHaveFocus()
  })
})

describe('criterion 6: 375 px and 1280 px', () => {
  it('the first screen is the title, the header and the chat, in that order; the rest comes after it', async () => {
    await show(brain({ questions: asked(question()) }))
    const first = document.querySelector('main.brain > .brain-first')
    expect([...first.children].map((el) => el.className.split(' ').find((c) => c.startsWith('brain-')))).toEqual(['brain-head', 'brain-status', 'brain-chat'])
    expect(first.nextElementSibling).toBe(screen.getByRole('region', { name: 'Needs me' }))
    expect(screen.queryByRole('button', { name: 'Write to the brain' })).toBeNull() // the box is in view: no way to it is needed
  })

  it('the first screen is exactly the window under the top bar, the chat takes what the header leaves, and only its log scrolls', () => {
    expect(css).toMatch(/\.brain-first:has\(\.brain-chat\) \{[^}]*display: flex;[^}]*flex-direction: column;[^}]*min-height: calc\(100dvh - var\(--header-height\)/)
    expect(css).toMatch(/\.brain-first:has\(\.brain-chat\) \{ min-height: calc\(100dvh - 8\.5rem - var\(--space-4\) - var\(--space-3\)\)/) // the phone's top bar has two lines, the page its padding
    expect(css).not.toMatch(/\.brain-first:has\(\.brain-chat\) \{[^}]*[^-]height: calc/) // a fixed height made a narrow phone run over Needs me (rig, 320 px)
    expect(css).toMatch(/\.brain-chat \{[^}]*flex: 1 1 0;[^}]*min-height: [^;]*rem/)
    expect(css).not.toMatch(/\.brain-chat \{[^}]*height: calc/) // its height is what the header leaves, never a second guess of it
    expect(css).toMatch(/\.brain-chat \.session-log \{[^}]*flex: 1 1 0;[^}]*min-height: [^;]*;[^}]*max-height: none;[^}]*overflow-y: auto/)
    expect(css).not.toMatch(/\.brain-chat \.composer \{[^}]*position: sticky/) // a box over the log hid its newest text (rig, T171)
  })

  it('on a phone an open question goes first, as in Live: its cards get room and the log gives it up', () => {
    const phone = css.slice(css.indexOf('@media (max-width: 767px) { /* the top bar has two lines'))
    expect(phone).toMatch(/\.brain-chat\.brain-asks \.chat-log \{ min-height: 0; \}/)
    expect(phone).toMatch(/\.brain-chat \.session-prompts \{ max-height: 45%; \}/)
    expect(phone).toMatch(/main \.brain-chat \{[^}]*padding: 0;[^}]*border: 0;/) // no frame: its room goes to the cards
    expect(phone).not.toMatch(/\.brain-far \{ display: none/) // the way to the report and windows stays on a phone
  })

  it('the chat says when a question waits, and only then do the cards come first', async () => {
    await show(brain({ questions: asked(question({ state: 'answered' })) }))
    expect(chat()).not.toHaveClass('brain-asks') // "Questions 0" and its notes never take the log's room
    cleanup()
    await show(brain({ questions: asked(question()) }))
    expect(chat()).toHaveClass('brain-asks')
    expect(css).toMatch(/\.brain-chat\.brain-asks \.chat-log \{ min-height: 4rem; \}/) // a laptop: the cards get a floor, the log keeps one
    expect(css).toMatch(/\.brain-chat\.brain-asks \.session-prompts \{ min-height: 8rem; \}/)
    expect(css).not.toMatch(/:has\(\.session-prompts:not\(:empty\)\)/) // NeedsYou always draws its card: that never told
  })

  it('a phone header keeps its ways in one row; a long count wraps inside its button', () => {
    const phone = css.slice(css.indexOf('@media (max-width: 767px) { /* the top bar has two lines'))
    expect(phone).toMatch(/main \.brain-links \{[^}]*flex-wrap: nowrap;/) // `main`: a plain `.brain-links` loses to app.css's `.actions` (fourth review)
    expect(phone).toMatch(/\.brain-links button \{[^}]*white-space: normal;/)
  })
})

describe('a Needs me item for a question brings its card into view in the cards area', () => {
  it('scrolls the cards area itself to the card, then that area into view', async () => {
    Element.prototype.scrollIntoView = vi.fn()
    await show(brain({ questions: asked(question({ id: 'Q1' }), question({ id: 'Q2', since: minutesAgo(1) })) }))
    const area = chat().querySelector('.session-prompts')
    const card = [...area.querySelectorAll('.brain-question')].at(-1)
    area.getBoundingClientRect = () => ({ top: 400, bottom: 520 })
    card.getBoundingClientRect = () => ({ top: 700, bottom: 900 })
    area.scrollTop = 0
    await act(async () => fireEvent.click(screen.getByRole('region', { name: 'Needs me' }).querySelectorAll('li button')[1])) // the items stand in the order of the cards
    expect(area.scrollTop).toBe(300) // the card's top at the area's top
    expect(Element.prototype.scrollIntoView.mock.contexts).toContain(area)
    expect(card).toHaveFocus()
  })

  it('the area keeps clear of the top bar when the page brings it in (rig: it went under the bar)', () => {
    expect(css).toMatch(/\.brain-chat \.session-prompts, \.brain-confirm h2[^{]*\{ scroll-margin-top: calc\(var\(--header-height\) \+ var\(--space-5\)\); \}/)
    expect(css).toMatch(/\.brain-chat \.session-prompts, \.brain-confirm h2[^{]*\{ scroll-margin-top: 8\.5rem; \}/)
  })
})

describe('what the box says before it sends', () => {
  it.each([
    ['the brain is paused', { config: { ...brain().config, state: 'off' } }, 'The brain is paused: a request waits until you press Resume.'],
    ['no chat runs', {}, 'The brain chat is not running: a request waits until it starts.'],
  ])('%s', async (_, over, line) => {
    await show(brain(over))
    expect(chat().querySelector('.composer')).toHaveTextContent(line)
  })

  it('says nothing more while the brain is on and its chat runs', async () => {
    await show(brain({ chat_runs: true }))
    expect(chat().querySelector('.composer')).not.toHaveTextContent('waits until')
  })
})

describe('the UX scan rows', () => {
  it('UX-21: one name for the waiting list, and the on/off state once', async () => {
    await show(brain({ questions: asked(question()) }))
    expect(screen.queryByRole('heading', { name: /^Needs you/ })).toBeNull()
    expect(screen.getByRole('heading', { name: /^Questions/ })).toBeInTheDocument()
    expect(screen.getByRole('heading', { name: 'Needs me' })).toBeInTheDocument()
    expect(screen.getAllByText(/^Brain: ON$/)).toHaveLength(1)
  })

  it('UX-07: not set up names the install step', async () => {
    const none = { status: 'missing' }
    vi.stubGlobal('fetch', vi.fn(async () => reply({ folder: 'missing', config: none, loop: none, checkpoint: none, restarts: none })))
    render(<BrainView />)
    const card = (await screen.findByRole('heading', { name: 'easy-brain is not set up' })).closest('section')
    expect(card).toHaveTextContent('cargo install --path . --locked')
    expect(card).toHaveTextContent('easy-brain init')
  })

  it('UX-22: the Window column of the restarts keeps its name on one line', () => {
    expect(css).toMatch(/\.brain-restarts tbody th \{[^}]*white-space: nowrap/)
  })

  it('UX-25: the read time is said as on Changes', async () => {
    const now = vi.spyOn(Date, 'now').mockReturnValue(Date.parse('2026-12-03T03:00:00Z'))
    await show()
    expect(screen.getByText(`Read at ${new Date(now()).toLocaleTimeString()}`)).toBeInTheDocument()
  })
})

// T187 (owner 2026-12-19): one timeline by time, a Thinking line, Follow up on a done request. Q1 (owner 2026-12-20): a follow-up is one new
// request whose text starts with the fixed line `Follow-up to <R-id>: "<first 120 characters of the earlier request>"`.
describe('T187: the chat is one timeline by time', () => {
  const items = () => [...within(chat()).getByRole('log').querySelectorAll('[data-item]')].map((li) => li.dataset.item)
  const item = (name) => within(chat()).getByRole('log').querySelector(`[data-item="${name}"]`)

  it('lists requests, their answers, questions, their answers and the last loop turn and report, oldest at the top, each with its time', async () => {
    await show(brain({
      requests: listed(request({ id: 'R1', at: minutesAgo(30), state: 'done', answer: 'Started T40', taken_at: minutesAgo(29), done_at: minutesAgo(10) })),
      questions: asked(question({ since: minutesAgo(20), state: 'answered', answer: 'Wait', answered_at: minutesAgo(5) })),
      loop: { status: 'ok', at: minutesAgo(3), stopped: false, running: 2, waiting: 0, last: 'kit: started T1' },
    }))
    expect(items()).toEqual(['report', 'request R1', 'question Q7', 'answer R1', 'answered Q7', 'loop'])
    expect(item('report')).toHaveTextContent('45 min ago')
    expect(item('report')).toHaveTextContent('kit: started T1')
    expect(item('question Q7')).toHaveTextContent('Merge T1 after review and verify?')
    expect(item('question Q7')).toHaveTextContent('20 min ago')
    expect(item('answer R1')).toHaveTextContent('Started T40')
    expect(item('answer R1')).toHaveTextContent('10 min ago')
    expect(item('answered Q7')).toHaveTextContent('Wait')
    expect(item('loop')).toHaveTextContent('kit: started T1')
    expect(item('loop')).toHaveTextContent('3 min ago')
  })

  it('an item with no time goes last and says so; two items at one time keep a request before its answer', async () => {
    const at = minutesAgo(8)
    await show(brain({
      requests: listed(
        request({ id: 'R2', at: minutesAgo(6), state: 'done', answer: 'old file', done_at: null }),
        request({ id: 'R1', at, state: 'done', answer: 'fast', done_at: at }),
      ),
      checkpoint: { status: 'missing' },
    }))
    expect(items()).toEqual(['request R1', 'answer R1', 'request R2', 'loop', 'answer R2'])
    expect(item('answer R2')).toHaveTextContent('time not known')
  })

  it('an open question stands in the timeline and its card with the options stays above the box', async () => {
    await show(brain({ questions: asked(question({ since: minutesAgo(1) })) }))
    expect(item('question Q7')).toHaveTextContent('Answer it below')
    expect(within(item('question Q7')).queryAllByRole('button')).toEqual([])
    expect(within(chat().querySelector('.session-prompts')).getByRole('listitem', { name: /^Q7 / })).toBeInTheDocument()
  })
})

describe('T187: a request the brain has taken shows a Thinking line', () => {
  it('says since when, and goes when the answer comes', async () => {
    const taken = minutesAgo(4)
    const f = await show(brain({ chat_runs: true, requests: listed(request({ id: 'R8', state: 'taken', taken_at: taken })) }))
    const line = within(chat()).getByText(/^Thinking…/)
    expect(line).toHaveTextContent(`Thinking… since ${localTime(taken)}`)
    expect(line.closest('[data-item]').dataset.item).toBe('request R8')
    f.mockResolvedValue(reply(brain({ chat_runs: true, requests: listed(request({ id: 'R8', state: 'done', taken_at: taken, done_at: minutesAgo(1), answer: 'Done: T40 started' })) })))
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Refresh' })))
    expect(within(chat()).queryByText(/^Thinking…/)).toBeNull()
    expect(within(chat()).getByText('Done: T40 started')).toBeInTheDocument()
  })

  it.each([
    ['taken', { taken_at: minutesAgo(4) }],
    ['sent', {}],
  ])('with no brain chat running a %s request says it waits for the brain chat, and no Thinking line', async (state, over) => {
    await show(brain({ chat_runs: false, requests: listed(request({ state, ...over })) }))
    expect(within(chat()).queryByText(/^Thinking…/)).toBeNull()
    expect(within(chat()).getByRole('log')).toHaveTextContent('Waits for the brain chat')
  })

  it('a done request and one whose chat is not known show no Thinking line', async () => {
    await show(brain({ chat_runs: true, requests: listed(request({ state: 'done', answer: 'ok', done_at: minutesAgo(1) })) }))
    expect(within(chat()).queryByText(/^Thinking…/)).toBeNull()
  })
})

describe('T187: Follow up on a done request', () => {
  const posts = (f) => f.mock.calls.filter(([, o]) => o?.method === 'POST').map(([path, o]) => [path, JSON.parse(o.body)])
  const serve = async (list) => {
    const f = vi.fn(async (path, options) => (options?.method === 'POST' ? reply({ id: 'R9' }) : reply(brain({ requests: listed(...list) }))))
    vi.stubGlobal('fetch', f)
    render(<BrainView />)
    await screen.findByRole('region', { name: 'Brain' })
    return f
  }

  it('opens the box with the request quoted, and Send makes one request that starts with the fixed line', async () => {
    const f = await serve([request({ state: 'done', answer: 'Started', done_at: minutesAgo(1) })])
    await act(async () => fireEvent.click(within(chat()).getByRole('button', { name: 'Follow up on R7' })))
    expect(box()).toHaveFocus()
    expect(chat().querySelector('.composer')).toHaveTextContent('Follow-up to R7: "Start T40"')
    fireEvent.change(box(), { target: { value: 'and T41 after it?' } })
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Send' })))
    expect(posts(f)).toEqual([['/api/brain/request', { text: 'Follow-up to R7: "Start T40"\nand T41 after it?', confirmed: true }]])
    expect(chat().querySelector('.composer')).not.toHaveTextContent('Follow-up to R7')
    expect(f.mock.calls.some(([path]) => String(path).includes('/api/brain/chat'))).toBe(false) // never starts the brain chat
  })

  it('quotes the first 120 characters on one line', async () => {
    const long = `${'a'.repeat(100)}\n${'b'.repeat(50)}`
    const f = await serve([request({ text: long, state: 'done', answer: 'ok', done_at: minutesAgo(1) })])
    await act(async () => fireEvent.click(within(chat()).getByRole('button', { name: 'Follow up on R7' })))
    fireEvent.change(box(), { target: { value: 'more' } })
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Send' })))
    expect(posts(f)[0][1].text).toBe(`Follow-up to R7: "${'a'.repeat(100)} ${'b'.repeat(19)}"\nmore`)
  })

  it('can be taken back, and the typed text stays', async () => {
    const f = await serve([request({ state: 'done', answer: 'ok', done_at: minutesAgo(1) })])
    await act(async () => fireEvent.click(within(chat()).getByRole('button', { name: 'Follow up on R7' })))
    fireEvent.change(box(), { target: { value: 'plain' } })
    await act(async () => fireEvent.click(within(chat()).getByRole('button', { name: 'No follow-up' })))
    expect(chat().querySelector('.composer')).not.toHaveTextContent('Follow-up to')
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Send' })))
    expect(posts(f)[0][1].text).toBe('plain')
  })

  it('a request that is not done, or whose text is hidden, has no Follow up', async () => {
    await serve([
      request({ id: 'R9', state: 'taken' }),
      request({ id: 'R8', state: 'sent' }),
      request({ text: { hidden: true }, state: 'done', answer: 'ok', done_at: minutesAgo(1) }),
    ])
    expect(within(chat()).queryAllByRole('button', { name: /^Follow up/ })).toEqual([])
  })
})
