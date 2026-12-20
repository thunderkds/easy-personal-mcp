import { render, screen, waitFor, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import AgentsView from './AgentsView.jsx'
import BoardView from './BoardView.jsx'
import ChangesView from './ChangesView.jsx'
import FirstRun from './FirstRun.jsx'
import JobsView from './JobsView.jsx'
import KitView from './KitView.jsx'
import MemoryView from './MemoryView.jsx'
import SettingsView from './SettingsView.jsx'
import UsageView from './UsageView.jsx'
import WarningsPlanView from './WarningsPlanView.jsx'
import WatchView from './WatchView.jsx'
import WorkflowView from './WorkflowView.jsx'
import WorkspacesView from './WorkspacesView.jsx'
import { ToastProvider } from './Toast.jsx'
import { accountsStatus, breakdowns, fakeFetch } from './test/fixtures.js'

beforeEach(() => {
  window.location.hash = '#secret-token'
})
afterEach(() => vi.unstubAllGlobals())

// T188 slice C: a view hosted in the Usage, Kit and Setup pages gives its title as an h2 (the page has one h1) and stays the page's main.
const VIEWS = [
  ['Usage', (p) => <UsageView {...p} />],
  ['Watch', (p) => <WatchView {...p} />],
  ['Kit', (p) => <KitView {...p} />],
  ['Memory', (p) => <MemoryView {...p} />],
  ['Warnings and plan', (p) => <WarningsPlanView {...p} />],
  ['Board', (p) => <BoardView {...p} />],
  ['Changes', (p) => <ChangesView {...p} />],
  ['Workflow', (p) => <WorkflowView {...p} />],
  ['First run', (p) => <FirstRun steps={[]} {...p} />],
  ['Workspaces', (p) => <ToastProvider><WorkspacesView {...p} /></ToastProvider>],
  ['Agents', (p) => <ToastProvider><AgentsView {...p} /></ToastProvider>],
  ['Scheduled jobs', (p) => <JobsView {...p} />],
  ['Settings', (p) => <SettingsView {...p} />],
]

describe('nested (T188 slice C)', () => {
  beforeEach(() => vi.stubGlobal('fetch', vi.fn(() => new Promise(() => {}))))

  it.each(VIEWS)('%s: alone it is a main with an h1', (name, view) => {
    render(view({}))
    expect(screen.getByRole('heading', { level: 1, name })).toBeInTheDocument()
    expect(screen.getByRole('main')).toBeInTheDocument()
  })

  it.each(VIEWS)('%s: nested it is an h2 with the same text, still the page main', (name, view) => {
    render(view({ nested: true }))
    expect(screen.getByRole('heading', { level: 2, name })).toBeInTheDocument()
    expect(screen.queryByRole('heading', { level: 1 })).toBeNull()
    expect(screen.getByRole('main')).toBeInTheDocument()
  })

  it('a Watch part under another view is a region, so the page keeps one main', () => {
    render(
      <>
        <KitView nested />
        <WatchView section="effectiveness" nested />
      </>,
    )
    expect(screen.getAllByRole('main')).toHaveLength(1)
    expect(screen.getByRole('region', { name: 'Watch' })).toBeInTheDocument()
  })
})

const NONE = { workspace: '', account: '' }
const urls = (f) => f.calls.map((c) => c.url.split('?')[0])
const model = (key, messages, input, cacheRead) => ({
  ...breakdowns.model.groups[0],
  key,
  messages,
  input_tokens: input,
  cache_creation_input_tokens: 0,
  cache_read_input_tokens: cacheRead,
})

const T0 = 1_800_000_000
const machine = {
  interval_s: 60,
  latest: { t: T0, cpu_pct: 10, ram_used: 2 ** 30, ram_total: 2 ** 31, disk_used: 1, disk_total: 4, load1: 1, battery_pct: null, charging: null, claude_procs: 2 },
  samples: [{ t: T0, cpu_pct: 10, ram_used: 2 ** 30, ram_total: 2 ** 31, disk_used: 1, disk_total: 4, load1: 1, battery_pct: null, charging: null, claude_procs: 2 }],
}
const history = { interval_s: 60, accounts: [{ id: 1, label: 'Claude default', samples: [{ t: T0, five_h_pct: 42, seven_d_pct: 75 }] }] }
const effectiveness = { oldest_stored_day: null, retention_note: null, notes: [], tasks: [], unattributed: { tokens: 0, api_equivalent_cost: { usd: 0, unknown_price: false, abstained_models: [] }, sessions: 0, good_results: 0, tokens_per_good_result: null }, totals: {} }

function stubUsage(overrides = {}) {
  const base = fakeFetch(overrides)
  const answers = { '/api/machine': machine, '/api/limits/history': history, '/api/effectiveness': effectiveness }
  const f = vi.fn(async (url, init) => {
    const path = new URL(String(url), 'http://127.0.0.1').pathname
    f.calls.push({ url: String(url), init })
    if (answers[path]) return { ok: true, status: 200, json: async () => answers[path] }
    return base(url, init)
  })
  f.calls = []
  vi.stubGlobal('fetch', f)
  return f
}

describe('Usage sections (T188 slice C)', () => {
  it('overview: key figures, plan limits, machine, tokens by day and totals; nothing of the other sections is read', async () => {
    const f = stubUsage({ accounts: accountsStatus })
    render(<UsageView section="overview" nested scope={NONE} period="7" />)
    expect(await screen.findByRole('heading', { name: 'Totals' })).toBeInTheDocument()
    expect(screen.getByRole('heading', { name: 'Tokens by day' })).toBeInTheDocument()
    expect(await screen.findByRole('heading', { name: 'This machine, last 24 h' })).toBeInTheDocument()
    const limits = await screen.findByRole('region', { name: 'Plan limits' })
    // every confirmed account with a window: the name, the 5 h and 7 d bars with their reset
    expect((await within(limits).findAllByText('Claude default')).length).toBeGreaterThan(0)
    expect(within(limits).getAllByText('Claude personal').length).toBeGreaterThan(0)
    expect(within(limits).getAllByText(/^resets /).length).toBeGreaterThanOrEqual(4)
    expect(within(limits).getByText('Bars turn amber at 70%, red at 90%.')).toBeInTheDocument()
    // the 24 h history of the same accounts sits in the same card
    expect(await within(limits).findByRole('img', { name: /Claude default plan limits, last 24 hours/ })).toBeInTheDocument()
    expect(screen.getByRole('img', { name: /^CPU, last 24 hours/ })).toBeInTheDocument()
    expect(screen.getByText(/written to cache/i)).toBeInTheDocument()
    const read = urls(f)
    expect(read).toEqual(expect.arrayContaining(['/api/usage/summary', '/api/usage/breakdown', '/api/machine', '/api/limits/history', '/api/accounts']))
    expect(read).not.toContain('/api/usage/outliers')
    expect(read).not.toContain('/api/usage/sessions')
    expect(f.calls.filter((c) => /by=(model|project|tool)/.test(c.url))).toHaveLength(0)
  })

  it('overview: the period buttons and the note are on the view, and the period is the one given', async () => {
    stubUsage()
    const onPeriodChange = vi.fn()
    render(<UsageView section="overview" nested scope={NONE} period="30" onPeriodChange={onPeriodChange} />)
    const period = screen.getByRole('group', { name: 'Period' })
    expect(within(period).getByRole('button', { name: 'Last 30 days' })).toHaveAttribute('aria-pressed', 'true')
    expect(screen.getByRole('note')).toHaveTextContent(/only Claude Code sessions stored on this machine/i)
  })

  it('overview: a plan-limit bar is amber from 70% and red from 90%', async () => {
    stubUsage({ accounts: accountsStatus })
    render(<UsageView section="overview" nested scope={NONE} period="7" />)
    const limits = await screen.findByRole('region', { name: 'Plan limits' })
    await within(limits).findAllByText('Claude personal')
    const tones = [...limits.querySelectorAll('.limit')].map((el) => el.className)
    expect(tones.some((c) => c.includes('limit-red'))).toBe(true)
    expect(tones.some((c) => c.includes('limit-amber'))).toBe(true)
  })

  it('breakdown: by model with the lowest cache model, by project, by tool, you and agents; no totals', async () => {
    const f = stubUsage({
      breakdowns: { ...breakdowns, model: { ...breakdowns.model, groups: [model('claude-opus-5-5', 50, 100, 900), model('claude-haiku', 40, 900, 100)] } },
    })
    render(<UsageView section="breakdown" nested scope={NONE} period="7" />)
    expect(await screen.findByRole('heading', { name: 'By model' })).toBeInTheDocument()
    expect(screen.getByRole('heading', { name: 'By project' })).toBeInTheDocument()
    expect(screen.getByRole('heading', { name: 'By tool' })).toBeInTheDocument()
    expect(screen.getByRole('heading', { name: 'You and agents' })).toBeInTheDocument()
    expect(screen.getByText('Lowest: claude-haiku 10.0%')).toBeInTheDocument()
    expect(screen.queryByRole('heading', { name: 'Totals' })).toBeNull()
    expect(urls(f)).not.toContain('/api/usage/outliers')
    expect(urls(f)).not.toContain('/api/machine')
  })

  it('sessions: outlier sessions and the session timeline only', async () => {
    const f = stubUsage()
    render(<UsageView section="sessions" nested scope={NONE} period="7" />)
    expect(await screen.findByRole('heading', { name: 'Outlier sessions' })).toBeInTheDocument()
    expect(await screen.findByRole('heading', { name: /^Session timeline/ })).toBeInTheDocument()
    expect(screen.queryByRole('heading', { name: 'Totals' })).toBeNull()
    expect(f.calls.filter((c) => c.url.startsWith('/api/usage/breakdown'))).toHaveLength(0)
  })
})

describe('Watch sections (T188 slice C)', () => {
  it('effectiveness reads only /api/effectiveness', async () => {
    const f = stubUsage()
    render(<WatchView section="effectiveness" nested />)
    expect(await screen.findByRole('heading', { name: 'Effectiveness' })).toBeInTheDocument()
    await waitFor(() => expect(urls(f)).toEqual(['/api/effectiveness']))
    expect(screen.queryByRole('heading', { name: 'Machine' })).toBeNull()
  })

  it('machine reads only /api/machine', async () => {
    const f = stubUsage()
    render(<WatchView section="machine" nested />)
    expect(await screen.findByRole('img', { name: /^CPU, last 24 hours/ })).toBeInTheDocument()
    expect(urls(f)).toEqual(['/api/machine'])
  })
})
