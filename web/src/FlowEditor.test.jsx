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
// T168: New flow opens on a start choice; Blank (the default) or a flow, then Continue
const newFlow = (start) => {
  click('New flow')
  if (start) fireEvent.click(screen.getByRole('radio', { name: start }))
  click('Continue')
}
const REPOS = '4. Repositories (optional)'
const group = (name) => screen.getByRole('group', { name })
const field = (groupName, label) => within(group(groupName)).getByLabelText(label)
const writes = (f) => f.calls.filter((c) => c.init.method).map((c) => [c.init.method, c.url, c.init.body ? JSON.parse(c.init.body) : undefined])
const repo = async (name) => within(group(REPOS)).findByRole('checkbox', { name: new RegExp(`^${name}( |$)`) })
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
    newFlow()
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
    // T163: the save's answer closes the form outside act; the view moves the focus in an effect that may run just after that render
    await waitFor(() => expect(picked()).toHaveFocus())
    expect(screen.getByRole('heading', { level: 2, name: 'My process' })).toBeInTheDocument()
    expect(screen.getByRole('status')).toHaveTextContent('Flow saved.')
    for (const c of f.calls) {
      expect(c.url).not.toContain('secret-token')
      expect(c.init.headers['X-Dashboard-Token']).toBe('secret-token')
    }
  })

  it('makes an id that no flow holds, and sends no repo map when no repo was changed', async () => {
    const f = await renderView()
    newFlow()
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
    newFlow()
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
    newFlow()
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

  it('moves steps up and down, removes them, and blanks a gate end that named a removed step', async () => {
    const f = await renderView()
    edit()
    expect(button('Move up: step 1')).toBeDisabled()
    expect(button('Move down: step 2')).toBeDisabled()
    click('Add step')
    type(field('Step 3', 'Step name'), 'Third')
    click('Move up: step 3')
    expect(field('Step 2', 'Step name')).toHaveValue('Third')
    expect(button('Move up: step 2')).toHaveFocus()
    click('Move up: step 2') // now first: its Move up is disabled, so focus goes to Move down
    expect(button('Move down: step 1')).toHaveFocus()
    click('Move down: step 1')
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
    const boxes = within(group(REPOS)).getAllByRole('checkbox')
    expect(boxes.map((b) => b.parentElement.textContent.trim())).toEqual(['company', 'company-web', 'constructor', 'gone'])
    expect(boxes.map((b) => b.checked)).toEqual([false, false, false, true])
    expect(within(group(REPOS)).queryByRole('textbox')).toBeNull()
  })

  it('says how to add a repo when none is stored, and says when the list cannot be read', async () => {
    await renderView({ workspaces: { workspaces: [] } })
    newFlow()
    expect(await within(group(REPOS)).findByText('Add a repository to a workspace on the Workspaces page to assign it here.')).toBeInTheDocument()
  })

  it('still saves when the repo list cannot be read, and leaves the repo map alone', async () => {
    const f = await renderView({ workspaces: { workspaces: null } })
    edit()
    expect(await within(group(REPOS)).findByRole('alert')).toHaveTextContent('Could not load the repositories')
    click('Save flow')
    await waitFor(() => expect(screen.queryByLabelText('Flow name')).toBeNull())
    expect(writes(f).map(([, url]) => url)).toEqual(['/api/kit/flows/my-flow'])
  })

  it('Cancel writes nothing and returns focus to the button that opened the form', async () => {
    const f = await renderView()
    click('New flow')
    click('Cancel') // on the start choice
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

describe('Guided New flow (T168)', () => {
  const start = () => screen.getByRole('group', { name: 'How do you want to start?' })

  it('opens on a start choice: Blank (chosen, focused) or a built-in or own flow; one primary Continue', async () => {
    await renderView()
    click('New flow')
    const radios = within(start()).getAllByRole('radio')
    expect(radios.map((r) => r.labels[0].textContent)).toEqual(['Blank: one empty step', 'Easy kit', 'Plain prompts (no kit)', 'My flow'])
    expect(screen.getByRole('radio', { name: 'Blank: one empty step' })).toBeChecked()
    expect(screen.getByRole('radio', { name: 'Blank: one empty step' })).toHaveFocus()
    expect(within(start()).getByRole('group', { name: 'Or start from a flow' })).toBeInTheDocument()
    expect(button('Continue')).toHaveClass('solid')
    expect(screen.queryByLabelText('Flow name')).toBeNull()
  })

  it('Blank gives one empty step and puts the focus in Flow name (SC 2)', async () => {
    await renderView()
    newFlow()
    expect(screen.getByLabelText('Flow name')).toHaveFocus()
    expect(screen.getByLabelText('Flow name')).toHaveValue('')
    expect(field('Step 1', 'Step name')).toHaveValue('')
    expect(screen.queryByRole('group', { name: 'Step 2' })).toBeNull()
  })

  it('a built-in flow fills the form as Copy does, and saves under a new id (SC 1)', async () => {
    const f = await renderView()
    newFlow('Easy kit')
    expect(screen.getByLabelText('Flow name')).toHaveValue('Easy kit copy')
    expect(screen.getByLabelText('Flow name')).toHaveFocus()
    expect(field('Step 1', 'Step name')).toHaveValue('Stage 0 · Define')
    expect(within(screen.getByRole('form')).getAllByRole('group', { name: /^Step \d$/ })).toHaveLength(6)
    expect(field('Gate 1', 'After step')).toHaveValue('2')
    click('Save flow')
    await waitFor(() => expect(picked()).toHaveTextContent('Easy kit copy'))
    expect(writes(f)[0][1]).toBe('/api/kit/flows/easy-kit-copy')
    expect(writes(f)[0][2].steps).toHaveLength(6)
  })

  it('an own flow can be the start too; Copy skips the choice', async () => {
    await renderView()
    newFlow('My flow')
    expect(screen.getByLabelText('Flow name')).toHaveValue('My flow copy')
    expect(chipsOf('Step 1', 'Parts')).toEqual(['Read', 'Ask'])
    click('Cancel')
    click('Copy')
    expect(screen.queryByRole('radio')).toBeNull()
    expect(screen.getByLabelText('Flow name')).toHaveValue('Easy kit copy')
  })

  it('blanks a gate end that names a step the start flow does not hold', async () => {
    const broken = { ...ownFlow, id: 'broken', name: 'Broken', gates: [{ after: '9', before: '2', text: 'Lost' }] }
    await renderView({ map: base({ flows: [...workflow.flows, broken] }) })
    newFlow('Broken')
    expect(field('Gate 1', 'After step')).toHaveValue('')
    expect(field('Gate 1', 'Before step')).toHaveValue('2')
  })

  it('says how a flow works and reads as numbered sections', async () => {
    await renderView()
    newFlow()
    expect(screen.getByText(/A flow is an ordered list of steps/)).toBeInTheDocument()
    expect(screen.getAllByRole('heading', { level: 3 }).map((h) => h.textContent)).toEqual(['1. Name', '2. Steps', '3. Gates (optional)', '4. Repositories (optional)'])
    expect(group(REPOS)).toBeInTheDocument()
  })

  it('gives every field a hint with an example, tied by aria-describedby (SC 4)', async () => {
    await renderView()
    edit()
    await repo('company')
    const fields = [...document.querySelectorAll('.flow-editor .field input, .flow-editor .field select')]
    expect(fields.length).toBe(1 + 2 * 8 + 3)
    for (const el of fields) {
      const hint = (el.getAttribute('aria-describedby') ?? '').split(' ').map((id) => document.getElementById(id)?.textContent ?? '').join(' ')
      expect(hint, el.id).toMatch(/e\.g\. \S/)
    }
    expect(field('Step 1', 'Skills')).toHaveAccessibleDescription(/e\.g\. tdd, code-review/)
    for (const label of ['Step name', 'Parts']) expect(field('Step 1', label)).toHaveAccessibleDescription(/letters, digits, spaces and : \. _ - ·/i) // the server's rule for names and parts (review P3)
    expect(field('Step 1', 'Tools')).toHaveAccessibleDescription(/e\.g\. Edit, Bash/)
    expect(field('Gate 1', 'Text')).toHaveAccessibleDescription(/e\.g\. Owner reviews the plan/)
  })

  it('catches an empty name, a nameless step and a gate without After step before Save (SC 3)', async () => {
    const f = await renderView()
    newFlow()
    click('Add step')
    type(field('Step 2', 'Step name'), 'Named')
    click('Add gate')
    fireEvent.change(field('Gate 1', 'After step'), { target: { value: '' } })
    click('Save flow')
    const summary = screen.getByRole('region', { name: 'Fix 3 things before saving' })
    expect(summary).toHaveFocus()
    expect(summary).not.toHaveAttribute('role', 'alert') // the focus announces it once; a live region would speak again at every fix (review P3)
    expect(within(summary).getByRole('heading')).toHaveTextContent('Fix 3 things before saving')
    const links = within(summary).getAllByRole('link')
    expect(links.map((a) => a.textContent)).toEqual(['Flow name: give the flow a name.', 'Step 1: give the step a name.', 'Gate 1: choose the step it comes after.'])
    expect(screen.getByLabelText('Flow name')).toHaveAttribute('aria-invalid', 'true')
    expect(screen.getByLabelText('Flow name')).toHaveAccessibleDescription(/Give the flow a name\./)
    expect(field('Step 1', 'Step name')).toHaveAccessibleDescription(/Give the step a name\./)
    expect(field('Step 2', 'Step name')).not.toHaveAttribute('aria-invalid')
    expect(field('Gate 1', 'After step')).toHaveAccessibleDescription(/Choose the step it comes after\./)
    fireEvent.click(links[1])
    expect(field('Step 1', 'Step name')).toHaveFocus()
    expect(window.location.hash).toBe('#secret-token')
    expect(writes(f)).toEqual([])
    type(screen.getByLabelText('Flow name'), 'Fixed')
    expect(within(screen.getByRole('region', { name: 'Fix 2 things before saving' })).getAllByRole('link')).toHaveLength(2)
  })

  it('names the move buttons for the list (UX-28)', async () => {
    await renderView()
    edit()
    expect(button('Move down: step 1')).toBeEnabled()
    expect(button('Move up: step 2')).toBeEnabled()
    expect(screen.queryByRole('button', { name: /Move (left|right)/ })).toBeNull()
  })

  it('folds Signals under "Signals (optional)", open when the step holds a signal (UX-30)', async () => {
    await renderView()
    edit()
    const fold = (name) => group(name).querySelector('details.signals')
    expect(fold('Step 1').querySelector('summary')).toHaveTextContent('Signals (optional)')
    expect(fold('Step 1')).toHaveAttribute('open')
    click('Add step')
    expect(fold('Step 3')).not.toHaveAttribute('open')
  })
})

describe('Pick-or-type list fields (T166)', () => {
  it('offers the values every flow holds for that field, sorted, without the chosen ones; asks only for the names and the repos', async () => {
    const f = await renderView()
    const before = f.calls.length
    edit()
    await repo('company')
    expect(optionsOf('Step 1', 'Agents')).toEqual(['backend-developer', 'common-infrastructure', 'frontend-developer', 'Plan', 'qa-expert', 'Supervisor'])
    expect(optionsOf('Step 2', 'Tools')).toEqual(['Edit', 'EnterPlanMode', 'ExitPlanMode', 'Glob', 'Grep', 'MultiEdit', 'NotebookEdit', 'Read', 'TodoWrite', 'WebFetch', 'WebSearch', 'Write'])
    expect(optionsOf('Step 1', 'Parts')).toEqual(['Agent team', 'Direction', 'Environment', 'Grilling', 'Requirements'])
    expect(f.calls.slice(before).map((c) => c.url).sort()).toEqual(['/api/kit/flow-names', '/api/workspaces'])
  })

  // T167: the names the app already knows (`GET /api/kit/flow-names`) join the flows' values
  const flowNames = { stages: ['0.5', '9'], skills: ['zz-seen-skill', 'brainstorming', 'aa-seen-skill'], agents: ['seen-agent'], tools: ['mcp__srv__seen'], commands: ['seen-cmd'] }

  it('adds the seen names to the options of each field, once each and sorted (T167 SC 1)', async () => {
    await renderView({ flowNames })
    newFlow()
    await waitFor(() => expect(optionsOf('Step 1', 'Skills')).toContain('aa-seen-skill'))
    const skills = optionsOf('Step 1', 'Skills')
    expect(skills).toEqual([...skills].sort((a, b) => a.localeCompare(b)))
    expect(skills.filter((s) => s === 'brainstorming')).toHaveLength(1)
    expect(skills).toContain('zz-seen-skill')
    expect(optionsOf('Step 1', 'Stages')).toContain('9')
    expect(optionsOf('Step 1', 'Sub-agent types')).toContain('seen-agent')
    expect(optionsOf('Step 1', 'Agents')).toContain('seen-agent')
    expect(optionsOf('Step 1', 'Tools')).toContain('mcp__srv__seen')
    expect(optionsOf('Step 1', 'Commands')).toContain('seen-cmd')
    expect(optionsOf('Step 1', 'Parts')).not.toContain('seen-agent')
  })

  it('keeps the flows\' values and shows no error when the names cannot be read (T167 SC 4)', async () => {
    await renderView({ flowNames: undefined })
    newFlow()
    await waitFor(() => expect(optionsOf('Step 1', 'Skills')).toContain('brainstorming'))
    expect(optionsOf('Step 1', 'Skills')).not.toContain('aa-seen-skill')
    expect(screen.queryByRole('alert')).toBeNull()
  })

  it('ignores an answer that is not lists of strings', async () => {
    await renderView({ flowNames: { skills: 'nope', agents: [1, null, 'ok-agent'] } })
    newFlow()
    await waitFor(() => expect(optionsOf('Step 1', 'Agents')).toContain('ok-agent'))
    expect(optionsOf('Step 1', 'Skills')).toContain('brainstorming')
  })

  it('is the same control in New flow, Edit and Copy', async () => {
    await renderView()
    newFlow()
    expect(within(group('Step 1')).getAllByRole('combobox')).toHaveLength(7)
    click('Cancel')
    edit()
    expect(within(group('Step 1')).getAllByRole('combobox')).toHaveLength(7)
    click('Cancel')
    click('Plain prompts (no kit)')
    click('Copy')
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

describe('Edit, Delete and Copy (AC 6)', () => {
  it('turns Edit and Delete on for an own flow; a built-in has them off and Copy on (T169)', async () => {
    await renderView()
    expect(button('Copy')).toBeEnabled()
    expect(button('Edit')).toBeDisabled()
    expect(button('Delete')).toBeDisabled()
    click('My flow')
    expect(button('Edit')).toBeEnabled()
    expect(button('Delete')).toBeEnabled()
    expect(button('Copy')).toBeEnabled()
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
    click('Copy')
    expect(screen.getByLabelText('Flow name')).toHaveValue('Plain prompts no kit copy')
    expect(field('Step 1', 'Step name')).toHaveValue('Understand')
    expect((await repo('company')).checked).toBe(false)
    expect(within(group(REPOS)).getByRole('checkbox', { name: 'company (now on My flow)' })).toBeInTheDocument()
    click('Save flow')
    await waitFor(() => expect(picked()).toHaveTextContent('Plain prompts no kit copy'))
    expect(writes(f)).toEqual([['PUT', '/api/kit/flows/plain-prompts-no-kit-copy', { ...workflow.flows[1], id: 'plain-prompts-no-kit-copy', name: 'Plain prompts no kit copy' }]])
    click('Plain prompts (no kit)')
    click('Copy')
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
    await waitFor(() => expect(within(group('Flow actions')).getByRole('button', { name: 'New flow' })).toHaveFocus()) // T163: focus moves in an effect, as after Save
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
    for (const b of within(group('Flow actions')).getAllByRole('button')) {
      expect(b).toBeDisabled()
      expect(b).toHaveAccessibleDescription(warning.textContent)
    }
  })
})

describe('T169: flow groups, one action bar and the empty My flows', () => {
  const ORDER = ['New flow', 'Copy', 'Edit', 'Assign to repositories', 'Delete']
  const bar = () => within(group('Flow actions')).getAllByRole('button')
  const REASON = 'Built-in: copy it to change it.'

  it('groups the picker under the headings Built-in and My flows (AC 1)', async () => {
    await renderView()
    expect(screen.getByRole('heading', { name: 'Built-in' })).toBeInTheDocument()
    expect(screen.getByRole('heading', { name: 'My flows' })).toBeInTheDocument()
    expect(within(group('Built-in')).getAllByRole('button').map((b) => b.textContent)).toEqual(['Easy kit', 'Plain prompts (no kit)'])
    expect(within(group('My flows')).getAllByRole('button').map((b) => b.textContent)).toEqual(['My flow'])
  })

  it('a built-in has the same bar: Copy on, Edit, Assign and Delete off with the reason (SC 1, AC 2)', async () => {
    await renderView()
    expect(bar().map((b) => b.textContent)).toEqual(ORDER)
    expect(button('New flow')).toHaveClass('solid')
    expect(button('Copy')).toBeEnabled()
    for (const name of ['Edit', 'Assign to repositories', 'Delete']) {
      expect(button(name)).toBeDisabled()
      expect(button(name)).toHaveAccessibleDescription(REASON)
    }
    expect(screen.getByText(REASON)).toBeVisible()
  })

  it('an own flow has the same bar in the same order, all on (SC 2, AC 2)', async () => {
    await renderView()
    click('My flow')
    expect(bar().map((b) => b.textContent)).toEqual(ORDER)
    for (const b of bar()) expect(b).toBeEnabled()
    expect(button('Delete')).toHaveClass('danger')
    expect(screen.queryByText(REASON)).toBeNull()
  })

  it('Copy works on an own flow too (AC 4)', async () => {
    const f = await renderView()
    click('My flow')
    click('Copy')
    expect(screen.queryByRole('radio')).toBeNull()
    expect(screen.getByLabelText('Flow name')).toHaveValue('My flow copy')
    click('Save flow')
    await waitFor(() => expect(picked()).toHaveTextContent('My flow copy'))
    expect(writes(f)[0][1]).toBe('/api/kit/flows/my-flow-copy')
  })

  it('Assign to repositories opens the editor with the focus on Repositories; Cancel goes back to it (SC 4, AC 3)', async () => {
    await renderView()
    const scrolled = vi.fn()
    Element.prototype.scrollIntoView = scrolled // jsdom has none
    click('My flow')
    click('Assign to repositories')
    expect(screen.getByRole('heading', { level: 2, name: 'Edit flow' })).toBeInTheDocument()
    expect(screen.getByRole('heading', { name: REPOS })).toHaveFocus()
    expect(scrolled.mock.contexts).toEqual([screen.getByRole('heading', { name: REPOS })]) // to the top: focus alone leaves it under the Save bar (real run)
    expect(scrolled).toHaveBeenCalledWith({ block: 'start' })
    delete Element.prototype.scrollIntoView
    expect(await repo('company')).toBeChecked()
    click('Cancel')
    expect(button('Assign to repositories')).toHaveFocus()
  })

  it('with no own flows, My flows says what one is for and offers New flow (SC 3, AC 5)', async () => {
    await renderView({ map: { ...workflow, projects: {} } })
    const mine = group('My flows')
    expect(mine).toHaveTextContent('No flows of your own yet.')
    expect(within(mine).getByRole('button', { name: 'New flow' })).not.toHaveClass('solid') // the bar's New flow is the one primary (B-a)
    click('Easy kit')
    fireEvent.click(within(mine).getByRole('button', { name: 'New flow' }))
    expect(screen.getByRole('group', { name: 'How do you want to start?' })).toBeInTheDocument()
    click('Cancel')
    expect(within(group('My flows')).getByRole('button', { name: 'New flow' })).toHaveFocus()
  })

  it('own_error turns every write button off with the one reason', async () => {
    await renderView({ map: { ...workflow, own_error: 'flows.json is not valid JSON' } })
    const warning = screen.getByRole('alert')
    for (const b of [...bar(), within(group('My flows')).getByRole('button', { name: 'New flow' })]) {
      expect(b).toBeDisabled()
      expect(b).toHaveAccessibleDescription(warning.textContent)
    }
  })
})
