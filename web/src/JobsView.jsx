import { useEffect, useId, useState } from 'react'
import { getDiff, getJson, sendJson } from './api.js'
import { ago, localTime } from './format.js'
import { useLoad } from './useLoad.js'
import Loading from './Loading.jsx'
import JobEditor, { DAYS, PRESETS } from './JobEditor.jsx'
import { Title } from './Hosted.jsx'

const NO_DATA = {
  systemd: 'systemd timers: no data (no systemctl or no user session)',
  cron: 'crontab: no data (no crontab for this user)',
}
const COLUMNS = ['Job', 'Kind', 'Schedule', 'Next run', 'Last run', 'Last exit']
const EMPTY = "Scheduled jobs run a command for you at set times, e.g. a daily summary of yesterday's sessions at 08:00."
const HIDDEN = '(hidden: looks like a secret)'

const nextRun = (job) => (job.next_run ? localTime(job.next_run) : '—')
// A crontab keeps no run history: its last run is not recorded, which is not the same as never.
const lastRun = (job) => (job.kind === 'cron' ? 'not recorded' : ago(job.last_run))
const folderName = (path) => path.split('/').filter(Boolean).pop() ?? path
const short = (text, max = 60) => (text.length > max ? `${text.slice(0, max - 1)}…` : text)

/** What an own job runs, in plain words. */
function whatText(s) {
  if (s.preset === 'claude') return `Claude: “${short(s.prompt ?? '')}” in ${folderName(s.repo ?? '')}`
  return PRESETS.find(([value]) => value === s.preset)?.[1] ?? s.preset
}

/** When an own job runs, in plain words. */
function whenText({ kind, at, day, calendar }) {
  if (kind === 'hourly') return 'Every hour'
  if (kind === 'daily') return `Every day at ${at}`
  if (kind === 'weekdays') return `Monday to Friday at ${at}`
  if (kind === 'weekly') return `Every ${DAYS.find(([value]) => value === day)?.[1] ?? day} at ${at}`
  return `Custom: ${calendar}`
}

function Exit({ code }) {
  if (code === null || code === undefined) return '—'
  return code === 0 ? '✓ 0' : <span className="error">{`✗ ${code}`}</span>
}

function Table({ jobs }) {
  return (
    <div className="table-wrap table-frame">
      <table>
        <thead>
          <tr>
            {COLUMNS.map((title) => (
              <th scope="col" key={title}>
                {title}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {jobs.map((job) => (
            <tr key={`${job.kind}:${job.name}`}>
              <th scope="row">{job.name}</th>
              <td data-label="Kind">{job.kind}</td>
              <td data-label="Schedule">{job.schedule ?? '—'}</td>
              <td data-label="Next run">{nextRun(job)}</td>
              <td data-label="Last run">{lastRun(job)}</td>
              <td data-label="Last exit">
                <Exit code={job.last_exit} />
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}

function Footer({ hidden }) {
  const count = hidden === 0 ? 'No other jobs hidden' : `${hidden} other job${hidden === 1 ? '' : 's'} hidden`
  return <p className="muted">{`${count} · /loop jobs and cloud routines are not included`}</p>
}

/** The last output lines of an own job, read when it opens. */
function Output({ id, job }) {
  const state = useLoad(() => getDiff(`/api/jobs/${encodeURIComponent(job.id)}/output`), [job.id])
  return (
    <div id={id} className="job-output">
      {state.status === 'loading' && <p className="muted">Loading the output.</p>}
      {state.status === 'error' && <p className="error">{`Could not read the output: ${state.message}`}</p>}
      {state.status === 'ready' &&
        (state.data.lines.length === 0 ? (
          <p className="muted">No output yet.</p>
        ) : (
          <>
            <pre className="plan">{state.data.lines.join('\n')}</pre>
            {state.data.lines.includes(HIDDEN) && <p className="muted">A line that looked like a secret is hidden.</p>}
          </>
        ))}
    </div>
  )
}

/** One job the app made: its facts and actions, or, when its files were changed by hand, why it is read-only. */
function JobCard({ job, busy, asking, onAct, onAsk, onEdit }) {
  const uid = useId()
  const [open, setOpen] = useState(false)
  const name = job.name
  const button = (verb, label, extra = {}) => (
    <button type="button" data-focus={`${verb}:${job.id}`} aria-label={`${label}: ${name}`} disabled={busy} {...extra}>
      {label}
    </button>
  )
  return (
    <li className="job-card" aria-labelledby={`${uid}-name`}>
      <h3 id={`${uid}-name`}>{name}</h3>
      {!job.editable ? (
        <p className="muted">{`Read-only: ${job.reason}`}</p>
      ) : (
        <>
          <dl className="job-facts">
            <div>
              <dt>What</dt>
              <dd>{whatText(job.settings)}</dd>
            </div>
            <div>
              <dt>When</dt>
              <dd>{whenText(job.settings.schedule)}</dd>
            </div>
            <div>
              <dt>Next run</dt>
              <dd>{job.paused ? 'paused' : nextRun(job)}</dd>
            </div>
            <div>
              <dt>Last run</dt>
              <dd>{ago(job.last_run)}</dd>
            </div>
            <div>
              <dt>Last result</dt>
              <dd>
                <Exit code={job.last_exit} />
              </dd>
            </div>
          </dl>
          {asking ? (
            <div className="actions" role="group" aria-label={`Delete ${name}`}>
              <p>{`Delete “${name}”? Its timer stops and its files are removed.`}</p>
              <button type="button" className="danger" disabled={busy} onClick={() => onAct(job, 'delete')}>
                Delete job
              </button>
              <button type="button" data-focus={`keep:${job.id}`} disabled={busy} onClick={() => onAsk(null)}>
                Keep it
              </button>
            </div>
          ) : (
            <div className="actions">
              {button('edit', 'Edit', { onClick: () => onEdit(job) })}
              {job.paused ? button('resume', 'Resume', { onClick: () => onAct(job, 'resume') }) : button('pause', 'Pause', { onClick: () => onAct(job, 'pause') })}
              {button('run', 'Run now', { onClick: () => onAct(job, 'run') })}
              {button('output', 'Output', { 'aria-expanded': open, 'aria-controls': `${uid}-output`, disabled: false, onClick: () => setOpen(!open) })}
              {button('delete', 'Delete', { className: 'danger', onClick: () => onAsk(job.id) })}
            </div>
          )}
          {open && <Output id={`${uid}-output`} job={job} />}
        </>
      )}
    </li>
  )
}

const WRITES = {
  pause: (id) => sendJson('POST', `/api/jobs/${id}/pause`, {}),
  resume: (id) => sendJson('POST', `/api/jobs/${id}/resume`, {}),
  run: (id) => sendJson('POST', `/api/jobs/${id}/run`, { confirmed: true }),
  delete: (id) => sendJson('DELETE', `/api/jobs/${id}`, { confirmed: true }),
}
const DONE = {
  pause: (name) => `${name} is paused.`,
  resume: (name) => `${name} runs on its schedule again.`,
  run: (name) => `${name} started.`,
  delete: (name) => `${name} is deleted.`,
}
// where the focus goes after each action: the button that now stands where the clicked one was
const FOCUS_AFTER = { pause: 'resume', resume: 'pause', run: 'run' }

function Jobs({ loaded }) {
  const [data, setData] = useState(loaded) // each write is followed by a fresh list
  const [editing, setEditing] = useState(null) // {job} while the form is open (job undefined for New job)
  const [asking, setAsking] = useState(null) // the id whose delete is being confirmed
  const [busy, setBusy] = useState(false)
  const [note, setNote] = useState({}) // {done} or {error} of the last action
  const [focusOn, setFocusOn] = useState(null)
  const noSystemdId = useId()

  useEffect(() => {
    if (focusOn === null) return
    document.querySelector(`main.jobs [data-focus="${focusOn}"]`)?.focus()
    setFocusOn(null)
  }, [focusOn, data, editing])

  const own = data.jobs.filter((j) => j.own)
  const foreign = data.jobs.filter((j) => !j.own)
  const noSystemd = data.sources.systemd === 'no data'
  const reload = async () => setData(await getJson('/api/jobs'))

  const ask = (id) => {
    setNote({})
    setFocusOn(id ? `keep:${id}` : `delete:${asking}`)
    setAsking(id)
  }
  async function act(job, verb) {
    setBusy(true)
    setNote({})
    try {
      await WRITES[verb](encodeURIComponent(job.id))
      setNote({ done: DONE[verb](job.name) })
      if (verb !== 'run') await reload()
      setFocusOn(verb === 'delete' ? 'new' : `${FOCUS_AFTER[verb]}:${job.id}`)
    } catch (e) {
      setNote({ error: e.message })
      setFocusOn(`${verb}:${job.id}`)
    } finally {
      setAsking(null)
      setBusy(false)
    }
  }

  if (editing)
    return (
      <JobEditor
        job={editing.job}
        onSaved={async (id) => {
          setEditing(null)
          setNote({ done: 'Job saved.' })
          try {
            await reload()
          } catch (e) {
            setNote({ error: `The job is saved, but the list could not be read again: ${e.message}` })
          }
          setFocusOn(`edit:${id}`)
        }}
        onCancel={() => {
          setFocusOn(editing.job ? `edit:${editing.job.id}` : 'new')
          setEditing(null)
        }}
      />
    )

  return (
    <>
      <section aria-labelledby="h-own">
        <h2 id="h-own">Jobs made here</h2>
        {own.length === 0 && <p>{EMPTY}</p>}
        <div className="actions">
          <button
            type="button"
            className="solid"
            data-focus="new"
            disabled={noSystemd}
            aria-describedby={noSystemd ? noSystemdId : undefined}
            onClick={() => {
              setNote({})
              setEditing({ job: undefined })
            }}
          >
            New job
          </button>
        </div>
        {note.done && (
          <p role="status" className="muted">
            {note.done}
          </p>
        )}
        {note.error && (
          <p role="alert" className="error">
            {note.error}
          </p>
        )}
        {own.length > 0 && (
          <ul className="job-cards">
            {own.map((job) => (
              <JobCard
                key={job.id}
                job={job}
                busy={busy}
                asking={asking === job.id}
                onAct={act}
                onAsk={ask}
                onEdit={(j) => {
                  setNote({})
                  setEditing({ job: j })
                }}
              />
            ))}
          </ul>
        )}
      </section>
      <section aria-labelledby="h-jobs">
        <h2 id="h-jobs">Made outside this app</h2>
        <p className="hint">Agent timers and cron lines made by hand or by other tools, shown read-only.</p>
        {foreign.length === 0 ? <p className="muted">No jobs made outside this app found.</p> : <Table jobs={foreign} />}
        {Object.entries(NO_DATA)
          .filter(([kind]) => data.sources[kind] === 'no data')
          .map(([kind, text]) => (
            <p key={kind} id={kind === 'systemd' ? noSystemdId : undefined} className="muted">
              {text}
            </p>
          ))}
        <Footer hidden={data.hidden} />
      </section>
    </>
  )
}

/** `// work` › Scheduled: the jobs the app made (T173, with T172's routes) and, read-only, agent timers and cron lines made elsewhere. Only a foreign command's first word is ever shown. */
export default function JobsView({ nested = false }) {
  const state = useLoad(() => getJson('/api/jobs'))
  return (
    <main className="jobs">
      <Title nested={nested}>Scheduled jobs</Title>
      {state.status === 'loading' && <Loading label="Loading scheduled jobs" />}
      {state.status === 'error' && (
        <p role="alert" className="error">
          Could not load scheduled jobs: {state.message}
        </p>
      )}
      {state.status === 'ready' && <Jobs loaded={state.data} />}
    </main>
  )
}
