import { fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import RepoAddons from './RepoAddons.jsx'

const UI_ENTRY = '{"type":"http","url":"http://localhost:8765/mcp"}'
const MEM_ENTRY = '{"type":"stdio","command":"/home/me/.local/bin/easy-memory","args":["serve"]}'
const ui = (over = {}) => ({
  name: 'easy-ui',
  about: 'Tests a web UI in a real browser.',
  state: 'off',
  installed: true,
  running: true,
  step: null,
  command: ['mcp', 'add-json', 'easy-ui', UI_ENTRY, '--scope', 'project'],
  ...over,
})
const mem = (over = {}) => ({
  name: 'easy-memory',
  about: 'Lets a session search the notes easy-memory saved.',
  state: 'off',
  installed: true,
  running: null,
  step: null,
  command: ['mcp', 'add-json', 'easy-memory', MEM_ENTRY, '--scope', 'project'],
  ...over,
})

// The server: GET answers `list`; POST answers `posted` (status, body). Every call is kept.
let calls
let list
let posted
beforeEach(() => {
  window.location.hash = '#secret-token'
  calls = []
  list = { claude: true, addons: [ui(), mem()] }
  posted = { status: 200, body: { name: 'easy-ui', state: 'on' } }
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url, init = {}) => {
      calls.push([url, init])
      const r = init.method === 'POST' ? posted : { status: 200, body: list }
      return { ok: r.status < 300, status: r.status, json: async () => r.body }
    }),
  )
})
afterEach(() => {
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

const posts = () => calls.filter(([, init]) => init.method === 'POST').map(([url, init]) => [url, JSON.parse(init.body)])
const open = async () => {
  render(<RepoAddons workspace="acme" repos={['/w/one', '/w/two words']} />)
  fireEvent.click(screen.getByText('Add-ons'))
  await screen.findAllByRole('group', { name: /^easy-ui in / })
}
const row = (name, repo = '/w/one') => screen.getByRole('group', { name: `${name} in ${repo}` })

describe('repo add-ons (T175)', () => {
  it('reads nothing until opened, then lists easy-ui and easy-memory with a line each and their state, per repo', async () => {
    render(<RepoAddons workspace="acme" repos={['/w/one', '/w/two words']} />)
    expect(calls).toEqual([])
    fireEvent.click(screen.getByText('Add-ons'))
    await screen.findAllByRole('group', { name: /^easy-ui in / })
    expect(calls.map(([url]) => url).sort()).toEqual([
      '/api/repos/addons?workspace=acme&repo_no=0',
      '/api/repos/addons?workspace=acme&repo_no=1',
    ])
    expect(within(row('easy-ui')).getByText('Tests a web UI in a real browser.')).toBeInTheDocument()
    expect(within(row('easy-memory')).getByText('Off')).toBeInTheDocument()
    expect(within(row('easy-ui', '/w/two words')).getByRole('button', { name: 'Turn on easy-ui' })).toBeInTheDocument()
  })

  it('On shows the exact command and the approval note, and only Confirm sends; then the state is On', async () => {
    await open()
    fireEvent.click(within(row('easy-ui')).getByRole('button', { name: 'Turn on easy-ui' }))
    const ask = within(row('easy-ui')).getByRole('alertdialog')
    expect(ask).toHaveTextContent(`claude mcp add-json easy-ui '${UI_ENTRY}' --scope project`)
    expect(ask).toHaveTextContent('/w/one')
    expect(ask).toHaveTextContent(/only this repo's \.mcp\.json/)
    expect(ask).toHaveTextContent(/Claude Code will ask you once to approve/)
    expect(posts()).toEqual([])
    list = { claude: true, addons: [ui({ state: 'on', command: ['mcp', 'remove', 'easy-ui', '--scope', 'project'] }), mem()] }
    fireEvent.click(within(ask).getByRole('button', { name: 'Confirm' }))
    await waitFor(() => expect(within(row('easy-ui')).getByText(/^On/)).toBeInTheDocument())
    expect(posts()).toEqual([
      ['/api/repos/addons', { workspace: 'acme', repo_no: 0, name: 'easy-ui', on: true, confirmed: true }],
    ])
    expect(within(row('easy-ui')).getByRole('button', { name: 'Turn off easy-ui' })).toBeInTheDocument()
  })

  it('Cancel sends nothing', async () => {
    await open()
    fireEvent.click(within(row('easy-memory')).getByRole('button', { name: 'Turn on easy-memory' }))
    fireEvent.click(within(row('easy-memory')).getByRole('button', { name: 'Cancel' }))
    expect(within(row('easy-memory')).queryByRole('alertdialog')).toBeNull()
    expect(posts()).toEqual([])
  })

  it('not installed and not running show the step in words; a missing easy-memory has no On', async () => {
    list = {
      claude: true,
      addons: [
        ui({ running: false, step: 'Start the easy-ui container.' }),
        mem({ installed: false, step: 'Link bin/easy-memory into ~/.local/bin.', command: null }),
      ],
    }
    await open()
    expect(within(row('easy-memory')).getByText('Not installed')).toBeInTheDocument()
    expect(within(row('easy-memory')).getByText('Link bin/easy-memory into ~/.local/bin.')).toBeInTheDocument()
    expect(within(row('easy-memory')).queryByRole('button', { name: /easy-memory/ })).toBeNull()
    expect(within(row('easy-ui')).getByText(/Not running/)).toBeInTheDocument()
    expect(within(row('easy-ui')).getByText('Start the easy-ui container.')).toBeInTheDocument()
    expect(within(row('easy-ui')).getByRole('button', { name: 'Turn on easy-ui' })).toBeInTheDocument()
  })

  it('an entry set by hand needs a second confirm, and the Off sends by_hand', async () => {
    list = { claude: true, addons: [ui({ state: 'on_by_hand', command: ['mcp', 'remove', 'easy-ui', '--scope', 'project'] }), mem()] }
    posted = { status: 200, body: { name: 'easy-ui', state: 'off' } }
    await open()
    expect(within(row('easy-ui')).getByText('On (set by hand)')).toBeInTheDocument()
    fireEvent.click(within(row('easy-ui')).getByRole('button', { name: 'Turn off easy-ui' }))
    const ask = within(row('easy-ui')).getByRole('alertdialog')
    expect(ask).toHaveTextContent('claude mcp remove easy-ui --scope project')
    expect(ask).toHaveTextContent(/set by hand/)
    fireEvent.click(within(ask).getByRole('button', { name: 'Confirm' }))
    expect(posts()).toEqual([])
    fireEvent.click(within(ask).getByRole('button', { name: 'Yes, remove the entry set by hand' }))
    await waitFor(() => expect(posts()).toHaveLength(1))
    expect(posts()[0][1]).toEqual({ workspace: 'acme', repo_no: 0, name: 'easy-ui', on: false, confirmed: true, by_hand: true })
  })

  it("an unreadable .mcp.json and a missing claude say what to do by hand, and offer no button", async () => {
    list = { claude: false, addons: [ui({ state: 'unreadable', command: null }), mem()] }
    await open()
    expect(within(row('easy-ui')).getByText(/\.mcp\.json cannot be read/)).toBeInTheDocument()
    expect(within(row('easy-ui')).queryByRole('button', { name: /easy-ui/ })).toBeNull()
    expect(screen.getAllByText(/claude was not found/).length).toBeGreaterThan(0)
    expect(within(row('easy-memory')).queryByRole('button', { name: /easy-memory/ })).toBeNull()
  })

  it("a refused change shows the server's words and keeps the state", async () => {
    posted = { status: 502, body: { error: 'claude mcp did not take it' } }
    await open()
    fireEvent.click(within(row('easy-ui')).getByRole('button', { name: 'Turn on easy-ui' }))
    fireEvent.click(within(row('easy-ui')).getByRole('button', { name: 'Confirm' }))
    expect(await within(row('easy-ui')).findByRole('alert')).toHaveTextContent('claude mcp did not take it')
    expect(within(row('easy-ui')).getByText('Off')).toBeInTheDocument()
  })

  it('quotes a path with spaces in the shown command', async () => {
    const odd = '{"type":"stdio","command":"/my home/easy-memory","args":["serve"]}'
    list = { claude: true, addons: [ui(), mem({ command: ['mcp', 'add-json', 'easy-memory', odd, '--scope', 'project'] })] }
    await open()
    fireEvent.click(within(row('easy-memory')).getByRole('button', { name: 'Turn on easy-memory' }))
    expect(within(row('easy-memory')).getByRole('alertdialog')).toHaveTextContent(`claude mcp add-json easy-memory '${odd}' --scope project`)
  })
})
