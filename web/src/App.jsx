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
import { NO_SCOPE, ScopeSelects, scopeNames } from './Scope.jsx'
import SettingsView, { FirstOpenPrompt } from './SettingsView.jsx'
import StatusChips from './StatusChips.jsx'
import TodayView, { waitsForYou } from './TodayView.jsx'
import { ToastProvider } from './Toast.jsx'
import UsageNow from './UsageNow.jsx'
import UsageView from './UsageView.jsx'
import WatchView from './WatchView.jsx'
import WarningsPlanView from './WarningsPlanView.jsx'
import WorkflowView from './WorkflowView.jsx'
import WorkspacesView from './WorkspacesView.jsx'

// T193: a page or tab marked `labs` is drawn in the rail and the tab bar only when Labs is on (Settings > Show Labs pages). Nothing else looks at the flag:
// a link, an alert or the start address that names a hidden page still opens it.
// T188: six pages, as in the approved prototype (docs/design/redesign-v2). A page with `tabs` shows them under its title; `scoped` tabs filter
// by the global Workspace/Account scope, the others ignore it. Each tab draws a view that existed before as a page of its own.
const PAGES = [
  { id: 'today', label: 'Today', title: 'Today' },
  { id: 'sessions', label: 'Sessions', title: 'Sessions', labs: true },
  { id: 'brain', label: 'Brain', title: 'Brain', labs: true },
  {
    id: 'usage',
    label: 'Usage',
    title: 'Usage and plan',
    tabs: [
      { id: 'overview', label: 'Overview', scoped: true },
      { id: 'breakdown', label: 'Breakdown', scoped: true },
      { id: 'sessions', label: 'Sessions', scoped: true },
      { id: 'plan', label: 'Fix plan', scoped: true },
    ],
  },
  {
    id: 'kit',
    label: 'Kit',
    title: 'Kit',
    labs: true,
    tabs: [
      { id: 'board', label: 'Board', scoped: true },
      { id: 'workflow', label: 'Workflow', scoped: true },
      { id: 'changes', label: 'Changes', scoped: true },
      { id: 'memory', label: 'Memory', scoped: true },
      { id: 'health', label: 'Kit health', scoped: true },
    ],
  },
  {
    id: 'setup',
    label: 'Setup',
    title: 'Setup',
    tabs: [
      { id: 'start', label: 'Get started' },
      { id: 'workspaces', label: 'Workspaces' },
      { id: 'accounts', label: 'Accounts' },
      { id: 'jobs', label: 'Scheduled jobs', labs: true },
      { id: 'settings', label: 'Settings' },
    ],
  },
]
const FIRST_TAB = Object.fromEntries(PAGES.filter((p) => p.tabs).map((p) => [p.id, p.tabs[0].id]))

// Where each view of the old sidebar lives now (the Feature coverage board): a link inside a view still names the old view.
const MOVED = {
  live: ['sessions'],
  brain: ['brain'],
  watch: ['usage', 'overview'],
  board: ['kit', 'board'],
  changes: ['kit', 'changes'],
  scheduled: ['setup', 'jobs'],
  memory: ['kit', 'memory'],
  usage: ['usage', 'overview'],
  warnings: ['usage', 'plan'],
  kit: ['kit', 'health'],
  workflow: ['kit', 'workflow'],
  workspaces: ['setup', 'workspaces'],
  agents: ['setup', 'accounts'],
  'first-run': ['setup', 'start'],
  settings: ['setup', 'settings'],
}

// The rest of the Easy family. Plain links: the page loads nothing from them.
const FAMILY = [
  { name: 'Easy Kit', href: 'https://easy-kits.vercel.app/' },
  { name: 'Easy Memory', href: 'https://easy-memory.vercel.app/' },
  { name: 'Easy Verifier', href: 'https://easy-verifier.vercel.app/' },
]

const STORAGE_KEY = 'easy-personal-scope'
export const LABS_KEY = 'easy-personal.labs'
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

/** Labs is off unless the owner turned it on: storage may be missing, blocked or hold junk. */
function readLabs() {
  try {
    return window.localStorage.getItem(LABS_KEY) === '1'
  } catch {
    return false
  }
}

function writeLabs(on) {
  try {
    window.localStorage.setItem(LABS_KEY, on ? '1' : '0')
  } catch {
    // remembering is optional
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
 * App owns the Workspace/Account scope: it survives page switches and is remembered in localStorage.
 * `options` is undefined while loading, null when the request failed (selects hidden, views unscoped).
 * T188: six pages (PAGES); a page with tabs remembers the last tab opened on it until the page is reloaded.
 */
function Shell() {
  const [start] = useState(readStart) // read once: the app opens the window on /?live=<session id>#<token> (T096)
  const [page, setPage] = useState(start === undefined ? 'today' : 'sessions')
  const [tabs, setTabs] = useState(FIRST_TAB) // page id -> the tab shown on it
  const [wantedId, setWantedId] = useState(start ?? null) // the session to select; given up WANT_MS after the first snapshot, once selected, when the owner opens a row, or when Sessions is left
  const [menuOpen, setMenuOpen] = useState(false)
  const sidebarRef = useRef(null)
  const menuButtonRef = useRef(null)
  const scrimRef = useRef(null)
  const [appTarget, setAppTarget] = useState(null) // what the New session sheet in Sessions opens on: {newFor: workspace name}, {resume} or {continueIn} (T104, T128); {} = a blank one (T188, Today)
  const [wantedApp, setWantedApp] = useState(null) // an app session just started: Sessions opens its panel (T118, FR-128)
  const [changesTarget, setChangesTarget] = useState(null) // the session whose folder Changes opens on, asked from a session panel (T137)
  const [settingsAt, setSettingsAt] = useState(null) // the Settings block to bring into view, asked from a session panel (T157): 'answer-bridge' or null
  const [chosen, setChosen] = useState(readScope)
  const [labs, setLabs] = useState(readLabs) // T193: show the Labs pages and tabs; the choice is remembered in localStorage
  const [period, setPeriod] = useState('7') // Usage period id, app-wide (FR-064); not remembered across reloads
  const [options, setOptions] = useState(undefined)
  const [firstRun, setFirstRun] = useState(undefined) // checklist steps; null when the request failed
  const [health, setHealth] = useState(undefined) // GET /api/store/health for the ingest chip; null when the request failed
  const [brain, setBrain] = useState(null) // the brain's open questions, as Today last read them (the Brain badge)

  const current = PAGES.find((p) => p.id === page)
  const tab = current.tabs ? current.tabs.find((t) => t.id === tabs[page]) : null
  const here = tab ? `${page}/${tab.id}` : page

  // The query is read once and removed, so a reload selects nothing; the fragment (the token) stays.
  useEffect(() => {
    if (start !== undefined) window.history.replaceState(window.history.state, '', window.location.pathname + window.location.hash)
  }, [start])
  const live = useContext(LiveContext)
  const loaded = Boolean(live?.loaded) // true once the stream's first snapshot has arrived
  useEffect(() => {
    // The wanted session is always looked for in the first snapshot, whenever it comes; the limit runs from that snapshot.
    if (wantedId === null || !loaded) return undefined
    const timer = setTimeout(() => setWantedId(null), WANT_MS)
    return () => clearTimeout(timer)
  }, [wantedId, loaded])
  useEffect(() => {
    if (page !== 'sessions') {
      setWantedId(null) // leaving Sessions drops a wish that is still pending
      setWantedApp(null)
    }
    if (here !== 'kit/changes') setChangesTarget(null) // the tab opened by itself shows the repositories only
    if (here !== 'setup/settings') setSettingsAt(null) // asked once: Settings opened later from the menu starts at the top
  }, [page, here])

  useEffect(() => {
    let alive = true
    loadOptions().then(
      (data) => alive && setOptions(data),
      () => alive && setOptions(null),
    )
    return () => {
      alive = false
    }
  }, [])

  // The checklist and the store check (cheap form) are read on start and again on every page or tab change, so the badge and chips follow what you just did.
  useEffect(() => {
    let alive = true
    getJson('/api/first-run').then(
      (data) => alive && setFirstRun(data.steps),
      () => alive && setFirstRun(null),
    )
    getJson('/api/store/health').then(
      (data) => alive && setHealth(data),
      () => alive && setHealth(null),
    )
    return () => {
      alive = false
    }
  }, [here])

  // Get started > Check again: read the checklist once more. A failed read rejects, so the page keeps the old steps.
  const checkFirstRun = useCallback(() => getJson('/api/first-run').then((data) => setFirstRun(data.steps)), [])

  // After Accounts changes an account: read the options again. A failed reload keeps the old ones.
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

  /** Show a page, and on a page with tabs the given tab (or the one it showed last). */
  const show = useCallback((to, toTab) => {
    setPage(to)
    if (toTab) setTabs((t) => ({ ...t, [to]: toTab }))
    setMenuOpen(false)
  }, [])

  // T178: a link in a view that opens another page moves focus to that page's heading, so a keyboard or screen reader follows it.
  const [headingAsk, setHeadingAsk] = useState(0)
  const go = useCallback(
    (to, toTab) => {
      show(to, toTab)
      setHeadingAsk((n) => n + 1)
    },
    [show],
  )
  /** A view's link to one of the old views (`agents`, `warnings`, …): the page and tab that hold it now. */
  const openTab = useCallback((id) => go(...MOVED[id]), [go])
  useEffect(() => {
    if (headingAsk === 0) return
    const heading = document.querySelector('#view h1')
    if (!heading) return
    heading.tabIndex = -1
    heading.focus()
  }, [headingAsk])
  const wantedUsed = useCallback(() => setWantedId(null), [])
  const openSession = useCallback(
    (id) => {
      setWantedId(id)
      show('sessions')
    },
    [show],
  )
  const appTargetUsed = useCallback(() => setAppTarget(null), [])
  const openApp = useCallback(
    (target) => {
      setAppTarget(target)
      show('sessions')
    },
    [show],
  )
  const newAppSession = useCallback((workspace) => openApp({ newFor: workspace }), [openApp])
  const openAppSession = useCallback(
    (id) => {
      setWantedApp(id)
      show('sessions')
    },
    [show],
  )
  const wantedAppUsed = useCallback(() => setWantedApp(null), [])
  const openChanges = useCallback(
    (target) => {
      setChangesTarget(target)
      show('kit', 'changes')
    },
    [show],
  )
  const openSettings = useCallback(
    (at) => {
      setSettingsAt(typeof at === 'string' ? at : null) // a click handler passes its event: no block
      show('setup', 'settings')
    },
    [show],
  )
  const resumeInApp = useCallback((resume) => openApp({ resume }), [openApp])
  const continueInApp = useCallback((workspace, repo) => openApp({ continueIn: { workspace, repo } }), [openApp])
  const changeLabs = (on) => {
    setLabs(on)
    writeLabs(on)
  }
  const scope = options ? validScope(chosen, options) : NO_SCOPE
  const choose = (next) => {
    setChosen(next)
    writeScope(next)
  }
  const scoped = Boolean(tab?.scoped)
  const left = stepsLeft(firstRun)
  const sessions = loaded ? Object.values(live.state.sessions) : null
  const waiting = sessions ? sessions.filter(waitsForYou).length : 0
  const badges = { sessions: waiting, brain: brain?.open ?? 0, setup: left }
  const scopeText = scoped && options ? `scope: ${scopeNames(scope, options).join(' · ')}` : null

  const props = {
    scope,
    options: options ?? null,
    steps: firstRun,
    onOpenAgents: () => openTab('agents'),
    onOpenWorkspaces: () => openTab('workspaces'),
    onOpenFirstRun: () => openTab('first-run'),
    onClearScope: () => {
      choose(NO_SCOPE)
      setHeadingAsk((n) => n + 1)
    },
    onOpenSettings: openSettings,
    labs,
    onLabsChange: changeLabs,
    settingsAt,
    onOpenUsage: () => openTab('usage'),
    onNewSession: newAppSession,
    onOpenAppSession: openAppSession,
    onOpenSession: openSession,
    appSessions: true,
    wantedApp,
    onWantedAppUsed: wantedAppUsed,
    onResumeInApp: resumeInApp,
    onOpenChanges: openChanges,
    changesTarget,
    onContinueInApp: continueInApp,
    target: appTarget,
    onTargetUsed: appTargetUsed,
    onCheckAgain: checkFirstRun,
    onAccountsChanged: reloadOptions,
    period,
    wantedId,
    onWantedUsed: wantedUsed,
    onPeriodChange: setPeriod,
  }
  const views = {
    today: () => (
      <TodayView steps={firstRun} accounts={options?.accounts} labs={labs} go={go} onOpenSession={openSession} onNewSession={() => openApp({})} onBrain={setBrain} />
    ),
    sessions: () => <LiveView {...props} />,
    brain: () => <BrainView {...props} />,
    'usage/overview': () => <UsageView {...props} section="overview" nested />,
    'usage/breakdown': () => <UsageView {...props} section="breakdown" nested />,
    'usage/sessions': () => <UsageView {...props} section="sessions" nested />,
    'usage/plan': () => <WarningsPlanView {...props} nested />,
    'kit/board': () => <BoardView {...props} nested />,
    'kit/workflow': () => <WorkflowView {...props} nested />,
    'kit/changes': () => <ChangesView {...props} nested />,
    'kit/memory': () => <MemoryView {...props} nested />,
    'kit/health': () => (
      <>
        <KitView {...props} nested />
        <WatchView {...props} section="effectiveness" nested />
      </>
    ),
    'setup/start': () => <FirstRun {...props} nested />,
    'setup/workspaces': () => <WorkspacesView {...props} nested />,
    'setup/accounts': () => <AgentsView {...props} nested />,
    'setup/jobs': () => <JobsView {...props} nested />,
    'setup/settings': () => <SettingsView {...props} nested />,
  }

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
        <nav aria-label="Views">
          {PAGES.filter((p) => labs || !p.labs).map((p) => {
            const badge = badges[p.id]
            return (
              <button key={p.id} type="button" aria-current={p.id === page ? 'page' : undefined} onClick={() => show(p.id)}>
                <span className="dot" aria-hidden="true" />
                {p.label}
                {badge > 0 && (
                  <span className="badge" title={p.id === 'setup' ? `${badge} first-run steps left` : `${badge} need you`}>
                    {badge}
                  </span>
                )}
              </button>
            )
          })}
        </nav>
        {options && (
          <div className="scope-block">
            <ScopeSelects options={options} scope={scope} onChange={choose} />
            <p className="scope-note">{labs ? 'Filters Usage, Kit and Board.' : 'Filters Usage.'}</p>
          </div>
        )}
        <UsageNow refresh={options} onOpenUsage={() => go('usage', 'overview')} />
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
          <p className="topbar-title">{current.title}</p>
          {scopeText && (
            <p className="topbar-scope" title={scopeText}>
              {scopeText}
            </p>
          )}
          <NoteButton />
          <StatusChips
            steps={firstRun}
            health={health}
            accounts={options === undefined ? undefined : options?.accounts ?? null}
            onOpenLive={() => go('sessions')}
            onOpenUsage={() => go('usage', 'overview')}
            onOpenSetup={() => go('setup', firstRun?.some((s) => s.id === 'ingest_timer' && !s.done) ? 'start' : 'jobs')}
          />
        </header>
        <div className="body">
          <div id="view">
            {current.tabs && (
              <div className="page-head">
                <h1>{current.title}</h1>
                <div className="page-tabs" role="group" aria-label={`${current.label} view`}>
                  {current.tabs.filter((t) => labs || !t.labs).map((t) => (
                    <button key={t.id} type="button" aria-pressed={t.id === tab.id} onClick={() => show(page, t.id)}>
                      {t.label}
                    </button>
                  ))}
                </div>
              </div>
            )}
            {scoped && options === undefined ? (
              <main>
                <Loading label="Loading" />
              </main>
            ) : (
              views[here]()
            )}
          </div>
        </div>
      </div>
      {/* A modal never covers Sessions: the question cards of every session are there (T118, FR-128), so the one-time prompt waits for another page. */}
      <FirstOpenPrompt accounts={options?.accounts} suppressed={here === 'setup/start' || here === 'setup/settings' || page === 'sessions'} />
    </div>
  )
}
