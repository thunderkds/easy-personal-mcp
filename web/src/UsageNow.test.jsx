import { fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import UsageNow, { limitAccounts, startOfToday } from './UsageNow.jsx'
import { accountsStatus, fakeFetch } from './test/fixtures.js'

// T188: the sidebar's "usage now" widget with its account picker.
beforeEach(() => {
  window.location.hash = '#secret-token'
  window.localStorage.clear()
})
afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

const widget = () => screen.getByRole('region', { name: '// usage now' })

it('lists only confirmed Claude accounts with a fresh limit: a bare, a stale or a Codex account is not offered', () => {
  const names = limitAccounts(accountsStatus).map((a) => a.label)
  expect(names).toContain('Claude default')
  expect(names).toContain('Claude personal')
  expect(names).not.toContain('Claude bare')
  expect(names).not.toContain('Claude old')
  expect(names).not.toContain('Codex')
})

it('shows the first account: its 5-hour and weekly bars, and today\u2019s tokens and API-equivalent cost of that account', async () => {
  const fetch = fakeFetch({ accounts: accountsStatus })
  vi.stubGlobal('fetch', fetch)
  render(<UsageNow onOpenUsage={() => {}} />)
  expect(await within(widget()).findByRole('img', { name: 'Claude default 5-hour limit 43%' })).toBeInTheDocument()
  expect(within(widget()).getByRole('img', { name: 'Claude default Weekly limit 75%' })).toBeInTheDocument()
  expect(await within(widget()).findByText(/ tokens$/)).toBeInTheDocument()
  expect(within(widget()).getByText('API-equivalent')).toBeInTheDocument()
  const today = fetch.calls.map((c) => new URL(c.url, 'http://x')).find((u) => u.pathname === '/api/usage/breakdown')
  expect(today.searchParams.get('by')).toBe('day')
  expect(today.searchParams.get('account')).toBe('1')
  expect(today.searchParams.get('since')).toBe(startOfToday())
})

it('the picker is a menu: choosing another account shows its bars, reads its day and is remembered', async () => {
  const fetch = fakeFetch({ accounts: accountsStatus })
  vi.stubGlobal('fetch', fetch)
  const { unmount } = render(<UsageNow onOpenUsage={() => {}} />)
  const pick = await within(widget()).findByRole('button', { name: 'Choose account, now Claude default' })
  expect(pick).toHaveAttribute('aria-haspopup', 'menu')
  fireEvent.click(pick)
  expect(pick).toHaveAttribute('aria-expanded', 'true')
  const menu = screen.getByRole('menu', { name: 'Accounts' })
  expect(within(menu).getByRole('menuitemradio', { name: /Claude default/ })).toHaveAttribute('aria-checked', 'true')
  fireEvent.click(within(menu).getByRole('menuitemradio', { name: /Claude personal/ }))
  expect(screen.queryByRole('menu')).not.toBeInTheDocument()
  expect(await within(widget()).findByRole('img', { name: 'Claude personal 5-hour limit 92%' })).toBeInTheDocument()
  await waitFor(() => expect(fetch.calls.some((c) => c.url.includes('/api/usage/breakdown') && c.url.includes('account=2'))).toBe(true))
  unmount()
  render(<UsageNow onOpenUsage={() => {}} />)
  expect(await within(widget()).findByRole('img', { name: 'Claude personal 5-hour limit 92%' })).toBeInTheDocument()
})

it('Escape closes the menu and gives focus back to the picker', async () => {
  vi.stubGlobal('fetch', fakeFetch({ accounts: accountsStatus }))
  render(<UsageNow onOpenUsage={() => {}} />)
  const pick = await within(widget()).findByRole('button', { name: /Choose account/ })
  fireEvent.click(pick)
  fireEvent.keyDown(screen.getByRole('menu'), { key: 'Escape' })
  expect(screen.queryByRole('menu')).not.toBeInTheDocument()
  expect(pick).toHaveFocus()
})

it('with no account that has limits it says so, still shows today and Open usage', async () => {
  const onOpenUsage = vi.fn()
  vi.stubGlobal('fetch', fakeFetch()) // the plain accounts list has no status-line limits
  render(<UsageNow onOpenUsage={onOpenUsage} />)
  expect(await within(widget()).findByText('No plan limits yet.')).toBeInTheDocument()
  expect(within(widget()).queryByRole('button', { name: /Choose account/ })).not.toBeInTheDocument()
  fireEvent.click(within(widget()).getByRole('button', { name: 'Open usage →' }))
  expect(onOpenUsage).toHaveBeenCalled()
})

it('a failed accounts read shows no data and nothing else breaks', async () => {
  vi.stubGlobal('fetch', fakeFetch({ status: 500 }))
  render(<UsageNow onOpenUsage={() => {}} />)
  expect((await within(widget()).findAllByText('no data')).length).toBeGreaterThan(0)
})
