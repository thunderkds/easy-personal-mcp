import { fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import JobsView from './JobsView.jsx'

// "Now" is fixed so the relative "last run" text is stable; only Date is faked.
const NOW = new Date('2026-10-31T12:00:00Z')

const jobs = {
  jobs: [
    { name: 'easy-personal-ingest.timer', kind: 'systemd', command: 'easy-personal', schedule: 'daily', next_run: '2026-10-31T13:00:00Z', last_run: '2026-10-31T11:48:00Z', last_exit: 0 },
    { name: 'tidy.timer', kind: 'systemd', command: 'claude', schedule: 'weekly', next_run: null, last_run: '2026-10-30T12:00:00Z', last_exit: 1 },
    { name: 'fresh.timer', kind: 'systemd', command: 'claude', schedule: 'hourly', next_run: '2026-10-31T13:00:00Z', last_run: null, last_exit: null },
    { name: '(crontab) claude', kind: 'cron', command: 'claude', schedule: '0 7 * * 1-5', next_run: '2026-11-02T00:00:00Z', last_run: null, last_exit: null },
  ],
  hidden: 1,
  sources: { systemd: 'ok', cron: 'ok' },
}

function stub(body, status = 200) {
  const fn = vi.fn(async () => ({ ok: status === 200, status, json: async () => body }))
  vi.stubGlobal('fetch', fn)
  return fn
}
const row = (name) => screen.getByRole('rowheader', { name }).closest('tr')
const cells = (name) => within(row(name)).getAllByRole('cell').map((c) => c.textContent)

beforeEach(() => {
  window.location.hash = '#secret-token'
  vi.useFakeTimers({ toFake: ['Date'] })
  vi.setSystemTime(NOW)
})
afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
})

describe('Scheduled view (HUN-163)', () => {
  it('asks for /api/jobs with the token and shows the six columns', async () => {
    const fn = stub(jobs)
    render(<JobsView />)
    await screen.findByRole('table')
    expect(fn.mock.calls[0][0]).toBe('/api/jobs')
    expect(fn.mock.calls[0][1].headers['X-Dashboard-Token']).toBe('secret-token')
    const heads = within(screen.getByRole('table')).getAllByRole('columnheader').map((h) => h.textContent)
    expect(heads).toEqual(['Job', 'Kind', 'Schedule', 'Next run', 'Last run', 'Last exit'])
  })

  it('shows a row per job with kind, schedule, next run, last run and exit code', async () => {
    stub(jobs)
    render(<JobsView />)
    await screen.findByRole('table')
    const own = cells('easy-personal-ingest.timer')
    expect(own.slice(0, 2)).toEqual(['systemd', 'daily'])
    expect(own[2]).toBe(new Date('2026-10-31T13:00:00Z').toLocaleString())
    expect(own[3]).toBe('12 min ago')
    expect(own[4]).toBe('✓ 0')
    expect(cells('(crontab) claude').slice(0, 2)).toEqual(['cron', '0 7 * * 1-5'])
  })

  it('marks a failed run, a timer that never ran, and shows cron last run as not recorded', async () => {
    stub(jobs)
    render(<JobsView />)
    await screen.findByRole('table')
    expect(cells('tidy.timer')[3]).toBe('1 d ago')
    expect(cells('tidy.timer')[4]).toBe('✗ 1')
    expect(cells('tidy.timer')[2]).toBe('—')
    expect(cells('fresh.timer').slice(3)).toEqual(['never', '—'])
    expect(cells('(crontab) claude').slice(3)).toEqual(['not recorded', '—'])
    expect(within(row('tidy.timer')).getByText('✗ 1')).toHaveClass('error')
  })

  it('has the footer with the hidden count and the not-included note', async () => {
    stub(jobs)
    render(<JobsView />)
    await screen.findByRole('table')
    expect(screen.getByText('1 other job hidden · /loop jobs and cloud routines are not included')).toBeInTheDocument()
  })

  it('pluralizes the hidden count and says "no other jobs" when none is hidden', async () => {
    stub({ ...jobs, hidden: 3 })
    const { unmount } = render(<JobsView />)
    expect(await screen.findByText(/^3 other jobs hidden/)).toBeInTheDocument()
    unmount()
    stub({ ...jobs, hidden: 0 })
    render(<JobsView />)
    expect(await screen.findByText(/^No other jobs hidden · /)).toBeInTheDocument()
  })

  it('says "no data" for a kind that could not be read and still renders the other', async () => {
    stub({ jobs: [jobs.jobs[3]], hidden: 0, sources: { systemd: 'no data', cron: 'ok' } })
    render(<JobsView />)
    await screen.findByRole('table')
    expect(screen.getByText('systemd timers: no data (no systemctl or no user session)')).toBeInTheDocument()
    expect(screen.queryByText(/^crontab: no data/)).not.toBeInTheDocument()
    expect(row('(crontab) claude')).toBeInTheDocument()
  })

  it('shows no empty table, keeping the footer', async () => {
    stub({ jobs: [], hidden: 2, sources: { systemd: 'ok', cron: 'no data' } })
    render(<JobsView />)
    expect(await screen.findByText('No jobs made outside this app found.')).toBeInTheDocument()
    expect(screen.queryByRole('table')).not.toBeInTheDocument()
    expect(screen.getByText(/^2 other jobs hidden/)).toBeInTheDocument()
    expect(screen.getByText('crontab: no data (no crontab for this user)')).toBeInTheDocument()
  })

  it('shows an alert when the request fails', async () => {
    stub({}, 500)
    render(<JobsView />)
    expect(await screen.findByRole('alert')).toHaveTextContent('Could not load scheduled jobs')
  })
})

// T173: the jobs the app made (T172's routes): an empty state, the New/Edit form, the actions of each own job.
const OWN = {
  kind: 'systemd',
  own: true,
  id: 'a1b2c3d4',
  unit: 'easy-personal-job-a1b2c3d4.timer',
  paused: false,
  next_run: '2026-11-01T08:00:00Z',
  last_run: null,
  last_exit: null,
  last_result: null,
  name: 'Morning check',
  command: 'claude',
  schedule: '*-*-* 08:00:00',
  editable: true,
  settings: { name: 'Morning check', preset: 'claude', repo: '/home/me/r1', prompt: 'look at the board', schedule: { kind: 'daily', at: '08:00' } },
}
const FAILED = {
  ...OWN,
  id: '0000beef',
  unit: 'easy-personal-job-0000beef.timer',
  name: 'Nightly ingest',
  command: 'easy-personal',
  last_run: '2026-10-31T11:00:00Z',
  last_exit: 2,
  last_result: 'failed',
  settings: { name: 'Nightly ingest', preset: 'ingest', schedule: { kind: 'weekly', day: 'tue', at: '23:30' } },
}
const EDITED = { ...OWN, id: '0000cafe', unit: 'easy-personal-job-0000cafe.timer', name: 'easy-personal-job-0000cafe.timer', command: null, schedule: null, editable: false, reason: 'the unit file was changed by hand', settings: undefined }
const RUNS = ['2026-11-01T08:00:00Z', '2026-11-02T08:00:00Z', '2026-11-03T08:00:00Z']
const ACCOUNTS = {
  accounts: [
    { id: 1, label: 'home', provider: 'claude', status: 'confirmed', folder: '/home/me/.claude' },
    { id: 2, label: 'work', provider: 'claude', status: 'confirmed', folder: '/home/me/.claude-work' },
    { id: 3, label: 'old', provider: 'claude', status: 'detected', folder: '/home/me/.claude-old' },
  ],
}
const WORKSPACES = { workspaces: [{ repos: ['/home/me/r1', '/home/me/r2'] }] }

/** A fake server: `routes` maps "METHOD path" to a body, a [status, body] pair, or body => [status, body]; every call is kept. */
function server(listBody, routes = {}) {
  const calls = []
  let list = listBody
  const fn = vi.fn(async (url, init = {}) => {
    const method = init.method ?? 'GET'
    const body = init.body ? JSON.parse(init.body) : undefined
    calls.push({ method, url, body })
    const key = `${method} ${url}`
    let status = 200
    let answer
    if (key === 'GET /api/jobs') answer = list
    else if (key === 'GET /api/accounts?by=account') answer = ACCOUNTS
    else if (key === 'GET /api/workspaces') answer = WORKSPACES
    else if (key === 'POST /api/jobs/preview') answer = { calendar: 'x', next: RUNS }
    if (key in routes) {
      const route = routes[key]
      ;[status, answer] = typeof route === 'function' ? route(body) : Array.isArray(route) ? route : [200, route]
    }
    return { ok: status >= 200 && status < 300, status, json: async () => answer }
  })
  vi.stubGlobal('fetch', fn)
  return {
    calls,
    writes: () => calls.filter((c) => c.method !== 'GET' && c.url !== '/api/jobs/preview'),
    setList: (next) => {
      list = next
    },
  }
}
const listOf = (...rows) => ({ jobs: rows, hidden: 0, sources: { systemd: 'ok', cron: 'ok' } })
const card = (name) => screen.getByRole('heading', { name, level: 3 }).closest('li')

describe('Scheduled jobs made by the app (T173)', () => {
  it('explains itself when no job is made here, with a New job button', async () => {
    server(listOf(jobs.jobs[0]))
    render(<JobsView />)
    expect(
      await screen.findByText("Scheduled jobs run a command for you at set times, e.g. a daily summary of yesterday's sessions at 08:00."),
    ).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'New job' })).toBeEnabled()
    expect(screen.queryByText('No agent jobs found.')).not.toBeInTheDocument()
  })

  it('turns New job off with the reason when there is no user systemd', async () => {
    server({ jobs: [], hidden: 0, sources: { systemd: 'no data', cron: 'ok' } })
    render(<JobsView />)
    const button = await screen.findByRole('button', { name: 'New job' })
    expect(button).toBeDisabled()
    expect(button).toHaveAccessibleDescription('systemd timers: no data (no systemctl or no user session)')
  })

  it('shows each own job: what, when in plain words, next and last run, result, and its actions named with the job', async () => {
    server(listOf(OWN, FAILED))
    render(<JobsView />)
    const own = within(await screen.findByRole('heading', { name: 'Morning check', level: 3 }).then((h) => h.closest('li')))
    expect(own.getByText('Claude: “look at the board” in r1')).toBeInTheDocument()
    expect(own.getByText('Every day at 08:00')).toBeInTheDocument()
    expect(own.getByText(new Date('2026-11-01T08:00:00Z').toLocaleString())).toBeInTheDocument()
    expect(own.getByText('never')).toBeInTheDocument()
    for (const name of ['Edit: Morning check', 'Pause: Morning check', 'Run now: Morning check', 'Delete: Morning check', 'Output: Morning check'])
      expect(own.getByRole('button', { name })).toBeInTheDocument()
    const failed = within(card('Nightly ingest'))
    expect(failed.getByText('Read new sessions (easy-personal ingest)')).toBeInTheDocument()
    expect(failed.getByText('Every Tuesday at 23:30')).toBeInTheDocument()
    expect(failed.getByText('1 h ago')).toBeInTheDocument()
    expect(failed.getByText('✗ 2')).toHaveClass('error')
  })

  it('shows a hand-edited own job read-only with its reason, and foreign jobs as made outside this app', async () => {
    server(listOf(EDITED, jobs.jobs[0]))
    render(<JobsView />)
    const edited = within(await screen.findByRole('heading', { name: 'easy-personal-job-0000cafe.timer', level: 3 }).then((h) => h.closest('li')))
    expect(edited.getByText('Read-only: the unit file was changed by hand')).toBeInTheDocument()
    expect(edited.queryByRole('button')).not.toBeInTheDocument()
    expect(screen.getByRole('heading', { name: 'Made outside this app', level: 2 })).toBeInTheDocument()
    expect(within(screen.getByRole('table')).queryByRole('button')).not.toBeInTheDocument()
  })

  it('opens the last output lines and says when a line was hidden', async () => {
    const lines = ['2026-10-31T08:00:01+00:00 host claude[1]: done', '(hidden: looks like a secret)']
    server(listOf(OWN), { 'GET /api/jobs/a1b2c3d4/output': { lines } })
    render(<JobsView />)
    const toggle = await screen.findByRole('button', { name: 'Output: Morning check' })
    expect(toggle).toHaveAttribute('aria-expanded', 'false')
    fireEvent.click(toggle)
    expect(await screen.findByText(/host claude\[1\]: done/)).toBeInTheDocument()
    expect(toggle).toHaveAttribute('aria-expanded', 'true')
    expect(screen.getByText('A line that looked like a secret is hidden.')).toBeInTheDocument()
  })

  it('makes a Daily at 08:00 job: the next runs come from the server, Save sends the T172 body, the job is listed and focused', async () => {
    const s = server(listOf(), {
      'POST /api/jobs': (body) => {
        s.setList(listOf(OWN))
        return [201, { id: OWN.id }]
      },
    })
    render(<JobsView />)
    fireEvent.click(await screen.findByRole('button', { name: 'New job' }))
    const form = within(await screen.findByRole('form', { name: 'New job' }))
    fireEvent.change(form.getByLabelText('Name'), { target: { value: 'Morning check' } })
    expect(form.getByRole('group', { name: 'What to run' })).toBeInTheDocument()
    fireEvent.click(form.getByRole('radio', { name: /Ask Claude/ }))
    await form.findByRole('option', { name: 'r2 (/home/me/r2)' })
    fireEvent.change(form.getByLabelText('Repo'), { target: { value: '/home/me/r1' } })
    expect(form.getByLabelText('Repo')).toHaveDisplayValue('r1 (/home/me/r1)') // review P2: the repo name first, so a cut path still shows it
    expect(form.getAllByRole('option').map((o) => o.textContent)).not.toContain('old')
    fireEvent.change(form.getByLabelText('Prompt'), { target: { value: 'look at the board' } })
    expect(form.getByRole('group', { name: 'When' })).toBeInTheDocument()
    fireEvent.click(form.getByRole('radio', { name: 'Daily at' }))
    fireEvent.change(form.getByLabelText('Time'), { target: { value: '08:00' } })
    const next = within(await form.findByRole('list', { name: 'Next runs' }))
    await waitFor(() => expect(next.getAllByRole('listitem')).toHaveLength(3))
    expect(s.calls.filter((c) => c.url === '/api/jobs/preview').at(-1).body).toEqual({ schedule: { kind: 'daily', at: '08:00' } })
    fireEvent.click(form.getByRole('button', { name: 'Save job' }))
    await waitFor(() => expect(screen.getByRole('button', { name: 'Edit: Morning check' })).toHaveFocus())
    expect(s.writes()).toEqual([
      {
        method: 'POST',
        url: '/api/jobs',
        body: { name: 'Morning check', preset: 'claude', repo: '/home/me/r1', prompt: 'look at the board', schedule: { kind: 'daily', at: '08:00' }, confirmed: true },
      },
    ])
    expect(screen.getByRole('status')).toHaveTextContent('Job saved.')
  })

  it('sends no repo, account or prompt for another preset, and the day for Weekly', async () => {
    const s = server(listOf(), { 'POST /api/jobs': [201, { id: 'ffff0000' }] })
    render(<JobsView />)
    fireEvent.click(await screen.findByRole('button', { name: 'New job' }))
    const form = within(await screen.findByRole('form', { name: 'New job' }))
    fireEvent.change(form.getByLabelText('Name'), { target: { value: 'Brain' } })
    fireEvent.click(form.getByRole('radio', { name: /easy-brain next/ }))
    expect(form.queryByLabelText('Prompt')).not.toBeInTheDocument()
    fireEvent.click(form.getByRole('radio', { name: 'Weekly on' }))
    fireEvent.change(form.getByLabelText('Day'), { target: { value: 'fri' } })
    fireEvent.change(form.getByLabelText('Time'), { target: { value: '17:15' } })
    fireEvent.click(form.getByRole('button', { name: 'Save job' }))
    await waitFor(() => expect(s.writes()).toHaveLength(1))
    expect(s.writes()[0].body).toEqual({ name: 'Brain', preset: 'brain-next', schedule: { kind: 'weekly', day: 'fri', at: '17:15' }, confirmed: true })
  })

  it('shows the server line by the Custom field and in one summary; no job is made', async () => {
    const bad = 'schedule is not a calendar systemd can read'
    const s = server(listOf(), {
      'POST /api/jobs/preview': [400, { error: bad }],
      'POST /api/jobs': [400, { error: bad }],
    })
    render(<JobsView />)
    fireEvent.click(await screen.findByRole('button', { name: 'New job' }))
    const form = within(await screen.findByRole('form', { name: 'New job' }))
    fireEvent.change(form.getByLabelText('Name'), { target: { value: 'Odd' } })
    fireEvent.click(form.getByRole('radio', { name: /easy-personal ingest/ }))
    fireEvent.click(form.getByRole('radio', { name: 'Custom' }))
    fireEvent.change(form.getByLabelText('Calendar'), { target: { value: 'every blue moon' } })
    await waitFor(() => expect(form.getByLabelText('Calendar')).toHaveAccessibleDescription(expect.stringContaining(bad)))
    expect(form.getByLabelText('Calendar')).toHaveAttribute('aria-invalid', 'true')
    fireEvent.click(form.getByRole('button', { name: 'Save job' }))
    expect(await form.findByRole('alert')).toHaveTextContent(bad)
    expect(screen.getByRole('form', { name: 'New job' })).toBeInTheDocument()
    expect(s.calls.filter((c) => c.method === 'GET' && c.url === '/api/jobs')).toHaveLength(1)
  })

  it('puts a refused name by the Name field', async () => {
    server(listOf(), { 'POST /api/jobs': [409, { error: 'a job with this name exists' }] })
    render(<JobsView />)
    fireEvent.click(await screen.findByRole('button', { name: 'New job' }))
    const form = within(await screen.findByRole('form', { name: 'New job' }))
    fireEvent.change(form.getByLabelText('Name'), { target: { value: 'Morning check' } })
    fireEvent.click(form.getByRole('radio', { name: /easy-personal ingest/ }))
    fireEvent.click(form.getByRole('button', { name: 'Save job' }))
    expect(await form.findByRole('alert')).toHaveTextContent('a job with this name exists')
    expect(form.getByLabelText('Name')).toHaveAttribute('aria-invalid', 'true')
    expect(form.getByLabelText('Name')).toHaveAccessibleDescription(expect.stringContaining('a job with this name exists'))
  })

  it('edits a job: the form is filled from its settings and Save sends a PUT with the account', async () => {
    const s = server(listOf(OWN), { 'PUT /api/jobs/a1b2c3d4': { id: OWN.id } })
    render(<JobsView />)
    fireEvent.click(await screen.findByRole('button', { name: 'Edit: Morning check' }))
    const form = within(await screen.findByRole('form', { name: 'Edit job' }))
    expect(form.getByLabelText('Name')).toHaveValue('Morning check')
    expect(form.getByLabelText('Prompt')).toHaveValue('look at the board')
    expect(form.getByRole('radio', { name: 'Daily at' })).toBeChecked()
    await form.findByRole('option', { name: 'work' })
    fireEvent.change(form.getByLabelText('Account'), { target: { value: '2' } })
    fireEvent.click(form.getByRole('button', { name: 'Save job' }))
    await waitFor(() => expect(s.writes()).toHaveLength(1))
    expect(s.writes()[0]).toEqual({
      method: 'PUT',
      url: '/api/jobs/a1b2c3d4',
      body: { name: 'Morning check', preset: 'claude', repo: '/home/me/r1', account: '2', prompt: 'look at the board', schedule: { kind: 'daily', at: '08:00' }, confirmed: true },
    })
  })

  it('Cancel closes the form and gives the focus back to New job', async () => {
    const s = server(listOf())
    render(<JobsView />)
    fireEvent.click(await screen.findByRole('button', { name: 'New job' }))
    fireEvent.click(await screen.findByRole('button', { name: 'Cancel' }))
    await waitFor(() => expect(screen.getByRole('button', { name: 'New job' })).toHaveFocus())
    expect(s.writes()).toEqual([])
  })

  it('pauses, resumes and runs a job now, keeping the focus on the job', async () => {
    const s = server(listOf(OWN), {
      'POST /api/jobs/a1b2c3d4/pause': () => {
        s.setList(listOf({ ...OWN, paused: true }))
        return [200, { paused: true }]
      },
      'POST /api/jobs/a1b2c3d4/run': [202, { started: true }],
    })
    render(<JobsView />)
    fireEvent.click(await screen.findByRole('button', { name: 'Pause: Morning check' }))
    const resume = await screen.findByRole('button', { name: 'Resume: Morning check' })
    await waitFor(() => expect(resume).toHaveFocus())
    expect(within(card('Morning check')).getByText('paused')).toBeInTheDocument()
    expect(screen.getByRole('status')).toHaveTextContent('Morning check is paused.')
    fireEvent.click(screen.getByRole('button', { name: 'Run now: Morning check' }))
    await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent('Morning check started.'))
    await waitFor(() => expect(screen.getByRole('button', { name: 'Run now: Morning check' })).toHaveFocus())
    expect(s.writes()).toEqual([
      { method: 'POST', url: '/api/jobs/a1b2c3d4/pause', body: {} },
      { method: 'POST', url: '/api/jobs/a1b2c3d4/run', body: { confirmed: true } },
    ])
  })

  it('shows a refused action as its one line', async () => {
    server(listOf(OWN), { 'POST /api/jobs/a1b2c3d4/run': [502, { error: 'systemctl did not do it' }] })
    render(<JobsView />)
    fireEvent.click(await screen.findByRole('button', { name: 'Run now: Morning check' }))
    expect(await screen.findByRole('alert')).toHaveTextContent('systemctl did not do it')
  })

  it('asks before Delete: Keep it sends nothing, Delete job sends one DELETE and focuses New job', async () => {
    const s = server(listOf(OWN), {
      'DELETE /api/jobs/a1b2c3d4': () => {
        s.setList(listOf())
        return [200, { deleted: true }]
      },
    })
    render(<JobsView />)
    fireEvent.click(await screen.findByRole('button', { name: 'Delete: Morning check' }))
    const ask = within(screen.getByRole('group', { name: 'Delete Morning check' }))
    await waitFor(() => expect(ask.getByRole('button', { name: 'Keep it' })).toHaveFocus())
    fireEvent.click(ask.getByRole('button', { name: 'Keep it' }))
    await waitFor(() => expect(screen.getByRole('button', { name: 'Delete: Morning check' })).toHaveFocus())
    expect(s.writes()).toEqual([])
    fireEvent.click(screen.getByRole('button', { name: 'Delete: Morning check' }))
    fireEvent.click(within(screen.getByRole('group', { name: 'Delete Morning check' })).getByRole('button', { name: 'Delete job' }))
    await waitFor(() => expect(screen.getByRole('button', { name: 'New job' })).toHaveFocus())
    expect(s.writes()).toEqual([{ method: 'DELETE', url: '/api/jobs/a1b2c3d4', body: { confirmed: true } }])
    expect(screen.queryByRole('heading', { name: 'Morning check', level: 3 })).not.toBeInTheDocument()
  })
})
