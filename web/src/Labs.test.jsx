import { render, screen, fireEvent, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import App from './App.jsx'
import { nav, pageButton, tabs } from './test/pages.js'
import { fakeFetch } from './test/fixtures.js'

const KEY = 'easy-personal.labs'
const railNames = () => within(nav()).getAllByRole('button').map((b) => b.textContent.replace(/\d+$/, ''))
const setupTabs = () => tabs('Setup').getAllByRole('button').map((b) => b.textContent)
const toSettings = async () => {
  fireEvent.click(pageButton('Setup'))
  fireEvent.click(tabs('Setup').getByRole('button', { name: 'Settings' }))
  return screen.findByRole('switch', { name: 'Show Labs pages' })
}

beforeEach(() => {
  window.location.hash = '#secret-token'
  window.history.replaceState(null, '', '/#secret-token')
  window.localStorage.clear()
  vi.stubGlobal('fetch', fakeFetch())
})
afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

describe('T193: Labs', () => {
  it('AC1: first start, the rail is Today, Usage, Setup and Setup has no Scheduled jobs tab', () => {
    render(<App />)
    expect(railNames()).toEqual(['Today', 'Usage', 'Setup'])
    expect(within(nav()).getAllByRole('button')).toHaveLength(3) // P3-2: exactly these three, in this order
    fireEvent.click(pageButton('Setup'))
    expect(setupTabs()).toEqual(['Get started', 'Workspaces', 'Accounts', 'Settings'])
  })

  it('AC2/AC3: Settings has the off switch with its note; on brings back all six pages and Scheduled jobs, and a reload keeps it', async () => {
    const first = render(<App />)
    const sw = await toSettings()
    expect(sw).toHaveAttribute('aria-checked', 'false')
    expect(screen.getByText(/Sessions, Brain, Kit and Scheduled jobs/)).toBeInTheDocument()
    fireEvent.click(sw)
    expect(sw).toHaveAttribute('aria-checked', 'true')
    expect(railNames()).toEqual(['Today', 'Sessions', 'Brain', 'Usage', 'Kit', 'Setup'])
    expect(setupTabs()).toEqual(['Get started', 'Workspaces', 'Accounts', 'Scheduled jobs', 'Settings'])
    expect(window.localStorage.getItem(KEY)).toBe('1')
    first.unmount()
    render(<App />)
    expect(railNames()).toEqual(['Today', 'Sessions', 'Brain', 'Usage', 'Kit', 'Setup'])
  })

  it('turning Labs off while on a Labs tab stays on it; the tab bar just drops the entry', async () => {
    window.localStorage.setItem(KEY, '1')
    render(<App />)
    fireEvent.click(pageButton('Setup'))
    fireEvent.click(tabs('Setup').getByRole('button', { name: 'Scheduled jobs' }))
    expect(await screen.findByRole('heading', { name: 'Scheduled jobs' })).toBeInTheDocument()
    fireEvent.click(tabs('Setup').getByRole('button', { name: 'Settings' }))
    fireEvent.click(await screen.findByRole('switch', { name: 'Show Labs pages' }))
    expect(railNames()).toEqual(['Today', 'Usage', 'Setup'])
    expect(setupTabs()).toEqual(['Get started', 'Workspaces', 'Accounts', 'Settings'])
  })

  it('AC4: with Labs off, Today draws no tile to a hidden page, and the scope note names none', async () => {
    render(<App />)
    await screen.findByRole('button', { name: /^Check usage and limits/ })
    expect(screen.queryByRole('button', { name: /Follow the kit work|Ask the brain|Watch and answer|Start a session/ })).toBeNull()
    expect(screen.queryByText(/Kit and Board/)).toBeNull()
  })

  it('AC4: with Labs on, Today links to Kit and opens it', async () => {
    window.localStorage.setItem(KEY, '1')
    render(<App />)
    fireEvent.click(await screen.findByRole('button', { name: /Follow the kit work/ }))
    expect(await screen.findByRole('heading', { level: 1, name: 'Kit' })).toBeInTheDocument()
  })

  it('AC4: with Labs off, a start address naming a session opens Sessions', async () => {
    window.history.replaceState(null, '', '/?live=abcdef12#secret-token')
    render(<App />)
    expect(await screen.findByRole('heading', { level: 1, name: 'Sessions' })).toBeInTheDocument()
    expect(railNames()).toEqual(['Today', 'Usage', 'Setup'])
  })

  it('AC5: with Labs off after a Labs page was open, a reload opens on Today', async () => {
    window.localStorage.setItem(KEY, '1')
    const first = render(<App />)
    fireEvent.click(pageButton('Brain'))
    window.localStorage.setItem(KEY, '0')
    first.unmount()
    render(<App />)
    expect(screen.getByRole('heading', { level: 1, name: 'Today' })).toBeInTheDocument()
    expect(pageButton('Today')).toHaveAttribute('aria-current', 'page')
  })

  it.each([
    ['junk', 'maybe'],
    ['empty', ''],
  ])('Labs is off when storage holds %s', (_, value) => {
    window.localStorage.setItem(KEY, value)
    render(<App />)
    expect(railNames()).toEqual(['Today', 'Usage', 'Setup'])
  })

  it('Labs is off and nothing throws when storage is blocked', () => {
    vi.spyOn(Storage.prototype, 'getItem').mockImplementation(() => {
      throw new Error('blocked')
    })
    render(<App />)
    expect(railNames()).toEqual(['Today', 'Usage', 'Setup'])
  })
})
