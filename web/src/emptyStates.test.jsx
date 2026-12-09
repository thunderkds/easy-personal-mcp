import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { render as rtlRender, screen, fireEvent, waitFor, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import App from './App.jsx'
import AgentsView from './AgentsView.jsx'
import Empty from './Empty.jsx'
import { ToastProvider } from './Toast.jsx'
import { emptyBreakdown, emptyOutliers, emptySessions, emptySummary, fakeFetch, statusLine, workspaceOverrides } from './test/fixtures.js'

// T178: empty states that say what to do next, with a link or button (UX-07, 08, 09, 11, 12, 31). jsdom applies no CSS, so UX-12 pins the rule itself.
const app = readFileSync(resolve(process.cwd(), 'src/app.css'), 'utf8')

beforeEach(() => {
  window.location.hash = '#secret-token'
  window.localStorage.clear()
  vi.stubGlobal('fetch', fakeFetch())
})
afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

// AgentsView needs the toast host that App gives it.
const render = (ui) => rtlRender(ui, ui.type === App ? undefined : { wrapper: ToastProvider })
// Workspaces with their repos: `work` holds one, `side` none.
const withRepos = { workspaces: [{ id: 2, name: 'work', is_orphan: false, repos: ['/w/app'] }, { id: 3, name: 'side', is_orphan: false, repos: [] }] }
const nav = () => screen.getByRole('navigation', { name: 'Views' })
const view = () => document.querySelector('#view')
const emptyUsage = {
  summary: emptySummary,
  breakdowns: { day: emptyBreakdown('day'), model: emptyBreakdown('model'), project: emptyBreakdown('project'), tool: emptyBreakdown('tool') },
  outliers: emptyOutliers,
  sessions: emptySessions,
}

describe('UX-12: one empty-state look', () => {
  it('Empty is one muted line with the next step as a link', () => {
    const onAction = vi.fn()
    render(
      <Empty action="Open Workspaces" onAction={onAction}>
        Nothing here.
      </Empty>,
    )
    const line = screen.getByText(/^Nothing here\./)
    expect(line).toHaveClass('muted', 'empty-state')
    fireEvent.click(within(line).getByRole('button', { name: 'Open Workspaces' }))
    expect(onAction).toHaveBeenCalledTimes(1)
  })

  it('Empty with no action is the same muted line, with no button', () => {
    render(<Empty>Nothing here.</Empty>)
    expect(screen.getByText('Nothing here.')).toHaveClass('muted', 'empty-state')
    expect(screen.queryByRole('button')).toBeNull()
  })

  it('CSS: the link sits inline in the line, with a 44 px tap area on a phone', () => {
    expect(app).toMatch(/\.empty-state \.link-button[^{]*\{[^}]*display: inline;/)
    expect(app).toMatch(/@media \(max-width: 39\.999rem\) \{[^\n]*\.empty-state \.link-button[^{]*\{[^}]*padding: 13px 0; margin: -13px 0;/)
  })
})

describe('UX-07: empty tabs say what to do next', () => {
  it('Board, empty for real: says so and opens First run, with focus on its heading', async () => {
    vi.stubGlobal('fetch', fakeFetch({ board: { projects: [] } }))
    render(<App />)
    fireEvent.click(within(nav()).getByRole('button', { name: 'Board' }))
    const line = await screen.findByText(/^No projects with usage on this machine yet\./)
    expect(line).toHaveClass('empty-state')
    fireEvent.click(within(line).getByRole('button', { name: 'Open First run' }))
    expect(within(nav()).getByRole('button', { name: /^First run/ })).toHaveAttribute('aria-current', 'page')
    await waitFor(() => expect(document.activeElement).toBe(within(view()).getByRole('heading', { level: 1 })))
  })

  it('Board, empty because of the scope: says so and offers to show all', async () => {
    window.localStorage.setItem('easy-personal-scope', JSON.stringify({ workspace: 'work', account: '' }))
    vi.stubGlobal('fetch', fakeFetch({ board: { projects: [] } }))
    render(<App />)
    fireEvent.click(within(nav()).getByRole('button', { name: 'Board' }))
    const line = await screen.findByText(/^No projects with usage in this scope\./)
    fireEvent.click(within(line).getByRole('button', { name: 'Show all workspaces and accounts' }))
    await waitFor(() => expect(screen.getByLabelText('workspace')).toHaveValue(''))
  })

  it('Kit: no projects opens First run; no easy-ui checks opens Workspaces', async () => {
    vi.stubGlobal('fetch', fakeFetch({ kit: { projects: [], ui: { status: 'no data' } } }))
    render(<App />)
    fireEvent.click(within(nav()).getByRole('button', { name: 'Kit' }))
    const projects = await screen.findByText(/^No projects with usage on this machine yet\./)
    expect(within(projects).getByRole('button', { name: 'Open First run' })).toBeInTheDocument()
    const ui = within(screen.getByRole('region', { name: 'easy-ui checks (overall)' })).getByText(/^No easy-ui checks yet\./)
    expect(ui).toHaveClass('muted', 'empty-state')
    fireEvent.click(within(ui).getByRole('button', { name: 'Open Workspaces' }))
    expect(within(nav()).getByRole('button', { name: 'Workspaces' })).toHaveAttribute('aria-current', 'page')
  })

  it('Usage: the next step sits at the top, above the cards, and opens First run; the cards keep one muted line (review P1-1)', async () => {
    vi.stubGlobal('fetch', fakeFetch(emptyUsage))
    render(<App />)
    const line = await screen.findByText(/^No usage recorded in this period\. Pick a longer period, or run the first ingest\./)
    expect(line).toHaveClass('empty-state')
    expect(within(line).getByRole('button', { name: 'Open First run' })).toBeInTheDocument()
    const firstCard = await screen.findByRole('heading', { name: 'By day' })
    expect(line.compareDocumentPosition(firstCard) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    expect(line.compareDocumentPosition(screen.getByRole('group', { name: 'Period' })) & Node.DOCUMENT_POSITION_PRECEDING).toBeTruthy()
    const totals = (await screen.findByRole('heading', { name: 'Totals' })).closest('section')
    expect(within(totals).queryByRole('button', { name: 'Open First run' })).toBeNull()
    for (const el of screen.getAllByText('No usage recorded in this period.')) expect(el).toHaveClass('muted', 'empty-state')
  })

  it('Usage in a scope: says the scope is why, and offers to show all', async () => {
    window.localStorage.setItem('easy-personal-scope', JSON.stringify({ workspace: 'work', account: '' }))
    vi.stubGlobal('fetch', fakeFetch({ ...emptyUsage, workspaces: withRepos }))
    render(<App />)
    const line = await screen.findByText(/^No usage recorded in this period for this scope\./)
    expect(within(line).getByRole('button', { name: 'Show all workspaces and accounts' })).toBeInTheDocument()
  })
})

describe('UX-08: Changes links to Workspaces', () => {
  it('no repository: the line has an Open Workspaces link', async () => {
    vi.stubGlobal('fetch', fakeFetch({ workspaces: { workspaces: [{ id: 3, name: 'side', is_orphan: false, repos: [] }] } }))
    render(<App />)
    fireEvent.click(within(nav()).getByRole('button', { name: 'Changes' }))
    const line = await screen.findByText(/^Add a repository to a workspace to read its changes here\./)
    expect(line).toHaveClass('empty-state')
    fireEvent.click(within(line).getByRole('button', { name: 'Open Workspaces' }))
    expect(within(nav()).getByRole('button', { name: 'Workspaces' })).toHaveAttribute('aria-current', 'page')
  })
})

describe('review P2-1: Changes empty because of the scope', () => {
  it('a chosen workspace with no repo, while another has one: says so and offers to show all', async () => {
    window.localStorage.setItem('easy-personal-scope', JSON.stringify({ workspace: 'side', account: '' }))
    vi.stubGlobal('fetch', fakeFetch({ workspaces: withRepos }))
    render(<App />)
    fireEvent.click(within(nav()).getByRole('button', { name: 'Changes' }))
    const line = await screen.findByText(/^No repository in this scope\./)
    expect(line).toHaveClass('empty-state')
    expect(screen.queryByText(/^Add a repository to a workspace/)).toBeNull()
    fireEvent.click(within(line).getByRole('button', { name: 'Show all workspaces and accounts' }))
    await waitFor(() => expect(screen.getByLabelText('workspace')).toHaveValue(''))
  })
})

describe('UX-09 and UX-31: Agents', () => {
  const stubAccounts = (accounts) => vi.stubGlobal('fetch', fakeFetch({ accounts: { by: 'account', accounts } }))

  it('none found: says so and what to do; the New account link moves focus to the name field', async () => {
    stubAccounts([])
    render(<AgentsView />)
    const line = await screen.findByText(/^No agent account found on this machine\./)
    expect(line).toHaveClass('empty-state')
    fireEvent.click(within(line).getByRole('button', { name: 'New account' }))
    expect(document.activeElement).toBe(screen.getByLabelText('New account name'))
  })

  it('every account removed: says none is in use, not that none was found', async () => {
    stubAccounts([{ id: 9, provider: 'claude', label: 'Claude old', folder: '/home/u/.claude-old', status: 'ignored', workspaces: [], status_line: statusLine() }])
    render(<AgentsView />)
    const line = await screen.findByText(/^No agent account in use\. Removed accounts are under Removed\./)
    expect(within(line).getByRole('button', { name: 'New account' })).toBeInTheDocument()
    expect(screen.queryByText(/^No agent account found/)).toBeNull()
  })

  it('found accounts come first, the New account form after them', async () => {
    render(<AgentsView />)
    const list = await screen.findByRole('region', { name: 'Agent accounts' })
    const form = screen.getByRole('region', { name: 'New account' })
    expect(list.compareDocumentPosition(form) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    expect(screen.queryByText(/^No agent account found/)).toBeNull()
  })

  it('no plan-limit snapshot: the hint shows the status-line line to add, not a bare "(README)"', async () => {
    stubAccounts([{ id: 9, provider: 'claude', label: 'Claude bare', folder: '/home/u/.claude-bare', status: 'confirmed', workspaces: [], status_line: statusLine({ limits: null }) }])
    render(<AgentsView />)
    const row = await screen.findByRole('listitem', { name: 'Claude bare' })
    expect(within(row).queryByText(/\(README\)/)).toBeNull()
    const hint = within(row).getByText(/^Plan limits: add one line to your status-line script/)
    expect(hint).toHaveClass('muted')
    fireEvent.click(within(row).getByText('Show the line'))
    expect(within(row).getByText(/easy-personal-limits\.json/)).toBeInTheDocument()
  })
})

describe('UX-11: in-app place names in Settings hints are links', () => {
  it('both "no confirmed Claude account" lines link to Agents', async () => {
    const base = fakeFetch({ ...workspaceOverrides(), accounts: { by: 'account', accounts: [] }, agentRun: { enabled: false, account: null, claude_found: true, running: false, started: null, last: null } })
    const hooks = { command: '/x/easy-personal-rs hook ask', entries_text: '{}', accounts: [] }
    vi.stubGlobal('fetch', async (url, init) => (String(url) === '/api/hooks' ? { ok: true, status: 200, json: async () => hooks } : base(url, init)))
    render(<App />)
    fireEvent.click(within(nav()).getByRole('button', { name: 'Settings' }))
    await screen.findByRole('heading', { level: 1, name: 'Settings' })
    await waitFor(() => expect(within(view()).getAllByText(/No confirmed Claude account yet\./)).toHaveLength(2))
    for (const line of within(view()).getAllByText(/No confirmed Claude account yet\./)) expect(line).toHaveClass('muted', 'empty-state')
    const links = within(view()).getAllByRole('button', { name: 'Agents' })
    expect(links).toHaveLength(2)
    fireEvent.click(links[1])
    expect(within(nav()).getByRole('button', { name: 'Agents' })).toHaveAttribute('aria-current', 'page')
  })
})
