import { useEffect, useRef } from 'react'
import { getAgentRun, getAppSessions, getJson, getTermSessions, isExited } from './api.js'
import Loading from './Loading.jsx'
import NewSession from './NewSession.jsx'
import { useLoad } from './useLoad.js'

// The New session sheet of the Live view (T104, FR-109; T128, FR-133): the FR-109 form, drawn in place in Live (never a dialog: FR-128 says no dialog
// covers a pending prompt card), with the reasons it cannot start. It lists no session; Live does, and `onStarted(id)` takes the new one there.
export const OFF = 'App sessions are off. Choose an agent run account in Settings.'
export const NO_CLAUDE = 'Claude Code was not found on this machine, so no session can start.'

const load = () => Promise.all([getAppSessions(), getAgentRun(), getJson('/api/workspaces'), getJson('/api/accounts?by=account'), getTermSessions().catch(() => null)]) // a failing terminal list hides Terminal; Chat still starts (AC 1)

const lastPart = (path) => String(path).split('/').filter(Boolean).pop()
/** `{workspace, repo}` of the first stored repo whose folder is named `project`, else null. */
function continueOf(workspaces, project) {
  for (const w of [...workspaces].sort((x, y) => Number(x.is_orphan) - Number(y.is_orphan))) { // a named workspace before the one of unassigned repos
    const repo = (w.repos ?? []).find((r) => lastPart(r) === project)
    if (repo) return { workspace: w.name, repo }
  }
  return null
}

/**
 * `form`: `{workspace}` opens the form on that workspace's first repo (or the first repo), `{resume: {id, project, account, fork}}` opens it for a stored
 * Claude session, `{continueIn: {workspace, repo}}` opens it to continue a repo, `{continueProject}` (T188, Past's *Continue folder*) to continue the stored repo
 * whose folder has that name. `onStarted(id)`, `onCancel()`, `onOpenSettings()`.
 * Give it a `key` that changes for each opening: the form's fields are read once.
 */
export default function NewSessionSheet({ form, onStarted, onCancel, onOpenSettings }) {
  const state = useLoad(load, [])
  const box = useRef(null)
  useEffect(() => {
    box.current?.scrollIntoView?.({ block: 'nearest' }) // opened from a button further down the page: bring it into view
    box.current?.focus({ preventScroll: true }) // and move the keyboard in
  }, [])
  const close = (
    <div className="actions">
      <button type="button" onClick={onCancel}>
        Close
      </button>
    </div>
  )
  let body
  if (state.status === 'loading') body = <Loading label="Loading the form" />
  else if (state.status === 'error')
    body = (
      <>
        <p role="alert" className="error">
          Could not load the form: {state.message}
        </p>
        {close}
      </>
    )
  else {
    const [list, agentRun, workspaces, accounts, terms] = state.data // `terms`: null when the server has no terminal route (T134)
    const going = (list ? list.sessions.filter((s) => s.state !== 'ended').length : 0) + (terms ?? []).filter((t) => !isExited(t)).length // one cap covers both kinds (question 41)
    if (list === null || agentRun === null)
      body = (
        <>
          <p className="muted">App sessions are not available in this version of the app.</p>
          {close}
        </>
      )
    else if (!agentRun.enabled)
      body = (
        <>
          <p className="muted">
            {OFF}{' '}
            {onOpenSettings && (
              <button type="button" className="link-button" onClick={onOpenSettings}>
                Open Settings
              </button>
            )}
          </p>
          {close}
        </>
      )
    else if (agentRun.claude_found === false)
      body = (
        <>
          <p role="alert" className="error">
            {NO_CLAUDE}
          </p>
          {close}
        </>
      )
    else if (going >= list.max)
      body = (
        <>
          <p className="muted">{`${list.max} sessions are going; stop one first.`}</p>
          {close}
        </>
      )
    else if (form.continueProject && !continueOf(workspaces.workspaces, form.continueProject))
      body = (
        <>
          <p className="muted">{`No stored repo has the folder name ${form.continueProject}. Add it to a workspace in Workspaces first.`}</p>
          {close}
        </>
      )
    else
      body = (
        <NewSession
          workspaces={workspaces.workspaces}
          accounts={accounts.accounts.filter((a) => a.provider === 'claude' && a.status === 'confirmed')}
          defaultAccount={agentRun.account ? String(agentRun.account.id) : ''}
          initialWorkspace={form.workspace}
          resume={form.resume}
          continueIn={form.continueIn ?? (form.continueProject ? continueOf(workspaces.workspaces, form.continueProject) : null)}
          terminal={terms !== null}
          onStarted={onStarted}
          onCancel={onCancel}
        />
      )
  }
  return (
    <div ref={box} tabIndex={-1} className="new-session-sheet" role="group" aria-label="Session form">
      <p className="muted">
        A session started here is Claude Code on this machine, run from Live like any other session. What you type and what Claude answers is kept in memory only: it is dropped when you close an ended session and when the app exits.
      </p>
      {body}
    </div>
  )
}
