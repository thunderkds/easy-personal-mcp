// Guarded API client: the per-launch token comes from the URL fragment (#<token>) and is
// sent as X-Dashboard-Token. Only same-origin /api/ paths are requested.
export function readToken() {
  const token = window.location.hash.replace(/^#/, '')
  return token
}

/** An Error that also carries the HTTP `status`, so a caller can tell 404 (no such route) from the rest without reading the message. */
const failure = (message, status) => Object.assign(new Error(message), { status })

export async function getJson(path) {
  const response = await fetch(path, { headers: { 'X-Dashboard-Token': readToken() } })
  if (!response.ok) throw failure(`${path} failed with status ${response.status}`, response.status)
  return response.json()
}

/** Guarded GET of a diff route (FR-139). A non-2xx answer throws with the server's one `error` line. */
export async function getDiff(path) {
  const response = await fetch(path, { headers: { 'X-Dashboard-Token': readToken() } })
  const data = await response.json().catch(() => null)
  if (!response.ok || data === null) throw failure(data?.error || `/api/diff failed with status ${response.status}`, response.status)
  return data
}

/** Guarded GET of a file's bytes (FR-090): the token goes in the header only. Returns {bytes, type}; a non-2xx answer throws. */
export async function getBytes(path) {
  const response = await fetch(path, { headers: { 'X-Dashboard-Token': readToken() } })
  if (!response.ok) throw new Error(`${path} failed with status ${response.status}`)
  return { bytes: await response.arrayBuffer(), type: response.headers.get('Content-Type') || '' }
}

/** Guarded JSON write (POST/DELETE). A non-2xx answer throws with the server's `error` text. */
export async function sendJson(method, path, body) {
  const response = await fetch(path, {
    method,
    headers: { 'X-Dashboard-Token': readToken(), 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  })
  const data = await response.json().catch(() => ({}))
  if (!response.ok) throw failure(data.error || `${path} failed with status ${response.status}`, response.status)
  return data
}

/** Saved investigate reports (FR-078): the list, newest first, and one report with its before / now per rule. */
export const getReports = () => getJson('/api/reports')
export const getReport = (id) => getJson(`/api/reports/${id}`)

/** Agent run (FR-103). The state, or null when the server has no such route (404: the Python server). */
export const getAgentRun = () =>
  getJson('/api/agent-run').catch((error) => {
    if (error.status === 404) return null
    throw error
  })
/** Choose the agent run account (the caller has shown the note and been confirmed), or turn the feature off with null. Answers the new state. */
export const setAgentRunAccount = (id) =>
  sendJson('PUT', '/api/agent-run/setting', id === null ? { account: null } : { account: String(id), confirmed: true })
/** Start the one job for the workspace (none = all). Answers the state, running. */
export const startAgentRun = (workspace) => sendJson('POST', '/api/agent-run', workspace ? { job: 'investigate', workspace } : { job: 'investigate' })
export const stopAgentRun = () => sendJson('POST', '/api/agent-run/stop', {})

/** Turn easy-brain on or off (FR-144; the caller has shown the confirm step). Answers `{state}`, read again from easy-brain's file; a failure throws with the server's words. */
export const turnBrain = (on) => sendJson('POST', '/api/brain/state', { on, confirmed: true })

/** Send easy-brain a request (FR-148). Answers `{id}`, found again in easy-brain's own files; a failure throws with the server's words, which say whether it is in the list. */
export const addBrainRequest = (text) => sendJson('POST', '/api/brain/request', { text, confirmed: true })

/** Add one note through the owner's own `easy-note add` (T164). Answers `{saved: true}`; a failure throws with the server's words, which say whether it was saved. */
export const addNote = (text) => sendJson('POST', '/api/note', { text, confirmed: true })

/** Answer one question of easy-brain (FR-149; the caller has shown the confirm step): `answer` is `{option}`, a number, or `{text}`. `hash` names the content the owner saw. A failure throws with the server's words, which say what was saved. */
export const answerBrainQuestion = (id, hash, answer) => sendJson('POST', '/api/brain/answer', { id, hash, ...answer, confirmed: true })

/** Start or stop the brain chat (FR-150; the caller has shown the confirm step). Answers `{runs}`, looked up again in the processes; a failure throws with the server's words. */
export const runBrainChat = (run) => sendJson('POST', '/api/brain/chat', { run, confirmed: true })

/** Start or stop one window of easy-brain (FR-150; the caller has shown the confirm step): `name` and `started` are what the owner saw. Answers `{state}`, read again from easy-brain's file; a failure throws with the server's words. */
export const runBrainWindow = ({ name, started }, run) => sendJson('POST', '/api/brain/window', { window: name, started, run, confirmed: true })

/** The ready, held and lost tickets that `easy-brain next` prints (T184, FR-161): `{status, ready, held, lost, errors, unread, cut}`, or `{status: 'no_program'}`. */
export const brainNext = () => getJson('/api/brain/next')

/** Run one act of easy-brain (T184, FR-161; the caller has shown the confirm step where one is needed): `act` is one of start, send, close, view, recover, view_chat, shell (T184), the record acts (T185) and the settings acts (T186), and `fields` its own fields. Answers `{ok, lines, cut, hidden}`; a refusal throws with the server's words. */
export const runBrain = (act, fields = {}) => sendJson('POST', '/api/brain/run', { act, ...fields, confirmed: true })

/** One record list of easy-brain (T185, FR-161): `of` is memory, decisions or learned. Answers `{status, rows | groups, errors, unread, cut}` (and `learning` for learned), `{status: 'no_command'}` or `{status: 'no_program'}`. */
export const brainRecords = (of) => getJson(`/api/brain/records?of=${of}`)

/** The brain's settings as easy-brain prints them (T186, FR-161): `{status, profile, profiles, notices, loop_minutes, remote_control, timer: {state, every}}`, a field `'unknown'` when its command failed; or `{status: 'no_program'}`. */
export const brainSettings = () => getJson('/api/brain/settings')

/** Answer bridge (FR-113). The accounts with their bridge state and the exact entry text, or null when the server has no such route (404: the Python server). */
export async function getHooks() {
  const response = await fetch('/api/hooks', { headers: { 'X-Dashboard-Token': readToken() } })
  if (response.status === 404) return null
  if (!response.ok) {
    const data = await response.json().catch(() => ({})) // 503 carries the server's reason in `error`
    const said = typeof data.error === 'string' && data.error ? data.error : response.status === 503 ? 'the app cannot answer terminal sessions now' : `/api/hooks failed with status ${response.status}`
    throw failure(said, response.status)
  }
  return response.json()
}
/** Turn the bridge on or off for one account (the caller has shown the entries and been confirmed). Answers that account's row. */
export const setHooks = (account, on) => sendJson('PUT', '/api/hooks', { account: String(account), on, confirmed: true })

/** Answer a prompt of a terminal session (FR-114): `fields` is `{answers: [{selected, other}]}` for a question or `{decision, message, suggestion?, accept_edits?}` for a permission or a plan (FR-132). */
export const answerPrompt = (id, fields) => sendJson('POST', '/api/answer', { ...fields, id, confirmed: true })
/** Hand a prompt back to the terminal. */
export const releasePrompt = (id) => sendJson('POST', '/api/answer/release', { id, confirmed: true })

/** App sessions (FR-109..FR-111). The list `{sessions, max}`, or null when the server has no such route (404: the Python server). Every id goes in the path as text. */
export const getAppSessions = () =>
  getJson('/api/app-sessions').catch((error) => {
    if (error.status === 404) return null
    throw error
  })
/** Start one from the form's fields only (the caller has shown the confirm step). Answers 202 `{id}`. */
export const startAppSession = (form) => sendJson('POST', '/api/app-sessions', { ...form, confirmed: true })
const appPath = (id, action) => `/api/app-sessions/${encodeURIComponent(id)}/${action}`
/**
 * Terminal sessions (T133 routes; FR-136, FR-137). The list `[...]`, or null when the server has no such route (404: the Python server or an app
 * from before the terminal). The list may come bare or as `{sessions}`.
 */
export const getTermSessions = () =>
  getJson('/api/term-sessions')
    .then((list) => (Array.isArray(list) ? list : (list.sessions ?? [])))
    .catch((error) => {
      if (error.status === 404) return null
      throw error
    })
/** The session ended: the list says `exited` (a `running: false` too). */
export const isExited = (term) => term.state === 'exited' || term.running === false
/** The words for an ended terminal session: its exit code when it has one. */
export const endedWords = (code) => (Number.isInteger(code) ? `Ended (code ${code})` : 'Ended')
/** A terminal session's account as a line: the list may give `{id, label}` or the label. */
export const accountLabel = (account) => (typeof account === 'string' ? account : (account?.label ?? 'Default Claude Code account'))
/** Start one from the form's fields only (repo, workspace, account, model, mode; no prompt: the caller has shown the confirm step). Answers 201 `{id}`. */
export const startTermSession = (form) => sendJson('POST', '/api/term-sessions', { ...form, confirmed: true })
/** Close its PTY (the server kills the group after 5 s). */
export const stopTermSession = (id) => sendJson('POST', `/api/term-sessions/${encodeURIComponent(id)}/stop`, { confirmed: true })
/** One more user message, sent as typed. Each of these answers the session as the list has it. */
export const sendAppMessage = (id, text) => sendJson('POST', appPath(id, 'message'), { text, confirmed: true })
export const interruptAppSession = (id) => sendJson('POST', appPath(id, 'interrupt'), { confirmed: true })
export const stopAppSession = (id) => sendJson('POST', appPath(id, 'stop'), { confirmed: true })
/** Answer a prompt card: `{behavior: 'allow' | 'deny', updatedInput?: {answers}, message?, suggestion?, accept_edits?}`. */
export const answerAppPrompt = (id, promptId, fields) => sendJson('POST', appPath(id, 'answer'), { ...fields, prompt_id: promptId, confirmed: true })
/** Close the panel of an ended session: its text is dropped on the server. */
export const closeAppSession = (id) => sendJson('POST', appPath(id, 'close'), { confirmed: true })
/** Steer a going app session (FR-131): each waits for the CLI's answer; a refusal throws with the CLI's own line. `bypass`: the second confirm was given. */
export const setAppModel = (id, model) => sendJson('POST', appPath(id, 'model'), { model, confirmed: true })
export const setAppMode = (id, mode, bypass = false) => sendJson('POST', appPath(id, 'mode'), bypass ? { mode, confirmed: true, confirmed_bypass: true } : { mode, confirmed: true })
export const setAppEffort = (id, effort) => sendJson('POST', appPath(id, 'effort'), { effort, confirmed: true })
/** The CLI's context use, numbers only: `{used, limit, percent, categories: [{id, kind, tokens}]}`. A refusal throws with the server's line. */
export async function getAppContext(id) {
  const response = await fetch(appPath(id, 'context'), { headers: { 'X-Dashboard-Token': readToken() } })
  const data = await response.json().catch(() => ({}))
  if (!response.ok) throw failure(typeof data.error === 'string' && data.error ? data.error : `The context use cannot be read (status ${response.status}).`, response.status)
  return data
}

/** Reply to an idle terminal session (FR-121, FR-122). Every write carries `confirmed: true` (FR-116). */
export const sendReply = (id, text) => sendJson('POST', '/api/reply', { id, text, confirmed: true })
export const releaseReply = (id) => sendJson('POST', '/api/reply/release', { id, confirmed: true })
/** "The owner is looking": keeps the hold going. The page sends it every 20 s while the session's panel is open and the page is visible and focused. */
export const watchReply = (sessionId) => sendJson('POST', '/api/reply/watch', { session_id: sessionId, confirmed: true })
/** Mark (on) or unmark a session: its next hold lasts up to 10 minutes without watch calls. */
export const markReply = (sessionId, on) => sendJson('POST', '/api/reply/mark', { session_id: sessionId, on, confirmed: true })

/**
 * One page of a session's transcript (FR-123): `{entries, next, complete}`. No offset reads the newest page; `after` is the byte offset to poll from
 * (the last answer's `next`), `before` the offset to page back from; `agent` reads that sub-agent's log instead of the main thread (FR-129). The text is read on demand and shown only: the token goes in the header, the
 * query holds only an offset. A refused read throws with the server's one line (404: the file is gone or cannot be read).
 */
export async function getTranscript(sessionId, { after, before, agent } = {}) {
  const query = [after !== undefined ? `after=${Number(after)}` : before !== undefined ? `before=${Number(before)}` : '', agent ? `agent=${encodeURIComponent(agent)}` : ''].filter(Boolean).join('&')
  const path = `/api/live/sessions/${encodeURIComponent(sessionId)}/transcript${query ? `?${query}` : ''}`
  const response = await fetch(path, { headers: { 'X-Dashboard-Token': readToken() } })
  if (!response.ok) {
    const data = await response.json().catch(() => ({}))
    throw failure(typeof data.error === 'string' && data.error ? data.error : `The conversation cannot be read (status ${response.status}).`, response.status)
  }
  return response.json()
}

/**
 * A session's sub-agent logs (FR-129, FR-130): `{agents: [{id, type, parent_call, depth, finished, size, modified}], total}`, the newest 200. Pass `agent` to
 * `getTranscript` to read one of them. Offsets are per file: never reuse one file's `next` or `start` for another. A refusal throws with `status` (404: no such route or session).
 */
export const getAgents = (sessionId) => getJson(`/api/live/sessions/${encodeURIComponent(sessionId)}/agents`)
/** The sub-processes below a session (FR-167): `{processes: [{id, parent, project, command, first, last, agents}], total}`, the newest 200. */
export const getProcesses = (sessionId) => getJson(`/api/live/sessions/${encodeURIComponent(sessionId)}/processes`)

/** Stop a terminal session (FR-124): SIGTERM after the server's checks; `force` sends SIGKILL (the caller has shown its own confirm). A refusal (409) throws with its one line. */
export const stopSession = (sessionId, { force = false } = {}) => sendJson('POST', `/api/live/sessions/${encodeURIComponent(sessionId)}/stop`, force ? { confirmed: true, force: true } : { confirmed: true })
/** Queue a text for a busy terminal session's next turn end (FR-125); a second call replaces it, `null` cancels. */
/** T198 (FR-168): the text and Enter go into the prompt of a session that runs in a herdr pane. */
export const sendToPane = (sessionId, text) => sendJson('POST', `/api/live/sessions/${encodeURIComponent(sessionId)}/send`, { text, confirmed: true })
export const queueReply = (sessionId, text) => sendJson('POST', '/api/reply/queue', { session_id: sessionId, text, confirmed: true })

/**
 * One page of past sessions (FR-126): `{sessions, next, window}`. `params` holds the filters the route takes (`project`, `branch`, `from`, `to`, `kind`, `before`);
 * an empty one is left out. The query holds only the owner's filter values and a cursor, never text of a session. A refusal (400) throws with the server's one line.
 */
export async function getPastSessions(params = {}) {
  const query = new URLSearchParams(Object.entries(params).filter(([, v]) => typeof v === 'string' && v !== '')).toString()
  const path = `/api/sessions/past${query ? `?${query}` : ''}`
  const response = await fetch(path, { headers: { 'X-Dashboard-Token': readToken() } })
  if (!response.ok) {
    const data = await response.json().catch(() => ({}))
    throw failure(typeof data.error === 'string' && data.error ? data.error : `The past sessions cannot be listed (status ${response.status}).`, response.status)
  }
  return response.json()
}
/** Name a session (FR-127), or remove its name with `null` (the caller has been confirmed by the owner's Enter). Answers `{id, name}`; a refusal throws with the server's line. */
export const renameSession = (sessionId, name) => sendJson('PUT', `/api/sessions/${encodeURIComponent(sessionId)}/name`, { name, confirmed: true })
