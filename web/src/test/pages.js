// T188: the old views now live as pages and tabs (docs/design/redesign-v2/Coverage.dc.html). `open(view)` clicks the page in the sidebar, then the tab;
// `viewIs(view)` checks that page is current and that tab pressed. Views keep their old names here so the tests read as before.
import { expect } from 'vitest'
import { fireEvent, screen, within } from '@testing-library/react'

export const WHERE = {
  Today: ['Today'],
  Live: ['Sessions'],
  Brain: ['Brain'],
  Watch: ['Usage', 'Overview'],
  Usage: ['Usage', 'Overview'],
  Breakdown: ['Usage', 'Breakdown'],
  'Warnings and plan': ['Usage', 'Fix plan'],
  Board: ['Kit', 'Board'],
  Workflow: ['Kit', 'Workflow'],
  Changes: ['Kit', 'Changes'],
  Memory: ['Kit', 'Memory'],
  Kit: ['Kit', 'Kit health'],
  'First run': ['Setup', 'Get started'],
  Workspaces: ['Setup', 'Workspaces'],
  Agents: ['Setup', 'Accounts'],
  'Scheduled jobs': ['Setup', 'Scheduled jobs'],
  Settings: ['Setup', 'Settings'],
}
export const nav = () => screen.getByRole('navigation', { name: 'Views' })
export const pageButton = (page) => within(nav()).getByRole('button', { name: new RegExp(`^${page}`) }) // a badge may follow the name
export const tabs = (page) => within(screen.getByRole('group', { name: `${page} view` }))
export const open = (view) => {
  const [page, tab] = WHERE[view]
  fireEvent.click(pageButton(page))
  if (tab) fireEvent.click(tabs(page).getByRole('button', { name: tab }))
}
export const viewIs = (view) => {
  const [page, tab] = WHERE[view]
  expect(pageButton(page)).toHaveAttribute('aria-current', 'page')
  if (tab) expect(tabs(page).getByRole('button', { name: tab })).toHaveAttribute('aria-pressed', 'true')
}

// T193: Sessions, Brain, Kit and Scheduled jobs are hidden from the rail until Labs is on (Settings > Show Labs pages, remembered in localStorage).
// A test that clicks one of them in the rail calls this first, after it clears localStorage and before it renders App.
export const labsOn = () => window.localStorage.setItem('easy-personal.labs', '1')
