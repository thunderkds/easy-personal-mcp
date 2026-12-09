import { fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import WorkflowView from './WorkflowView.jsx'
import { fakeFetch, ownFlow, workflow, workspacesFull } from './test/fixtures.js'

const base = (over = {}) => ({ ...workflow, flows: [...workflow.flows, ownFlow], projects: { company: 'my-flow', elsewhere: 'plain' }, ...over })

/** The three write routes over an in-memory body, as `flows.rs` answers them. `refuse(method, path)` may answer `{status, body}`. */
function server(initial, refuse) {
  let state = initial
  return (method, path, body) => {
    const refused = refuse?.(method, path)
    if (refused) return refused
    if (path === '/api/kit/flow-projects') state = { ...state, projects: body }
    else {
      const id = decodeURIComponent(path.split('/').pop())
      const others = state.flows.filter((f) => f.id !== id)
      state =
        method === 'DELETE'
          ? { ...state, flows: others, projects: Object.fromEntries(Object.entries(state.projects).filter(([, f]) => f !== id)) }
          : { ...state, flows: state.flows.some((f) => f.id === id) ? state.flows.map((f) => (f.id === id ? body : f)) : [...state.flows, body] }
    }
    return state
  }
}

async function renderView({ map = base(), refuse, ...overrides } = {}) {
  const f = fakeFetch({ workflow: map, workspaces: workspacesFull, flowWrite: server(map, refuse), ...overrides })
  vi.stubGlobal('fetch', f)
  render(<WorkflowView />)
  await screen.findByRole('group', { name: 'Flow' })
  return f
}

const button = (name) => screen.getByRole('button', { name })
const click = (name) => fireEvent.click(button(name))
const edit = () => {
  click('My flow')
  click('Edit')
}
const type = (el, value) => fireEvent.change(el, { target: { value } })
// T166: a list field is a pick-or-type control; typed text becomes chips on Enter (the old helper typed `a, b` into a plain text box)
const add = (el, value) => {
  type(el, value)
  fireEvent.keyDown(el, { key: 'Enter' })
}
const group = (name) => screen.getByRole('group', { name })
const field = (groupName, label) => within(group(groupName)).getByLabelText(label)
const writes = (f) => f.calls.filter((c) => c.init.method).map((c) => [c.init.method, c.url, c.init.body ? JSON.parse(c.init.body) : undefined])
const repo = async (name) => within(group('Repositories')).findByRole('checkbox', { name: new RegExp(`^${name}( |$)`) })
const chipsOf = (groupName, label) => within(field(groupName, label).closest('.picklist')).queryAllByRole('listitem').map((li) => li.querySelector('.chip-text').textContent)
const optionsOf = (groupName, label) => {
  fireEvent.click(field(groupName, label))
  return within(field(groupName, label).closest('.picklist')).queryAllByRole('option').map((o) => o.textContent)
}
const picked = () => within(screen.getByRole('group', { name: 'Flow' })).getByRole('button', { pressed: true })
const signals = { stages: [], skills: [], agents: [], tools: [], commands: [] }

beforeEach(() => {
  window.location.hash = '#secret-token'
})
afterEach(() => {
  vi.unstubAllGlobals()
})

describe('New flow (AC 5)', () => {
  it('sends the typed flow and the repo map, and picks the new flow', async () => {
    const f = await renderView()
    click('New flow')
    expect(screen.getByLabelText('Flow name')).toHaveFocus()
    type(screen.getByLabelText('Flow name'), '  My process ')
    type(field('Step 1', 'Step name'), 'Look')
    add(field('Step 1', 'Parts'), 'Read, Ask ,, ')
    add(field('Step 1', 'Agents'), 'Explore')
    for (const [label, value] of [['Stages', '3'], ['Skills', 'tdd, verify'], ['Sub-agent types', 'qa-expert'], ['Tools', 'Read,Grep'], ['Commands', 'cargo']]) add(field('Step 1', label), value)
    expect(chipsOf('Step 1', 'Parts')).toEqual(['Read', 'Ask'])
    click('Add step')
    expect(field('Step 2', 'Step name')).toHaveFocus()
    type(field('Step 2', 'Step name'), 'Do')
    click('Add gate')
    type(field('Gate 1', 'Text'), 'Agree first')
    expect(field('Gate 1', 'After step')).toHaveValue('1')
    expect(field('Gate 1', 'Before step')).toHaveValue('2')
    fireEvent.click(await repo('company-web'))
    click('Save flow')
    await waitFor(() => expect(screen.queryByLabelText('Flow name')).toBeNull())
    expect(writes(f)).toEqual([
      [
        'PUT',
        '/api/kit/flows/my-process',
        {
          id: 'my-process',
          name: 'My process',
          steps: [
            { id: '1', name: 'Look', parts: ['Read', 'Ask'], agents: ['Explore'], signals: { stages: ['3'], skills: ['tdd', 'verify'], agents: ['qa-expert'], tools: ['Read', 'Grep'], commands: ['cargo'] } },
            { id: '2', name: 'Do', parts: [], agents: [], signals },
          ],
          gates: [{ after: '1', before: '2', text: 'Agree first' }],
        },
      ],
      ['PUT', '/api/kit/flow-projects', { company: 'my-flow', elsewhere: 'plain', 'company-web': 'my-process' }],
    ])
    expect(picked()).toHaveTextContent('My process')
    expect(picked()).toHaveFocus()
    expect(screen.getByRole('heading', { level: 2, name: 'My process' })).toBeInTheDocument()
    expect(screen.getByRole('status')).toHaveTextContent('Flow saved.')
    for (const c of f.calls) {
      expect(c.url).not.toContain('secret-token')
      expect(c.init.headers['X-Dashboard-Token']).toBe('secret-token')
    }
  })

  it('makes an id that no flow holds, and sends no repo map when no repo was changed', async () => {
    const f = await renderView()
    click('New flow')
    type(screen.getByLabelText('Flow name'), 'Plain')
    type(field('Step 1', 'Step name'), 'One')
    await repo('company')
    click('Save flow')
    await waitFor(() => expect(picked()).toHaveTextContent('Plain'))
    expect(writes(f).map(([, url, body]) => [url, body.id])).toEqual([['/api/kit/flows/plain-2', 'plain-2']])
  })

  it("shows a 400's one line and keeps the form; the next save may use another id", async () => {
    let bad = true
    const f = await renderView({ refuse: () => (bad ? { status: 400, body: { error: 'flow x: name is missing or not valid' } } : null) })
    click('New flow')
    type(screen.getByLabelText('Flow name'), '(x)')
    type(field('Step 1', 'Step name'), 'Kept')
    click('Save flow')
    expect(await screen.findByRole('alert')).toHaveTextContent('flow x: name is missing or not valid')
    expect(screen.getByLabelText('Flow name')).toHaveValue('(x)')
    expect(field('Step 1', 'Step name')).toHaveValue('Kept')
    expect(button('Save flow')).toBeEnabled()
    bad = false
    type(screen.getByLabelText('Flow name'), 'Good')
    click('Save flow')
    await waitFor(() => expect(picked()).toHaveTextContent('Good'))
    expect(writes(f).map(([, url]) => url)).toEqual(['/api/kit/flows/x', '/api/kit/flows/good'])
  })

  it('says the flow is saved when only the repo map is refused, and saves under the same id again', async () => {
    let bad = true
    const f = await renderView({ refuse: (method, path) => (bad && path === '/api/kit/flow-projects' ? { status: 400, body: { error: 'projects: a repo name is not valid' } } : null) })
    click('New flow')
    type(screen.getByLabelText('Flow name'), 'Half')
    type(field('Step 1', 'Step name'), 'One')
    fireEvent.click(await repo('company-web'))
    click('Save flow')
    expect(await screen.findByRole('alert')).toHaveTextContent('The flow is saved, but its repositories are not: projects: a repo name is not valid')
    expect(await repo('company-web')).toBeChecked()
    bad = false
    type(screen.getByLabelText('Flow name'), 'Half renamed')
    click('Save flow')
    await waitFor(() => expect(picked()).toHaveTextContent('Half renamed'))
    expect(writes(f).map(([, url]) => url)).toEqual(['/api/kit/flows/half', '/api/kit/flow-projects', '/api/kit/flows/half', '/api/kit/flow-projects'])
  })

  it('moves steps left and right, removes them, and blanks a gate end that named a removed step', async () => {
    const f = await renderView()
    edit()
    expect(button('Move left: step 1')).toBeDisabled()
    expect(button('Move right: step 2')).toBeDisabled()
    click('Add step')
    type(field('Step 3', 'Step name'), 'Third')
    click('Move left: step 3')
    expect(field('Step 2', 'Step name')).toHaveValue('Third')
    expect(button('Move left: step 2')).toHaveFocus()
    click('Move left: step 2') // now first: its Move left is disabled, so focus goes to Move right
    expect(button('Move right: step 1')).toHaveFocus()
    click('Move right: step 1')
    click('Remove step 3') // "Do", which the gate names as its before end
    expect(button('Add step')).toHaveFocus()
    expect(field('Gate 1', 'Before step')).toHaveValue('')
    expect(field('Gate 1', 'After step')).toHaveValue('1')
    click('Save flow')
    await waitFor(() => expect(screen.queryByLabelText('Flow name')).toBeNull())
    const [, , body] = writes(f)[0]
    expect(body.steps.map((s) => [s.id, s.name])).toEqual([['1', 'Think'], ['3', 'Third']])
    expect(body.gates).toEqual([{ after: '1', before: null, text: 'Agree first, then do' }])
  })

  it('removes a gate', async () => {
    const f = await renderView()
    edit()
    click('Remove gate 1')
    expect(button('Add gate')).toHaveFocus()
    click('Save flow')
    await waitFor(() => expect(screen.queryByLabelText('Flow name')).toBeNull())
    expect(writes(f)[0][2].gates).toEqual([])
  })

  it('offers the stored repo folder names once, keeps an assigned one that no workspace holds, and takes no free path', async () => {
    const workspaces = { workspaces: [...workspacesFull.workspaces, { id: 9, name: 'x', is_orphan: false, repos: ['/other/company', '/other/constructor'] }] }
    await renderView({ workspaces, map: base({ projects: { gone: 'my-flow', elsewhere: 'plain' } }) })
    edit()
    await repo('company-web')
    const boxes = within(group('Repositories')).getAllByRole('checkbox')
    expect(boxes.map((b) => b.parentElement.textContent.trim())).toEqual(['company', 'company-web', 'constructor', 'gone'])
    expect(boxes.map((b) => b.checked)).toEqual([false, false, false, true])
    expect(within(group('Repositories')).queryByRole('textbox')).toBeNull()
  })

  it('says how to add a repo when none is stored, and says when the list cannot be read', async () => {
    await renderView({ workspaces: { workspaces: [] } })
    click('New flow')
    expect(await within(group('Repositories')).findByText('Add a repository to a workspace on the Workspaces page to assign it here.')).toBeInTheDocument()
  })

  it('still saves when the repo list cannot be read, and leaves the repo map alone', async () => {
    const f = await renderView({ workspaces: { workspaces: null } })
    edit()
    expect(await within(group('Repositories')).findByRole('alert')).toHaveTextContent('Could not load the repositories')
    click('Save flow')
    await waitFor(() => expect(screen.queryByLabelText('Flow name')).toBeNull())
    expect(writes(f).map(([, url]) => url)).toEqual(['/api/kit/flows/my-flow'])
  })

  it('Cancel writes nothing and returns focus to the button that opened the form', async () => {
    const f = await renderView()
    click('New flow')
    click('Cancel')
    expect(button('New flow')).toHaveFocus()
    expect(screen.getByRole('list', { name: 'Steps' })).toBeInTheDocument()
    expect(writes(f)).toEqual([])
  })

  it('labels every input', async () => {
    await renderView()
    edit()
    await repo('company')
    const controls = [...document.querySelectorAll('.flow-editor input, .flow-editor select')]
    expect(controls.length).toBeGreaterThan(15)
    for (const el of controls) expect(el.labels.length, el.outerHTML).toBe(1)
  })
})

describe('Pick-or-type list fields (T166)', () => {
  it('offers the values every flow holds for that field, sorted, without the chosen ones; no new request', async () => {
    const f = await renderView()
    const before = f.calls.length
    edit()
    await repo('company')
    expect(optionsOf('Step 1', 'Agents')).toEqual(['backend-developer', 'common-infrastructure', 'frontend-developer', 'Plan', 'qa-expert', 'Supervisor'])
    expect(optionsOf('Step 2', 'Tools')).toEqual(['Edit', 'EnterPlanMode', 'ExitPlanMode', 'Glob', 'Grep', 'MultiEdit', 'NotebookEdit', 'Read', 'TodoWrite', 'WebFetch', 'WebSearch', 'Write'])
    expect(optionsOf('Step 1', 'Parts')).toEqual(['Agent team', 'Direction', 'Environment', 'Grilling', 'Requirements'])
    expect(f.calls.slice(before).map((c) => c.url)).toEqual(['/api/workspaces'])
  })

  it('is the same control in New flow, Edit and Copy to my flows', async () => {
    await renderView()
    click('New flow')
    expect(within(group('Step 1')).getAllByRole('combobox')).toHaveLength(7)
    click('Cancel')
    edit()
    expect(within(group('Step 1')).getAllByRole('combobox')).toHaveLength(7)
    click('Cancel')
    click('Plain prompts (no kit)')
    click('Copy to my flows')
    expect(within(group('Step 1')).getAllByRole('combobox')).toHaveLength(7)
    expect(chipsOf('Step 1', 'Tools')).toEqual(['Read', 'Grep', 'Glob', 'WebSearch', 'WebFetch'])
  })

  it('saves the chips in their order, and an unchanged edit sends the same body as before', async () => {
    const f = await renderView()
    edit()
    click('Save flow')
    await waitFor(() => expect(screen.queryByLabelText('Flow name')).toBeNull())
    expect(writes(f)[0]).toEqual(['PUT', '/api/kit/flows/my-flow', ownFlow])
    edit()
    fireEvent.click(within(group('Step 1')).getAllByRole('button', { name: 'Remove Read' })[0])
    add(field('Step 1', 'Parts'), 'Read')
    click('Save flow')
    await waitFor(() => expect(screen.queryByLabelText('Flow name')).toBeNull())
    expect(writes(f)[1][2].steps[0].parts).toEqual(['Ask', 'Read'])
  })

  it('shows a value a hand-edited file holds twice as one chip, and one × removes it (review P3)', async () => {
    const twice = { ...ownFlow, steps: [{ ...ownFlow.steps[0], parts: ['Read', 'Read', 'Ask'] }, ownFlow.steps[1]] }
    const f = await renderView({ map: base({ flows: [...workflow.flows, twice] }) })
    edit()
    expect(chipsOf('Step 1', 'Parts')).toEqual(['Read', 'Ask'])
    fireEvent.click(within(field('Step 1', 'Parts').closest('.picklist')).getByRole('button', { name: 'Remove Read' }))
    click('Save flow')
    await waitFor(() => expect(screen.queryByLabelText('Flow name')).toBeNull())
    expect(writes(f)[0][2].steps[0].parts).toEqual(['Ask'])
  })

  it("keeps the chips when the server refuses a value, and shows its one line", async () => {
    await renderView({ refuse: () => ({ status: 400, body: { error: 'flow my-flow: step 1: a signal is not valid' } }) })
    edit()
    add(field('Step 1', 'Commands'), '/x')
    click('Save flow')
    expect(await screen.findByRole('alert')).toHaveTextContent('flow my-flow: step 1: a signal is not valid')
    expect(chipsOf('Step 1', 'Commands')).toEqual(['/x'])
  })
})

describe('Edit, Delete and Copy to my flows (AC 6)', () => {
  it('shows Edit and Delete on an own flow, Copy to my flows on a built-in', async () => {
    await renderView()
    expect(button('Copy to my flows')).toBeInTheDocument()
    expect(screen.queryByRole('button', { name: 'Edit' })).toBeNull()
    expect(screen.queryByRole('button', { name: 'Delete' })).toBeNull()
    click('My flow')
    expect(button('Edit')).toBeInTheDocument()
    expect(button('Delete')).toBeInTheDocument()
    expect(screen.queryByRole('button', { name: 'Copy to my flows' })).toBeNull()
  })

  it('edits under the same id: the form is filled, and unchecking a repo takes only that entry out', async () => {
    const f = await renderView()
    click('My flow')
    click('Edit')
    expect(screen.getByRole('heading', { level: 2, name: 'Edit flow' })).toBeInTheDocument()
    expect(screen.getByLabelText('Flow name')).toHaveValue('My flow')
    expect(chipsOf('Step 1', 'Parts')).toEqual(['Read', 'Ask'])
    expect(chipsOf('Step 1', 'Tools')).toEqual(['Read', 'Grep'])
    expect(field('Step 1', 'Parts')).toHaveValue('')
    expect(field('Gate 1', 'Text')).toHaveValue('Agree first, then do')
    expect(await repo('company')).toBeChecked()
    fireEvent.click(await repo('company'))
    type(screen.getByLabelText('Flow name'), 'Renamed')
    click('Save flow')
    await waitFor(() => expect(picked()).toHaveTextContent('Renamed'))
    expect(writes(f)).toEqual([
      ['PUT', '/api/kit/flows/my-flow', { ...ownFlow, name: 'Renamed' }],
      ['PUT', '/api/kit/flow-projects', { elsewhere: 'plain' }],
    ])
  })

  it('copies a built-in into a filled form with a new id and a valid, new name; no repo is checked', async () => {
    const f = await renderView()
    click('Plain prompts (no kit)')
    click('Copy to my flows')
    expect(screen.getByLabelText('Flow name')).toHaveValue('Plain prompts no kit copy')
    expect(field('Step 1', 'Step name')).toHaveValue('Understand')
    expect((await repo('company')).checked).toBe(false)
    expect(within(group('Repositories')).getByRole('checkbox', { name: 'company (now on My flow)' })).toBeInTheDocument()
    click('Save flow')
    await waitFor(() => expect(picked()).toHaveTextContent('Plain prompts no kit copy'))
    expect(writes(f)).toEqual([['PUT', '/api/kit/flows/plain-prompts-no-kit-copy', { ...workflow.flows[1], id: 'plain-prompts-no-kit-copy', name: 'Plain prompts no kit copy' }]])
    click('Plain prompts (no kit)')
    click('Copy to my flows')
    expect(screen.getByLabelText('Flow name')).toHaveValue('Plain prompts no kit copy 2')
    click('Save flow')
    await waitFor(() => expect(picked()).toHaveTextContent('Plain prompts no kit copy 2'))
    expect(writes(f).at(-1)[1]).toBe('/api/kit/flows/plain-prompts-no-kit-copy-2')
  })

  it('asks once before it deletes', async () => {
    const f = await renderView()
    click('My flow')
    click('Delete')
    expect(group('Delete flow')).toHaveTextContent('Delete “My flow”? Its repository assignments go too.')
    expect(button('Keep it')).toHaveFocus()
    click('Keep it')
    expect(button('Delete')).toHaveFocus()
    expect(writes(f)).toEqual([])
    click('Delete')
    click('Delete flow')
    await waitFor(() => expect(screen.queryByRole('button', { name: 'My flow' })).toBeNull())
    expect(writes(f)).toEqual([['DELETE', '/api/kit/flows/my-flow', undefined]])
    expect(button('New flow')).toHaveFocus()
    expect(screen.getByRole('status')).toHaveTextContent('Flow deleted.')
  })

  it('shows the line of a refused delete and keeps the flow', async () => {
    await renderView({ refuse: () => ({ status: 409, body: { error: 'flows.json is not valid JSON' } }) })
    click('My flow')
    click('Delete')
    click('Delete flow')
    expect(await screen.findByRole('alert')).toHaveTextContent('flows.json is not valid JSON')
    expect(picked()).toHaveTextContent('My flow')
  })

  it('shows own_error as one warning line above the picker and disables the editor with that reason', async () => {
    await renderView({ map: { ...workflow, own_error: 'flows.json is not valid JSON' } })
    const warning = screen.getByRole('alert')
    expect(warning).toHaveTextContent('Your own flows are not used: flows.json is not valid JSON. Editing is off until the file is fixed.')
    expect(warning.compareDocumentPosition(screen.getByRole('group', { name: 'Flow' })) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    for (const name of ['New flow', 'Copy to my flows']) {
      expect(button(name)).toBeDisabled()
      expect(button(name)).toHaveAccessibleDescription(warning.textContent)
    }
  })
})
