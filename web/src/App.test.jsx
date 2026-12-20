import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { render, screen, fireEvent, within, waitFor } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import App from './App.jsx'
import { act } from '@testing-library/react'
import { readToken } from './api.js'
import { startOfToday } from './UsageNow.jsx'
import { labsOn, nav, open, pageButton, tabs, viewIs } from './test/pages.js'
import { agentRunOff, agentRunOn, fakeFetch, firstRun, workflow, workspaceOverrides } from './test/fixtures.js'

beforeEach(() => {
  window.location.hash = '#secret-token'
  window.localStorage.clear()
  labsOn() // these tests click Sessions, Brain, Kit or Scheduled jobs in the rail (T193)
  vi.stubGlobal('fetch', fakeFetch())
})
afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

// The N of M count is two spans (N is in accent mono): match the outer span by its whole text.
const count = (text) => (_, el) => el.tagName === 'SPAN' && el.textContent === text

it('opens on Today and switches in-page between the pages and their tabs without changing the URL fragment (T188)', async () => {
  render(<App />)
  expect(screen.getByRole('heading', { level: 1, name: 'Today' })).toBeInTheDocument()
  viewIs('Today')
  open('Usage')
  expect(await screen.findByRole('heading', { name: 'Totals' })).toBeInTheDocument()
  viewIs('Usage')
  open('Warnings and plan')
  expect(await screen.findByRole('heading', { name: 'Warnings and plan' })).toBeInTheDocument()
  open('Kit')
  expect(await screen.findByRole('heading', { name: /^Kit by project/ })).toBeInTheDocument()
  expect(window.location.hash).toBe('#secret-token')
})

it('the Usage period is app-wide: the other Usage tabs follow it, and it survives a page switch (HUN-196, FR-064)', async () => {
  const f = fakeFetch()
  vi.stubGlobal('fetch', f)
  render(<App />)
  open('Usage')
  await screen.findByRole('heading', { name: 'Totals' })
  const periods = () => within(screen.getByRole('group', { name: 'Period' }))
  expect(periods().getByRole('button', { name: 'Last 7 days' })).toHaveAttribute('aria-pressed', 'true')
  fireEvent.click(periods().getByRole('button', { name: 'Last 30 days' }))
  open('Breakdown')
  expect(periods().getByRole('button', { name: 'Last 30 days' })).toHaveAttribute('aria-pressed', 'true')
  open('Board')
  open('Usage')
  await screen.findByRole('heading', { name: 'Totals' })
  expect(periods().getByRole('button', { name: 'Last 30 days' })).toHaveAttribute('aria-pressed', 'true')
  expect(periods().getByRole('button', { name: 'Last 7 days' })).toHaveAttribute('aria-pressed', 'false')
})

it('Usage › Overview with no plan limits gives the next step and opens Setup › Accounts (T178 P1-1, kept by T188 review P2-1)', async () => {
  vi.stubGlobal('fetch', fakeFetch({ accounts: { by: 'account', accounts: [] } }))
  render(<App />)
  open('Usage')
  const card = (await screen.findByRole('heading', { name: 'Plan limits' })).closest('section')
  const line = await within(card).findByText(/Add the status-line line on Agents\./)
  fireEvent.click(within(line).getByRole('button', { name: 'Open Agents' }))
  viewIs('Agents')
})

it('lists the six pages in the sidebar and marks only the active one (T188)', () => {
  vi.stubGlobal('fetch', fakeFetch({ firstRun: { steps: firstRun.steps.map((s) => ({ ...s, done: true })) } }))
  render(<App />)
  const buttons = within(nav()).getAllByRole('button')
  expect(buttons.map((b) => b.textContent)).toEqual(['Today', 'Sessions', 'Brain', 'Usage', 'Kit', 'Setup'])
  open('Kit')
  viewIs('Kit')
  expect(pageButton('Usage')).not.toHaveAttribute('aria-current')
  expect(buttons.filter((b) => b.hasAttribute('aria-current'))).toHaveLength(1)
})

it('each page with tabs shows its tabs under its title, and remembers the last one until the page changes back (T188)', async () => {
  render(<App />)
  const tabNames = (page) => tabs(page).getAllByRole('button').map((b) => b.textContent)
  fireEvent.click(pageButton('Usage'))
  expect(screen.getByRole('heading', { level: 1, name: 'Usage and plan' })).toBeInTheDocument()
  expect(tabNames('Usage')).toEqual(['Overview', 'Breakdown', 'Sessions', 'Fix plan'])
  fireEvent.click(pageButton('Kit'))
  expect(tabNames('Kit')).toEqual(['Board', 'Workflow', 'Changes', 'Memory', 'Kit health'])
  fireEvent.click(pageButton('Setup'))
  expect(tabNames('Setup')).toEqual(['Get started', 'Workspaces', 'Accounts', 'Scheduled jobs', 'Settings'])
  open('Memory')
  fireEvent.click(pageButton('Today'))
  fireEvent.click(pageButton('Kit'))
  viewIs('Memory')
  expect(screen.getAllByRole('heading', { level: 1 })).toHaveLength(1)
})

describe('pages and Get started (HUN-160, T188)', () => {
  const allDone = { steps: firstRun.steps.map((s) => ({ ...s, done: true })) }

  it('opens the Board from the Kit page and asks /api/board with the global scope (HUN-162)', async () => {
    const base = fakeFetch(workspaceOverrides())
    const f = vi.fn(async (url, init) =>
      String(url).startsWith('/api/board') ? { ok: true, status: 200, json: async () => ({ projects: [] }) } : base(url, init),
    )
    vi.stubGlobal('fetch', f)
    render(<App />)
    open('Board')
    expect(await screen.findByRole('heading', { name: 'Board' })).toBeInTheDocument()
    viewIs('Board')
    await waitFor(() => expect(f.mock.calls.some(([u]) => u === '/api/board')).toBe(true))
  })

  it("opens Sessions and its stream is the page's one stream (HUN-178)", async () => {
    const opened = []
    vi.stubGlobal('EventSource', class { constructor(url) { opened.push(url) } addEventListener() {} close() {} })
    render(<App />)
    open('Live')
    expect(await screen.findByRole('heading', { level: 1, name: 'Sessions' })).toBeInTheDocument()
    viewIs('Live')
    expect(opened).toEqual(['/api/live?token=secret-token'])
  })

  it('opens Scheduled jobs on the Setup page (HUN-163)', async () => {
    render(<App />)
    open('Scheduled jobs')
    expect(await screen.findByRole('heading', { name: 'Scheduled jobs' })).toBeInTheDocument()
    viewIs('Scheduled jobs')
  })

  it('the top bar names the page; each old view opens in the page and tab the coverage board names', async () => {
    render(<App />)
    const bar = () => document.querySelector('header.topbar')
    for (const [view, title] of [['Live', 'Sessions'], ['Brain', 'Brain'], ['Watch', 'Usage and plan'], ['Warnings and plan', 'Usage and plan'], ['Changes', 'Kit'], ['Workflow', 'Kit'], ['Agents', 'Setup'], ['Scheduled jobs', 'Setup']]) {
      open(view)
      viewIs(view)
      expect(within(bar()).getByText(title, { selector: '.topbar-title' })).toBeInTheDocument()
    }
  })

  it('opens Memory on the Kit page', async () => {
    render(<App />)
    open('Memory')
    viewIs('Memory')
    expect(await screen.findByRole('heading', { name: 'Memory' })).toBeInTheDocument()
  })

  it('shows the "N left" badge on Setup', async () => {
    vi.stubGlobal('fetch', fakeFetch({ firstRun: { steps: firstRun.steps.map((s, i) => ({ ...s, done: i === 0 })) } }))
    render(<App />)
    expect(await within(nav()).findByText('3')).toBeInTheDocument()
  })

  it('shows 4 left on a fresh home', async () => {
    render(<App />)
    expect(await within(nav()).findByText('4')).toBeInTheDocument()
  })

  it('hides the badge when all four are done', async () => {
    const f = fakeFetch({ firstRun: allDone })
    vi.stubGlobal('fetch', f)
    render(<App />)
    await waitFor(() => expect(f.calls.some((c) => c.url === '/api/first-run')).toBe(true))
    await waitFor(() => expect(pageButton('Setup')).toHaveTextContent(/^Setup$/))
    expect(within(nav()).queryByTitle(/left$/)).not.toBeInTheDocument()
  })

  it('hides the badge when the checklist cannot be read', async () => {
    const f = fakeFetch()
    vi.stubGlobal('fetch', async (url, init) => (String(url) === '/api/first-run' ? { ok: false, status: 500, json: async () => ({}) } : f(url, init)))
    render(<App />)
    open('Usage')
    await screen.findByRole('heading', { name: 'Totals' })
    expect(within(nav()).queryByTitle(/left$/)).not.toBeInTheDocument()
  })

  it('opens the checklist, whose buttons switch to the Agents and Workspaces views', async () => {
    render(<App />)
    open('First run')
    viewIs('First run')
    expect(await screen.findByText('easy-personal ingest')).toBeInTheDocument()
    fireEvent.click(screen.getByRole('button', { name: 'Open Agents' }))
    viewIs('Agents')
    open('First run')
    fireEvent.click(await screen.findByRole('button', { name: 'Open Workspaces' }))
    viewIs('Workspaces')
    expect(window.location.hash).toBe('#secret-token')
  })

  it('reads the checklist again when you come back to it', async () => {
    const f = fakeFetch()
    vi.stubGlobal('fetch', f)
    render(<App />)
    await within(nav()).findByText('4')
    const before = f.calls.filter((c) => c.url === '/api/first-run').length
    open('First run')
    await waitFor(() => expect(f.calls.filter((c) => c.url === '/api/first-run').length).toBeGreaterThan(before))
  })

  it('shows a mono badge with the number of steps left, 2 with two open', async () => {
    vi.stubGlobal('fetch', fakeFetch({ firstRun: { steps: firstRun.steps.map((s, i) => ({ ...s, done: i < 2 })) } }))
    render(<App />)
    expect(await within(nav()).findByText('2')).toHaveClass('badge')
  })

  it('Check again reads /api/first-run again and draws the new state', async () => {
    const f = fakeFetch()
    let reads = 0
    vi.stubGlobal('fetch', async (url, init) => {
      if (String(url) !== '/api/first-run') return f(url, init)
      reads += 1
      f.calls.push({ url: String(url), init: init ?? {} })
      const upto = reads > 2 ? 2 : 1 // the 3rd read (Check again) finds the timer installed
      return { ok: true, status: 200, json: async () => ({ steps: firstRun.steps.map((s, i) => ({ ...s, done: i < upto })) }) }
    })
    render(<App />)
    open('First run')
    await screen.findByText(count('1 of 4 steps done'))
    const before = f.calls.filter((c) => c.url === '/api/first-run').length
    fireEvent.click(await screen.findByRole('button', { name: 'Check again' }))
    expect(await screen.findByText(count('2 of 4 steps done'))).toBeInTheDocument()
    expect(f.calls.filter((c) => c.url === '/api/first-run').length).toBe(before + 1)
    expect(within(nav()).getByText('2')).toHaveClass('badge')
    expect(screen.getByRole('listitem', { name: 'Ingest timer installed' })).toHaveAttribute('data-state', 'done')
  })

  it('Check again keeps the old steps and shows an error line when the read fails', async () => {
    const f = fakeFetch()
    let reads = 0
    vi.stubGlobal('fetch', async (url, init) => {
      if (String(url) !== '/api/first-run') return f(url, init)
      reads += 1
      if (reads > 2) return { ok: false, status: 500, json: async () => ({}) }
      return { ok: true, status: 200, json: async () => firstRun }
    })
    render(<App />)
    open('First run')
    fireEvent.click((await screen.findAllByRole('button', { name: 'Check again' }))[0])
    expect(await screen.findByRole('alert')).toHaveTextContent('Could not check again')
    expect(screen.getByText(count('0 of 4 steps done'))).toBeInTheDocument()
  })

  it('with all four done: the banner shows, Go to Usage opens Usage, and the badge is gone', async () => {
    vi.stubGlobal('fetch', fakeFetch({ firstRun: allDone }))
    render(<App />)
    open('First run')
    expect(await screen.findByText('Setup is complete. Your usage appears after the next ingest.')).toBeInTheDocument()
    expect(within(nav()).queryByTitle(/left$/)).not.toBeInTheDocument()
    fireEvent.click(screen.getByRole('button', { name: 'Go to Usage' }))
    viewIs('Usage')
  })

  it('only ever reads /api/first-run with GET', async () => {
    const f = fakeFetch()
    vi.stubGlobal('fetch', f)
    render(<App />)
    await within(nav()).findByText('4')
    expect(f.calls.filter((c) => c.url === '/api/first-run').every((c) => !c.init.method)).toBe(true)
  })
})

it('shows the active page title in the top bar', async () => {
  render(<App />)
  const bar = screen.getByRole('banner')
  expect(within(bar).getByText('Today')).toBeInTheDocument()
  open('Kit')
  expect(within(bar).getByText('Kit', { selector: '.topbar-title' })).toBeInTheDocument()
  expect(await screen.findByRole('heading', { name: /^Kit by project/ })).toBeInTheDocument()
})

it('opens the Workflow tab from the kit group and reads the map, not the board (T108, FR-118)', async () => {
  window.localStorage.setItem('easy-personal-scope', JSON.stringify({ workspace: 'work', account: '' }))
  const f = fakeFetch({ workflow, board: { projects: [] }, workspaces: { workspaces: [{ id: 'w1', name: 'work', is_orphan: false, repos: [] }] }, accounts: { accounts: [] } })
  vi.stubGlobal('fetch', f)
  render(<App />)
  open('Workflow')
  expect(await screen.findByRole('heading', { name: 'Workflow' })).toBeInTheDocument()
  viewIs('Workflow')
  expect(await screen.findByText('Stage 3 · Execute')).toBeInTheDocument()
  expect(f.calls.some((c) => c.url === '/api/kit/workflow')).toBe(true)
  expect(f.calls.some((c) => c.url.startsWith('/api/board'))).toBe(false) // the view draws the flow only (redo 2)
})

it('has a menu button that toggles aria-expanded and closes after choosing a view', () => {
  render(<App />)
  const menu = screen.getByRole('button', { name: 'Menu' })
  expect(menu).toHaveAttribute('aria-expanded', 'false')
  fireEvent.click(menu)
  expect(menu).toHaveAttribute('aria-expanded', 'true')
  open('Agents')
  expect(menu).toHaveAttribute('aria-expanded', 'false')
})

describe('the phone menu over the page (T176 UX-34)', () => {
  const scrim = () => document.querySelector('.menu-scrim')
  const sidebar = () => document.getElementById('sidebar')

  it('dims the page only while the menu is open; a tap on the dim area closes it and gives focus back to the menu button', () => {
    render(<App />)
    const menu = screen.getByRole('button', { name: 'Menu' })
    expect(scrim()).toBeNull()
    fireEvent.click(menu)
    expect(scrim()).not.toBeNull()
    expect(scrim()).toHaveAttribute('aria-hidden', 'true')
    fireEvent.click(scrim())
    expect(menu).toHaveAttribute('aria-expanded', 'false')
    expect(scrim()).toBeNull()
    expect(menu).toHaveFocus()
  })

  it('moves focus into the menu when it opens and keeps it there with Tab and Shift+Tab', () => {
    render(<App />)
    fireEvent.click(screen.getByRole('button', { name: 'Menu' }))
    const items = [...sidebar().querySelectorAll('a[href], button, select')]
    expect(items[0]).toHaveFocus()
    fireEvent.keyDown(items[0], { key: 'Tab', shiftKey: true })
    expect(items.at(-1)).toHaveFocus()
    fireEvent.keyDown(items.at(-1), { key: 'Tab' })
    expect(items[0]).toHaveFocus()
  })

  it('Escape closes the menu and gives focus back to the menu button', () => {
    render(<App />)
    const menu = screen.getByRole('button', { name: 'Menu' })
    fireEvent.click(menu)
    fireEvent.keyDown(document.activeElement, { key: 'Escape' })
    expect(menu).toHaveAttribute('aria-expanded', 'false')
    expect(menu).toHaveFocus()
  })

  it('CSS: the dim area shows only below the desktop width, under the menu, and the menu sits above it', () => {
    const css = readFileSync(resolve(process.cwd(), 'src/app.css'), 'utf8')
    expect(css).toMatch(/\n\.menu-scrim \{ display: none; \}/)
    const narrow = css.match(/@media \(max-width: 63\.999rem\) \{([\s\S]*?)\n\}/)[1]
    const dim = narrow.match(/\.menu-scrim \{([^}]*)\}/)[1]
    for (const part of ['display: block;', 'position: fixed;', 'inset: 0;', 'z-index: 3;']) expect(dim).toContain(part)
    expect(narrow).toMatch(/\.sidebar \{[^}]*z-index: 4;/)
  })
})

describe('global scope selector (HUN-118)', () => {
  const scopeWorkspaces = {
    workspaces: [
      { id: 'o', name: 'orphan', is_orphan: true, repos: [] },
      { id: 'w1', name: 'work', is_orphan: false, repos: ['/w'] },
      { id: 'w2', name: 'personal', is_orphan: false, repos: ['/p'] },
    ],
  }
  const scopeAccounts = {
    accounts: [
      { id: 1, provider: 'claude', label: 'Claude default', status: 'confirmed' },
      { id: 2, provider: 'claude', label: 'Claude personal', status: 'confirmed' },
      { id: 3, provider: 'claude', label: 'Claude detected', status: 'detected' },
      { id: 4, provider: 'codex', label: 'Codex', status: 'confirmed' },
    ],
  }
  beforeEach(() => stub())
  const scope = () => screen.getByRole('region', { name: 'Scope' })
  const select = async (name) => within(await screen.findByRole('region', { name: 'Scope' })).findByLabelText(name)
  const pick = async (name, value) => fireEvent.change(await select(name), { target: { value } })
  const go = open
  const stub = (overrides) => {
    const f = fakeFetch({ workspaces: scopeWorkspaces, accounts: scopeAccounts, ...overrides })
    vi.stubGlobal('fetch', f)
    return f
  }

  it('AC1: the sidebar has a Scope block with the selects labelled workspace and account on every tab', async () => {
    stub(workspaceOverrides())
    render(<App />)
    expect(await within(screen.getByRole('complementary')).findByRole('region', { name: 'Scope' })).toBeInTheDocument()
    for (const tab of ['Usage', 'Warnings and plan', 'Kit', 'Workspaces', 'Agents']) {
      go(tab)
      expect(await select('workspace')).toBeInTheDocument()
      expect(within(scope()).getByLabelText('account')).toBeInTheDocument()
    }
  })

  it('lists All plus non-orphan workspaces and confirmed Claude accounts', async () => {
    render(<App />)
    expect(within(await select('workspace')).getAllByRole('option').map((o) => o.textContent)).toEqual(['All workspaces', 'work', 'personal'])
    expect(within(await select('account')).getAllByRole('option').map((o) => o.textContent)).toEqual(['All accounts', 'Claude default', 'Claude personal'])
  })

  it('AC2/AC3: a choice made on Usage is kept on Kit, and Kit sends it', async () => {
    const f = stub()
    render(<App />)
    open('Usage')
    await screen.findByRole('heading', { name: 'Totals' })
    await pick('workspace', 'personal')
    go('Kit')
    expect(await screen.findByRole('heading', { name: /^Kit by project/ })).toBeInTheDocument()
    expect(await select('workspace')).toHaveValue('personal')
    const kitCalls = f.calls.filter((c) => /^\/api\/kit(\?|$)/.test(c.url)) // the page read, not the by-workspace block (HUN-239)
    expect(kitCalls.at(-1).url).toBe('/api/kit?workspace=personal')
  })

  it('AC3: Warnings & plan sends workspace and account, and refetches when they change', async () => {
    const f = stub()
    render(<App />)
    go('Warnings and plan')
    await screen.findByTestId('headline')
    await pick('workspace', 'work')
    await waitFor(() => expect(f.calls.some((c) => c.url === '/api/warnings?workspace=work')).toBe(true))
    expect(f.calls.some((c) => c.url.startsWith('/api/plan'))).toBe(false) // the cards come from warnings
    await pick('account', '2')
    await waitFor(() => expect(f.calls.some((c) => c.url === '/api/warnings?workspace=work&account=2')).toBe(true))
  })

  it('AC3: Usage requests include workspace= and account=', async () => {
    const f = stub()
    render(<App />)
    open('Usage')
    await screen.findByRole('heading', { name: 'Totals' })
    await pick('workspace', 'work')
    await pick('account', '1')
    await waitFor(() =>
      expect(f.calls.filter((c) => c.url.startsWith('/api/usage/') && c.url.includes('workspace=work') && c.url.includes('account=1')).length).toBeGreaterThanOrEqual(3), // T188: Overview reads only what it shows
    )
  })

  it('AC4: the header of each of the three views names the scope, All workspaces / All accounts when empty', async () => {
    render(<App />)
    open('Usage')
    await screen.findByRole('heading', { name: 'Totals' })
    expect(await within(screen.getByRole('banner')).findByText('scope: All workspaces · All accounts')).toBeInTheDocument()
    await pick('workspace', 'work')
    await pick('account', '2')
    for (const [tab, heading] of [['Usage', 'Totals'], ['Warnings and plan', 'Warnings and plan'], ['Kit', /^Kit by project/]]) {
      go(tab)
      await screen.findByRole('heading', { name: heading })
      expect(within(screen.getByRole('banner')).getByText('scope: work · Claude personal')).toBeInTheDocument()
    }
  })

  it('AC5: remembers the choice in localStorage and restores it on the next load', async () => {
    const first = render(<App />)
    await pick('workspace', 'personal')
    await pick('account', '1')
    expect(JSON.parse(window.localStorage.getItem('easy-personal-scope'))).toEqual({ workspace: 'personal', account: '1' })
    first.unmount()
    const f = stub()
    render(<App />)
    expect(await select('workspace')).toHaveValue('personal')
    expect(await select('account')).toHaveValue('1')
    open('Usage')
    await screen.findByRole('heading', { name: 'Totals' })
    const widget = `since=${encodeURIComponent(startOfToday())}` // the sidebar widget reads today for its own account (T188)
    expect(f.calls.filter((c) => c.url.startsWith('/api/usage/') && !c.url.includes(widget)).every((c) => c.url.includes('workspace=personal') && c.url.includes('account=1'))).toBe(true)
  })

  it('AC5: a stored workspace or account that no longer exists falls back to All', async () => {
    window.localStorage.setItem('easy-personal-scope', JSON.stringify({ workspace: 'gone', account: '99' }))
    const f = stub()
    render(<App />)
    expect(await select('workspace')).toHaveValue('')
    expect(await select('account')).toHaveValue('')
    open('Usage')
    await screen.findByRole('heading', { name: 'Totals' })
    expect(within(screen.getByRole('banner')).getByText('scope: All workspaces · All accounts')).toBeInTheDocument()
    expect(f.calls.every((c) => !/workspace=|account=/.test(c.url.replace('/api/workspaces', '').replace('/api/accounts', '')))).toBe(true)
  })

  it('works when localStorage throws', async () => {
    vi.spyOn(Storage.prototype, 'getItem').mockImplementation(() => {
      throw new Error('denied')
    })
    vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
      throw new Error('denied')
    })
    render(<App />)
    open('Usage')
    await screen.findByRole('heading', { name: 'Totals' })
    await pick('workspace', 'work')
    expect(await select('workspace')).toHaveValue('work')
  })

  it('AC6: the header shows the scope as text, and the block lives in the sidebar menu', async () => {
    render(<App />)
    open('Usage')
    await screen.findByRole('heading', { name: 'Totals' })
    await pick('workspace', 'work')
    expect(within(screen.getByRole('banner')).getByText('scope: work · All accounts')).toBeInTheDocument()
    expect(screen.getByRole('complementary')).toContainElement(await screen.findByRole('region', { name: 'Scope' }))
    fireEvent.click(screen.getByRole('button', { name: 'Menu' }))
    expect(screen.getByRole('complementary')).toHaveAttribute('data-open', 'true')
  })

  it('AC7: no select lives in the top bar any more', async () => {
    render(<App />)
    open('Usage')
    await screen.findByRole('heading', { name: 'Totals' })
    expect(within(screen.getByRole('banner')).queryByLabelText('workspace')).toBeNull()
    expect(screen.getAllByLabelText('workspace')).toHaveLength(1)
  })

  it('options request fails: the selects are hidden and the views load unscoped', async () => {
    const base = fakeFetch()
    const f = async (url, init) =>
      String(url).startsWith('/api/workspaces') || String(url).startsWith('/api/accounts') ? { ok: false, status: 500, json: async () => ({}) } : base(url, init)
    vi.stubGlobal('fetch', f)
    window.localStorage.setItem('easy-personal-scope', JSON.stringify({ workspace: 'work', account: '1' }))
    render(<App />)
    open('Usage')
    await screen.findByRole('heading', { name: 'Totals' })
    expect(screen.queryByLabelText('workspace')).toBeNull()
    expect(base.calls.every((c) => !/workspace=|account=/.test(c.url))).toBe(true)
  })

  it('keeps the ignored-accounts note working (HUN-114)', async () => {
    stub({ accounts: { accounts: [{ id: 1, provider: 'claude', label: 'A', status: 'confirmed' }, { id: 7, provider: 'claude', label: 'Z', status: 'ignored' }] } })
    render(<App />)
    open('Usage')
    expect(await screen.findByText('1 agent account is ignored, so its usage is not counted.')).toBeInTheDocument()
    fireEvent.click(screen.getByRole('button', { name: 'Open Agents' }))
    viewIs('Agents')
  })
})

describe('the sidebar and the top bar (HUN-121, HUN-126, T188)', () => {
  it('SC1: the header of a scoped tab reads "scope: All workspaces · All accounts"; Today has no scope line', async () => {
    render(<App />)
    expect(within(screen.getByRole('banner')).queryByText(/^scope: /)).toBeNull()
    open('Usage')
    expect(await within(screen.getByRole('banner')).findByText('scope: All workspaces · All accounts')).toBeInTheDocument()
  })

  it('AC3: the sidebar has the brand, the six pages, the scope selects labelled in lowercase, the usage widget and the "// family" links, in that order', async () => {
    render(<App />)
    const side = screen.getByRole('complementary')
    expect(within(side).getByText('Easy Personal')).toBeInTheDocument()
    const scope = await within(side).findByRole('region', { name: 'Scope' })
    expect(within(scope).getByLabelText('workspace')).toBeInTheDocument()
    expect(within(scope).getByLabelText('account')).toBeInTheDocument()
    const widget = within(side).getByRole('region', { name: '// usage now' })
    expect(nav().compareDocumentPosition(scope) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    expect(scope.compareDocumentPosition(widget) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    expect(within(side).getByText('// family')).toBeInTheDocument()
    const links = within(side).getAllByRole('link')
    expect(links.map((a) => [a.textContent, a.getAttribute('href')])).toEqual([
      ['Easy Kit', 'https://easy-kits.vercel.app/'],
      ['Easy Memory', 'https://easy-memory.vercel.app/'],
      ['Easy Verifier', 'https://easy-verifier.vercel.app/'],
    ])
    for (const a of links) expect(a).toHaveAttribute('rel', 'noopener noreferrer')
  })

  it('AC3: the header holds the menu button, the page title and the scope line of a scoped tab only', async () => {
    render(<App />)
    const bar = screen.getByRole('banner')
    expect(within(bar).getByRole('button', { name: 'Menu' })).toBeInTheDocument()
    expect(within(bar).getByText('Today')).toBeInTheDocument()
    open('Usage')
    expect(within(bar).getByText('Usage and plan')).toBeInTheDocument()
    expect(await within(bar).findByText(/^scope: /)).toBeInTheDocument()
    open('Workspaces')
    expect(within(bar).queryByText(/^scope: /)).toBeNull() // Workspaces and Accounts ignore the scope
  })

  it('the widget’s "Open usage →" opens Usage › Overview and moves focus to its heading', async () => {
    render(<App />)
    fireEvent.click(within(screen.getByRole('region', { name: '// usage now' })).getByRole('button', { name: 'Open usage →' }))
    viewIs('Usage')
    await waitFor(() => expect(screen.getByRole('heading', { level: 1, name: 'Usage and plan' })).toHaveFocus())
  })

  it('AC3: each page item has a colored dot, hidden from screen readers', () => {
    render(<App />)
    for (const name of ['Today', 'Sessions', 'Brain', 'Usage', 'Kit', 'Setup']) {
      const dot = pageButton(name).querySelector('.dot')
      expect(dot).not.toBeNull()
      expect(dot).toHaveAttribute('aria-hidden', 'true')
    }
  })

  it('the usage widget stays beside every page; the right rail is gone', async () => {
    render(<App />)
    for (const view of ['Today', 'Live', 'Usage', 'Agents']) {
      open(view)
      expect(screen.getByRole('region', { name: '// usage now' })).toBeInTheDocument()
    }
    expect(document.querySelector('.rail')).toBeNull()
  })

  it('the chips open their pages: 5 h limit opens Usage, ingest opens Get started while the timer is missing', async () => {
    render(<App />)
    const bar = within(screen.getByRole('banner'))
    fireEvent.click(await bar.findByRole('button', { name: /^5h / }))
    viewIs('Usage')
    fireEvent.click(await bar.findByRole('button', { name: /^ingest/ }))
    viewIs('First run')
  })

  describe('AC9: Agents changes reload the scope options', () => {
    const accountsBy = (list) => ({ by: 'account', accounts: list })
    const acc = (id, label, status) => ({ id, provider: 'claude', label, folder: `/h/.c${id}`, status, workspaces: [], status_line: null })

    it('confirming a detected account adds it to the sidebar Account list', async () => {
      let list = [acc(1, 'Claude default', 'confirmed'), acc(5, '', 'detected')]
      const read = fakeFetch()
      const f = vi.fn(async (url, init = {}) => {
        if (init.method === 'POST') {
          list = [acc(1, 'Claude default', 'confirmed'), acc(5, 'Claude side', 'confirmed')]
          return { ok: true, status: 200, json: async () => ({}) }
        }
        if (String(url).startsWith('/api/accounts')) return { ok: true, status: 200, json: async () => accountsBy(list) }
        return read(url, init)
      })
      vi.stubGlobal('fetch', f)
      render(<App />)
      open('Agents')
      const row = await screen.findByRole('listitem', { name: '.c5' })
      const accountSelect = await within(await screen.findByRole('region', { name: 'Scope' })).findByLabelText('account')
      expect(within(accountSelect).getAllByRole('option').map((o) => o.textContent)).toEqual(['All accounts', 'Claude default'])
      fireEvent.change(within(row).getByLabelText('Name'), { target: { value: 'Claude side' } })
      fireEvent.click(within(row).getByRole('button', { name: 'Confirm & name' }))
      await waitFor(() => expect(within(accountSelect).getAllByRole('option').map((o) => o.textContent)).toEqual(['All accounts', 'Claude default', 'Claude side']))
    })

    it('ignoring an account updates the sidebar list and the ignored-accounts note without a reload', async () => {
      let list = [acc(1, 'Claude default', 'confirmed'), acc(2, 'Claude personal', 'confirmed')]
      const read = fakeFetch()
      vi.stubGlobal(
        'fetch',
        vi.fn(async (url, init = {}) => {
          if (init.method === 'POST') {
            list = [acc(1, 'Claude default', 'confirmed'), acc(2, 'Claude personal', 'ignored')]
            return { ok: true, status: 200, json: async () => ({}) }
          }
          if (String(url).startsWith('/api/accounts')) return { ok: true, status: 200, json: async () => accountsBy(list) }
          return read(url, init)
        }),
      )
      render(<App />)
      expect(await screen.findByText('Claude personal', { selector: 'option' })).toBeInTheDocument()
      open('Agents')
      const row = await screen.findByRole('listitem', { name: 'Claude personal' })
      fireEvent.click(within(row).getByRole('button', { name: 'Remove' }))
      await waitFor(() => expect(screen.queryByText('Claude personal', { selector: 'option' })).toBeNull())
      open('Usage')
      expect(await screen.findByText('1 agent account is ignored, so its usage is not counted.')).toBeInTheDocument()
    })
  })
})

describe('the session the page is asked for (T095, FR-108)', () => {
  const ID = 'a1b2c3d4-0000-4000-8000-000000000001'
  const OTHER = 'a1b2c3d4-0000-4000-8000-000000000002'
  let sources
  class FakeStream {
    constructor() { this.listeners = {}; sources.push(this) }
    addEventListener(type, fn) { (this.listeners[type] ??= []).push(fn) }
    close() {}
    emit(type, data) { act(() => (this.listeners[type] ?? []).forEach((fn) => fn({ type, data: JSON.stringify(data) }))) }
  }
  const one = (id, project) => ({ session_id: id, account: 'Claude work', project, last_ts: new Date().toISOString(), tool_calls: 0, tokens_in: 0, tokens_out: 0, cost_usd: 0 })
  const snapshot = (...sessions) => sources.at(-1).emit('snapshot', { active_window_s: 300, last_id: 0, sessions })
  const startOn = (url) => window.history.replaceState(null, '', url)
  const row = (id) => document.getElementById(`live-row-${id}`)
  const selected = () => document.querySelectorAll('.live-row[aria-current="true"]')

  beforeEach(() => {
    sources = []
    vi.stubGlobal('EventSource', FakeStream)
    window.scrollTo = vi.fn()
  })
  afterEach(() => {
    vi.useRealTimers()
    window.history.replaceState(null, '', '/')
  })

  it('AC5: /?live=<listed id>#tok opens Live, selects that row with its panel open, and strips the query but not the fragment', async () => {
    startOn(`/?live=${ID}#tok`)
    render(<App />)
    viewIs('Live')
    expect(window.location.search).toBe('')
    expect(window.location.hash).toBe('#tok')
    expect(readToken()).toBe('tok')
    snapshot(one(OTHER, 'beta'), one(ID, 'alpha'))
    expect(row(ID)).toHaveAttribute('aria-current', 'true')
    expect(row(ID)).toHaveAttribute('aria-expanded', 'true')
    expect(row(OTHER)).not.toHaveAttribute('aria-current')
    expect(selected()).toHaveLength(1)
    expect(document.getElementById('live-panel')).not.toBeNull() // the one panel is open for it
    expect(within(document.getElementById('live-panel')).getByRole('button', { name: 'Back to sessions' })).toBeInTheDocument()
  })

  it('T137: Changes on a Live panel opens the Changes view on that session; the tab alone has no session left', async () => {
    const base = globalThis.fetch
    const asked = []
    vi.stubGlobal('fetch', async (url, init) => {
      if (url === '/api/app-sessions') return { ok: true, status: 200, json: async () => ({ sessions: [] }) }
      if (url === '/api/workspaces') return { ok: true, status: 200, json: async () => ({ workspaces: [] }) }
      if (!String(url).startsWith('/api/diff/')) return base(url, init)
      asked.push(String(url))
      const body = String(url).startsWith('/api/diff/repo')
        ? { name: 'alpha', tree: 't', base: 'main', worktrees: [], branches: [], commits: [] }
        : { files: [], total: 0, truncated: false, filters_off: false }
      return { ok: true, status: 200, json: async () => body }
    })
    startOn(`/?live=${ID}#tok`)
    render(<App />)
    snapshot(one(ID, 'alpha'))
    const panel = document.getElementById('live-panel')
    fireEvent.click(await within(panel).findByRole('button', { name: 'Changed files' })) // T188: the panel's Changed files tab holds it
    fireEvent.click(within(panel).getByRole('button', { name: 'Open in Changes' }))
    viewIs('Changes')
    expect(await screen.findByText('No changes.')).toBeInTheDocument()
    expect(asked[0]).toBe(`/api/diff/repo?session=${ID}`)
    open('Usage')
    open('Changes')
    expect(screen.queryByRole('option', { name: /^Session: / })).toBeNull()
  })

  describe('T145: Open the brain chat on the Brain page', () => {
    const openChat = async () => {
      const base = globalThis.fetch
      const none = { status: 'missing' }
      const brain = { folder: 'ok', program: true, chat: ID, config: none, loop: none, checkpoint: none, restarts: none, requests: none, questions: none }
      vi.stubGlobal('fetch', async (url, init) => (url === '/api/brain' ? { ok: true, status: 200, json: async () => brain } : base(url, init)))
      render(<App />)
      open('Brain')
      fireEvent.click(await screen.findByRole('button', { name: 'Open the brain chat' }))
      viewIs('Live')
    }

    it('opens Live with that session selected and its panel open', async () => {
      await openChat()
      snapshot(one(OTHER, 'beta'), one(ID, 'home'))
      expect(selected()).toHaveLength(1)
      expect(row(ID)).toHaveAttribute('aria-current', 'true')
      expect(document.getElementById('live-panel')).not.toBeNull()
    })

    it('a chat that left the list since: Live opens, selects nothing and shows no error', async () => {
      await openChat()
      snapshot(one(OTHER, 'beta'))
      expect(row(OTHER)).not.toBeNull()
      expect(selected()).toHaveLength(0)
      expect(document.getElementById('live-panel')).toBeNull()
      expect(screen.queryByRole('alert')).toBeNull()
    })
  })

  it('AC5: the row is scrolled into view, once', () => {
    const scroll = vi.fn()
    Element.prototype.scrollIntoView = scroll
    try {
      startOn(`/?live=${ID}#tok`)
      render(<App />)
      snapshot(one(ID, 'alpha'))
      expect(scroll).toHaveBeenCalledTimes(1)
      expect(scroll.mock.contexts.at(-1)).toBe(row(ID).closest('li'))
      snapshot(one(ID, 'alpha'), one(OTHER, 'beta'))
      expect(scroll).toHaveBeenCalledTimes(1)
    } finally {
      delete Element.prototype.scrollIntoView
    }
  })

  it('Stage 4 round 2 (1): the 10 s limit runs from the first snapshot: one that arrives at 11 s with the id selects it', () => {
    vi.useFakeTimers()
    startOn(`/?live=${ID}#tok`)
    render(<App />)
    act(() => vi.advanceTimersByTime(11_000))
    snapshot(one(OTHER, 'beta'), one(ID, 'alpha'))
    expect(row(ID)).toHaveAttribute('aria-current', 'true')
  })

  it('Stage 4 round 2 (1): the id first listed 9 s after a first snapshot (that came at 11 s) is selected; 10.5 s after it is not', () => {
    vi.useFakeTimers()
    startOn(`/?live=${ID}#tok`)
    render(<App />)
    act(() => vi.advanceTimersByTime(11_000))
    snapshot(one(OTHER, 'beta'))
    act(() => vi.advanceTimersByTime(9_000))
    snapshot(one(OTHER, 'beta'), one(ID, 'alpha'))
    expect(row(ID)).toHaveAttribute('aria-current', 'true')
  })

  it('Stage 4 round 2 (1): 10.5 s after a first snapshot (that came at 11 s) without the id, a later one with it selects nothing', () => {
    vi.useFakeTimers()
    startOn(`/?live=${ID}#tok`)
    render(<App />)
    act(() => vi.advanceTimersByTime(11_000))
    snapshot(one(OTHER, 'beta'))
    act(() => vi.advanceTimersByTime(10_500))
    snapshot(one(OTHER, 'beta'), one(ID, 'alpha'))
    expect(selected()).toHaveLength(0)
  })

  it('Stage 4 round 2 (2): the user opening a row ends the wish: the wanted session later listed does not take the selection', () => {
    vi.useFakeTimers()
    startOn(`/?live=${ID}#tok`)
    render(<App />)
    snapshot(one(OTHER, 'beta'))
    fireEvent.click(row(OTHER))
    act(() => vi.advanceTimersByTime(5_000))
    snapshot(one(OTHER, 'beta'), one(ID, 'alpha'))
    expect(row(OTHER)).toHaveAttribute('aria-expanded', 'true')
    expect(row(ID)).toHaveAttribute('aria-expanded', 'false')
  })

  it('Stage 4 round 2 (3): leaving Live drops a pending wish: going to Usage and back, the wanted session listed later selects nothing', () => {
    startOn(`/?live=${ID}#tok`)
    render(<App />)
    snapshot(one(OTHER, 'beta'))
    open('Usage')
    open('Live')
    snapshot(one(OTHER, 'beta'), one(ID, 'alpha'))
    expect(selected()).toHaveLength(0)
    expect(row(ID)).toHaveAttribute('aria-expanded', 'false')
  })

  it('AC5: a session that first appears in a later snapshot within 10 s is selected', () => {
    vi.useFakeTimers()
    startOn(`/?live=${ID}#tok`)
    render(<App />)
    snapshot(one(OTHER, 'beta'))
    expect(selected()).toHaveLength(0)
    act(() => vi.advanceTimersByTime(9_000))
    snapshot(one(OTHER, 'beta'), one(ID, 'alpha'))
    expect(row(ID)).toHaveAttribute('aria-current', 'true')

  })

  it('AC5: after 10 s the wish is given up: a later snapshot selects nothing', () => {
    vi.useFakeTimers()
    startOn(`/?live=${ID}#tok`)
    render(<App />)
    snapshot(one(OTHER, 'beta'))
    act(() => vi.advanceTimersByTime(10_500))
    snapshot(one(OTHER, 'beta'), one(ID, 'alpha'))
    expect(selected()).toHaveLength(0)
    expect(row(ID)).toHaveAttribute('aria-expanded', 'false')
  })

  it('AC5: the selection is made once: after the user closes the row a new snapshot does not open it again', () => {
    startOn(`/?live=${ID}#tok`)
    render(<App />)
    snapshot(one(ID, 'alpha'))
    fireEvent.click(row(ID))
    expect(row(ID)).toHaveAttribute('aria-expanded', 'false')
    snapshot(one(ID, 'alpha'), one(OTHER, 'beta'))
    expect(row(ID)).toHaveAttribute('aria-expanded', 'false')
  })

  it('AC5 (T121, FR-072): a selected session that leaves the list has no row left; its panel says it is no longer active; no error', () => {
    startOn(`/?live=${ID}#tok`)
    render(<App />)
    snapshot(one(ID, 'alpha'), one(OTHER, 'beta'))
    snapshot(one(OTHER, 'beta'))
    expect(selected()).toHaveLength(0)
    expect(document.getElementById('live-panel')).toHaveTextContent('no longer active')
    expect(screen.queryByRole('alert')).toBeNull()
  })

  it.each([
    ['no id', '/?live#tok'],
    ['an empty id', '/?live=#tok'],
    ['an unknown id', '/?live=ffffffff-0000#tok'],
    ['a script', '/?live=%3Cscript%3E#tok'],
    ['a 65-character id', `/?live=${'a'.repeat(65)}#tok`],
    ['a non-hex letter', '/?live=xyz#tok'],
  ])('AC5: ?live with %s opens Live, selects nothing, shows no error, still strips the query', (_, url) => {
    startOn(url)
    render(<App />)
    viewIs('Live')
    snapshot(one(ID, 'alpha'), one('a'.repeat(65), 'long'))
    expect(selected()).toHaveLength(0)
    expect(document.querySelectorAll('.live-row[aria-expanded="true"]')).toHaveLength(0)
    expect(screen.queryByRole('alert')).toBeNull()
    expect(window.location.search).toBe('')
    expect(window.location.hash).toBe('#tok')
    expect(readToken()).toBe('tok')
  })

  it('AC5: a 64-character id is accepted', () => {
    const id = 'a'.repeat(64)
    startOn(`/?live=${id}#tok`)
    render(<App />)
    snapshot(one(id, 'alpha'))
    expect(row(id)).toHaveAttribute('aria-current', 'true')
  })

  it('AC5: with no parameter the page starts on Today (T188) and leaves the address alone', () => {
    startOn('/?other=1#tok')
    render(<App />)
    viewIs('Today')
    expect(window.location.search).toBe('?other=1')
    expect(readToken()).toBe('tok')
  })
})

describe('Settings and the first-open prompt (T092)', () => {
  const MARK = 'easy-personal-agent-run-asked'
  beforeEach(() => {
    HTMLDialogElement.prototype.showModal = function () {
      this.setAttribute('open', '')
    }
    HTMLDialogElement.prototype.close = function () {
      this.removeAttribute('open')
    }
  })

  it('opens Settings on the Setup page', async () => {
    vi.stubGlobal('fetch', fakeFetch({ agentRun: agentRunOn() }))
    window.localStorage.setItem(MARK, '1')
    render(<App />)
    open('Settings')
    viewIs('Settings')
    expect(await screen.findByRole('heading', { name: 'Agent run account' })).toBeInTheDocument()
    expect(screen.getByText('The app uses this account for every agent run.')).toBeInTheDocument()
  })

  it('offers the choice once on load when the setting is off and the browser holds no mark', async () => {
    vi.stubGlobal('fetch', fakeFetch({ agentRun: agentRunOff }))
    render(<App />)
    const dialog = await screen.findByRole('dialog', { name: 'Choose an account for agent runs' })
    fireEvent.click(within(dialog).getByRole('button', { name: 'Not now' }))
    expect(screen.queryByRole('dialog')).toBeNull()
    expect(window.localStorage.getItem(MARK)).toBe('1')
  })

  it('does not offer it while the Settings tab is open, so that view never goes stale under it', async () => {
    vi.stubGlobal('fetch', fakeFetch({ agentRun: agentRunOff }))
    render(<App />)
    await screen.findByRole('dialog', { name: 'Choose an account for agent runs' })
    open('Settings')
    expect(await screen.findByRole('heading', { name: 'Agent run account' })).toBeInTheDocument()
    expect(screen.queryByRole('dialog')).toBeNull()
    expect(window.localStorage.getItem(MARK)).toBeNull() // not answered: it may come back on another tab
  })

  it('T118 AC3: the one-time prompt waits while Sessions is open, so it never covers a question card there; it comes when another page opens', async () => {
    const fetchStub = fakeFetch({ agentRun: agentRunOff })
    vi.stubGlobal('fetch', fetchStub)
    window.history.replaceState(null, '', '/?live=abcdef12#tok') // the app opens the window on Live (T096)
    render(<App />)
    viewIs('Live')
    await waitFor(() => expect(fetchStub.calls.some((c) => c.url === '/api/agent-run')).toBe(true))
    await act(async () => {})
    expect(screen.queryByRole('dialog')).toBeNull()
    expect(window.localStorage.getItem(MARK)).toBeNull() // not answered: it waits
    open('Usage')
    expect(await screen.findByRole('dialog', { name: 'Choose an account for agent runs' })).toBeInTheDocument()
    window.history.replaceState(null, '', '/')
  })

  it('does not offer it with the mark set, with the setting on, or on a server without the route', async () => {
    for (const [mark, given] of [[true, agentRunOff], [false, agentRunOn()], [false, undefined]]) {
      window.localStorage.clear()
      if (mark) window.localStorage.setItem(MARK, '1')
      vi.stubGlobal('fetch', fakeFetch({ agentRun: given }))
      const { unmount } = render(<App />)
      open('Usage')
      await screen.findByRole('heading', { name: 'Totals' })
      await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
      unmount()
    }
  })

  it('the Warnings & plan page links to Settings when the setting is off', async () => {
    vi.stubGlobal('fetch', fakeFetch({ agentRun: agentRunOff }))
    window.localStorage.setItem(MARK, '1')
    render(<App />)
    open('Warnings and plan')
    await screen.findByRole('heading', { name: 'Warnings and plan' })
    fireEvent.click(await within(screen.getByRole('main')).findByRole('button', { name: 'Settings' }))
    expect(await screen.findByRole('heading', { name: 'Agent run account' })).toBeInTheDocument()
  })
})

it('the top bar holds the Note button on every view (T164)', async () => {
  render(<App />)
  open('Usage')
  expect(await screen.findByRole('heading', { name: 'Totals' })).toBeInTheDocument()
  const bar = () => document.querySelector('header.topbar')
  expect(within(bar()).getByRole('button', { name: 'Note' })).toBeInTheDocument()
  open('Kit')
  expect(await screen.findByRole('heading', { name: /^Kit by project/ })).toBeInTheDocument()
  expect(within(bar()).getByRole('button', { name: 'Note' })).toBeInTheDocument()
})
