import { act, fireEvent, render, screen, within } from '@testing-library/react'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import LiveView from './LiveView.jsx'
import Conversation, { AGENTS_POLL_MS } from './SubAgents.jsx'
import { TRANSCRIPT_POLL_MS } from './Transcript.jsx'
import { FakeEventSource, entryAssistant, entryAuto, entryNote, entryReply, entrySkipped, entryTool, entryUser, liveRow, page, snapshot, stream } from './test/liveStream.js'
import { appServer, appSession, tool as appTool } from './test/appSessions.js'

// The steps of a conversation in plain words (T152, FR-152), on the page: closed lines, groups, the running state, sub-agent cards. All data is made up.
const SID = 'aaaaaaaa-1111-2222'
const json = (o) => JSON.stringify(o, null, 2)
const read = (id, path, over = {}) => entryTool(id, { name: 'Read', label: null, input: json({ file_path: path }), result: `text of ${path}`, ...over })
const bash = (id, command, over = {}) => entryTool(id, { label: command.split(' ')[0], input: command, result: `out of ${command}`, ...over })
const agentCall = (id, over = {}) => entryTool(id, { name: 'Agent', label: 'code-reviewer', input: json({ description: 'private words', subagent_type: 'code-reviewer' }), result: null, ...over })
const listed = (id, call, over = {}) => ({ id, type: 'code-reviewer', parent_call: call, depth: 1, finished: false, size: 1, modified: 'x', ...over })

/** Both routes. `pages`: answers of the main thread in order (the last repeats) or a function of the query; `agents()`: the listed sub-agents; `logs`: their logs. */
function install({ pages, agents = () => [], logs = {} }) {
  let reads = 0
  vi.stubGlobal('fetch', async (url) => {
    const u = new URL(String(url), 'http://127.0.0.1')
    const ok = (body) => ({ ok: true, status: 200, json: async () => body })
    if (u.pathname.endsWith('/agents')) return ok({ agents: agents(), total: agents().length })
    if (!u.pathname.endsWith('/transcript')) return { ok: false, status: 404, json: async () => ({ error: 'no such route' }) }
    if (u.searchParams.has('agent')) return ok(logs[u.searchParams.get('agent')])
    if (typeof pages === 'function') return ok(pages(u.searchParams))
    return ok(pages[Math.min(reads++, pages.length - 1)])
  })
}
const settle = (ms = 0) =>
  act(async () => {
    await vi.advanceTimersByTimeAsync(ms)
  })
const log = () => screen.getByRole('log', { name: 'Conversation' })
const folds = () => [...log().querySelectorAll('button[aria-expanded]')]
/** Every closed or open line in words, as a reader sees them. */
const lines = () => folds().map((b) => b.textContent)
const fold = (words) => folds().find((b) => b.textContent === words)
const press = (words) => fireEvent.click(fold(words))

/** A conversation by itself; `props` as the panels give them. */
async function show(server, props = {}) {
  install(server)
  const view = render(<Conversation key={SID} sessionId={SID} {...props} />)
  await settle()
  return view
}
/** One terminal session in Live with its panel open; `send(over)` is the next snapshot of it. */
async function live(server, over = {}) {
  install(server)
  render(<LiveView />)
  stream().emit('snapshot', snapshot([liveRow(SID, over)]))
  fireEvent.click(document.getElementById(`live-row-${SID}`))
  await settle()
  return (next) => stream().emit('snapshot', snapshot(next === null ? [] : [liveRow(SID, next)]))
}

beforeEach(() => {
  window.location.hash = '#secret-token'
  window.localStorage.clear()
  FakeEventSource.instances = []
  vi.stubGlobal('EventSource', FakeEventSource)
  vi.useFakeTimers()
})
afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
})

describe('one step', () => {
  it('is one closed line in words; a click opens its tool name, input and result, and closes them', async () => {
    await show({ pages: [page([bash('t1', 'git status --short')])] })
    expect(lines()).toEqual(['Ran git'])
    const button = fold('Ran git')
    expect(button).toHaveAttribute('aria-expanded', 'false')
    expect(button.tagName).toBe('BUTTON') // Enter and Space are the browser's own
    expect(log()).not.toHaveTextContent('status --short')
    fireEvent.click(button)
    expect(button).toHaveAttribute('aria-expanded', 'true')
    expect(within(log()).getByText('Bash · git')).toBeInTheDocument()
    expect(within(log()).getByLabelText('Input of Bash · git').textContent).toBe('git status --short')
    expect(within(log()).getByLabelText('Result of Bash · git')).toHaveTextContent('out of git status --short')
    fireEvent.click(button)
    expect(log()).not.toHaveTextContent('status --short')
  })

  it('shows nothing more of an input than the first word of a command and a file\'s name, in the whole page, attributes included', async () => {
    const secret = bash('t1', 'TOKEN=abc123 curl -H "x: secret" https://example.com', { label: 'curl', result: 'answer-private' })
    const entries = [
      secret,
      entryAssistant('between'),
      secret && bash('t2', 'TOKEN=abc123 curl -H "x: secret"', { label: 'curl' }),
      read('t3', '/home/private-folder/cart.js', { result: 'answer-private' }),
      entryAssistant('between'),
      bash('t4', 'TOKEN=abc123 x secret', { label: null, is_error: true }),
      bash('t5', 'TOKEN=abc123 npm secret', { label: 'npm', result: null }),
      entryTool('t6', { name: 'Grep', label: null, input: json({ pattern: 'secret' }), is_error: true }),
      agentCall('t7', { input: json({ description: 'secret', prompt: 'abc123' }) }),
    ]
    await live({ pages: [page(entries)], agents: () => [listed('a1', 't7')] }, { proc: { busy: true } })
    expect(lines()).toEqual(['Ran curl', 'Ran 1 command, read 1 file', 'Ran a command failed', 'Running npm', 'Searched failed', 'Sub-agent: code-reviewer running'])
    const html = document.documentElement.outerHTML
    for (const word of ['abc123', 'secret', 'private']) expect(html).not.toContain(word)
    press('Ran 1 command, read 1 file') // the group opened: still closed lines
    expect(lines().slice(1, 4)).toEqual(['Ran 1 command, read 1 file', 'Ran curl', 'Read cart.js'])
    for (const word of ['abc123', 'secret', 'private']) expect(document.documentElement.outerHTML).not.toContain(word)
  })

  it('a file name with HTML in it, very long and with a right-to-left code, is text inside its own cut box', async () => {
    const name = `‮<img src=x onerror="window.__pwned=1">${'n'.repeat(5000)}`
    await show({ pages: [page([read('t1', `/a/${name}`)])] })
    const shown = log().querySelector('.turn-name')
    expect(shown.textContent).toBe(name)
    expect(shown.children).toHaveLength(0)
    expect(log().querySelector('img')).toBeNull()
    expect(window.__pwned).toBeUndefined()
  })

  it('a failed step says "failed" in words', async () => {
    await show({ pages: [page([bash('t1', 'npm test', { is_error: true })])] })
    expect(within(fold('Ran npm failed')).getByText('failed')).not.toHaveClass('sr-only')
  })
})

describe('a step with no result', () => {
  const open = { pages: [page([bash('t1', 'npm test', { result: null })])] }

  it('runs only while its session works', async () => {
    const send = await live(open, { proc: { busy: true } })
    expect(lines()).toEqual(['Running npm'])
    expect(log().querySelector('.spinner')).not.toBeNull()
    press('Running npm')
    expect(within(log()).getByText('No result yet.')).toBeInTheDocument()
    for (const over of [
      { proc: { busy: false } },
      { proc: null },
      { proc: { busy: true }, pending_answer: { id: 'p1', kind: 'permission', tool: 'Bash', input: 'ls', complete: true } },
      { proc: { busy: true }, pending_reply: { id: 'r1', until: Date.now() / 1000 + 600, last: 'x' } },
      { proc: { busy: true }, attention: [{ state: 'waiting' }] },
      { proc: { busy: true }, attention: [{ state: 'your_turn' }] },
      null, // it left the list
    ]) {
      send(over)
      expect(lines(), JSON.stringify(over)).toEqual(['Ran npm no result'])
      expect(log().querySelector('.spinner')).toBeNull()
      expect(within(log()).queryByText('Claude is working')).toBeNull()
      expect(within(log()).getByText('No result.')).toBeInTheDocument()
      send({ proc: { busy: true } })
      expect(lines()).toEqual(['Running npm'])
      expect(within(log()).getByText('Claude is working')).toBeInTheDocument()
    }
  })

  it('says "no result" in a past session', async () => {
    await show(open)
    expect(lines()).toEqual(['Ran npm no result'])
    expect(within(log()).queryByText('Claude is working')).toBeNull()
  })

  it.each([['working', true], ['waiting', false], ['idle', false], ['stopping', false], ['ended', false]])('an app session that is %s', async (state, works) => {
    const apps = appServer({ sessions: [appSession({ session_id: SID, state })] })
    install(open)
    const routes = globalThis.fetch
    vi.stubGlobal('fetch', async (url, init) => (/\/(transcript|agents)(\?|$)/.test(String(url)) ? routes(url, init) : apps(url, init)))
    render(<LiveView appSessions />)
    stream().emit('snapshot', snapshot([]))
    await settle()
    fireEvent.click(document.querySelector('.live-row'))
    await settle()
    expect(lines()).toEqual([works ? 'Running npm' : 'Ran npm no result'])
    expect(within(log()).queryAllByText('Claude is working')).toHaveLength(works ? 1 : 0)
  })

  it('the steps an app session shows before its id is known use the same words', async () => {
    vi.stubGlobal('fetch', appServer({ sessions: [appSession({ session_id: null, state: 'working', items: [appTool('Bash', 'npm', 'ok'), appTool('Read', null, 'error'), appTool('Grep', null, 'running')] })] }))
    render(<LiveView appSessions />)
    stream().emit('snapshot', snapshot([]))
    await settle()
    fireEvent.click(document.querySelector('.live-row'))
    await settle()
    expect([...log().children].map((li) => li.textContent)).toEqual(['Ran npm', 'Read a file failed', 'Running: search', 'Claude is working'])
  })

  it('"Claude is working" is the last line', async () => {
    await live({ pages: [page([entryUser('go'), bash('t1', 'ls')])] }, { proc: { busy: true } })
    expect(log().lastElementChild).toHaveTextContent('Claude is working')
  })
})

describe('a group', () => {
  it('two or more finished steps are one line, which opens to closed lines, which open by themselves', async () => {
    await show({ pages: [page([read('t1', '/a/b/cart.js'), read('t2', '/a/c.js'), read('t3', '/a/b/cart.js'), bash('t4', 'git status')])] })
    expect(lines()).toEqual(['Read 2 files, ran 1 command'])
    press('Read 2 files, ran 1 command')
    expect(lines()).toEqual(['Read 2 files, ran 1 command', 'Read cart.js', 'Read c.js', 'Read cart.js', 'Ran git'])
    expect(folds().map((b) => b.getAttribute('aria-expanded'))).toEqual(['true', 'false', 'false', 'false', 'false'])
    press('Read c.js')
    expect(log()).toHaveTextContent('text of /a/c.js')
    expect(log()).not.toHaveTextContent('text of /a/b/cart.js')
    press('Read 2 files, ran 1 command')
    expect(lines()).toEqual(['Read 2 files, ran 1 command'])
    expect(log()).not.toHaveTextContent('text of /a/c.js')
  })

  it('a failed step is never inside one', async () => {
    await show({ pages: [page([bash('t1', 'a'), bash('t2', 'b', { is_error: true }), bash('t3', 'c'), bash('t4', 'd')])] })
    expect(lines()).toEqual(['Ran a', 'Ran b failed', 'Ran 2 commands'])
  })

  it('other records between two steps do not part it, and show when it is open', async () => {
    await show({ pages: [page([bash('t1', 'a'), entrySkipped(3), bash('t2', 'b')])] })
    expect(lines()).toEqual(['Ran 2 commands'])
    expect(log()).not.toHaveTextContent('3 other records')
    press('Ran 2 commands')
    expect(log()).toHaveTextContent('3 other records')
  })

  it('a todo list between steps needs no click', async () => {
    const todo = entryTool('t2', { name: 'TodoWrite', label: null, input: json({ todos: [{ content: 'Write the test', status: 'pending' }] }) })
    await show({ pages: [page([bash('t0', 'z'), bash('t1', 'a'), todo, bash('t3', 'b')])] })
    expect(lines()).toEqual(['Ran 2 commands', 'Used TodoWrite', 'Ran b'])
    expect(within(log()).getByRole('list', { name: 'Todo list' })).toHaveTextContent('Write the test')
  })

  it('broken entries do not crash it: a result with no call, no name, an input that is no text', async () => {
    const orphan = { kind: 'tool', id: 'o1', orphan: true, name: null, label: null, input: null, result: 'late', is_error: false }
    await show({ pages: [page([orphan, { kind: 'tool', id: 'o2', name: 7, label: 9, input: { a: 1 }, result: { b: 2 } }, read('t1', 'x', { input: '{"file_path": "/a' })])] })
    expect(lines()).toEqual(['Used 2 tools, read 1 file'])
    press('Used 2 tools, read 1 file')
    expect(lines().slice(1)).toEqual(['result of an earlier call', 'Used a tool', 'Read a file'])
    for (const b of folds().slice(1)) fireEvent.click(b)
    expect(log()).toHaveTextContent('late')
  })

  it('2,000 steps are one line, and a refresh with no news leaves the same nodes', async () => {
    await show({ pages: [page(Array.from({ length: 2000 }, (_, i) => read(`t${i}`, `/a/${i}`))), page([])] })
    expect(lines()).toEqual(['Read 2000 files'])
    const before = [...log().querySelectorAll('*')]
    await settle(TRANSCRIPT_POLL_MS * 2)
    const after = [...log().querySelectorAll('*')]
    expect(after).toHaveLength(before.length)
    after.forEach((el, i) => expect(el).toBe(before[i]))
  })
})

describe('what the owner opened stays open', () => {
  it('a group, on a refresh that adds a step and after Load earlier, with the same button', async () => {
    const pages = (q) => {
      if (q.has('before')) return page([read('t0', '/a/zero.js')], { start: 0 })
      if (q.get('after') === '100') return page([read('t3', '/a/three.js')], { next: 200 })
      if (q.has('after')) return page([], { next: 200 })
      return page([read('t1', '/a/one.js'), read('t2', '/a/two.js')], { start: 50 })
    }
    await show({ pages })
    press('Read 2 files')
    press('Read one.js')
    const [group, one] = folds()
    const block = log().querySelector('.turn-pre')
    group.focus()
    await settle(TRANSCRIPT_POLL_MS)
    expect(lines()).toEqual(['Read 3 files', 'Read one.js', 'Read two.js', 'Read three.js'])
    fireEvent.click(screen.getByRole('button', { name: 'Load earlier' }))
    await settle()
    expect(lines()).toEqual(['Read 4 files', 'Read zero.js', 'Read one.js', 'Read two.js', 'Read three.js'])
    expect(fold('Read 4 files')).toBe(group)
    expect(group).toHaveFocus()
    expect(fold('Read one.js')).toBe(one)
    expect(one).toHaveAttribute('aria-expanded', 'true')
    expect(log().querySelector('.turn-pre')).toBe(block) // its scroll place and a selection in it stay
  })

  it('a running step, when its result comes and it joins the steps before it', async () => {
    const first = page([bash('t1', 'a'), bash('t2', 'b'), bash('t3', 'npm test', { result: null })])
    await live({ pages: [first, page([entryTool('t3', { name: null, label: null, input: null, orphan: true, result: 'all green' })]), page([])] }, { proc: { busy: true } })
    expect(lines()).toEqual(['Ran 2 commands', 'Running npm'])
    press('Running npm')
    const button = fold('Running npm')
    button.focus()
    await settle(TRANSCRIPT_POLL_MS)
    expect(lines()).toEqual(['Ran 3 commands', 'Ran a', 'Ran b', 'Ran npm'])
    expect(fold('Ran npm')).toBe(button)
    expect(button).toHaveFocus()
    expect(button).toHaveAttribute('aria-expanded', 'true')
    expect(log()).toHaveTextContent('all green')
    press('Ran 3 commands')
    expect(lines()).toEqual(['Ran 3 commands']) // and it can be closed again
  })

  it('a step that fails while the group before it is open', async () => {
    const first = page([bash('t1', 'a'), bash('t2', 'b'), bash('t3', 'npm test', { result: null })])
    await live({ pages: [first, page([entryTool('t3', { name: null, label: null, input: null, orphan: true, result: 'red', is_error: true })]), page([])] }, { proc: { busy: true } })
    press('Ran 2 commands')
    await settle(TRANSCRIPT_POLL_MS)
    expect(lines()).toEqual(['Ran 2 commands', 'Ran a', 'Ran b', 'Ran npm failed'])
  })

  it('a closed step with the focus that goes into a closed group gives the focus to the group', async () => {
    const first = page([bash('t1', 'a'), bash('t2', 'npm test', { result: null })])
    await live({ pages: [first, page([entryTool('t2', { result: 'done', label: 'npm', input: 'npm test' })]), page([])] }, { proc: { busy: true } })
    fold('Running npm').focus()
    await settle(TRANSCRIPT_POLL_MS)
    expect(lines()).toEqual(['Ran 2 commands'])
    expect(fold('Ran 2 commands')).toHaveFocus()
  })

  it('two steps that run at once, with their results in the other order', async () => {
    const result = (id, text) => entryTool(id, { name: null, label: null, input: null, orphan: true, result: text })
    await live(
      { pages: [page([bash('t1', 'a', { result: null }), bash('t2', 'b', { result: null })]), page([result('t2', 'two')]), page([result('t1', 'one')]), page([])] },
      { proc: { busy: true } },
    )
    expect(lines()).toEqual(['Running a', 'Running b'])
    await settle(TRANSCRIPT_POLL_MS)
    expect(lines()).toEqual(['Running a', 'Ran b'])
    await settle(TRANSCRIPT_POLL_MS)
    expect(lines()).toEqual(['Ran 2 commands'])
  })

  it('a line opened at the bottom is not scrolled away by the next entry', async () => {
    await live({ pages: [page([bash('t1', 'a')]), page([entryAssistant('next')]), page([])] }, { proc: { busy: true } })
    const el = log()
    let height = 400
    Object.defineProperties(el, { scrollHeight: { get: () => height, configurable: true }, clientHeight: { value: 400, configurable: true } })
    height = 900 // the opened line is longer than the log
    press('Ran a')
    el.scrollTop = 0
    await settle(TRANSCRIPT_POLL_MS)
    expect(log()).toHaveTextContent('next')
    expect(el.scrollTop).toBe(0)
  })
})

describe('a sub-agent\'s call is a card', () => {
  it('says its type and its state from the list, and opens its log; its input and result are one click away', async () => {
    let finished = false
    const server = { pages: [page([agentCall('t1')]), page([])], agents: () => [listed('a1', 't1', { finished })], logs: { a1: page([entryAssistant('sub says')]) } }
    await live(server, { proc: { busy: true } })
    const card = log().querySelector('.turn-agent')
    expect(card).toHaveTextContent('Sub-agent: code-reviewer')
    expect(within(card).getByText('running')).toBeInTheDocument()
    expect(card.querySelector('.spinner')).not.toBeNull()
    finished = true
    await settle(AGENTS_POLL_MS)
    expect(within(card).getByText('finished')).toBeInTheDocument()
    expect(card.querySelector('.spinner')).toBeNull()
    fireEvent.click(card.querySelector('[aria-expanded]'))
    expect(within(card).getByText('Agent · code-reviewer')).toBeInTheDocument()
    expect(card).toHaveTextContent('private words')
    fireEvent.click(within(card).getByRole('button', { name: 'Open log' }))
    await settle()
    expect(log()).toHaveTextContent('sub says')
  })

  it('not in the list: "state unknown" and no Open log; a failed call says failed', async () => {
    await show({ pages: [page([agentCall('t1'), agentCall('t2', { name: 'Task', label: null, is_error: true, result: 'no' })])] }, { working: true, live: true })
    expect(lines()).toEqual(['Sub-agent: code-reviewer state unknown', 'Sub-agent failed'])
    expect(within(log()).queryByRole('button', { name: 'Open log' })).toBeNull()
  })

  it('never runs in a past session', async () => {
    await show({ pages: [page([agentCall('t1')])], agents: () => [listed('a1', 't1')] })
    expect(lines()).toEqual(['Sub-agent: code-reviewer state unknown'])
    expect(within(log()).getByRole('button', { name: 'Open log' })).toBeInTheDocument()
  })

  it('in its log the steps run and "Claude is working" shows while that sub-agent runs, whatever the main thread does', async () => {
    let finished = false
    const logs = { a1: page([bash('s1', 'npm test', { result: null })]) }
    await live({ pages: [page([agentCall('t1')]), page([])], agents: () => [listed('a1', 't1', { finished })], logs }, { proc: { busy: false } })
    expect(within(log()).queryByText('Claude is working')).toBeNull()
    fireEvent.click(within(log()).getByRole('button', { name: 'Open log' }))
    await settle()
    expect(lines()).toEqual(['Running npm'])
    expect(within(log()).getByText('Claude is working')).toBeInTheDocument()
    finished = true
    await settle(AGENTS_POLL_MS)
    expect(lines()[0]).toBe('Ran npm no result')
    expect(within(log()).queryByText('Claude is working')).toBeNull()
  })
})

describe('automatic messages (T156)', () => {
  const autos = (from, n) => Array.from({ length: n }, (_, i) => entryAuto(`update ${from + i}`, { offset: (from + i) * 10 }))
  const shown = () => [...log().querySelectorAll('.turn-auto > .turn-text')].map((p) => p.textContent)
  const updates = (from, n) => autos(from, n).map((e) => e.text)

  it('in a row are one closed line with their number, other records not counted', async () => {
    await show({ pages: [page([...autos(1, 7), entrySkipped(3), ...autos(8, 5), entryAssistant('said'), ...autos(13, 1)])] })
    expect(lines()).toEqual(['12 automatic updates', '1 automatic update'])
    expect(log()).not.toHaveTextContent('update 3')
    expect(log()).not.toHaveTextContent('other records')
    const button = fold('12 automatic updates')
    expect(button.tagName).toBe('BUTTON') // Enter and Space are the browser's own
    expect(button).toHaveAttribute('aria-expanded', 'false')
    fireEvent.click(button)
    expect(button).toHaveAttribute('aria-expanded', 'true')
    expect(shown()).toEqual(updates(1, 12))
    expect(log()).toHaveTextContent('3 other records')
    fireEvent.click(button)
    expect(shown()).toEqual([])
  })

  it('stay open, with the focus, when messages join them and after Load earlier', async () => {
    let more = []
    await show({
      pages: (q) => {
        if (q.has('before')) return page(autos(7, 3), { start: 0 })
        return q.has('after') ? page(more, { next: 140 }) : page(autos(10, 2), { start: 100, next: 120 })
      },
    })
    const button = fold('2 automatic updates')
    button.focus()
    fireEvent.click(button)
    more = autos(12, 2)
    await settle(TRANSCRIPT_POLL_MS)
    more = []
    expect(lines()).toEqual(['4 automatic updates'])
    expect(shown()).toEqual(updates(10, 4))
    fireEvent.click(screen.getByRole('button', { name: 'Load earlier' }))
    await settle()
    expect(lines()).toEqual(['7 automatic updates'])
    expect(fold('7 automatic updates')).toBe(button)
    expect(button).toHaveAttribute('aria-expanded', 'true')
    expect(button).toHaveFocus()
    expect(shown()).toEqual(updates(7, 7))
  })

  it('stay closed when messages join them', async () => {
    await show({ pages: [page(autos(1, 1)), page(autos(2, 1)), page([])] })
    await settle(TRANSCRIPT_POLL_MS)
    expect(lines()).toEqual(['2 automatic updates'])
    expect(shown()).toEqual([])
  })

  it('are text as sent: never HTML, never Markdown, with the note when cut', async () => {
    const evil = '<img src=x onerror="window.__pwned=1">\n# no heading **bold** \\u{202e}'
    await show({ pages: [page([entryAuto(evil, { cut: true })])] })
    press('1 automatic update')
    expect(shown()).toEqual([evil])
    expect(log().querySelector('.turn-auto .turn-text').children).toHaveLength(0)
    expect(window.__pwned).toBeUndefined()
    expect(log()).toHaveTextContent('Cut at 16,000 characters')
  })

  it('part a line of steps', async () => {
    await show({ pages: [page([read('t1', '/a'), read('t2', '/b'), entryAuto('x'), read('t3', '/c'), read('t4', '/d')])] })
    expect(lines()).toEqual(['Read 2 files', '1 automatic update', 'Read 2 files'])
  })
})

describe('the brain chat: answers to automatic messages fold too (T161, FR-157)', () => {
  const said = () => [...log().querySelectorAll('.turn-assistant .turn-text')].map((d) => d.textContent)
  const turn = [entryAuto('tick 1', { offset: 10 }), entryAssistant('checked the board', { offset: 20 }), read('t1', '/a', { offset: 30 }), read('t2', '/b', { offset: 40 })]

  it('the answers of an automatic turn are in its closed line; the owner\'s turn after it is not (AC 2, 3)', async () => {
    await show({ pages: [page([...turn, entryUser('mine', { offset: 50 }), entryAssistant('answer to mine', { offset: 60 })])] }, { brain: true })
    expect(lines()).toEqual(['1 automatic update · 1 answer · 2 steps'])
    expect(said()).toEqual(['answer to mine'])
    expect(within(log()).getByText('mine')).toBeInTheDocument()
  })

  it('without `brain` the conversation draws as before (AC 1)', async () => {
    await show({ pages: [page([...turn, entryUser('mine'), entryAssistant('answer to mine')])] })
    expect(lines()).toEqual(['1 automatic update', 'Read 2 files'])
    expect(said()).toEqual(['checked the board', 'answer to mine'])
  })

  it('opened, it shows every message, answer and step in order, drawn as today; a step opens to its input (AC 7)', async () => {
    await show({ pages: [page([...turn, entryUser('mine'), entryAssistant('answer to mine')])] }, { brain: true })
    press('1 automatic update · 1 answer · 2 steps')
    expect(fold('1 automatic update · 1 answer · 2 steps')).toHaveAttribute('aria-expanded', 'true')
    expect(within(log()).getByText('tick 1')).toBeInTheDocument()
    expect(said()).toEqual(['checked the board', 'answer to mine'])
    expect(lines()).toEqual(['1 automatic update · 1 answer · 2 steps', 'Read 2 files'])
    press('Read 2 files')
    expect(lines()).toEqual(['1 automatic update · 1 answer · 2 steps', 'Read 2 files', 'Read a', 'Read b'])
    press('Read a')
    expect(within(log()).getByLabelText('Result of Read')).toHaveTextContent('text of /a')
    press('1 automatic update · 1 answer · 2 steps')
    expect(said()).toEqual(['answer to mine'])
  })

  it('the newest answer stays in view; when a newer one comes, it goes into its line (AC 4)', async () => {
    await show({ pages: [page([entryAuto('tick 1'), entryAssistant('first')]), page([entryAuto('tick 2'), entryAssistant('second')]), page([])] }, { brain: true })
    expect(lines()).toEqual(['1 automatic update'])
    expect(said()).toEqual(['first'])
    await settle(TRANSCRIPT_POLL_MS)
    expect(lines()).toEqual(['2 automatic updates · 1 answer'])
    expect(said()).toEqual(['second'])
  })

  it('a running step and "Claude is working" stay in view (AC 5)', async () => {
    await show({ pages: [page([entryAuto('tick'), entryAssistant('on it'), bash('t1', 'npm test', { result: null })])] }, { brain: true, working: true })
    expect(lines()).toEqual(['1 automatic update', 'Running npm'])
    expect(said()).toEqual(['on it'])
    expect(within(log()).getByText('Claude is working')).toBeInTheDocument()
  })

  it('stays open, with its focus, through the refresh, when entries join it and after Load earlier; nothing it showed is drawn anew (AC 8)', async () => {
    let more = []
    await show(
      {
        pages: (q) => {
          if (q.has('before')) return page([entryAuto('tick 0', { offset: 5 })], { start: 0 })
          return q.has('after') ? page(more, { next: 200 }) : page([entryAuto('tick 1', { offset: 10 }), entryAssistant('first', { offset: 20 })], { start: 10, next: 100 })
        },
      },
      { brain: true },
    )
    const button = fold('1 automatic update')
    button.focus()
    fireEvent.click(button)
    const first = within(log()).getByText('first').closest('li')
    more = [entryAuto('tick 2', { offset: 110 }), entryAssistant('second', { offset: 120 })]
    await settle(TRANSCRIPT_POLL_MS)
    more = []
    expect(lines()).toEqual(['2 automatic updates · 1 answer'])
    expect(button).toHaveAttribute('aria-expanded', 'true')
    expect(within(log()).getByText('first').closest('li')).toBe(first) // the old answer kept its place: the page does not jump
    expect(said()).toEqual(['first', 'second'])
    fireEvent.click(screen.getByRole('button', { name: 'Load earlier' }))
    await settle()
    expect(fold('3 automatic updates · 1 answer')).toBe(button)
    expect(button).toHaveAttribute('aria-expanded', 'true')
    expect(button).toHaveFocus()
    expect(within(log()).getByText('tick 0')).toBeInTheDocument()
  })

  it('a step that had the focus and goes into the closed line gives the focus to the line', async () => {
    let more = []
    await show({ pages: (q) => (q.has('after') ? page(more, { next: 200 }) : page([entryAuto('tick'), bash('t1', 'npm test', { result: null })], { next: 100 })) }, { brain: true, working: true })
    fold('Running npm').focus()
    more = [bash('t1', 'npm test', { result: 'ok' })]
    await settle(TRANSCRIPT_POLL_MS)
    expect(lines()).toEqual(['1 automatic update · 1 step'])
    expect(fold('1 automatic update · 1 step')).toHaveFocus()
  })

  it('a step that had the focus and joins a closed line inside an open turn gives the focus to that line, not to the turn', async () => {
    let more = []
    await show({ pages: (q) => (q.has('after') ? page(more, { next: 200 }) : page([entryAuto('tick'), read('t1', '/a'), bash('t2', 'npm test', { result: null })], { next: 100 })) }, { brain: true, working: true })
    press('1 automatic update · 1 step')
    fold('Running npm').focus()
    more = [bash('t2', 'npm test', { result: 'ok' })]
    await settle(TRANSCRIPT_POLL_MS)
    expect(lines()).toEqual(['1 automatic update · 2 steps', 'Read 1 file, ran 1 command'])
    expect(fold('Read 1 file, ran 1 command')).toHaveFocus()
  })

  it('a sub-agent\'s log of the brain chat draws as before (AC 1)', async () => {
    const logs = { a1: page([entryUser('do it'), entryAuto('report'), entryAssistant('checked'), entryAssistant('done')]) }
    await show({ pages: [page([entryAuto('tick'), agentCall('t1'), entryAssistant('waiting')])], agents: () => [listed('a1', 't1')], logs }, { brain: true })
    expect(lines()).toEqual(['1 automatic update · 1 step'])
    press('1 automatic update · 1 step')
    fireEvent.click(within(log()).getByRole('button', { name: 'Open log' }))
    await settle()
    expect(lines()).toEqual(['1 automatic update'])
    expect(said()).toEqual(['checked', 'done'])
  })
})

describe('who wrote a message (T156)', () => {
  const bubbles = () => [...log().querySelectorAll('.turn-user > .turn-text')].map((p) => p.textContent)

  it('a note is in full view under what is known of it, and is not the owner\'s', async () => {
    await show({ pages: [page([entryUser('mine'), entryReply('sent'), entryNote('<b>who</b> knows'), entryNote('lint failed', { hook: true })])] })
    const notes = [...log().querySelectorAll('.turn-note')]
    expect(notes.map((n) => [...n.children].map((c) => c.textContent))).toEqual([
      ['Not typed in this chat, or not known', '<b>who</b> knows'],
      ['Stop hook feedback', 'lint failed'],
    ])
    for (const n of notes) expect(n.querySelector('.turn-who')).not.toHaveClass('sr-only')
    expect(within(log()).getAllByText('You')).toHaveLength(1)
    expect(within(log()).getAllByText('Reply from the app')).toHaveLength(1)
  })

  it('a text queued while Claude worked that comes again as a record of its own is shown once, in either order', async () => {
    const typed = (text, id, offset) => entryUser(text, { id, offset })
    let more = [typed('typed early', 'u-1', 50), typed('part one', 'u-2', 60), typed('part two', 'u-2', 60)] // one record of two blocks
    await show({
      pages: (q) => {
        if (q.has('before')) return page([typed('part one', 'u-2', 1)], { start: 0 })
        return q.has('after') ? page(more) : page([typed('typed early', 'u-1', 10)], { start: 10 })
      },
    })
    await settle(TRANSCRIPT_POLL_MS)
    more = []
    expect(bubbles()).toEqual(['typed early', 'part one', 'part two'])
    fireEvent.click(screen.getByRole('button', { name: 'Load earlier' }))
    await settle()
    expect(bubbles()).toEqual(['typed early', 'part one', 'part two'])
  })

  it('the first message of a sub-agent\'s log is still its prompt', async () => {
    await show({ pages: [page([agentCall('t1')])], agents: () => [listed('a1', 't1')], logs: { a1: page([entryUser('do it'), entryAuto('report')]) } })
    fireEvent.click(within(log()).getByRole('button', { name: 'Open log' }))
    await settle()
    expect(within(log()).getByText('Prompt')).toBeInTheDocument()
    expect(lines()).toEqual(['1 automatic update'])
  })
})

describe('the look of the steps', () => {
  const css = readFileSync(resolve(process.cwd(), 'src/appsession.css'), 'utf8')
  const rule = (selector) => css.split('\n').find((l) => l.trim().startsWith(`${selector} {`)) ?? ''

  it('a name is cut by its line, in Plex Mono; the words are Inter', () => {
    for (const part of ['overflow: hidden', 'text-overflow: ellipsis', 'white-space: nowrap', 'font-family: var(--font-mono)']) expect(rule('.turn-name')).toContain(part)
    expect(rule('main button.turn-fold')).toContain('font-family: var(--font-sans)')
  })

  it('a touch screen of any width has 44 px lines and buttons', () => {
    expect(css).toMatch(/@media \(pointer: coarse\) \{ main button\.turn-fold, main button\.turn-open \{ min-height: 44px; \} \}/)
  })

  it('nothing moves with reduced motion, and the new rules hold no colour literal', () => {
    expect(css).toMatch(/@media \(prefers-reduced-motion: reduce\) \{ \.turn-dots i \{ animation: none; \} \}/)
    const steps = css.split('\n').filter((l) => /\.turn-(fold|name|words|icon|agent|dots|working|failed|step)/.test(l)).join('\n')
    expect(steps).not.toMatch(/#[0-9a-f]{3,8}\b|rgba?\(/i)
  })
})
