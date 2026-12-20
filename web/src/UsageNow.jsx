import { useEffect, useId, useRef, useState } from 'react'
import { getJson } from './api.js'
import { compact, costFigure, limitTone, NO_LIMITS, totalTokens, until } from './format.js'
import { useLoad } from './useLoad.js'

/** A limit window with a fresh percentage (a stale limits file counts as no data, as in the rail). */
const hasPct = (w) => Boolean(w) && !w.stale && typeof w.used_percentage === 'number'

const STORAGE_KEY = 'easy-personal-usage-now' // the account the widget shows, remembered on this browser
const WINDOWS = [
  ['five_hour', '5-hour'],
  ['seven_day', 'Weekly'],
]

function readPicked() {
  try {
    return window.localStorage.getItem(STORAGE_KEY) ?? ''
  } catch {
    return ''
  }
}

function writePicked(id) {
  try {
    window.localStorage.setItem(STORAGE_KEY, id)
  } catch {
    // remembering is optional
  }
}

/** Local midnight as an ISO time: "today" is the owner's day, not the UTC one. */
export function startOfToday(now = new Date()) {
  const d = new Date(now)
  d.setHours(0, 0, 0, 0)
  return d.toISOString()
}

/** The confirmed Claude accounts that have plan limits from the status line, as the rail chose them. */
export function limitAccounts(data) {
  return (data?.accounts ?? []).filter(
    (a) => a.provider === 'claude' && a.status === 'confirmed' && a.status_line?.limits && WINDOWS.some(([key]) => hasPct(a.status_line.limits[key])),
  )
}

function Bar({ name, window: w, account }) {
  if (!hasPct(w)) return null
  const pct = Math.round(w.used_percentage)
  const reset = until(w.resets_at)
  return (
    <div className={`usage-now-limit limit-${limitTone(pct)}`}>
      <p>
        <span>{name}</span>
        <span className="mono">{`${pct}%`}</span>
      </p>
      <span className="usage-now-track" role="img" aria-label={`${account} ${name} limit ${pct}%`}>
        <span className="usage-now-fill" style={{ width: `${Math.min(100, Math.max(0, pct))}%` }} />
      </span>
      <span className="usage-now-reset mono">{`resets ${reset === 'soon' ? 'soon' : `in ${reset}`}`}</span>
    </div>
  )
}

/** Today's tokens and API-equivalent cost of one account (or of all, with no account). */
function Today({ account }) {
  const state = useLoad(() => {
    const parts = ['by=day', `since=${encodeURIComponent(startOfToday())}`, account && `account=${encodeURIComponent(account)}`]
    return getJson(`/api/usage/breakdown?${parts.filter(Boolean).join('&')}`)
  }, [account])
  const total = state.status === 'ready' ? state.data.total : null
  return (
    <div className="usage-now-today">
      <span className="usage-now-label">Today</span>
      {state.status === 'loading' && <span className="mono muted">…</span>}
      {state.status === 'error' && <span className="mono muted">no data</span>}
      {total && (
        <>
          <span className="mono">{`${compact(totalTokens(total))} tokens`}</span>
          <span className="mono">
            {costFigure(total.api_equivalent_cost)} <span className="usage-now-label">API-equivalent</span>
          </span>
        </>
      )}
    </div>
  )
}

/**
 * The sidebar's "usage now" widget (T188): the plan limits of one account, today's tokens and cost, and a way to Usage.
 * The account picker is a small menu; the choice is remembered. `refresh` changes when the accounts changed, so they are read again.
 */
export default function UsageNow({ refresh, onOpenUsage }) {
  const state = useLoad(() => getJson('/api/accounts?by=account'), [refresh])
  const accounts = state.status === 'ready' ? limitAccounts(state.data) : []
  const [picked, setPicked] = useState(readPicked)
  const [open, setOpen] = useState(false)
  const menuId = useId()
  const button = useRef(null)
  const menu = useRef(null)
  const shown = accounts.find((a) => String(a.id) === picked) ?? accounts[0] ?? null
  const nameOf = (a) => a.label || a.folder

  useEffect(() => {
    if (open) menu.current?.querySelector('[aria-checked="true"]')?.focus()
  }, [open])

  const choose = (a) => {
    setPicked(String(a.id))
    writePicked(String(a.id))
    setOpen(false)
    button.current?.focus()
  }
  const onMenuKey = (e) => {
    const items = [...menu.current.querySelectorAll('[role="menuitemradio"]')]
    const at = items.indexOf(document.activeElement)
    if (e.key === 'Escape') {
      e.stopPropagation()
      setOpen(false)
      button.current?.focus()
    } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault()
      const step = e.key === 'ArrowDown' ? 1 : -1
      items[(at + step + items.length) % items.length]?.focus()
    }
  }

  return (
    <section className="usage-now" aria-labelledby="usage-now-title">
      <div className="usage-now-head">
        <h2 id="usage-now-title" className="mono">
          // usage now
        </h2>
        {accounts.length > 1 && (
          <button
            type="button"
            ref={button}
            className="usage-now-pick mono"
            aria-haspopup="menu"
            aria-expanded={open}
            aria-controls={open ? menuId : undefined}
            aria-label={`Choose account, now ${nameOf(shown)}`}
            onClick={() => setOpen((o) => !o)}
          >
            {`${nameOf(shown)} ▾`}
          </button>
        )}
        {accounts.length === 1 && <span className="usage-now-one mono">{nameOf(shown)}</span>}
      </div>
      {open && (
        <div id={menuId} ref={menu} role="menu" aria-label="Accounts" className="usage-now-menu" onKeyDown={onMenuKey}>
          {accounts.map((a) => {
            const on = a === shown
            return (
              <button key={a.id} type="button" role="menuitemradio" aria-checked={on} className="mono" onClick={() => choose(a)}>
                <span>{nameOf(a)}</span>
                <span aria-hidden="true">{on ? '✓' : ''}</span>
              </button>
            )
          })}
        </div>
      )}
      {state.status === 'loading' && <p className="muted">Loading</p>}
      {state.status === 'error' && <p className="muted">no data</p>}
      {state.status === 'ready' && !shown && <p className="muted usage-now-none">{NO_LIMITS}</p>}
      {shown && WINDOWS.map(([key, name]) => <Bar key={key} name={name} window={shown.status_line.limits[key]} account={nameOf(shown)} />)}
      {state.status !== 'loading' && <Today account={shown ? String(shown.id) : ''} />}
      <button type="button" className="usage-now-open" onClick={onOpenUsage}>
        Open usage →
      </button>
    </section>
  )
}
