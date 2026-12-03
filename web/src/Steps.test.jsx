import { act, fireEvent, render, screen, within } from '@testing-library/react'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import LiveView from './LiveView.jsx'
import Conversation, { AGENTS_POLL_MS } from './SubAgents.jsx'
import { TRANSCRIPT_POLL_MS } from './Transcript.jsx'
import { FakeEventSource, entryAssistant, entrySkipped, entryTool, entryUser, liveRow, page, snapshot, stream } from './test/liveStream.js'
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
