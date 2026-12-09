import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { render, screen, fireEvent, waitFor, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import App from './App.jsx'
import { abstainedText, costText, readAtText } from './format.js'
import { projectHealth } from './KitView.jsx'
import { fakeFetch } from './test/fixtures.js'

// T177: labels and wording of the UX scan (UX-02, 04, 05, 06, 20, 25, 35). jsdom applies no CSS, so UX-02 pins the rule itself.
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

const nav = () => screen.getByRole('navigation', { name: 'Views' })

describe('UX-02: the scope line', () => {
  it('wraps instead of being cut with an ellipsis', () => {
    const rule = app.match(/\n\.topbar-scope \{([^}]*)\}/)?.[1] ?? ''
    expect(rule).not.toBe('')
    expect(rule).not.toContain('text-overflow: ellipsis')
    expect(rule).not.toContain('white-space: nowrap')
    expect(rule).toContain('overflow-wrap: anywhere')
  })
})

describe('UX-06: nav label = page title', () => {
  it.each([
    ['Scheduled jobs', 'Scheduled jobs'],
    ['Warnings and plan', 'Warnings and plan'],
    ['Kit', 'Kit'],
  ])('the nav item "%s" opens a page titled "%s", and the top bar says the same', async (item, title) => {
    render(<App />)
    fireEvent.click(within(nav()).getByRole('button', { name: item }))
    expect(await screen.findByRole('heading', { level: 1, name: title })).toBeInTheDocument()
    expect(within(screen.getByRole('banner')).getByText(title, { selector: '.topbar-title' })).toBeInTheDocument()
  })
})

describe('UX-04: one name for the cache value', () => {
  it('the rail card and the Usage tile are both "Cache hit ratio"', async () => {
    render(<App />)
    await waitFor(() => expect(document.querySelector('.rail')).not.toBeNull())
    expect(await within(document.querySelector('.rail')).findByRole('heading', { name: 'Cache hit ratio' })).toBeInTheDocument()
    expect(await within(screen.getByRole('main')).findByRole('heading', { name: 'Cache hit ratio' })).toBeInTheDocument()
    expect(screen.queryByText(/Cache reuse/)).toBeNull()
  })
})

describe('UX-05: Plan limits once per screen', () => {
  it('on Watch the rail leaves out its Plan limits card; on other views it stays', async () => {
    render(<App />)
    expect(await screen.findByRole('heading', { name: 'Plan limits' })).toBeInTheDocument()
    fireEvent.click(within(nav()).getByRole('button', { name: 'Watch' }))
    await screen.findByRole('heading', { level: 1, name: 'Watch' })
    expect(document.querySelector('.rail')).not.toBeNull()
    expect(within(document.querySelector('.rail')).queryByRole('heading', { name: 'Plan limits' })).toBeNull()
  })
})

describe('UX-20: cost cells in plain words', () => {
  const cost = (usd, models) => ({ usd, abstained_models: models })
  it('names the models whose price is not known, never "abstained"', () => {
    expect(costText(cost(null, ['claude-sonnet-4-5']))).toBe('price not known for claude-sonnet-4-5')
    expect(costText(cost(1.5, ['a', 'b']))).toBe('$1.50 + price not known for a, b')
    expect(costText(cost(null, []))).toBe('price not known')
    expect(abstainedText(cost(null, ['claude-sonnet-4-5']))).toBe('price not known for claude-sonnet-4-5')
    expect(abstainedText(cost(2, []))).toBe('')
  })
})

describe('UX-25: one read-time format', () => {
  it('readAtText is "Read at" and the local time', () => {
    const at = new Date(2026, 11, 8, 18, 31, 47).getTime()
    expect(readAtText(at)).toBe(`Read at ${new Date(at).toLocaleTimeString()}`)
  })
})

describe('UX-35: the Kit badge matches the "Not set up here" footer', () => {
  it('a project with some parts not set up is "Partly set up", not "Healthy"', () => {
    const parts = { kernel: { status: 'no data' }, verifier: { status: 'no data' }, git: { status: 'ok', commits: 3 } }
    expect(projectHealth({ parts })).toEqual({ level: 'partial', text: 'Partly set up' })
  })
  it('a part that is not in use does not count as not set up', () => {
    const parts = { kernel: { status: 'ok', error_rate: 0 }, context: { status: 'not in use' }, verifier: { status: 'ok' }, git: { status: 'ok', commits: 1 } }
    expect(projectHealth({ parts })).toEqual({ level: 'healthy', text: 'Healthy' })
  })
  it('a part that is missing from the answer counts as not set up, as in the footer', () => {
    expect(projectHealth({ parts: { kernel: { status: 'ok', error_rate: 0 } } })).toEqual({ level: 'partial', text: 'Partly set up' })
  })
  it('a needs-attention reason still wins over "Partly set up"', () => {
    const parts = { kernel: { status: 'ok', error_rate: 0.5 }, verifier: { status: 'no data' } }
    expect(projectHealth({ parts }).level).toBe('attention')
  })
})
