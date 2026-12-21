import { fireEvent, render, screen, within } from '@testing-library/react'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { LiveContext } from './LiveView.jsx'
import TodayView, { brainSummary, fiveHour, waitsForYou } from './TodayView.jsx'
import { accountsStatus, fakeFetch, firstRun } from './test/fixtures.js'

// T188: Today, the start page of the approved prototype.
const NOW = Date.parse('2026-10-29T10:00:00Z')
beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date'] })
  vi.setSystemTime(NOW)
  window.location.hash = '#secret-token'
})
afterEach(() => {
  vi.useRealTimers()
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

const session = (id, over = {}) => ({ session_id: id, project: 'easy-kit', name: '', last_ts: new Date(NOW - 30_000).toISOString(), attention: [], pending: null, feed: [], ...over })
const waiting = (id, question, over = {}) => session(id, { attention: [{ state: 'waiting', questions: [question] }], ...over })
const liveOf = (...list) => ({ loaded: true, link: 'open', state: { sessions: Object.fromEntries(list.map((s) => [s.session_id, s])), windowS: 300, lastId: 0 } })

const brainData = (open = 1, state = 'on') => ({
  folder: 'ok',
  config: { status: 'ok', state },
  questions: { status: 'ok', list: [...Array(open)].map((_, i) => ({ id: `q${i}`, state: 'open' })).concat([{ id: 'done', state: 'answered' }, { id: 'secret', state: 'open', hidden: true }]) },
})
const withBrain = (brain) => {
  const base = fakeFetch()
  const fn = async (url, init) => (String(url).startsWith('/api/brain') ? { ok: true, status: 200, json: async () => brain } : base(url, init))
  return fn
}

function show(live, props = {}) {
  return render(
    <LiveContext.Provider value={live}>
      <TodayView steps={firstRun.steps} accounts={accountsStatus.accounts} {...props} />
    </LiveContext.Provider>,
  )
}

it('pure parts: a waiting state or a bridge prompt waits for you; the brain counts open, shown questions; the 5 h figure is the highest fresh one', () => {
  expect(waitsForYou(session('a'))).toBe(false)
  expect(waitsForYou(waiting('a', 'Go?'))).toBe(true)
  expect(waitsForYou(session('a', { pending: { id: 'p', kind: 'permission' } }))).toBe(true)
  expect(brainSummary(brainData(2, 'off'))).toEqual({ open: 2, paused: true })
  expect(brainSummary({ folder: 'missing' })).toBeNull()
  expect(fiveHour(accountsStatus.accounts)).toBe(92)
  expect(fiveHour([])).toBeNull()
})

it('nothing waits: All clear, the line of counts and six tiles that open their pages', async () => {
  vi.stubGlobal('fetch', withBrain(brainData(0)))
  const go = vi.fn()
  show(liveOf(session('s1'), session('s2')), { go })
  expect(screen.getByRole('heading', { level: 1, name: 'Today' })).toBeInTheDocument()
  expect(screen.getByRole('heading', { name: 'All clear' })).toBeInTheDocument()
  expect(screen.getByText('Nothing waits for you. Sessions and the brain run on their own.')).toBeInTheDocument()
  expect(await screen.findByText('2 running · 0 need you · 5h limit 92% · brain on')).toBeInTheDocument()
  const tiles = within(screen.getByRole('region', { name: 'What you can do here' })).getAllByRole('button')
  expect(tiles).toHaveLength(6)
  fireEvent.click(screen.getByRole('button', { name: /^Check usage and limits/ }))
  expect(go).toHaveBeenLastCalledWith('usage', 'overview')
  fireEvent.click(screen.getByRole('button', { name: /^Set up and settings/ }))
  expect(go).toHaveBeenLastCalledWith('setup', 'start')
  fireEvent.click(screen.getByRole('button', { name: /^Follow the kit work/ }))
  expect(go).toHaveBeenLastCalledWith('kit', 'board')
})

it('a waiting session comes first: its question, Open session opens it, and the rest is counted', async () => {
  vi.stubGlobal('fetch', withBrain(brainData(1)))
  const onOpenSession = vi.fn()
  const go = vi.fn()
  show(liveOf(waiting('old', 'Older question?', { last_ts: new Date(NOW - 90_000).toISOString() }), waiting('new', 'Run the migration?')), { onOpenSession, go })
  const first = screen.getByRole('region', { name: 'Do this first' })
  expect(within(first).getByText('Run the migration?')).toBeInTheDocument()
  expect(within(first).queryByText('Older question?')).not.toBeInTheDocument()
  fireEvent.click(within(first).getByRole('button', { name: 'Open session →' }))
  expect(onOpenSession).toHaveBeenCalledWith('new')
  fireEvent.click(await within(first).findByRole('button', { name: '2 more need you →' }))
  expect(go).toHaveBeenCalledWith('sessions')
})

it('only the brain asks: Answer the brain opens the Brain page, and the count goes to the badge', async () => {
  vi.stubGlobal('fetch', withBrain(brainData(2)))
  const go = vi.fn()
  const onBrain = vi.fn()
  show(liveOf(session('s1')), { go, onBrain })
  fireEvent.click(await screen.findByRole('button', { name: 'Answer the brain' }))
  expect(go).toHaveBeenCalledWith('brain')
  expect(screen.getByText('2 questions wait for your answer.')).toBeInTheDocument()
  expect(onBrain).toHaveBeenCalledWith({ open: 2, paused: false })
})

it('before the first snapshot the counts are unknown, not 0; without easy-brain the brain part is left out', async () => {
  vi.stubGlobal('fetch', fakeFetch()) // /api/brain answers 404
  show({ loaded: false, link: 'connecting', state: { sessions: {}, windowS: 300 } })
  expect(screen.getByText('Reading the live sessions…')).toBeInTheDocument()
  expect(await screen.findByText('not set up')).toBeInTheDocument()
  expect(screen.getByText('… running · … need you · 5h limit 92%')).toBeInTheDocument()
})

it('Start a session asks for a new session sheet', () => {
  vi.stubGlobal('fetch', fakeFetch())
  const onNewSession = vi.fn()
  show(liveOf(), { onNewSession })
  fireEvent.click(screen.getByRole('button', { name: /^Start a session/ }))
  expect(onNewSession).toHaveBeenCalled()
})

// T193 review P2-1: with Labs off Today names no hidden page (Sessions, Brain, Kit, Scheduled jobs); a waiting session still shows and opens.
const HIDDEN = /Sessions|Brain|brain|Kit|kit|scheduled/

it('Labs off, nothing waits: only the Usage and Setup tiles, and no text names a hidden page', async () => {
  vi.stubGlobal('fetch', withBrain(brainData(1)))
  const { container } = show(liveOf(session('s1')), { labs: false })
  expect(screen.getByText('Nothing waits for you.')).toBeInTheDocument()
  const tiles = within(screen.getByRole('region', { name: 'What you can do here' })).getAllByRole('button')
  expect(tiles.map((t) => t.textContent)).toEqual([expect.stringMatching(/^Check usage and limits/), expect.stringMatching(/^Set up and settings/)])
  expect(await screen.findByText('1 running · 0 need you · 5h limit 92%')).toBeInTheDocument() // no "brain on" and the brain's question is not counted
  expect(container.textContent).not.toMatch(HIDDEN)
})

it('Labs off, a session waits: its row stays and opens it; the brain question and the hidden-page buttons are not drawn', async () => {
  vi.stubGlobal('fetch', withBrain(brainData(2)))
  const onOpenSession = vi.fn()
  const go = vi.fn()
  show(liveOf(waiting('w1', 'Run the migration?')), { labs: false, onOpenSession, go })
  expect(screen.getByText('Run the migration?')).toBeInTheDocument()
  fireEvent.click(screen.getByRole('button', { name: 'Open session →' }))
  expect(onOpenSession).toHaveBeenCalledWith('w1')
  expect(screen.queryByRole('button', { name: /more need/ })).toBeNull()
  expect(screen.queryByRole('button', { name: 'Answer the brain' })).toBeNull()
})

it('Labs off, only the brain asks: nothing is drawn to answer, and Today says All clear', async () => {
  vi.stubGlobal('fetch', withBrain(brainData(1)))
  show(liveOf(session('s1')), { labs: false })
  await screen.findByText(/0 need you/)
  expect(screen.getByRole('heading', { name: 'All clear' })).toBeInTheDocument()
  expect(screen.queryByRole('button', { name: 'Answer the brain' })).toBeNull()
})

it('T195: a session that a running session started is not one more running session; one whose parent is quiet or gone is', async () => {
  vi.stubGlobal('fetch', withBrain(brainData(0)))
  const quiet = new Date(NOW - 600_000).toISOString()
  show(liveOf(session('mum'), session('kid', { parent: 'mum' }), session('still', { last_ts: quiet }), session('kid2', { parent: 'still' }), session('kid3', { parent: 'gone' })))
  expect(await screen.findByText('3 running · 0 need you · 5h limit 92% · brain on')).toBeInTheDocument()
})
