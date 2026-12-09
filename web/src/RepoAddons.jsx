import { useEffect, useState } from 'react'
import { getJson, sendJson } from './api.js'
import './addons.css'

/**
 * Repo add-ons (T175): per workspace repo, turn the easy-ui and easy-memory MCP servers on or off in that repo's `.mcp.json`.
 * The server builds the entry and runs `claude mcp add-json|remove --scope project` in the repo; this page only shows the command it
 * will run, asks to confirm, and sends the add-on's name. Nothing is read before the part is opened.
 */
export default function RepoAddons({ workspace, repos }) {
  const [open, setOpen] = useState(false)
  if (repos.length === 0) return null
  return (
    <details className="addons" onToggle={(e) => setOpen(e.currentTarget.open)}>
      <summary>Add-ons</summary>
      <p className="muted">
        Optional MCP servers for one repo. Each change is shown before it runs, and writes only that repo&apos;s .mcp.json.
      </p>
      {open &&
        repos.map((repo, i) => <RepoList key={repo} workspace={workspace} repoNo={i} repo={repo} />)}
    </details>
  )
}

const path = (workspace, repoNo) => `/api/repos/addons?workspace=${encodeURIComponent(workspace)}&repo_no=${repoNo}`

function RepoList({ workspace, repoNo, repo }) {
  const [state, setState] = useState({ status: 'loading' })
  const reload = () =>
    getJson(path(workspace, repoNo))
      .then((data) => setState({ status: 'ok', data }))
      .catch((e) => setState({ status: 'error', message: e.message }))
  useEffect(() => {
    reload()
  }, [workspace, repoNo]) // eslint-disable-line react-hooks/exhaustive-deps

  return (
    <section className="addon-repo" aria-label={`Add-ons of ${repo}`}>
      <h3 className="mono">{repo}</h3>
      {state.status === 'loading' && <p className="muted">Loading add-ons…</p>}
      {state.status === 'error' && (
        <p role="alert" className="error">
          Could not read the add-ons: {state.message}
        </p>
      )}
      {state.status === 'ok' && (
        <>
          {!state.data.claude && (
            <p className="muted">
              claude was not found on the PATH, in ~/.local/bin or in ~/.claude/local, so nothing can be changed here. Install Claude
              Code first.
            </p>
          )}
          <ul className="addon-list">
            {state.data.addons.map((a) => (
              <AddonRow key={a.name} addon={a} repo={repo} canRun={state.data.claude} send={(body) => turn(workspace, repoNo, body)} onDone={reload} />
            ))}
          </ul>
        </>
      )}
    </section>
  )
}

const turn = (workspace, repoNo, body) =>
  sendJson('POST', '/api/repos/addons', { workspace, repo_no: repoNo, ...body, confirmed: true })

/** A shell word as the owner would type it: plain when safe, else in single quotes. */
const word = (w) => (/^[A-Za-z0-9_./:=@%+-]+$/.test(w) ? w : `'${w.replaceAll("'", `'\\''`)}'`)
const commandWords = (args) => ['claude', ...args].map(word).join(' ')

function stateWords(a) {
  if (a.state === 'unreadable') return "This repo's .mcp.json cannot be read. Fix it by hand; nothing is changed here."
  if (a.state === 'on_by_hand') return 'On (set by hand)'
  if (a.state === 'on') return 'On. Claude Code asks you once to approve it when it next starts in this repo.'
  if (!a.installed) return 'Not installed'
  return 'Off'
}

function AddonRow({ addon: a, repo, canRun, send, onDone }) {
  const [asking, setAsking] = useState(false)
  const [second, setSecond] = useState(false)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const on = a.state === 'off'
  const byHand = a.state === 'on_by_hand'
  const action = `${on ? 'Turn on' : 'Turn off'} ${a.name}`

  const cancel = () => {
    setAsking(false)
    setSecond(false)
  }
  const confirm = async () => {
    if (byHand && !second) {
      setSecond(true)
      return
    }
    setBusy(true)
    setError('')
    try {
      await send(byHand ? { name: a.name, on, by_hand: true } : { name: a.name, on })
      cancel()
      await onDone()
    } catch (e) {
      setError(e.status ? e.message : 'The app did not answer; reload to see whether it changed.')
    }
    setBusy(false)
  }

  return (
    <li role="group" aria-label={`${a.name} in ${repo}`} className="addon">
      <div className="addon-head">
        <strong className="mono">{a.name}</strong>
        <span className="addon-state">{stateWords(a)}</span>
      </div>
      <p className="muted">{a.about}</p>
      {a.running === false && <p className="addon-step">Not running.</p>}
      {a.step && <p className="addon-step">{a.step}</p>}
      {canRun && a.command && !asking && (
        <div className="actions">
          <button type="button" onClick={() => setAsking(true)}>
            {action}
          </button>
        </div>
      )}
      {asking && (
        <div role="alertdialog" aria-label={action} className="addon-confirm">
          <p>
            This runs, in <span className="mono">{repo}</span>:
          </p>
          <pre className="mono addon-command">{commandWords(a.command)}</pre>
          <p>
            It writes only this repo&apos;s .mcp.json, never a settings or hooks file.
            {on && ' Claude Code will ask you once to approve the server the next time it starts in this repo.'}
          </p>
          {byHand && <p className="addon-step">This entry was set by hand, not by this app. Turning it off removes it.</p>}
          <div className="actions">
            {second ? (
              <button type="button" disabled={busy} onClick={confirm}>
                Yes, remove the entry set by hand
              </button>
            ) : (
              <button type="button" disabled={busy} onClick={confirm}>
                Confirm
              </button>
            )}
            <button type="button" disabled={busy} onClick={cancel}>
              Cancel
            </button>
          </div>
        </div>
      )}
      {error && (
        <p role="alert" className="error">
          {error}
        </p>
      )}
    </li>
  )
}
