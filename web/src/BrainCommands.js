// The words of the Brain page (T188): the header line, the slash commands of the chat box and what the commands that only show data say.
// Pure: nothing here reads or sends anything. A command that acts runs in BrainView.jsx, through the requests that page already makes.
import { ago, localTime } from './format.js'

const AHEAD_MS = 60_000 // as in the core: a time further ahead than this is a wrong clock, never "just now"

/** A time in words: "5 min ago (12/2/2026, 10:27:00 PM)". */
export function when(at) {
  const ahead = new Date(at) - Date.now() > AHEAD_MS
  return `${ahead ? "ahead of this computer's clock" : ago(at)} (${localTime(at)})`
}

/** [command, help] in the order the list shows them. */
export const CMDS = [
  ['/status', 'brain, slots, loop, chat and every window'],
  ['/next', 'ready tickets, the most urgent first'],
  ['/start', '<repo> --ticket <ID>'],
  ['/read', '<repo>/<ID> state and files of a window'],
  ['/send', '<repo>/<ID> <text> paste text and press Enter'],
  ['/questions', 'what waits for you'],
  ['/answer', '<id> <n> answer one question'],
  ['/stop', '<repo>/<ID> end one window'],
  ['/off', 'stop every start and send'],
  ['/on', 'allow start and send again'],
  ['/notify', 'on | off desktop notices'],
  ['/chat', 'start | stop the brain chat process'],
  ['/requests', 'your requests, with state and answer'],
  ['/report', 'the last loop report, whole'],
  ['/restarts', 'last 10 restarts and registered repos'],
  ['/help', 'all of this'],
  ['/clear', 'clear the command output'],
]

/** The hint buttons under the box. */
export const HINTS = ['/status', '/next', '/report', '/help']

/** The commands the draft is still the start of: only while it is one word that begins with "/". */
export const matching = (draft) => (/^\/\S*$/.test(draft) ? CMDS.filter(([cmd]) => cmd.startsWith(draft.toLowerCase())) : [])

/** `"/send kit/T1 hello there"` → {cmd: '/send', arg: 'kit/T1 hello there', rest: ['kit/T1', 'hello', 'there']}. */
export function parse(raw) {
  const [cmd = '', ...rest] = raw.trim().split(/\s+/)
  return { cmd: cmd.toLowerCase(), arg: rest.join(' '), rest }
}

/** A name, a title or a text of easy-brain, or the words for the server's mark that it looks like a secret. */
export const plain = (value) => (value?.hidden ? '(hidden: it looks like it holds a secret)' : value ?? '')

/** Dot color of a repo: one of five tokens, the same for the same name (brain.css `.repo-c0` to `.repo-c4`). */
export function repoTone(name) {
  if (typeof name !== 'string') return 'repo-c4'
  let sum = 0
  for (const ch of name) sum = (sum * 31 + ch.codePointAt(0)) % 997
  return `repo-c${sum % 5}`
}

/** The windows that have a name this page may show and use. */
export const named = (w) => ![w.name, w.repo, w.ticket].some((part) => part?.hidden)

/** The windows in use: the loop's count, else the running ones in the last checkpoint, else null. */
export function used({ loop, checkpoint }) {
  if (loop.status === 'ok' && typeof loop.running === 'number') return loop.running
  return checkpoint.status === 'ok' ? checkpoint.windows.filter((w) => w.state === 'running').length : null
}

function loopWord({ status, stopped, every }) {
  if (status !== 'ok') return 'no data'
  if (stopped) return 'stopped'
  const minutes = every ? every / 60 : 0
  return Number.isInteger(minutes) && minutes > 0 ? `every ${minutes} min` : stopped === null ? 'not known' : 'running'
}

/**
 * The line of the header (the prototype's "● brain on · loop 4:12 · slots 2/5"): {tone, text}. No endpoint tells how many slots there are in all,
 * so it says how many are in use; the loop shows its interval, as there is no countdown to the next turn.
 */
export function headLine(data) {
  const { config, loop } = data
  const tone = config.status === 'ok' ? config.state : 'unknown'
  const slots = used(data)
  return {
    tone,
    text: ` brain ${tone === 'unknown' ? 'not known' : tone} · loop ${loopWord(loop)} · slots ${slots === null ? 'not known' : `${slots} in use`}`,
  }
}

const P = (text) => ({ k: 'p', text })
const PRE = (text) => ({ k: 'pre', text })
const ROWS = (rows) => ({ k: 'rl', rows })

export const helpParts = () => [PRE(CMDS.map(([cmd, help]) => cmd.padEnd(12) + help).join('\n')), P('Any other text is sent to the brain as a request.')]

function loopLine({ status, at, stopped, last }) {
  if (status !== 'ok') return 'no data'
  return `${stopped ? 'has not run since' : 'last turn'} ${when(at)}${last == null ? '' : `: ${plain(last)}`}`
}

/** /status: what the page already read, as lines. */
export function statusParts(data) {
  const { config, loop, checkpoint, chat_runs: runs } = data
  const slots = used(data)
  const lines = [
    `brain: ${config.status === 'ok' ? config.state : 'not known'}`,
    `slots: ${slots === null ? 'not known' : `${slots} in use`}`,
    `loop: ${loopLine(loop)}`,
    `chat: ${runs === true ? 'running' : runs === false ? 'not running' : 'not known'}`,
  ]
  if (checkpoint.status === 'ok') {
    if (checkpoint.windows.length === 0) lines.push('windows: none')
    for (const w of checkpoint.windows) lines.push(`${String(plain(w.name)).padEnd(24)} ${String(w.state).padEnd(8)} ${plain(w.branch ?? 'no branch')} · ${w.uncommitted ?? 'unknown'} uncommitted`)
  } else lines.push('windows: no data')
  return [PRE(lines.join('\n'))]
}

/** /read: what the last checkpoint holds of one window. */
export function readParts(w, at) {
  const lines = [`window: ${plain(w.name)}`, `state: ${w.state}`, `branch: ${plain(w.branch ?? 'none')}`, `uncommitted files: ${w.uncommitted ?? 'unknown'}`]
  if (typeof w.started === 'number') lines.push(`started: ${localTime(w.started * 1000)}`)
  return [PRE(lines.join('\n')), P(`As of ${when(at)}.`)]
}

/** /next: the rows of `easy-brain next` that the Ready tickets card shows. */
export function nextParts(next) {
  if (next.status === 'no_program') return [P('easy-brain was not found on the PATH, in ~/.cargo/bin or in ~/.local/bin.')]
  if (next.status !== 'ok' || !Array.isArray(next.ready)) return [P(`Could not read the ready tickets${next.message ? `: ${next.message}` : '.'}`)]
  const { ready, held = [], lost = [] } = next
  const parts = []
  if (ready.length === 0) parts.push(P('No ticket is ready. Tickets come from the boards of the registered repos.'))
  else parts.push(ROWS(ready.map((r) => [plain(r.repo), `${plain(r.id)} ${plain(r.title)} · ${r.priority === null ? 'no priority' : `P${r.priority}`}`])))
  parts.push(P(`held: ${held.length === 0 ? 'none' : held.map((r) => `${plain(r.repo)} ${plain(r.id)} (${plain(r.why)})`).join(', ')} · lost: ${lost.length === 0 ? 'none' : lost.map((r) => `${plain(r.repo)} ${plain(r.id)}`).join(', ')}`))
  return parts
}

/** /questions: each open question with its numbered options. */
export function questionsParts({ questions }) {
  if (questions.status !== 'ok') return [P('The questions cannot be read now.')]
  const open = (questions.list ?? []).filter((q) => q.hidden || q.state === 'open')
  if (open.length === 0) return [P('Nothing waits for you.')]
  const rows = open.map((q) => {
    if (q.hidden) return [plain(q.repo), `${q.id} (hidden: it looks like it holds a secret; answer it in the brain chat)`]
    const options = q.options.map((o) => `\n${o.n}) ${o.text}${o.n === q.recommended ? ' (recommended)' : ''}`).join('')
    return [plain(q.repo), `${q.id} ${q.question}${options}${q.owner_only ? '\n(owner only: do this by hand)' : ''}`]
  })
  return [ROWS(rows), P('Answer with /answer <id> <n>.')]
}

const REQUEST_WORD = { sent: 'sent', taken: 'picked up', done: 'done' }

/** /requests: the requests with their state and answer. */
export function requestsParts({ requests }) {
  if (requests.status !== 'ok') return [P('The requests cannot be read now.')]
  if (requests.list.length === 0) return [P('No requests yet.')]
  const rows = requests.list.map((r) => {
    if (r.status !== 'ok') return [r.id, 'cannot be read']
    const answer = r.answer == null ? '' : `\nanswer: ${plain(r.answer)}`
    return [r.id, `${plain(r.text)} · ${REQUEST_WORD[r.state] ?? r.state} · ${when(r.at)}${answer}`]
  })
  return [ROWS(rows)]
}

/** /report: the whole text of the last report. */
export function reportParts({ checkpoint }) {
  if (checkpoint.status !== 'ok') return [P('There is no report: checkpoint.json cannot be read.')]
  const { at, report } = checkpoint
  if (report.hidden) return [P('Report hidden: it looks like it holds a secret.')]
  const whole = report.lines?.length ? report.lines.join('\n') : report.text.replaceAll('\\n', '\n') // easy-brain writes a line break as the two characters `\n`
  return [P(`Last report, written ${when(at)}:`), PRE(whole.trim() === '' ? '(empty)' : whole), ...(report.cut ? [P('Cut: only the first 4,000 characters are shown.')] : [])]
}

/** /restarts: the last restarts and the registered repos. */
export function restartsParts({ restarts, config }, how) {
  const parts = []
  if (restarts.status !== 'ok') parts.push(P('The restarts cannot be read now.'))
  else if (restarts.lines.length === 0) parts.push(P('No restart yet.'))
  else parts.push(ROWS(restarts.lines.map((line) => [String(plain(line.window)).split('/')[0], `${plain(line.window)} ${how[line.how] ?? line.how} · ${when(line.at)}`])))
  const repos = config.status === 'ok' ? config.repos.filter((name) => !name.hidden) : []
  parts.push(P(config.status === 'ok' ? `Registered repos (${config.repos_total}): ${repos.length === 0 ? 'none' : repos.join(', ')}` : 'The registered repos cannot be read now.'))
  return parts
}

/** What `POST /api/brain/run` answered, as a brain message. */
export function saidParts(answer) {
  if (answer.hidden) return [P('What easy-brain printed is hidden: it looks like it holds a secret.')]
  const head = P(answer.ok ? 'easy-brain did it.' : 'easy-brain did not do it.')
  return answer.lines?.length > 0 ? [head, PRE(answer.lines.join('\n')), ...(answer.cut ? [P('More lines were printed than are shown.')] : [])] : [head]
}

/** The window an argument names: {window}, {none} or {many}. `repo/ID`, the window's name, an ID or a repo, each when it names one window. */
export function windowOf(arg, windows) {
  const a = arg.trim().toLowerCase().replace(/\s+--ticket\s+/, '/')
  const all = windows.filter(named)
  const by = (test) => all.filter(test)
  const tries = [
    (w) => w.name.toLowerCase() === a,
    (w) => `${w.repo}/${w.ticket}`.toLowerCase() === a,
    (w) => w.ticket !== null && w.ticket.toLowerCase() === a,
    (w) => w.repo.toLowerCase() === a,
  ]
  for (const test of tries) {
    const found = by(test)
    if (found.length === 1) return { window: found[0] }
    if (found.length > 1) return { many: found }
  }
  return { none: true }
}
