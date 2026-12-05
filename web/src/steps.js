// A tool call in plain words, and the runs of finished calls as one line (T152, FR-152). Pure functions over the entries of the transcript route; they give text
// only, never markup. Of an input they take one thing, the last part of a file's path: a closed line must not show more of a command than the server's `label`.
export const isName = (v) => typeof v === 'string' && v !== ''
export const isSpawn = (e) => e.name === 'Agent' || e.name === 'Task' // the calls that start a sub-agent (FR-130)

const KIND = {
  Read: 'read',
  NotebookRead: 'read',
  Edit: 'edit',
  MultiEdit: 'edit',
  Write: 'edit',
  NotebookEdit: 'edit',
  Bash: 'command',
  Grep: 'search',
  Glob: 'search',
}
const kindOf = (e) => (Object.hasOwn(KIND, e.name) ? KIND[e.name] : 'other')

/** The call label as one text: a name, or "server · tool" for an MCP call; any other shape gives none. */
export function labelText(label) {
  if (isName(label)) return label
  if (label && typeof label === 'object' && isName(label.server) && isName(label.tool)) return `${label.server} · ${label.tool}`
  return ''
}

// The path in an input that is no JSON any more: cut, or with a hidden character that the server wrote as `\u{202e}`. A text inside the JSON has no real line
// break, so a line that starts with two spaces and the key is the call's own field.
const PATH_LINE = /^ {2}"(?:file_path|notebook_path)": "((?:[^"\\]|\\.)*)"/m

/** The parts of the path a call reads or writes, or null when the input does not say it. */
function readPath(input) {
  if (typeof input !== 'string') return null
  let parts
  try {
    const o = JSON.parse(input)
    const path = o?.file_path ?? o?.notebook_path
    parts = typeof path === 'string' ? path.split(/[\\/]/) : []
  } catch {
    parts = (PATH_LINE.exec(input)?.[1] ?? '').split(/\/|\\\\/)
  }
  parts = parts.filter(Boolean)
  return parts.length > 0 ? parts : null
}
const paths = new WeakMap() // entry -> its path: an input can be 16,000 characters, and a group is put in words again at each new step
function pathOf(e) {
  if (!paths.has(e)) paths.set(e, readPath(e.input))
  return paths.get(e)
}

/** `running` only while the session works: a call that never got its result is not running for ever. */
export function stepState(e, working) {
  if (e.is_error === true) return 'failed'
  if (e.result !== null && e.result !== undefined) return 'finished'
  return working ? 'running' : 'no result'
}

/** One call: its kind (the icon), the words, and the name after them (a file, a command's first word, a tool) or ''. */
export function stepWords(e, state) {
  const kind = kindOf(e)
  const say = (done, now, name = '') => ({ kind, text: state === 'running' ? now : done, name })
  const label = labelText(e.label)
  if (isSpawn(e)) return label ? { kind: 'agent', text: 'Sub-agent:', name: label } : { kind: 'agent', text: 'Sub-agent', name: '' }
  if (kind === 'read' || kind === 'edit') {
    const file = pathOf(e)?.at(-1)
    const [done, now] = kind === 'read' ? ['Read', 'Running: read'] : ['Edited', 'Running: edit']
    return file ? say(done, now, file) : say(`${done} a file`, `${now} a file`)
  }
  if (kind === 'command') return isName(e.label) ? say('Ran', 'Running', e.label) : say('Ran a command', 'Running a command')
  if (kind === 'search') return say('Searched', 'Running: search')
  if (e.name === 'Skill') return label ? say('Used the skill', 'Running: the skill', label) : say('Used a skill', 'Running: a skill')
  if (isName(e.name)) return say('Used', 'Running:', label || e.name)
  return e.orphan === true ? say('result of an earlier call', 'result of an earlier call') : say('Used a tool', 'Running: a tool')
}

const many = (n, one) => `${n} ${one}${n === 1 ? '' : 's'}`
const COUNTED = {
  read: (n) => `read ${many(n, 'file')}`,
  edit: (n) => `edited ${many(n, 'file')}`,
  command: (n) => `ran ${many(n, 'command')}`,
  search: (n) => `searched ${many(n, 'time')}`,
  other: (n) => `used ${many(n, 'tool')}`,
}

/** A group in words, "Read 3 files, ran 1 command": kinds in the order they came, different files once, everything else by its calls. */
export function summary(steps) {
  const seen = new Map() // kind -> what is counted: a path, or the call itself
  for (const e of steps) {
    const kind = kindOf(e)
    if (!seen.has(kind)) seen.set(kind, new Set())
    seen.get(kind).add(((kind === 'read' || kind === 'edit') && pathOf(e)?.join('/')) || e)
  }
  const words = [...seen].map(([kind, what]) => COUNTED[kind](what.size)).join(', ')
  return words.charAt(0).toUpperCase() + words.slice(1)
}

const TODO_STATUS = ['pending', 'in_progress', 'completed']
/** The todos of a `TodoWrite` input (the server's pretty JSON text), or null when the text is anything else: the caller then shows the JSON (FR-133). */
export function readTodos(name, input) {
  if (name !== 'TodoWrite' || typeof input !== 'string') return null
  try {
    const todos = JSON.parse(input)?.todos
    if (!Array.isArray(todos)) return null
    const ok = todos.every((t) => t && typeof t === 'object' && isName(t.content) && TODO_STATUS.includes(t.status))
    return ok ? todos.map((t) => ({ content: t.content, status: t.status })) : null
  } catch {
    return null // cut or escaped text is not JSON
  }
}

/** A finished call that can share a line. A failed one, a sub-agent and a todo list that can be read are always seen. */
const joins = (e) => e.kind === 'tool' && stepState(e, false) === 'finished' && !isSpawn(e) && readTodos(e.name, e.input) === null
const PARTS = ['user', 'reply', 'note', 'assistant', 'tool'] // what ends a run; other records go along with it
const LEAST = { steps: 2, autos: 1 } // a step alone is its own line; an automatic message never is (T156, FR-155)
const runOf = (e) => (e.kind === 'auto' ? 'autos' : joins(e) ? 'steps' : null)
const stepsOnly = (e) => (joins(e) ? 'steps' : null) // inside an open automatic turn its messages stand alone (T161)

/**
 * The entries as lines: `{entry}`, for two or more finished calls in a row `{key, steps, entries}`, and for automatic messages in a row, one is enough,
 * `{key, autos, entries}`. `entries` also holds the other records between them.
 * `k` only grows, also for older entries put in front, so the smallest one names the first member the line was made with: the key stays while the line grows.
 */
export function groupSteps(entries, { brain = false, working = false } = {}) {
  return brain ? turns(entries, working) : lineUp(entries, runOf)
}

function lineUp(entries, runOf) {
  const lines = []
  let run = [] // from the first member of the run on
  let members = []
  let what = null // 'steps' or 'autos'
  const close = () => {
    if (members.length >= LEAST[what]) {
      const end = run.lastIndexOf(members.at(-1)) + 1
      lines.push({ key: `group-${Math.min(...members.map((e) => e.k))}`, [what]: members, entries: run.slice(0, end) })
      run = run.slice(end)
    }
    for (const entry of run) lines.push({ entry })
    run = []
    members = []
    what = null
  }
  for (const e of entries) {
    const joined = runOf(e)
    if (joined) {
      if (joined !== what) close()
      what = joined
      members.push(e)
    } else if (PARTS.includes(e.kind) || members.length === 0) {
      close()
      lines.push({ entry: e })
      continue
    }
    run.push(e)
  }
  close()
  return lines
}

const ENDS_TURN = ['user', 'reply', 'note'] // what ends an automatic turn: the owner's message, and one whose writer is not certain (T156)

/**
 * The brain chat (T161, FR-157): an automatic turn, a run of automatic messages and everything after it up to the owner's next message or a note, is one line
 * `{key, autos, turn: {answers, steps}, entries, kept, inner}`. `entries`: the whole turn in order; `kept`: what stays in view under the closed line (the newest
 * text of the conversation, a step running while the session works); `answers` and `steps` are the texts and calls the closed line holds; `inner`: the turn's
 * own lines when it is open, its finished steps in a row as one line. The key is its first automatic message's, so it stays as the turn grows.
 */
function turns(entries, working) {
  const newest = entries.findLast((e) => e.kind === 'assistant')
  const keep = (e) => e === newest || (e.kind === 'tool' && stepState(e, working) === 'running')
  const lines = []
  let plain = [] // entries outside an automatic turn
  let turn = null
  const end = () => {
    if (!turn) return
    const autos = turn.filter((e) => e.kind === 'auto')
    const kept = turn.filter(keep)
    const held = (kind) => turn.filter((e) => e.kind === kind && !kept.includes(e))
    lines.push({ key: `group-${Math.min(...autos.map((e) => e.k))}`, autos, turn: { answers: held('assistant'), steps: held('tool') }, entries: turn, kept, inner: lineUp(turn, stepsOnly) })
    turn = null
  }
  for (const e of entries) {
    if (turn && ENDS_TURN.includes(e.kind)) end()
    if (turn) {
      turn.push(e)
    } else if (e.kind === 'auto') {
      lines.push(...lineUp(plain, runOf))
      plain = []
      turn = [e]
    } else plain.push(e)
  }
  end()
  lines.push(...lineUp(plain, runOf))
  return lines
}

/** A closed automatic turn in words, "3 automatic updates · 2 answers · 4 steps"; a count of 0 is left out. */
export function turnWords(line) {
  const n = line.autos.length
  const words = [n === 1 ? '1 automatic update' : `${n} automatic updates`]
  if (line.turn) {
    if (line.turn.answers.length > 0) words.push(many(line.turn.answers.length, 'answer'))
    if (line.turn.steps.length > 0) words.push(many(line.turn.steps.length, 'step'))
  }
  return words.join(' · ')
}
