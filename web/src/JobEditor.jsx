import { useEffect, useId, useRef, useState } from 'react'
import { getJson, sendJson } from './api.js'
import { useLoad } from './useLoad.js'

// T173: the form of New job and Edit (T172's `POST /api/jobs`, `PUT /api/jobs/{id}`). The server is the validator, as in FlowEditor: a refused
// write shows its one line by the field it names and once in the summary, and the form stays. What to run is a radio group, not T166's
// pick-or-type control: the owner's D2 (2026-12-09) allows only the presets, so a typed command would always be refused.
export const PRESETS = [
  ['claude', 'Ask Claude (claude -p) in a repo'],
  ['ingest', 'Read new sessions (easy-personal ingest)'],
  ['brain-next', 'Brain next step (easy-brain next)'],
]
const KINDS = [
  ['hourly', 'Hourly'],
  ['daily', 'Daily at'],
  ['weekdays', 'Weekdays at'],
  ['weekly', 'Weekly on'],
  ['custom', 'Custom'],
]
export const DAYS = [
  ['mon', 'Monday'],
  ['tue', 'Tuesday'],
  ['wed', 'Wednesday'],
  ['thu', 'Thursday'],
  ['fri', 'Friday'],
  ['sat', 'Saturday'],
  ['sun', 'Sunday'],
]
/** A server line names its field by its first word (`name must ...`, `schedule.day must ...`); these name it another way. */
const FIELD_OF = [
  [/^(name\b|a job with this name)/, 'name'],
  [/^(preset\b|claude was not found|easy-brain was not found|repo, account and prompt)/, 'preset'],
  [/^(repo\b|the repo folder)/, 'repo'],
  [/^account\b/, 'account'],
  [/^prompt\b/, 'prompt'],
  [/^(schedule|this schedule)/, 'schedule'],
]
export const fieldOf = (message) => FIELD_OF.find(([test]) => test.test(message))?.[1] ?? null

function firstDraft(job) {
  const s = job?.settings
  const at = s?.schedule?.at ?? '08:00'
  return {
    name: s?.name ?? '',
    preset: s?.preset ?? 'claude',
    repo: s?.repo ?? '',
    account: s?.account ?? '',
    prompt: s?.prompt ?? '',
    kind: s?.schedule?.kind ?? 'daily',
    at,
    day: s?.schedule?.day ?? 'mon',
    calendar: s?.schedule?.calendar ?? '',
  }
}

/** The `schedule` of a body, as `parse_schedule` takes it. */
function scheduleOf(d) {
  if (d.kind === 'hourly') return { kind: 'hourly' }
  if (d.kind === 'weekly') return { kind: 'weekly', day: d.day, at: d.at }
  if (d.kind === 'custom') return { kind: 'custom', calendar: d.calendar.trim() }
  return { kind: d.kind, at: d.at }
}

/** The body of a create or an edit: repo, account and prompt only for the claude preset (the server refuses them otherwise). */
function bodyOf(d) {
  const body = { name: d.name.trim(), preset: d.preset }
  if (d.preset === 'claude') {
    body.repo = d.repo
    if (d.account) body.account = d.account
    body.prompt = d.prompt
  }
  return { ...body, schedule: scheduleOf(d), confirmed: true }
}

const runText = (utc) => new Date(utc).toLocaleString(undefined, { weekday: 'long', day: 'numeric', month: 'long', hour: '2-digit', minute: '2-digit' })

const loadChoices = () =>
  Promise.all([getJson('/api/workspaces'), getJson('/api/accounts?by=account')]).then(([w, a]) => ({
    repos: [...new Set((Array.isArray(w.workspaces) ? w.workspaces : []).flatMap((x) => (Array.isArray(x.repos) ? x.repos : [])))].sort((x, y) => x.localeCompare(y)),
    accounts: (Array.isArray(a.accounts) ? a.accounts : []).filter((x) => x.provider === 'claude' && x.status === 'confirmed'),
  }))

/** A repo's folder name, shown before its path: a closed select cuts the end, so the name stays in view (review P2). */
const folderName = (path) => path.split('/').filter(Boolean).pop() ?? path

/** The ids of a field's hint and error, for `aria-describedby`. */
const described = (...ids) => ids.filter(Boolean).join(' ') || undefined

/** `job`: the row to edit (its `settings`), or none for New job. `onSaved(id)` after the write landed, `onCancel()`. */
export default function JobEditor({ job, onSaved, onCancel }) {
  const uid = useId()
  const nameRef = useRef(null)
  const [draft, setDraft] = useState(() => firstDraft(job))
  const [saving, setSaving] = useState(false)
  const [error, setError] = useState(null) // {field, message} of a refused save
  const [preview, setPreview] = useState({}) // {next} or {error} for the schedule as it is now
  const choices = useLoad(loadChoices, [])
  const set = (change) => setDraft((d) => ({ ...d, ...change }))
  const schedule = scheduleOf(draft)
  const scheduleKey = JSON.stringify(schedule)

  useEffect(() => nameRef.current?.focus(), [])
  useEffect(() => {
    setPreview({})
    if (schedule.kind === 'custom' && !schedule.calendar) return undefined
    let current = true
    const timer = setTimeout(() => {
      sendJson('POST', '/api/jobs/preview', { schedule }).then(
        (data) => current && setPreview({ next: Array.isArray(data.next) ? data.next : [] }),
        (e) => current && setPreview({ error: e.message }),
      )
    }, 300)
    return () => {
      current = false
      clearTimeout(timer)
    }
  }, [scheduleKey])

  async function save(event) {
    event.preventDefault()
    if (saving) return
    setSaving(true)
    setError(null)
    try {
      const answer = job ? await sendJson('PUT', `/api/jobs/${encodeURIComponent(job.id)}`, bodyOf(draft)) : await sendJson('POST', '/api/jobs', bodyOf(draft))
      onSaved(answer.id ?? job?.id)
    } catch (e) {
      setError({ field: fieldOf(e.message), message: e.message })
      setSaving(false)
    }
  }

  const ids = Object.fromEntries(['name', 'preset', 'repo', 'account', 'prompt', 'schedule'].map((f) => [f, `${uid}-${f}`]))
  const errorText = (field) => (error?.field === field ? error.message : field === 'schedule' && preview.error ? preview.error : null)
  const errorId = (field) => (errorText(field) ? `${ids[field]}-error` : null)
  const fieldError = (field) =>
    errorText(field) && (
      <span id={errorId(field)} className="field-error">
        {errorText(field)}
      </span>
    )
  const invalid = (field) => (errorText(field) ? true : undefined)
  const repos = choices.data ? [...new Set([...choices.data.repos, ...(draft.repo ? [draft.repo] : [])])] : draft.repo ? [draft.repo] : []
  const timed = ['daily', 'weekdays', 'weekly'].includes(draft.kind)
  const scheduleInvalid = invalid('schedule')
  const title = job ? 'Edit job' : 'New job'

  return (
    <form className="flow-editor job-editor" aria-labelledby={`${uid}-title`} onSubmit={save} noValidate>
      <h2 id={`${uid}-title`}>{title}</h2>
      <div className="field">
        <label htmlFor={ids.name}>Name</label>
        <input
          ref={nameRef}
          id={ids.name}
          value={draft.name}
          autoComplete="off"
          aria-invalid={invalid('name')}
          aria-describedby={described(`${ids.name}-hint`, errorId('name'))}
          onChange={(e) => set({ name: e.target.value })}
        />
        <span id={`${ids.name}-hint`} className="hint">
          Up to 80 characters, on one line.
        </span>
        {fieldError('name')}
      </div>
      <fieldset className="flow-part" aria-describedby={described(errorId('preset'))}>
        <legend>What to run</legend>
        <div className="picks job-picks">
          {PRESETS.map(([value, label]) => (
            <label key={value}>
              <input type="radio" name={ids.preset} value={value} checked={draft.preset === value} onChange={() => set({ preset: value })} />
              {label}
            </label>
          ))}
        </div>
        {fieldError('preset')}
        {draft.preset === 'claude' && (
          <div className="form-grid">
            <div className="field">
              <label htmlFor={ids.repo}>Repo</label>
              <select id={ids.repo} value={draft.repo} aria-invalid={invalid('repo')} aria-describedby={described(errorId('repo'))} onChange={(e) => set({ repo: e.target.value })}>
                <option value="">Choose a repo</option>
                {repos.map((r) => (
                  <option key={r} value={r}>
                    {`${folderName(r)} (${r})`}
                  </option>
                ))}
              </select>
              {choices.status === 'ready' && choices.data.repos.length === 0 && <span className="hint">Add a repo to a workspace on the Workspaces page to pick it here.</span>}
              {fieldError('repo')}
            </div>
            <div className="field">
              <label htmlFor={ids.account}>Account</label>
              <select id={ids.account} value={draft.account} aria-invalid={invalid('account')} aria-describedby={described(errorId('account'))} onChange={(e) => set({ account: e.target.value })}>
                <option value="">Default account</option>
                {(choices.data?.accounts ?? []).map((a) => (
                  <option key={a.id} value={String(a.id)}>
                    {a.label}
                  </option>
                ))}
              </select>
              {fieldError('account')}
            </div>
            <div className="field wide">
              <label htmlFor={ids.prompt}>Prompt</label>
              <textarea
                id={ids.prompt}
                rows={4}
                value={draft.prompt}
                aria-invalid={invalid('prompt')}
                aria-describedby={described(`${ids.prompt}-hint`, errorId('prompt'))}
                onChange={(e) => set({ prompt: e.target.value })}
              />
              <span id={`${ids.prompt}-hint`} className="hint">
                What Claude is asked each time, in the repo, up to 8,000 characters. A secret in it is refused.
              </span>
              {fieldError('prompt')}
            </div>
          </div>
        )}
        {choices.status === 'error' && <p className="error">{`Could not load the repos and accounts: ${choices.message}`}</p>}
      </fieldset>
      <fieldset className="flow-part" aria-describedby={`${ids.schedule}-hint`}>
        <legend>When</legend>
        <span id={`${ids.schedule}-hint`} className="hint">
          Times are this computer&apos;s local time. A run missed while the computer was off runs when it is back.
        </span>
        <div className="picks job-picks">
          {KINDS.map(([value, label]) => (
            <label key={value}>
              <input type="radio" name={ids.schedule} value={value} checked={draft.kind === value} onChange={() => set({ kind: value })} />
              {label}
            </label>
          ))}
        </div>
        {(timed || draft.kind === 'custom') && (
          <div className="form-grid">
            {draft.kind === 'weekly' && (
              <div className="field">
                <label htmlFor={`${ids.schedule}-day`}>Day</label>
                <select id={`${ids.schedule}-day`} value={draft.day} onChange={(e) => set({ day: e.target.value })}>
                  {DAYS.map(([value, label]) => (
                    <option key={value} value={value}>
                      {label}
                    </option>
                  ))}
                </select>
              </div>
            )}
            {timed && (
              <div className="field">
                <label htmlFor={`${ids.schedule}-at`}>Time</label>
                <input
                  id={`${ids.schedule}-at`}
                  type="time"
                  value={draft.at}
                  aria-invalid={scheduleInvalid}
                  aria-describedby={described(errorId('schedule'))}
                  onChange={(e) => set({ at: e.target.value })}
                />
              </div>
            )}
            {draft.kind === 'custom' && (
              <div className="field wide">
                <label htmlFor={`${ids.schedule}-calendar`}>Calendar</label>
                <input
                  id={`${ids.schedule}-calendar`}
                  value={draft.calendar}
                  autoComplete="off"
                  spellCheck={false}
                  aria-invalid={scheduleInvalid}
                  aria-describedby={described(`${ids.schedule}-calendar-hint`, errorId('schedule'))}
                  onChange={(e) => set({ calendar: e.target.value })}
                />
                <span id={`${ids.schedule}-calendar-hint`} className="hint">
                  A systemd calendar, e.g. Mon..Fri *-*-* 09:30 or *-*-01 06:00 (the first of each month).
                </span>
              </div>
            )}
          </div>
        )}
        {fieldError('schedule')}
        {preview.next && (
          <div className="job-next">
            <span id={`${ids.schedule}-next`} className="hint">
              Next runs
            </span>
            <ul aria-labelledby={`${ids.schedule}-next`}>
              {preview.next.map((run) => (
                <li key={run}>{runText(run)}</li>
              ))}
            </ul>
          </div>
        )}
      </fieldset>
      <div className="flow-save">
        {error && (
          <p role="alert" className="error">
            {`Not saved: ${error.message}`}
          </p>
        )}
        <div className="actions">
          <button type="submit" className="solid" disabled={saving}>
            {saving ? 'Saving…' : 'Save job'}
          </button>
          <button type="button" disabled={saving} onClick={onCancel}>
            Cancel
          </button>
        </div>
      </div>
    </form>
  )
}
