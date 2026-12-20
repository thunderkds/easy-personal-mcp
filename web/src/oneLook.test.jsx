import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { act, fireEvent, render as rtlRender, screen, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import App from './App.jsx'
import { labsOn } from './test/pages.js'
import AgentsView from './AgentsView.jsx'
import SavedReports from './SavedReports.jsx'
import Timeline from './Timeline.jsx'
import { ToastProvider } from './Toast.jsx'
import WorkspacesView from './WorkspacesView.jsx'
import { agentRunOn, emptySessions, fakeFetch, workspaceOverrides } from './test/fixtures.js'
import { appServer } from './test/appSessions.js'

// T179: one look for actions, sections and filters (UX-13, 14, 23, 24, 32). jsdom applies no CSS, so the shared looks pin the rules themselves.
const app = readFileSync(resolve(process.cwd(), 'src/app.css'), 'utf8')
const rule = (selector) => app.match(new RegExp(`^${selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')} \\{[^}]*\\}`, 'm'))?.[0] ?? ''

class FakeEventSource {
  constructor(url) {
    this.url = url
  }
  addEventListener() {}
  close() {}
}

beforeEach(() => {
  window.location.hash = '#secret-token'
  window.localStorage.clear()
  labsOn() // these tests click Sessions, Brain, Kit or Scheduled jobs in the rail (T193)
  vi.stubGlobal('EventSource', FakeEventSource)
  vi.stubGlobal('fetch', fakeFetch())
})
afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

const render = (ui) => rtlRender(ui, ui.type === App ? undefined : { wrapper: ToastProvider })

describe('UX-13: one primary button style (.solid) for the main action of each screen', () => {
  it('CSS: .solid is the filled accent button on every page, not only First run, Workflow and Jobs', () => {
    expect(app).toMatch(/^main button\.solid:not\(:disabled\)[^{]*\{[^}]*background: var\(--color-accent\);/m)
  })

  it('Sessions: New session is solid', async () => {
    const base = fakeFetch({ agentRun: agentRunOn(), ...workspaceOverrides({ workspaces: { workspaces: [{ id: 2, name: 'company', is_orphan: false, repos: ['/work/company'] }] } }) })
    const server = appServer()
    vi.stubGlobal('fetch', (url, init) => (new URL(String(url), 'http://127.0.0.1').pathname.startsWith('/api/app-sessions') ? server(url, init) : base(url, init)))
    render(<App />)
    fireEvent.click(within(screen.getByRole('navigation', { name: 'Views' })).getByRole('button', { name: /^Sessions/ })) // T188: Live is the Sessions page
    expect(await screen.findByRole('button', { name: 'New session' })).toHaveClass('solid')
  })

  it('Workspaces: + Add workspace is solid, and so is Save in the new-workspace form', async () => {
    vi.stubGlobal('fetch', fakeFetch(workspaceOverrides()))
    render(<WorkspacesView />)
    const add = await screen.findByRole('button', { name: '+ Add workspace' })
    expect(add).toHaveClass('solid')
    fireEvent.click(add)
    expect(await screen.findByRole('button', { name: 'Save' })).toHaveClass('solid')
  })

  it('Agents: Create is solid', async () => {
    render(<AgentsView />)
    expect(await screen.findByRole('button', { name: 'Create' })).toHaveClass('solid')
  })
})

describe('UX-14: Usage and Warnings sections are cards with one heading size', () => {
  it('Usage: Session timeline is a card', () => {
    render(<Timeline data={emptySessions} />)
    expect(screen.getByRole('heading', { name: /^Session timeline/ }).closest('section')).toHaveClass('card')
  })

  it('Warnings: Saved reports is a card', async () => {
    render(<SavedReports command="/x" />)
    await act(() => Promise.resolve())
    expect(screen.getByRole('heading', { name: 'Saved reports' }).closest('section')).toHaveClass('card')
  })

  it('CSS: a heading in a card head (Outlier sessions) has the size of the other card headings', () => {
    expect(app).toMatch(/\.card > \.card-head > h2[^{]*\{[^}]*font-size: var\(--fs-section\)/)
  })
})

describe('UX-24: one filter-label look', () => {
  it('CSS: the Board and Live filter label has the look of a form field label: no mono, the same size and colour', () => {
    const filter = rule('.board-filter')
    const field = rule('.field')
    expect(filter).not.toMatch(/font-family/)
    expect(filter).toMatch(/font-size: var\(--fs-cell\);/)
    expect(field).toMatch(/font-size: var\(--fs-cell\);/)
    expect(filter).toMatch(/color: var\(--color-secondary\);/)
    expect(field).toMatch(/color: var\(--color-secondary\);/)
  })
})

describe('UX-32: Workspaces card', () => {
  it('one main button: New session is the card\'s primary, Open and Continue in app are not', async () => {
    vi.stubGlobal('fetch', fakeFetch(workspaceOverrides()))
    render(<WorkspacesView onNewSession={() => {}} onContinueInApp={() => {}} />)
    const company = await screen.findByRole('region', { name: 'company' })
    const marked = within(company)
      .getAllByRole('button')
      .filter((b) => b.classList.contains('primary') || b.classList.contains('solid'))
    expect(marked.map((b) => b.textContent)).toEqual(['New session'])
  })

  it('without New session (no handler), Open is the card\'s main button', async () => {
    vi.stubGlobal('fetch', fakeFetch(workspaceOverrides()))
    render(<WorkspacesView />)
    const company = await screen.findByRole('region', { name: 'company' })
    expect(within(company).getByRole('button', { name: 'Open' })).toHaveClass('primary')
  })
})
