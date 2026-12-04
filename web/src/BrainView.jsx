import { useEffect, useId, useRef, useState } from 'react'
import { addBrainRequest, getJson, turnBrain } from './api.js'
import { CopyLine } from './CopyCommand.jsx'
import { ago, localTime } from './format.js'
import Loading from './Loading.jsx'
import './brain.css'

const REFRESH_MS = 30_000
const AHEAD_MS = 60_000 // as in the core: a time further ahead than this is a wrong clock, never "just now"

// Why a file gives no data: [short, for a tile; sentence, for a card].
const NO_DATA = {
  missing: ['No data', (file) => `No data: easy-brain has not written ${file} yet.`],
  unsupported: ['Not supported', (file) => `Not supported: ${file} is in a newer format than this app knows. Update Easy Personal.`],
  unreadable: ['Cannot be read', (file) => `Cannot be read: ${file} is damaged, too big, a link, or not your file.`],
}
const why = (status) => NO_DATA[status] ?? NO_DATA.unreadable

/**
 * `GET /api/brain` now and every 30 s, only while the view is open and visible (a page that shows again reads at once).
 * `refresh()` reads now. A failed read keeps the last good `data` and its time: {status: 'loading'|'ready'|'error', data, readAt, message}.
 * `reread(state)` is for after the switch or a sent request: an open read is too old and is dropped, `state` (when known) shows at once, and a new read starts.
 */
function useBrain() {
  const [state, setState] = useState({ status: 'loading' })
  const start = useRef(() => {})
  useEffect(() => {
    let current = true
    let open = null // the read that is going; the answer of any other one is dropped
    let timer = null
    const read = () => {
      if (open) return
      const mine = (open = {})
      const end = (next) => {
        if (open !== mine) return
        open = null
        if (current) setState(next)
      }
      getJson('/api/brain').then(
        (data) => end({ status: 'ready', data, readAt: Date.now() }),
        (error) => end((s) => ({ ...s, status: 'error', message: error.message })),
      )
    }
    start.current = (drop = false) => {
      if (drop) open = null
      clearInterval(timer)
      if (document.visibilityState === 'hidden') return
      read()
      timer = setInterval(read, REFRESH_MS)
    }
    start.current()
    const changed = () => start.current()
    document.addEventListener('visibilitychange', changed)
    return () => {
      current = false
      clearInterval(timer)
      document.removeEventListener('visibilitychange', changed)
    }
  }, [])
  const reread = (brain) => {
    if (brain) setState((s) => ({ ...s, data: { ...s.data, config: { ...s.data.config, state: brain } } }))
    start.current(true)
  }
  return [state, () => start.current(), reread]
}

/** A time in words: "5 min ago (12/2/2026, 10:27:00 PM)". */
function when(at) {
  const ahead = new Date(at) - Date.now() > AHEAD_MS
  return `${ahead ? "ahead of this computer's clock" : ago(at)} (${localTime(at)})`
}

function Tile({ name, value, note, tone }) {
  return (
    <section className="kpi" aria-label={name}>
      <p className="kpi-name">{name}</p>
      <p className={tone ? `kpi-value tone-${tone}` : 'kpi-value'}>{value}</p>
      {note && <p className="kpi-note">{note}</p>}
    </section>
  )
}

function loopTile({ status, at, stopped, running }) {
  if (status !== 'ok') return { value: why(status)[0], note: 'loop.json' }
  const windows = running === null ? '' : ` · ${running} running ${running === 1 ? 'window' : 'windows'}`
  const note = `Last turn ${when(at)}${windows}`
  if (stopped === null) return { value: 'Loop unknown', tone: 'amber', note }
  return stopped ? { value: 'Loop stopped', tone: 'amber', note } : { value: 'Loop running', tone: 'accent', note }
}

function Tiles({ config, loop }) {
  return (
    <div className="kpi-strip">
      {config.status === 'ok' ? (
        <Tile name="Brain" value={config.state === 'on' ? 'On' : 'Off'} tone={config.state === 'on' ? 'accent' : 'amber'} />
      ) : (
        <Tile name="Brain" value={why(config.status)[0]} note="config.json" />
      )}
      <Tile name="Loop" {...loopTile(loop)} />
      {loop.status === 'ok' ? (
        <Tile name="Waiting for you" value={loop.waiting} tone={loop.waiting > 0 ? 'amber' : undefined} note="at the last turn" />
      ) : (
        <Tile name="Waiting for you" value={why(loop.status)[0]} note="loop.json" />
      )}
    </div>
  )
}

const NO_PROGRAM = 'easy-brain was not found on the PATH, in ~/.cargo/bin or in ~/.local/bin.'

/** Why the switch cannot be used, or null. */
function noSwitch({ program, config }) {
  if (config.status !== 'ok') return why(config.status)[1]('config.json')
  return program ? null : NO_PROGRAM
}

/**
 * The on/off switch (T144, FR-144): one confirm, then one call that runs the installed `easy-brain on` or `off`. The state shown is
 * the one easy-brain's file holds: read again after the call, also when it failed.
 */
function Switch({ data, reread }) {
  const [asked, setAsked] = useState(null) // 'on' or 'off' while its confirm is open
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const id = useId()
  const heading = useRef(null)
  const button = useRef(null)
  const wasAsked = useRef(false)
  useEffect(() => {
    if (asked) heading.current?.focus()
    else if (wasAsked.current) button.current?.focus()
    wasAsked.current = asked !== null
  }, [asked])

  const turn = async () => {
    setBusy(true)
    try {
      const { state } = await turnBrain(asked === 'on')
      reread(state)
    } catch (e) {
      setError(`Could not turn the brain ${asked}: ${e.message}`)
      reread()
    }
    setBusy(false)
    setAsked(null)
  }

  if (asked) {
    return (
      <div className="card brain-confirm" role="group" aria-labelledby={id}>
        <h2 id={id} ref={heading} tabIndex={-1}>{`Turn the brain ${asked}?`}</h2>
        <p>
          {asked === 'off' ? 'easy-brain stops starting and sending work until you turn it on again.' : 'easy-brain may start and send work again.'} Sessions that are
          already running keep running.
        </p>
        <div className="actions">
          <button type="button" className="primary" disabled={busy} onClick={turn}>
            {busy ? `Turning ${asked}…` : `Turn ${asked}`}
          </button>
          <button type="button" disabled={busy} onClick={() => setAsked(null)}>
            Cancel
          </button>
        </div>
      </div>
    )
  }
  const reason = noSwitch(data)
  const next = data.config.state === 'on' ? 'off' : 'on'
  return (
    <div className="brain-switch">
      <button
        type="button"
        ref={button}
        disabled={reason !== null}
        aria-describedby={reason ? id : undefined}
        onClick={() => {
          setError('')
          setAsked(next)
        }}
      >
        Turn the brain {data.config.status === 'ok' ? next : 'on or off'}
      </button>
      {reason && (
        <span id={id} className="muted">
          {reason}
        </span>
      )}
      {error && (
        <p role="alert" className="field-error">
          {error}
        </p>
      )}
    </div>
  )
}

/** The brain chat (T145, FR-145): opened in Live when it is in the live list, else the command that starts it, to copy. */
function Chat({ id, onOpen }) {
  if (id) {
    return (
      <div className="brain-chat">
        <button type="button" onClick={() => onOpen(id)}>
          Open the brain chat
        </button>
      </div>
    )
  }
  return (
    <div className="brain-chat copy-command">
      <p>No brain chat seen in Live</p>
      <p className="muted">To start it, run this in a terminal.</p>
      <CopyLine line="easy-brain chat" />
    </div>
  )
}

const MAX_CHARS = 8000 // the server's limit, in characters
const COUNT_FROM = 7000
const count = (n) => `${n.toLocaleString('en-US')} / ${MAX_CHARS.toLocaleString('en-US')}`
const REQUEST_STATE = { sent: ['sent', 'chip'], taken: ['picked up', 'chip chip-ok'], done: ['done', 'chip'] }

/** Why no request can be sent, or null. A missing folder: an easy-brain without the command, or an updated one that has not run yet. */
function noBox({ program, requests }) {
  if (requests.status === 'missing') return 'Update easy-brain to send requests. The box turns on by itself once the updated easy-brain has run.'
  if (requests.status !== 'ok') return 'The folder ~/.easy-brain/requests cannot be read: it must be a real folder that you own.'
  return program ? null : NO_PROGRAM
}

/** Why an open request waits, as far as it is known (FR-148). One that was picked up comes back by itself when its chat has ended. */
function waits(state, config, loop) {
  const reasons = []
  if (state === 'sent' && config.state === 'off') reasons.push('The brain is paused: turn it on and it picks this up.')
  if (state !== 'done' && loop.stopped) reasons.push('The loop has stopped, so the brain chat may not be running.')
  return reasons.join(' ')
}

/** A request's text or answer: text only, a long one in a box that the keyboard can scroll. */
function RequestText({ name, value }) {
  const long = value.length > 600 || value.split('\n').length > 8
  return (
    <div className="brain-request-text" {...(long && { role: 'region', 'aria-label': name, tabIndex: 0 })}>
      {value}
    </div>
  )
}

function RequestRow({ item, config, loop }) {
  const { id, status, at, state, text, answer } = item
  if (status !== 'ok') {
    return (
      <li className="brain-request">
        <strong>{id}</strong>
        <p className="muted">{why(status)[1](`requests/${id}.json`)}</p>
      </li>
    )
  }
  const [word, chip] = REQUEST_STATE[state]
  const reason = waits(state, config, loop)
  return (
    <li className="brain-request">
      <div className="brain-request-head">
        <strong>{id}</strong>
        <span className={chip}>{word}</span>
        <span className="muted">{when(at)}</span>
      </div>
      {reason && <p className="brain-request-wait">{reason}</p>}
      {text.hidden ? <p className="muted">Text hidden: it looks like it holds a secret. It was sent as typed.</p> : <RequestText name={`Text of ${id}`} value={text} />}
      {answer !== null && (
        <div className="brain-request-answer">
          {answer.hidden ? (
            <p className="muted">Answer hidden: it looks like it holds a secret</p>
          ) : (
            <>
              <p className="muted">Answer:</p>
              <RequestText name={`Answer of ${id}`} value={answer} />
            </>
          )}
        </div>
      )}
    </li>
  )
}

/** Enter sends, Shift+Enter makes a new line; an Enter that ends an input method composition does not send (as in Live's composer). */
const isSend = (e) => e.key === 'Enter' && !e.shiftKey && !e.nativeEvent.isComposing && e.keyCode !== 229

/**
 * The request box (T148, FR-148): one call that runs `easy-brain request add -`. The text is held in this state only, and leaves the box when the
 * server found the request in easy-brain's own files. `reread` then shows it from there, also after a failure.
 */
function RequestBox({ off, reread }) {
  const [text, setText] = useState('')
  const [busy, setBusy] = useState(false)
  const [sent, setSent] = useState('')
  const [error, setError] = useState('')
  const open = useRef(false) // `busy` is a render late for a second Enter
  const id = useId()
  const chars = Array.from(text).length
  const ready = !off && !busy && chars <= MAX_CHARS && text.trim() !== ''

  const send = async () => {
    if (!ready || open.current) return
    open.current = true
    setBusy(true)
    setSent('')
    setError('')
    try {
      const answer = await addBrainRequest(text)
      setText((now) => (now === text ? '' : now)) // a text typed while the call was out stays
      setSent(`Sent as ${answer.id}`)
    } catch (e) {
      // no status, or the server's own crash: nobody looked at the list
      const known = e.status && e.status !== 500
      setError(known ? `Could not send: ${e.message}` : 'It is not known whether the request is in the list: the app did not answer. Look at the list before you send it again.')
    }
    open.current = false
    setBusy(false)
    reread()
  }
  return (
    <div className="brain-box">
      <label className="field" htmlFor={id}>
        Request to the brain
        <textarea
          id={id}
          rows={3}
          value={text}
          disabled={Boolean(off)}
          aria-describedby={`${id}-note`}
          onChange={(e) => {
            setText(e.target.value)
            setSent('')
          }}
          onKeyDown={(e) => {
            if (isSend(e)) {
              e.preventDefault()
              send()
            }
          }}
        />
      </label>
      <p id={`${id}-note`} className="muted">
        {off ?? 'Enter sends, Shift+Enter adds a line. The brain chat takes it as your own words.'}
      </p>
      {chars >= COUNT_FROM && chars <= MAX_CHARS && <p className="muted">{count(chars)}</p>}
      {chars > MAX_CHARS && (
        <p role="alert" className="field-error">
          Too long to send: {count(chars)}
        </p>
      )}
      {error && (
        <p role="alert" className="field-error">
          {error}
        </p>
      )}
      <div className="actions">
        <button type="button" className="primary" disabled={!ready} onClick={send}>
          {busy ? 'Sending…' : 'Send'}
        </button>
        <span role="status" className="muted">
          {sent}
        </span>
      </div>
    </div>
  )
}

function Requests({ data, reread }) {
  const { requests, config, loop } = data
  return (
    <section className="card" aria-labelledby="brain-requests">
      <h2 id="brain-requests">Requests</h2>
      <RequestBox off={noBox(data)} reread={reread} />
      {requests.status === 'ok' && requests.list.length === 0 && <p className="muted">Nothing sent yet. A request stands here with its state and the brain&apos;s answer.</p>}
      {requests.status === 'ok' && requests.list.length > 0 && (
        <ul className="brain-requests">
          {requests.list.map((item) => (
            <RequestRow key={item.id} item={item} config={config} loop={loop} />
          ))}
        </ul>
      )}
      {requests.total > requests.list?.length && <p className="footnote">{`The newest ${requests.list.length} of ${requests.total} are shown.`}</p>}
    </section>
  )
}

/** One card: its file's data, or why there is none. */
function Card({ id, title, part, file, children }) {
  return (
    <section className="card" aria-labelledby={id}>
      <h2 id={id}>{title}</h2>
      {part.status === 'ok' ? children : <p className="muted">{why(part.status)[1](file)}</p>}
    </section>
  )
}

const WAITS = 'waiting for the owner'
const WHOLE = {
  'no change': 'No change: nothing happened in any repo at the last turn.',
  'brain is off': 'The brain was off at the last turn, so it did nothing.',
}

/** The `; ` parts of one repo's text; the part that holds "waiting for the owner:" goes on to the end, whole. */
function split(text) {
  const at = text.indexOf(`${WAITS}:`)
  const before = text.lastIndexOf('; ', at)
  const start = at < 0 ? text.length : before < 0 ? 0 : before + 2
  return [...text.slice(0, start).split('; '), text.slice(start)].map((part) => part.trim()).filter(Boolean)
}

/** [{repo, text}]: `text` cut where a registered name and its ":" stand at the start or right after the two characters `\n`. */
function byName(text, repos) {
  const names = repos.filter(Boolean)
  const found = []
  const add = (at, skip) => {
    const repo = names.find((name) => text.startsWith(`${name}:`, at + skip))
    if (repo !== undefined) found.push({ repo, at, from: at + skip + repo.length + 1 })
  }
  add(0, 0)
  for (let at = text.indexOf('\\n'); at >= 0; at = text.indexOf('\\n', at + 2)) add(at, 2)
  if (found.length === 0) return []
  const before = { repo: null, text: text.slice(0, found[0].at) }
  return [before, ...found.map(({ repo, from }, i) => ({ repo, text: text.slice(from, found[i + 1]?.at) }))]
}

/**
 * The report in blocks, or null when its shape is not known: [{repo, lines}], a repo once, `repo` null for lines of no registered
 * repo. With `lines` (easy-brain's `report_lines`) each entry is one line and nothing is split (FR-146).
 */
function toBlocks({ text, lines }, repos) {
  const pieces = lines?.length
    ? lines.map((line) => {
        const repo = repos.find((name) => name && line.startsWith(`${name}: `)) ?? null
        return { repo, lines: [repo === null ? line : line.slice(repo.length + 2)] }
      })
    : byName(text, repos).map((piece) => ({ repo: piece.repo, lines: split(piece.text) }))
  const blocks = new Map()
  for (const { repo, lines: more } of pieces) if (more.length > 0) blocks.set(repo, [...(blocks.get(repo) ?? []), ...more])
  return blocks.size > 0 ? [...blocks].map(([repo, all]) => ({ repo, lines: all })) : null
}

/** What waits for the owner (read-only). "Nothing waits" is said only of a whole report that names nothing, at a turn that counted nothing. */
function NeedsYou({ blocks, report, waiting }) {
  const items = (blocks ?? []).flatMap(({ repo, lines }) =>
    lines.filter((line) => line.includes(`${WAITS}:`)).map((line) => ({ repo, part: split(line).at(-1) })),
  )
  const named = [report.text, ...(report.lines ?? [])].some((text) => text.includes(WAITS))
  return (
    <div className="brain-needs">
      <h3>Needs you</h3>
      {items.length > 0 && (
        <ul>
          {items.map(({ repo, part }, i) => (
            <li key={i}>
              {repo !== null && <strong>{repo}: </strong>}
              {part}
            </li>
          ))}
        </ul>
      )}
      {report.cut ? (
        <p>The report was cut, so something that waits for you can be missing here.</p>
      ) : (
        items.length === 0 && <p>{named || waiting > 0 ? 'Something may wait for you: read the full text.' : 'Nothing waits for you in this report.'}</p>
      )}
    </div>
  )
}

const FullText = ({ text }) => (
  <div className="brain-report" role="region" aria-label="Report text" tabIndex={0}>
    {text}
  </div>
)

/** The report is free text written by a model: drawn as text only, in blocks when its shape is known (FR-146), and whole on request. */
function ReportText({ report, repos, waiting }) {
  const sentence = Object.hasOwn(WHOLE, report.text.trim()) ? WHOLE[report.text.trim()] : null
  const blocks = sentence ? null : toBlocks(report, repos)
  return (
    <>
      <NeedsYou blocks={blocks} report={report} waiting={waiting} />
      {sentence && <p>{sentence}</p>}
      {blocks?.map(({ repo, lines }) => (
        <div key={repo ?? ''} className="brain-block">
          {repo !== null && <h3>{repo}</h3>}
          <ul>
            {lines.map((line, i) => (
              <li key={i}>{line}</li>
            ))}
          </ul>
        </div>
      ))}
      {sentence || blocks ? (
        <details className="full-table brain-full">
          <summary>Show full text</summary>
          <FullText text={report.text} />
        </details>
      ) : (
        <FullText text={report.text} />
      )}
    </>
  )
}

function Report({ at, report, repos, waiting }) {
  return (
    <>
      <p className="muted">Written {when(at)}</p>
      {report.hidden ? (
        <p>Report hidden: it looks like it holds a secret</p>
      ) : report.text.trim() === '' && !report.lines?.length ? (
        <p className="muted">The report is empty.</p>
      ) : (
        <ReportText report={report} repos={repos} waiting={waiting} />
      )}
      {report.cut && <p className="footnote">Cut: only the first 4,000 characters are shown.</p>}
    </>
  )
}

/** A window, repo or branch name, or the server's mark that it looks like a secret (FR-147). */
const Name = ({ value }) => (value.hidden ? <span className="muted">Name hidden: it looks like it holds a secret</span> : value)

const STATE_CHIP = { running: 'chip chip-ok', lost: 'chip chip-attention' }
const HOW = { resume: 'session resumed', fresh: 'new session', replace: 'window replaced' }

/**
 * `rows`: one list of cells per row, the first names the row. On a narrow screen brain.css stacks each row as label and
 * value lines; the roles keep it a table for a screen reader when its boxes are no table boxes.
 */
function Table({ head, rows }) {
  return (
    <div className="table-wrap table-frame">
      <table role="table">
        <thead role="rowgroup">
          <tr role="row">
            {head.map((name) => (
              <th key={name} scope="col" role="columnheader">
                {name}
              </th>
            ))}
          </tr>
        </thead>
        <tbody role="rowgroup">
          {rows.map(([name, ...cells], i) => (
            <tr key={i} role="row">
              <th scope="row" role="rowheader" data-label={head[0]}>
                {name}
              </th>
              {cells.map((cell, j) => (
                <td key={j} role="cell" data-label={head[j + 1]}>
                  {cell}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}

const More = ({ shown, total }) => (total > shown ? <p className="footnote">{`The first ${shown} of ${total} are shown.`}</p> : null)

function Windows({ at, windows, windows_total: total }) {
  return (
    <>
      <p className="muted">As of {when(at)}</p>
      {windows.length === 0 ? (
        <p className="muted">No window was open.</p>
      ) : (
        <Table
          head={['Window', 'State', 'Branch', 'Uncommitted files']}
          rows={windows.map((w) => [
            <Name value={w.name} />,
            <span className={STATE_CHIP[w.state] ?? 'chip'}>{w.state}</span>,
            <Name value={w.branch ?? 'none'} />,
            w.uncommitted ?? 'unknown',
          ])}
        />
      )}
      <More shown={windows.length} total={total} />
    </>
  )
}

function Restarts({ lines }) {
  if (lines.length === 0) return <p className="muted">No restart yet.</p>
  return <Table head={['Window', 'How', 'When']} rows={lines.map((line) => [<Name value={line.window} />, HOW[line.how] ?? line.how, when(line.at)])} />
}

function Repos({ repos, repos_total: total }) {
  if (repos.length === 0) return <p className="muted">No repo is registered.</p>
  return (
    <>
      <ul className="brain-repos">
        {repos.map((name, i) => (
          <li key={i}>
            <Name value={name} />
          </li>
        ))}
      </ul>
      <More shown={repos.length} total={total} />
    </>
  )
}

function Page({ data, reread, onOpenSession }) {
  const { folder, config, loop, checkpoint, restarts } = data
  if (folder === 'missing') {
    return (
      <section className="card">
        <h2>easy-brain is not set up</h2>
        <p className="muted">There is no ~/.easy-brain folder. This page fills when easy-brain is installed and its loop has run.</p>
      </section>
    )
  }
  if (folder !== 'ok') return <p className="error">The folder ~/.easy-brain cannot be read: it must be a real folder that you own.</p>
  return (
    <>
      <Tiles config={config} loop={loop} />
      <Switch data={data} reread={reread} />
      <Chat id={data.chat} onOpen={onOpenSession} />
      <Requests data={data} reread={reread} />
      <Card id="brain-report" title="Last report" part={checkpoint} file="checkpoint.json">
        <Report {...checkpoint} repos={(config.repos ?? []).filter((name) => !name.hidden)} waiting={loop.waiting ?? 0} />
      </Card>
      <Card id="brain-windows" title="Windows" part={checkpoint} file="checkpoint.json">
        <Windows {...checkpoint} />
      </Card>
      <Card id="brain-restarts" title="Last 10 restarts" part={restarts} file="restarts.jsonl">
        <Restarts {...restarts} />
      </Card>
      <Card id="brain-repos" title="Registered repos" part={config} file="config.json">
        <Repos {...config} />
      </Card>
    </>
  )
}

/**
 * The Brain view (T143, FR-143, DDR-0012): what easy-brain's files say, its on/off switch (T144, FR-144), the way to the brain
 * chat (T145, FR-145) and the request box (T148, FR-148). `onOpenSession(id)` opens Live on that session. It keeps nothing.
 */
export default function BrainView({ onOpenSession }) {
  const [{ status, data, readAt, message }, refresh, reread] = useBrain()
  return (
    <main className="brain">
      <div className="brain-head">
        <h1>Brain</h1>
        <div className="brain-read">
          {readAt && <span className="muted">Last read {localTime(readAt)}</span>}
          <button type="button" onClick={refresh}>
            Refresh
          </button>
        </div>
      </div>
      {status === 'error' && (
        <p role="alert" className="error">
          Could not load the brain: {message}
          {data && '. Below is the last good answer.'}
        </p>
      )}
      {status === 'loading' ? <Loading label="Loading the brain" /> : data && <Page data={data} reread={reread} onOpenSession={onOpenSession} />}
    </main>
  )
}
