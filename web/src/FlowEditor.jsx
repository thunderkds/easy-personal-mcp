import { useEffect, useId, useRef, useState } from 'react'
import { getJson, sendJson } from './api.js'
import PickList from './PickList.jsx'
import { useLoad } from './useLoad.js'

// The owner's own flows (T109, FR-119, FR-120): the form of New flow, Edit, Copy and Assign to repositories (T169). The server is the validator: a refused write shows its one line and the form stays.
const SIGNALS = [
  ['stages', 'Stages'],
  ['skills', 'Skills'],
  ['agents', 'Sub-agent types'],
  ['tools', 'Tools'],
  ['commands', 'Commands'],
]
const NAME_MAX = 64
/** T168: one line of help and an example for each field, by field key. */
const HINT = {
  'flow-name': 'Letters, digits, spaces and : . _ - ·, up to 64 characters. e.g. My release flow',
  name: 'What happens in this step; letters, digits, spaces and : . _ - ·. e.g. Build',
  parts: 'The pieces of the step, for your own reference; letters, digits, spaces and : . _ - ·. e.g. backend, api',
  agents: 'Who works in this step. e.g. Supervisor, backend-developer',
  'signal-stages': 'Easy kit stage ids. e.g. 3, 0.5',
  'signal-skills': 'Skill names. e.g. tdd, code-review',
  'signal-agents': 'Sub-agent types. e.g. Explore, qa-expert',
  'signal-tools': 'Tool names. e.g. Edit, Bash',
  'signal-commands': 'The first word of a shell command. e.g. cargo, npm',
  after: 'The step the check comes after. e.g. 1. Plan',
  before: 'The step that waits for the check, or no step at the end of the flow. e.g. 2. Build',
  text: 'What the owner checks. e.g. Owner reviews the plan',
}

const list = (v) => (Array.isArray(v) ? v : [])
/** The strings of a stored list, each once (a hand-edited file may hold one twice; a chip is one value). */
const strings = (v) => [...new Set(list(v).filter((x) => typeof x === 'string'))]
const folderName = (path) => path.split('/').filter(Boolean).pop() ?? path

/** T166: the values every flow (built-in and own) holds in one list field of its steps, once each, sorted: the field's options. */
const known = (flows, get) => [...new Set(flows.flatMap((f) => list(f.steps).flatMap((s) => strings(get(s)))))].sort((a, b) => a.localeCompare(b))

/** T167: the fields that also offer the names the app already knows (`GET /api/kit/flow-names`): field key -> the answer's kind. */
const NAMED = { agents: 'agents', ...Object.fromEntries(SIGNALS.map(([kind]) => [`signal-${kind}`, kind])) }
const sorted = (values) => [...new Set(values)].sort((a, b) => a.localeCompare(b))
const loadNames = () => getJson('/api/kit/flow-names')

/** An id no flow holds, made from the name: lower case, `-` between words, then `-2`, `-3`, ... */
function newId(name, flows) {
  const slug = name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '').slice(0, NAME_MAX - 4) || 'flow'
  const taken = new Set(flows.map((f) => f.id))
  let id = slug
  for (let n = 2; taken.has(id); n++) id = `${slug}-${n}`
  return id
}

/** "<name> copy", "<name> copy 2", ...: a name no flow holds, in the characters the server allows (a built-in name may hold others). */
function copyName(name, flows) {
  const clean = name.replace(/[^A-Za-z0-9:._ ·-]+/g, ' ').replace(/\s+/g, ' ').replace(/^[^A-Za-z0-9]+/, '').trim() || 'Flow'
  const taken = new Set(flows.map((f) => f.name))
  for (let n = 1; ; n++) {
    const suffix = n === 1 ? ' copy' : ` copy ${n}`
    const candidate = clean.slice(0, NAME_MAX - suffix.length).trimEnd() + suffix
    if (!taken.has(candidate)) return candidate
  }
}

const stepDraft = (step) => ({
  id: step.id,
  name: step.name ?? '',
  parts: strings(step.parts),
  agents: strings(step.agents),
  signals: Object.fromEntries(SIGNALS.map(([kind]) => [kind, strings(step.signals?.[kind])])),
  showSignals: SIGNALS.some(([kind]) => strings(step.signals?.[kind]).length > 0), // the form's own: Signals start open when the step holds one
})

function firstDraft(mode, flow, flows) {
  if (!flow) return { name: '', steps: [stepDraft({ id: '1' })], gates: [] }
  const steps = list(flow.steps).map(stepDraft)
  const end = (id) => (steps.some((s) => s.id === id) ? id : '') // a gate end that names no step of the flow is blank until the owner picks one
  return {
    name: mode === 'copy' ? copyName(flow.name, flows) : flow.name,
    steps,
    gates: list(flow.gates).map((g, key) => ({ key, after: end(g.after), before: end(g.before ?? ''), text: g.text })),
  }
}

/** T168: what the form can tell before Save (the server still checks the rest): `{ id, where, message }`, `id` the field's. */
function problems(draft, uid) {
  const found = []
  if (!draft.name.trim()) found.push({ id: `${uid}-name`, where: 'Flow name', message: 'Give the flow a name.' })
  draft.steps.forEach((s, i) => {
    if (!s.name.trim()) found.push({ id: `${uid}-step-${s.id}-name`, where: `Step ${i + 1}`, message: 'Give the step a name.' })
  })
  draft.gates.forEach((g, i) => {
    if (!g.after) found.push({ id: `${uid}-gate-${g.key}-after`, where: `Gate ${i + 1}`, message: 'Choose the step it comes after.' })
  })
  return found
}

/** The body of `PUT /api/kit/flows/{id}`: only the keys the server takes. */
const toFlow = (id, draft) => ({
  id,
  name: draft.name.trim(),
  steps: draft.steps.map((s) => ({
    id: s.id,
    name: s.name.trim(),
    parts: s.parts,
    agents: s.agents,
    signals: s.signals,
  })),
  gates: draft.gates.map((g) => ({ after: g.after, before: g.before || null, text: g.text.trim() })),
})

/** The repo map with this flow's check boxes applied, or null when they change nothing. Only the repos the form listed are touched. */
function repoMap(projects, id, listed, checked) {
  const next = new Map(Object.entries(projects ?? {})) // a Map: a repo folder may be named `constructor`
  let changed = false
  for (const repo of listed) {
    if (checked.has(repo) && next.get(repo) !== id) {
      next.set(repo, id)
      changed = true
    } else if (!checked.has(repo) && next.get(repo) === id) {
      next.delete(repo)
      changed = true
    }
  }
  return changed ? Object.fromEntries(next) : null
}

const loadRepos = () =>
  getJson('/api/workspaces').then((data) => {
    if (!Array.isArray(data.workspaces)) throw new Error('the answer holds no workspace list')
    return data.workspaces.flatMap((w) => list(w.repos).map(folderName))
  })

/** The `aria-describedby` of a field: its hint, and its error when it has one. */
const describedBy = (id, error) => (error ? `${id}-hint ${id}-error` : `${id}-hint`)

function Field({ id, label, hint, error, wide, children }) {
  return (
    <div className={wide ? 'field wide' : 'field'}>
      <label htmlFor={id}>{label}</label>
      {children}
      <span id={`${id}-hint`} className="hint">
        {hint}
      </span>
      {error && (
        <span id={`${id}-error`} className="field-error">
          {error}
        </span>
      )}
    </div>
  )
}

/**
 * `mode`: 'new', 'edit' (the id is kept) or 'copy' (filled from `flow`, new id and name). `flows` and `projects` are the route's, the latter as it is now.
 * `section`: 'repos' opens the form with the focus on its Repositories section (T169). `onWritten(body)` after each write that landed, `onSaved(body, id)` when all did, `onCancel()`.
 */
export default function FlowEditor({ mode, flow, flows, projects, section, onWritten, onSaved, onCancel }) {
  const uid = useId()
  const form = useRef(null)
  const savedId = useRef(mode === 'edit' ? flow.id : null) // once the flow is written, every later save goes to the same id
  const [draft, setDraft] = useState(() => firstDraft(mode, flow, flows))
  const [starting, setStarting] = useState(mode === 'new') // T168: New flow first asks how to start
  const [from, setFrom] = useState('')
  const [tried, setTried] = useState(false) // after a Save the checks caught something, they follow every change
  const [assigned] = useState(() => (mode === 'edit' ? Object.keys(projects ?? {}).filter((repo) => projects[repo] === flow.id) : []))
  const [checked, setChecked] = useState(() => new Set(assigned))
  const [focusOn, setFocusOn] = useState(mode === 'new' ? 'start' : section === 'repos' ? 'repos' : 'flow-name')
  const [saving, setSaving] = useState(false)
  const [error, setError] = useState(null)
  const gateKey = useRef(draft.gates.length)
  const stored = useLoad(loadRepos, [])
  const [options] = useState(() => ({
    parts: known(flows, (s) => s.parts),
    agents: known(flows, (s) => s.agents),
    ...Object.fromEntries(SIGNALS.map(([kind]) => [`signal-${kind}`, known(flows, (s) => s.signals?.[kind])])),
  }))
  const names = useLoad(loadNames, []) // T167: a failed load leaves the flows' values and says nothing
  const optionsOf = (key) => (NAMED[key] && names.data ? sorted([...options[key], ...strings(names.data[NAMED[key]])]) : options[key])
  const repos = [...new Set([...assigned, ...(stored.data ?? [])])].sort((a, b) => a.localeCompare(b))

  useEffect(() => {
    if (focusOn === null) return
    const el = form.current.querySelector(`[data-focus="${focusOn}"]`)
    el?.focus()
    if (focusOn === 'repos') el?.scrollIntoView?.({ block: 'start' }) // T169: focus alone leaves the section under the Save bar
    setFocusOn(null)
  }, [focusOn])

  const setStep = (id, change) => setDraft((d) => ({ ...d, steps: d.steps.map((s) => (s.id === id ? { ...s, ...change(s) } : s)) }))
  const setGate = (key, change) => setDraft((d) => ({ ...d, gates: d.gates.map((g) => (g.key === key ? { ...g, ...change } : g)) }))

  function addStep() {
    let n = 1
    while (draft.steps.some((s) => s.id === String(n))) n++
    setDraft({ ...draft, steps: [...draft.steps, stepDraft({ id: String(n) })] })
    setFocusOn(`step:${n}`)
  }
  function moveStep(at, by) {
    const steps = [...draft.steps]
    const [step] = steps.splice(at, 1)
    steps.splice(at + by, 0, step)
    setDraft({ ...draft, steps })
    // the focus stays with the moved step: on the same button, or on the other one when this end is reached
    const end = at + by === 0 || at + by === steps.length - 1
    setFocusOn(`${(by < 0) !== end ? 'up' : 'down'}:${step.id}`)
  }
  function removeStep(id) {
    // a gate keeps its text; an end that named the removed step is blank until the owner picks another
    const blank = (end) => (end === id ? '' : end)
    setDraft({ ...draft, steps: draft.steps.filter((s) => s.id !== id), gates: draft.gates.map((g) => ({ ...g, after: blank(g.after), before: blank(g.before) })) })
    setFocusOn('add-step')
  }
  function addGate() {
    const key = gateKey.current++
    setDraft({ ...draft, gates: [...draft.gates, { key, after: draft.steps[0]?.id ?? '', before: draft.steps[1]?.id ?? '', text: '' }] })
    setFocusOn(`gate:${key}`)
  }
  function removeGate(key) {
    setDraft({ ...draft, gates: draft.gates.filter((g) => g.key !== key) })
    setFocusOn('add-gate')
  }
  const toggle = (repo) => {
    const next = new Set(checked)
    if (!next.delete(repo)) next.add(repo)
    setChecked(next)
  }

  function begin(event) {
    event.preventDefault()
    const start = flows.find((f) => f.id === from)
    const next = firstDraft(start ? 'copy' : 'new', start, flows)
    gateKey.current = next.gates.length
    setDraft(next)
    setStarting(false)
    setFocusOn('flow-name')
  }

  async function save(event) {
    event.preventDefault()
    if (saving) return
    if (problems(draft, uid).length > 0) {
      setTried(true)
      setFocusOn('problems')
      return
    }
    setSaving(true)
    setError(null)
    const id = savedId.current ?? newId(draft.name.trim(), flows)
    let flowSaved = false
    try {
      let body = await sendJson('PUT', `/api/kit/flows/${encodeURIComponent(id)}`, toFlow(id, draft))
      flowSaved = true
      savedId.current = id
      onWritten(body)
      const map = repoMap(body.projects, id, repos, checked)
      if (map) body = await sendJson('PUT', '/api/kit/flow-projects', map)
      onSaved(body, id)
    } catch (e) {
      setError(flowSaved ? `The flow is saved, but its repositories are not: ${e.message}` : e.message)
      setSaving(false)
    }
  }

  const stepOptions = draft.steps.map((s, i) => (
    <option key={s.id} value={s.id}>{`${i + 1}. ${s.name.trim() || 'Unnamed step'}`}</option>
  ))
  const otherFlow = (repo) => {
    const id = projects && Object.hasOwn(projects, repo) ? projects[repo] : null
    return id && id !== savedId.current ? flows.find((f) => f.id === id)?.name : null
  }
  const title = mode === 'new' ? 'New flow' : mode === 'edit' ? 'Edit flow' : `Copy of ${flow.name}`

  if (starting)
    return (
      <form ref={form} className="flow-editor" aria-labelledby={`${uid}-title`} onSubmit={begin}>
        <h2 id={`${uid}-title`}>{title}</h2>
        <fieldset className="flow-part flow-start">
          <legend>How do you want to start?</legend>
          <label>
            <input type="radio" name={`${uid}-start`} data-focus="start" checked={from === ''} onChange={() => setFrom('')} />
            Blank: one empty step
          </label>
          <fieldset className="group">
            <legend>Or start from a flow</legend>
            <p className="hint">Its steps and gates are copied into a new flow that you change; the flow itself stays as it is.</p>
            {flows.map((f) => (
              <label key={f.id}>
                <input type="radio" name={`${uid}-start`} checked={from === f.id} onChange={() => setFrom(f.id)} />
                {f.name}
              </label>
            ))}
          </fieldset>
        </fieldset>
        <div className="actions">
          <button type="submit" className="solid">
            Continue
          </button>
          <button type="button" onClick={onCancel}>
            Cancel
          </button>
        </div>
      </form>
    )

  const found = tried ? problems(draft, uid) : []
  const errorOf = Object.fromEntries(found.map((p) => [p.id, p.message]))
  const invalid = (id) => (errorOf[id] ? { 'aria-invalid': true } : {})
  const nameId = `${uid}-name`

  return (
    <form ref={form} className="flow-editor" aria-labelledby={`${uid}-title`} onSubmit={save} noValidate>
      <h2 id={`${uid}-title`}>{title}</h2>
      {found.length > 0 && (
        <div role="region" aria-labelledby={`${uid}-problems`} className="flow-problems" tabIndex={-1} data-focus="problems">
          <h3 id={`${uid}-problems`}>{found.length === 1 ? 'Fix 1 thing before saving' : `Fix ${found.length} things before saving`}</h3>
          <ul>
            {found.map((p) => (
              <li key={p.id}>
                <a
                  href={`#${p.id}`}
                  onClick={(e) => {
                    e.preventDefault() // the page's hash holds the token and the route: a jump must not change it
                    document.getElementById(p.id)?.focus()
                  }}
                >
                  {`${p.where}: ${p.message[0].toLowerCase()}${p.message.slice(1)}`}
                </a>
              </li>
            ))}
          </ul>
        </div>
      )}
      <p className="flow-intro">
        A flow is an ordered list of steps. A live session is drawn on the step whose signals match what it does: its stage, a skill, an agent type, a tool or a command. Gates are checks the owner makes between two steps. Fill in the sections in order, then save.
      </p>
      <h3>1. Name</h3>
      <Field id={nameId} label="Flow name" hint={HINT['flow-name']} error={errorOf[nameId]}>
        <input id={nameId} data-focus="flow-name" value={draft.name} autoComplete="off" aria-describedby={describedBy(nameId, errorOf[nameId])} {...invalid(nameId)} onChange={(e) => setDraft({ ...draft, name: e.target.value })} />
      </Field>
      <h3>2. Steps</h3>
      <p className="hint">Give each step a name. In a list field, pick a known value or type a new one; Enter or a comma adds it. Signals put a live session on the step: letters, digits and : . _ - only.</p>
      {draft.steps.map((step, i) => {
        const at = `${uid}-step-${step.id}`
        const input = (key, label, value, change, extra = {}) => (
          <Field key={key} id={`${at}-${key}`} label={label} hint={HINT[key]} error={errorOf[`${at}-${key}`]}>
            <input id={`${at}-${key}`} value={value} autoComplete="off" spellCheck={false} aria-describedby={describedBy(`${at}-${key}`, errorOf[`${at}-${key}`])} {...invalid(`${at}-${key}`)} onChange={(e) => setStep(step.id, (s) => change(s, e.target.value))} {...extra} />
          </Field>
        )
        const pickList = (key, label, values, change) => (
          <Field key={key} id={`${at}-${key}`} label={label} hint={HINT[key]}>
            <PickList id={`${at}-${key}`} describedBy={describedBy(`${at}-${key}`)} values={values} options={optionsOf(key)} onChange={(next) => setStep(step.id, (s) => change(s, next))} />
          </Field>
        )
        return (
          <fieldset key={step.id} className="flow-part">
            <legend>{`Step ${i + 1}`}</legend>
            <div className="form-grid">
              {input('name', 'Step name', step.name, (_, name) => ({ name }), { 'data-focus': `step:${step.id}` })}
              {pickList('parts', 'Parts', step.parts, (_, parts) => ({ parts }))}
              {pickList('agents', 'Agents', step.agents, (_, agents) => ({ agents }))}
            </div>
            <details className="group signals" open={step.showSignals}>
              <summary>Signals (optional)</summary>
              <p className="hint">A live session that matches any of these is drawn on this step.</p>
              <div className="form-grid">
                {SIGNALS.map(([kind, label]) => pickList(`signal-${kind}`, label, step.signals[kind], (s, v) => ({ signals: { ...s.signals, [kind]: v } })))}
              </div>
            </details>
            <div className="actions">
              <button type="button" data-focus={`up:${step.id}`} aria-label={`Move up: step ${i + 1}`} disabled={i === 0} onClick={() => moveStep(i, -1)}>
                Move up
              </button>
              <button type="button" data-focus={`down:${step.id}`} aria-label={`Move down: step ${i + 1}`} disabled={i === draft.steps.length - 1} onClick={() => moveStep(i, 1)}>
                Move down
              </button>
              <button type="button" className="danger" aria-label={`Remove step ${i + 1}`} onClick={() => removeStep(step.id)}>
                Remove step
              </button>
            </div>
          </fieldset>
        )
      })}
      <div className="actions">
        <button type="button" data-focus="add-step" onClick={addStep}>
          Add step
        </button>
      </div>
      <h3>3. Gates (optional)</h3>
      <p className="hint">A gate is a check the owner makes after one step, before the next one starts.</p>
      {draft.gates.map((gate, i) => {
        const at = `${uid}-gate-${gate.key}`
        return (
          <fieldset key={gate.key} className="flow-part">
            <legend>{`Gate ${i + 1}`}</legend>
            <div className="form-grid">
              <Field id={`${at}-after`} label="After step" hint={HINT.after} error={errorOf[`${at}-after`]}>
                <select id={`${at}-after`} data-focus={`gate:${gate.key}`} value={gate.after} aria-describedby={describedBy(`${at}-after`, errorOf[`${at}-after`])} {...invalid(`${at}-after`)} onChange={(e) => setGate(gate.key, { after: e.target.value })}>
                  <option value="">Choose a step</option>
                  {stepOptions}
                </select>
              </Field>
              <Field id={`${at}-before`} label="Before step" hint={HINT.before}>
                <select id={`${at}-before`} value={gate.before} aria-describedby={describedBy(`${at}-before`)} onChange={(e) => setGate(gate.key, { before: e.target.value })}>
                  <option value="">No step (end of the flow)</option>
                  {stepOptions}
                </select>
              </Field>
              <Field id={`${at}-text`} label="Text" hint={HINT.text} wide>
                <input id={`${at}-text`} value={gate.text} autoComplete="off" aria-describedby={describedBy(`${at}-text`)} onChange={(e) => setGate(gate.key, { text: e.target.value })} />
              </Field>
            </div>
            <div className="actions">
              <button type="button" className="danger" aria-label={`Remove gate ${i + 1}`} onClick={() => removeGate(gate.key)}>
                Remove gate
              </button>
            </div>
          </fieldset>
        )
      })}
      <div className="actions">
        <button type="button" data-focus="add-gate" onClick={addGate}>
          Add gate
        </button>
      </div>
      <h3 id={`${uid}-repos`} tabIndex={-1} data-focus="repos">
        4. Repositories (optional)
      </h3>
      <fieldset className="flow-part" aria-labelledby={`${uid}-repos`}>
        <p className="hint">A live session in a checked repository is drawn on this flow.</p>
        {stored.status === 'loading' && <p className="muted">Loading the repositories.</p>}
        {stored.status === 'error' && (
          <p role="alert" className="error">{`Could not load the repositories: ${stored.message}`}</p>
        )}
        {stored.status === 'ready' && repos.length === 0 && <p className="muted">Add a repository to a workspace on the Workspaces page to assign it here.</p>}
        <div className="picks">
          {repos.map((repo) => (
            <label key={repo}>
              <input type="checkbox" checked={checked.has(repo)} onChange={() => toggle(repo)} />
              {otherFlow(repo) ? `${repo} (now on ${otherFlow(repo)})` : repo}
            </label>
          ))}
        </div>
      </fieldset>
      <div className="flow-save">
        {error && (
          <p role="alert" className="error">
            {error}
          </p>
        )}
        <div className="actions">
          <button type="submit" className="solid" disabled={saving}>
            {saving ? 'Saving…' : 'Save flow'}
          </button>
          <button type="button" disabled={saving} onClick={onCancel}>
            Cancel
          </button>
        </div>
      </div>
    </form>
  )
}
