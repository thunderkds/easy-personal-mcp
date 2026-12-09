import { useCallback, useContext, useEffect, useRef, useState } from 'react'
import { getJson } from './api.js'
import AgentsView from './AgentsView.jsx'
import BoardView from './BoardView.jsx'
import BrainView from './BrainView.jsx'
import ChangesView from './ChangesView.jsx'
import FirstRun, { stepsLeft } from './FirstRun.jsx'
import JobsView from './JobsView.jsx'
import KitView from './KitView.jsx'
import LiveView, { LiveContext, LiveProvider } from './LiveView.jsx'
import Loading from './Loading.jsx'
import MemoryView from './MemoryView.jsx'
import NoteButton from './NoteButton.jsx'
import Rail from './Rail.jsx'
import { NO_SCOPE, ScopeSelects, scopeNames } from './Scope.jsx'
import SettingsView, { FirstOpenPrompt } from './SettingsView.jsx'
import StatusChips from './StatusChips.jsx'
import { ToastProvider } from './Toast.jsx'
import UsageView from './UsageView.jsx'
import WatchView from './WatchView.jsx'
import WarningsPlanView from './WarningsPlanView.jsx'
import WorkflowView from './WorkflowView.jsx'
import WorkspacesView from './WorkspacesView.jsx'

// `scoped` views filter by the global Workspace/Account scope; the others ignore it.
// `work` holds the Work view (HUN-162..164, Live HUN-178); a group with no views is hidden.
const GROUPS = [
  {
    id: 'work',
    label: '// work',
    tabs: [
      { id: 'live', label: 'Live', View: LiveView },
      { id: 'brain', label: 'Brain', View: BrainView },
      { id: 'watch', label: 'Watch', View: WatchView },
      { id: 'board', label: 'Board', View: BoardView, scoped: true },
      { id: 'changes', label: 'Changes', View: ChangesView, scoped: true },
      { id: 'scheduled', label: 'Scheduled jobs', View: JobsView },
      { id: 'memory', label: 'Memory', View: MemoryView, scoped: true },
    ],
  },
  {
    id: 'usage',
    label: '// usage',
    tabs: [
      { id: 'usage', label: 'Usage', View: UsageView, scoped: true },
      { id: 'warnings', label: 'Warnings and plan', View: WarningsPlanView, scoped: true },
    ],
  },
  {
    id: 'kit',
    label: '// kit',
    tabs: [
      { id: 'kit', label: 'Kit', View: KitView, scoped: true },
      { id: 'workflow', label: 'Workflow', View: WorkflowView, scoped: true },
    ],
  },
  {
    id: 'connect',
    label: '// connect',
    tabs: [
      { id: 'workspaces', label: 'Workspaces', View: WorkspacesView },
      { id: 'agents', label: 'Agents', View: AgentsView },
    ],
  },
  {
    id: 'system',
    label: '// system',
    tabs: [
      { id: 'first-run', label: 'First run', View: FirstRun },
      { id: 'settings', label: 'Settings', View: SettingsView },
    ],
  },
]
const TABS = GROUPS.flatMap((g) => g.tabs)

// The rest of the Easy family. Plain links: the page loads nothing from them.
const FAMILY = [
  { name: 'Easy Kit', href: 'https://easy-kits.vercel.app/' },
  { name: 'Easy Memory', href: 'https://easy-memory.vercel.app/' },
  { name: 'Easy Verifier', href: 'https://easy-verifier.vercel.app/' },
]

const STORAGE_KEY = 'easy-personal-scope'
const WANT_MS = 10_000 // a session asked for by the address is looked for this long after the first snapshot
const SESSION_ID = /^[0-9a-f-]{1,64}$/i
const FOCUSABLE = 'a[href], button:not([disabled]), select:not([disabled]), input:not([disabled]), textarea:not([disabled])'

/**
 * The page's start address: undefined without a `live` parameter, null with one that names no usable session, else the session id.
 * `?app-sessions` is the address of the removed App sessions tab (T128, FR-133): it opens Live, with no session wanted.
 */
function readStart() {
  const params = new URLSearchParams(window.location.search)
  if (params.has('app-sessions') && !params.has('live')) return null
  if (!params.has('live')) return undefined
  const id = params.get('live')
  return SESSION_ID.test(id) ? id : null
}

/** The remembered scope, or none: storage may be missing, blocked or hold junk. */
function readScope() {
  try {
    const { workspace, account } = JSON.parse(window.localStorage.getItem(STORAGE_KEY))
    return { workspace: typeof workspace === 'string' ? workspace : '', account: typeof account === 'string' ? account : '' }
  } catch {
    return NO_SCOPE
  }
}

function writeScope(scope) {
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(scope))
  } catch {
    // remembering is optional
  }
}

async function loadOptions() {
  const [ws, acc] = await Promise.all([getJson('/api/workspaces'), getJson('/api/accounts?by=account')])
  return {
    workspaces: ws.workspaces.filter((w) => !w.is_orphan),
    accounts: acc.accounts.filter((a) => a.provider === 'claude' && a.status === 'confirmed'),
    ignored: acc.accounts.filter((a) => a.provider === 'claude' && a.status === 'ignored').length,
  }
}

/** Keep only what still exists in `options`; a stale workspace or account becomes All. */
function validScope(scope, options) {
  return {
    workspace: options.workspaces.some((w) => w.name === scope.workspace) ? scope.workspace : '',
    account: options.accounts.some((a) => String(a.id) === scope.account) ? scope.account : '',
  }
}

/** The page: one toast host above everything (`useNotify()` in any view), the one live stream (top bar chips and Live view), then the shell. */
export default function App() {
  return (
    <ToastProvider>
      <LiveProvider>
        <Shell />
      </LiveProvider>
    </ToastProvider>
  )
}

/**
 * Sidebar shell. In-page views only: the URL fragment holds the dashboard token, so there is no routing.
 * App owns the Workspace/Account scope: it survives tab switches and is remembered in localStorage.
 * `options` is undefined while loading, null when the request failed (selects hidden, views unscoped).
 */
function Shell() {
  const [start] = useState(readStart) // read once: the app opens the window on /?live=<session id>#<token> (T096)
  const [active, setActive] = useState(start === undefined ? 'usage' : 'live')
  const [wantedId, setWantedId] = useState(start ?? null) // the session to select; given up WANT_MS after the first snapshot, once selected, when the owner opens a row, or when Live is left
  const [menuOpen, setMenuOpen] = useState(false)
  const sidebarRef = useRef(null)
  const menuButtonRef = useRef(null)
  const scrimRef = useRef(null)
  const [appTarget, setAppTarget] = useState(null) // what the New session sheet in Live opens on: {newFor: workspace name}, {resume} or {continueIn} (T104, T128)
  const [wantedApp, setWantedApp] = useState(null) // an app session just started: Live opens its panel (T118, FR-128)
  const [changesTarget, setChangesTarget] = useState(null) // the session whose folder Changes opens on, asked from a Live panel (T137)
  const [settingsAt, setSettingsAt] = useState(null) // the Settings block to bring into view, asked from a Live panel (T157): 'answer-bridge' or null
  const [chosen, setChosen] = useState(readScope)
  const [period, setPeriod] = useState('7') // Usage period id, app-wide (FR-064); not remembered across reloads
  const [options, setOptions] = useState(undefined)
  const [closed, setClosed] = useState({}) // group id -> collapsed
  const [firstRun, setFirstRun] = useState(undefined) // checklist steps; null when the request failed
  const [health, setHealth] = useState(undefined) // GET /api/store/health for the ingest chip; null when the request failed

  // The query is read once and removed, so a reload selects nothing; the fragment (the token) stays.
  useEffect(() => {
    if (start !== undefined) window.history.replaceState(window.history.state, '', window.location.pathname + window.location.hash)
  }, [start])
  const loaded = Boolean(useContext(LiveContext)?.loaded) // true once the stream's first snapshot has arrived
  useEffect(() => {
    // The wanted session is always looked for in the first snapshot, whenever it comes; the limit runs from that snapshot.
    if (wantedId === null || !loaded) return undefined
    const timer = setTimeout(() => setWantedId(null), WANT_MS)
    return () => clearTimeout(timer)
  }, [wantedId, loaded])
  useEffect(() => {
    if (active !== 'live') {
      setWantedId(null) // leaving Live drops a wish that is still pending
      setWantedApp(null)
    }
    if (active !== 'changes') setChangesTarget(null) // the tab opened by itself shows the repositories only
  }, [active])

  useEffect(() => {
    let current = true
    loadOptions().then(
      (data) => current && setOptions(data),
      () => current && setOptions(null),
    )
    return () => {
      current = false
    }
  }, [])

  // The checklist is read on start and again on every view change, so the badge follows what you just did.
  useEffect(() => {
    let current = true
    getJson('/api/first-run').then(
      (data) => current && setFirstRun(data.steps),
      () => current && setFirstRun(null),
    )
    return () => {
      current = false
    }
  }, [active])

  // The store check (cheap form) is read on start and again on every view change, like the checklist.
  useEffect(() => {
    let current = true
    getJson('/api/store/health').then(
      (data) => current && setHealth(data),
      () => current && setHealth(null),
    )
    return () => {
      current = false
    }
  }, [active])

  // First run > Check again: read the checklist once more. A failed read rejects, so the page keeps the old steps.
  const checkFirstRun = useCallback(() => getJson('/api/first-run').then((data) => setFirstRun(data.steps)), [])

  // After Agents changes an account: read the options again. A failed reload keeps the old ones.
  const reloadOptions = useCallback(() => {
    loadOptions().then(setOptions, () => {})
  }, [])

  // T176 UX-34: the phone menu is a drawer over the dimmed page. Focus moves into it and stays there until it closes;
  // Escape or a tap on the dim area closes it and gives focus back to the menu button. A desktop hides the dim area, and then nothing is held.
  const drawer = () => scrimRef.current !== null && window.getComputedStyle(scrimRef.current).display !== 'none'
  useEffect(() => {
    if (menuOpen && drawer()) sidebarRef.current?.querySelector(FOCUSABLE)?.focus()
  }, [menuOpen])
  const closeMenu = () => {
    setMenuOpen(false)
    menuButtonRef.current?.focus()
  }
  const holdFocus = (e) => {
    if (!menuOpen || !drawer()) return
    if (e.key === 'Escape') {
      e.stopPropagation()
      closeMenu()
      return
    }
    if (e.key !== 'Tab') return
    const items = [...sidebarRef.current.querySelectorAll(FOCUSABLE)]
    if (items.length === 0) return
    const edge = e.shiftKey ? items[0] : items.at(-1)
    if (document.activeElement === edge || !sidebarRef.current.contains(document.activeElement)) {
      e.preventDefault()
      ;(e.shiftKey ? items.at(-1) : items[0]).focus()
    }
  }

  // T178: a link in a view that opens another tab moves focus to that tab's heading, so a keyboard or screen reader follows it.
  const [headingAsk, setHeadingAsk] = useState(0)
  const openTab = useCallback((id) => {
    setActive(id)
    setMenuOpen(false)
    setHeadingAsk((n) => n + 1)
  }, [])
  useEffect(() => {
    if (headingAsk === 0) return
    const heading = document.querySelector('#view h1')
    if (!heading) return
    heading.tabIndex = -1
    heading.focus()
  }, [headingAsk])
  const wantedUsed = useCallback(() => setWantedId(null), [])
  const openSession = useCallback((id) => {
    setWantedId(id)
    setActive('live')
    setMenuOpen(false)
  }, [])
  const appTargetUsed = useCallback(() => setAppTarget(null), [])
  const openApp = useCallback((target) => {
    setAppTarget(target)
    setActive('live')
    setMenuOpen(false)
  }, [])
  const newAppSession = useCallback((workspace) => openApp({ newFor: workspace }), [openApp])
  const openAppSession = useCallback((id) => {
    setWantedApp(id)
    setActive('live')
    setMenuOpen(false)
  }, [])
  const wantedAppUsed = useCallback(() => setWantedApp(null), [])
  const openChanges = useCallback((target) => {
    setChangesTarget(target)
    setActive('changes')
    setMenuOpen(false)
  }, [])
  const openSettings = useCallback((at) => {
    setSettingsAt(typeof at === 'string' ? at : null) // a click handler passes its event: no block
    setActive('settings')
    setMenuOpen(false)
  }, [])
  useEffect(() => {
    if (active !== 'settings') setSettingsAt(null) // asked once: Settings opened later from the menu starts at the top
  }, [active])
  const resumeInApp = useCallback((resume) => openApp({ resume }), [openApp])
  const continueInApp = useCallback((workspace, repo) => openApp({ continueIn: { workspace, repo } }), [openApp])
  const scope = options ? validScope(chosen, options) : NO_SCOPE
  const choose = (next) => {
    setChosen(next)
    writeScope(next)
  }
  const { label, View, scoped } = TABS.find((t) => t.id === active)
  const left = stepsLeft(firstRun)
  const scopeText = scoped && options ? `scope: ${scopeNames(scope, options).join(' · ')}` : null
  return (
    <div className="shell">
      {menuOpen && <div ref={scrimRef} className="menu-scrim" aria-hidden="true" onClick={closeMenu} />}
      <aside id="sidebar" ref={sidebarRef} className="sidebar" data-open={menuOpen} onKeyDown={holdFocus}>
        <div className="brand">
          <svg width="24" height="24" viewBox="0 0 26 26" fill="none" aria-hidden="true" focusable="false">
            <rect x="1.5" y="1.5" width="23" height="23" rx="5" stroke="currentColor" strokeWidth="1.5" />
            <circle cx="13" cy="10" r="3.2" stroke="currentColor" strokeWidth="1.4" />
            <path d="M7 19.5c1.2-3 3.4-4.4 6-4.4s4.8 1.4 6 4.4" stroke="currentColor" strokeWidth="1.4" strokeLinecap="round" />
          </svg>
          <span>Easy Personal</span>
        </div>
        {options && <ScopeSelects options={options} scope={scope} onChange={choose} />}
        <nav aria-label="Views">
          {GROUPS.map((g) => (
            <div key={g.id} className="nav-group" data-group={g.id} hidden={g.tabs.length === 0}>
              <button
                type="button"
                className="group-toggle"
                aria-expanded={!closed[g.id]}
                aria-controls={`group-${g.id}`}
                onClick={() => setClosed((c) => ({ ...c, [g.id]: !c[g.id] }))}
              >
                <svg className="chevron" width="10" height="10" viewBox="0 0 10 10" aria-hidden="true" focusable="false">
                  <path d="M2 3.5l3 3 3-3" fill="none" stroke="currentColor" strokeWidth="1.4" />
                </svg>
                {g.label}
              </button>
              <div id={`group-${g.id}`} className="group-items">
                {!closed[g.id] &&
                  g.tabs.map((t) => (
                    <button
                      key={t.id}
                      type="button"
                      aria-current={t.id === active ? 'page' : undefined}
                      onClick={() => {
                        setActive(t.id)
                        setMenuOpen(false)
                      }}
                    >
                      <span className="dot" aria-hidden="true" />
                      {t.label}
                      {t.id === 'first-run' && left > 0 && (
                        <span className="badge" title={`${left} left`}>
                          {left}
                        </span>
                      )}
                    </button>
                  ))}
              </div>
            </div>
          ))}
        </nav>
        <div className="family">
          <span className="family-label">// family</span>
          {FAMILY.map((f) => (
            <a key={f.name} href={f.href} target="_blank" rel="noopener noreferrer">
              {f.name}
            </a>
          ))}
        </div>
      </aside>
      <div className="content">
        <header className="topbar">
          <button type="button" ref={menuButtonRef} className="menu-button" aria-label="Menu" aria-controls="sidebar" aria-expanded={menuOpen} onClick={() => setMenuOpen((o) => !o)}>
            <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true" focusable="false">
              <path d="M4 6h16M4 12h16M4 18h16" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" />
            </svg>
          </button>
          <p className="topbar-title">{label}</p>
          {scopeText && (
            <p className="topbar-scope" title={scopeText}>
              {scopeText}
            </p>
          )}
          <NoteButton />
          <StatusChips steps={firstRun} health={health} accounts={options === undefined ? undefined : options?.accounts ?? null} onOpenLive={() => setActive('live')} />
        </header>
        <div className="body">
          <div id="view">
            {scoped && options === undefined ? (
              <main>
                <Loading label="Loading" />
              </main>
            ) : (
              <View
                scope={scope}
                options={options ?? null}
                steps={firstRun}
                onOpenAgents={() => openTab('agents')}
                onOpenWorkspaces={() => openTab('workspaces')}
                onOpenFirstRun={() => openTab('first-run')}
                onClearScope={() => {
                  choose(NO_SCOPE)
                  setHeadingAsk((n) => n + 1)
                }}
                onOpenSettings={openSettings}
                settingsAt={settingsAt}
                onOpenUsage={() => openTab('usage')}
                onNewSession={newAppSession}
                onOpenAppSession={openAppSession}
                onOpenSession={openSession}
                appSessions
                wantedApp={wantedApp}
                onWantedAppUsed={wantedAppUsed}
                onResumeInApp={resumeInApp}
                onOpenChanges={openChanges}
                changesTarget={changesTarget}
                onContinueInApp={continueInApp}
                target={appTarget}
                onTargetUsed={appTargetUsed}
                onCheckAgain={checkFirstRun}
                onAccountsChanged={reloadOptions}
                period={period}
                wantedId={wantedId}
                onWantedUsed={wantedUsed}
                onPeriodChange={setPeriod}
              />
            )}
          </div>
          {options !== undefined && <Rail scope={scope} period={period} refresh={options} limits={active !== 'watch'} onOpenPlan={() => setActive('warnings')} />}
        </div>
      </div>
      {/* A modal never covers the Live view: the question cards of every session are there (T118, FR-128), so the one-time prompt waits for another view. */}
      <FirstOpenPrompt accounts={options?.accounts} suppressed={active === 'first-run' || active === 'settings' || active === 'live'} />
    </div>
  )
}
