// API-shaped fixtures. `sessions` follows the HUN-53 response contract exactly.
const cost = (usd, abstained = []) => ({
  usd,
  price_table_date: '2026-10-01',
  abstained_models: abstained,
})
const group = (key, i, o, cc, cr, messages, usd, abstained, split) => ({
  key,
  messages,
  input_tokens: i,
  output_tokens: o,
  cache_creation_input_tokens: cc,
  cache_read_input_tokens: cr,
  api_equivalent_cost: cost(usd, abstained),
  ...(split && { split }),
})
const period = { since_utc: null, until_utc: null }

export const summary = {
  period,
  sessions: 3,
  messages: 20,
  input_tokens: 1200,
  output_tokens: 3400,
  cache_creation_input_tokens: 5600,
  cache_read_input_tokens: 78900,
  cache_hit_ratio: 0.9184,
  split: { typed: 50600, agent: 38500, unknown: 0 },
  entrypoints: { cli: 50600, 'sdk-cli': 38500 },
  abstained: { total: 4, by_version: { '9.9.9': 4 } },
}

const total = group('', 1200, 3400, 5600, 78900, 20, 12.5, [])
const { key: _k, ...totalRow } = total
export const breakdowns = {
  day: {
    by: 'day',
    period,
    groups: [
      group('2026-10-19', 100, 200, 300, 400, 5, 1.25, [], { typed: 600, agent: 400, unknown: 0 }),
      group('2026-10-20', 1100, 3200, 5300, 78500, 15, 11.25, [], { typed: 50000, agent: 38100, unknown: 0 }),
    ],
    total: { ...totalRow, split: { typed: 50600, agent: 38500, unknown: 0 } },
  },
  model: {
    by: 'model',
    period,
    groups: [
      group('claude-opus-5-5', 1000, 3000, 5000, 78000, 15, 11, []),
      group('mystery-model', 200, 400, 600, 900, 5, null, ['mystery-model']),
    ],
    total: totalRow,
  },
  project: {
    by: 'project',
    period,
    groups: [
      group('app', 600, 1700, 2800, 39000, 10, 6, []),
      group('app', 600, 1700, 2800, 39900, 10, 6.5, []),
    ],
    total: totalRow,
  },
  tool: {
    by: 'tool',
    period,
    groups: [group('Bash', 900, 2000, 4000, 60000, 12, 8, []), group('(none)', 300, 1400, 1600, 18900, 8, 4.5, [])],
    total: totalRow,
  },
}

// HUN-83: previous equal period (request carries `until`). Current day total: 89,100 tokens, 20 messages, $12.50.
const prevTotal = { ...totalRow, input_tokens: 600, output_tokens: 1700, cache_creation_input_tokens: 2800, cache_read_input_tokens: 39450, messages: 16, api_equivalent_cost: cost(20) }
export const previousDay = { by: 'day', period, groups: [], total: prevTotal }

export const outliers = {
  period,
  thresholds: { tool_calls: 100, context_tokens: 150000 },
  sessions: [
    { session_id: 'sess-outlier-1', project: 'app', tool_calls: 140, max_context_tokens: 180000, reasons: ['tool_calls', 'context_tokens'] },
  ],
}

const point = (ts, i, o, cc, cr) => ({
  ts_utc: ts,
  model: 'claude-opus-5-5',
  input_tokens: i,
  output_tokens: o,
  cache_creation_input_tokens: cc,
  cache_read_input_tokens: cr,
})
export const sessions = {
  period,
  gap_minutes: 30,
  sessions: [
    {
      session_id: 'abc12345-aaaa',
      project: 'demo-app',
      start_utc: '2026-10-20T08:00:00.000000Z',
      end_utc: '2026-10-20T10:00:00.000000Z',
      models: ['claude-haiku-5-5', 'claude-opus-5-5'],
      messages: 3,
      input_tokens: 30,
      output_tokens: 60,
      cache_creation_input_tokens: 90,
      cache_read_input_tokens: 120,
      points: [
        point('2026-10-20T08:00:00.000000Z', 10, 20, 30, 40),
        point('2026-10-20T08:10:00.000000Z', 10, 20, 30, 40),
        point('2026-10-20T10:00:00.000000Z', 10, 20, 30, 40),
      ],
      gaps: [{ start_utc: '2026-10-20T08:10:00.000000Z', end_utc: '2026-10-20T10:00:00.000000Z', minutes: 110.0 }],
    },
    {
      session_id: 'single-point',
      project: 'app',
      start_utc: '2026-10-19T08:00:00.000000Z',
      end_utc: '2026-10-19T08:00:00.000000Z',
      models: ['claude-opus-5-5'],
      messages: 1,
      input_tokens: 1,
      output_tokens: 2,
      cache_creation_input_tokens: 3,
      cache_read_input_tokens: 4,
      points: [point('2026-10-19T08:00:00.000000Z', 1, 2, 3, 4)],
      gaps: [],
    },
  ],
}

export const emptySummary = {
  ...summary,
  sessions: 0,
  messages: 0,
  input_tokens: 0,
  output_tokens: 0,
  cache_creation_input_tokens: 0,
  cache_read_input_tokens: 0,
  cache_hit_ratio: null,
  abstained: { total: 0, by_version: {} },
}
export const emptyBreakdown = (by) => ({
  by,
  period,
  groups: [],
  total: { ...totalRow, messages: 0, input_tokens: 0, output_tokens: 0, cache_creation_input_tokens: 0, cache_read_input_tokens: 0, api_equivalent_cost: cost(0) },
})
export const emptyOutliers = { ...outliers, sessions: [] }
export const emptySessions = { period, gap_minutes: 30, sessions: [] }

/** A fetch stub answering the five read routes; `overrides` replaces a route's body. */
// Shapes copied from core/rules.evaluate, core/plan.improvement_plan and core/kit.kit_summary.
export const warnings = {
  as_of_utc: '2026-10-22T04:00:00Z',
  hits: [
    {
      rule_id: 'cache_hit_low', label: 'warning', priority: 1, measured: 0.31, threshold: 0.5, window_days: 7,
      title: 'Low cache reuse',
      why: 'A prompt read from cache costs far less.',
      steps: ['Keep the start of your prompts the same.', 'Avoid editing CLAUDE.md mid-session.'],
      summary: '31% of prompt tokens came from cache; target 50% or more, last 7 days',
      fix: 'Keep the start of your prompts the same. Avoid editing CLAUDE.md mid-session.',
    },
    {
      rule_id: 'context_index_stale', label: 'improve', priority: 2, measured: 1, threshold: 0, window_days: 7,
      title: 'Code index is out of date',
      why: 'Search returns old results.',
      steps: ['Call index_path for the listed projects.'],
      summary: '1 project has a stale easy-context index; target none, last 7 days',
      fix: 'Call index_path for the listed projects.',
      detail: { projects: ['alpha'] },
    },
    {
      rule_id: 'top_project_share', label: 'aware', priority: 3, measured: 0.82, threshold: 0.8, window_days: 7,
      title: 'One project uses most of your tokens',
      why: 'Your limit runs out sooner.',
      steps: ['Confirm this project should take most of your effort.'],
      summary: 'One project (alpha) used 82% of tokens; target 80% or less, last 7 days',
      fix: 'Confirm this project should take most of your effort.',
      detail: { project: 'alpha' },
    },
  ],
  abstained: [{ rule_id: 'kit_error_rate', title: 'Many tool calls fail', reason: 'no kernel-trace tool calls in the window' }],
}
export const plan = {
  groups: [
    { priority: 1, items: [{ rule_id: 'cache_hit_low', label: 'warning', measured: 0.31, threshold: 0.5, fix: 'Keep the start of your prompts the same.', title: 'Low cache reuse' }] },
  ],
}
export const kit = {
  projects: [
    {
      project: 'beta',
      missing_on_disk: true,
      parts: { kernel: { status: 'no data' }, git: { status: 'abstained' }, context: { status: 'no data' } },
    },
    {
      project: 'alpha',
      missing_on_disk: false,
      parts: {
        kernel: { status: 'ok', tool_calls: 40, tool_errors: 0, error_rate: 0.0, kit_tasks: 2, first_utc: '2026-10-01T12:00:00Z', last_utc: '2026-10-20T12:00:00Z', abstained: 0 },
        git: { status: 'ok', commits: 7, commits_by_day: { '2026-10-20': 7 } },
        context: { status: 'ok', last_index_at: '2026-10-01T12:00:00Z', latest_commit_utc: '2026-10-20T12:00:00Z', stale: true },
      },
    },
    {
      project: 'gamma',
      missing_on_disk: false,
      parts: {
        kernel: { status: 'ok', tool_calls: 5, tool_errors: 2, error_rate: 0.4, kit_tasks: 1, first_utc: '2026-10-01T12:00:00Z', last_utc: '2026-10-02T12:00:00Z', abstained: 1 },
        git: { status: 'ok', commits: 0, commits_by_day: {} },
        context: { status: 'ok', last_index_at: '2026-10-21T12:00:00Z', latest_commit_utc: null, stale: null },
      },
    },
    {
      project: 'delta',
      missing_on_disk: false,
      parts: {
        kernel: { status: 'ok', tool_calls: 1200, tool_errors: 0, error_rate: 0.0, kit_tasks: 9, first_utc: '2026-09-01T12:00:00Z', last_utc: '2026-10-21T12:00:00Z', abstained: 0 },
        git: { status: 'ok', commits: 342, commits_by_day: { '2026-10-21': 3, '2026-10-15': 2, '2025-10-21': 100 } },
        context: { status: 'ok', last_index_at: '2026-10-19T12:00:00Z', latest_commit_utc: '2026-10-19T12:00:00Z', stale: false },
        verifier: { status: 'ok', scope: 'repo', generated_at: '2026-10-20T12:00:00Z', overall: { value: 82, abstained: false, reason_code: null } },
      },
    },
  ],
  ui: { status: 'ok', sessions: 6, passed: 4, failed: 1, other: 1, actions: 33, first_utc: '2026-10-01T00:00:00Z', last_utc: '2026-10-21T00:00:00Z' },
}

export const connectors = {
  workspace_connectors: [],
  connectors: [
    {
      id: 'slack',
      category: 'Messaging',
      provider: 'Slack',
      claude_ai_connector: true,
      claude_ai_link: 'https://claude.ai/settings/connectors',
      configured: false,
      fields: [{ env: 'SLACK_MCP_XOXB_TOKEN', label: 'Bot token (xoxb-...)', secret: true }],
    },
    {
      id: 'discord',
      category: 'Messaging',
      provider: 'Discord',
      claude_ai_connector: false,
      claude_ai_link: null,
      configured: true,
      fields: [
        { env: 'DISCORD_BOT_NAME', label: 'Bot name', secret: false },
        { env: 'DISCORD_TOKEN', label: 'Bot token', secret: true },
      ],
    },
  ],
}

// HUN-68: GET /api/accounts and /api/workspaces shapes (3 Claude, 1 Codex, 1 detected, 1 missing).
const acct = (id, provider, label, folder, status, workspaces = []) => ({
  id, provider, label, folder, status, config_dir_env: null, workspaces,
})
export const accountList = [
  acct(1, 'claude', 'Claude default', '/home/o/.claude', 'confirmed', ['work']),
  acct(2, 'claude', 'Claude personal', '/home/o/.claude-personal', 'confirmed', []),
  acct(3, 'claude', 'Claude gone', '/home/o/.claude-gone', 'missing'),
  acct(4, 'codex', 'Codex', '/home/o/.codex', 'confirmed'),
  acct(5, 'claude', '', '/home/o/.claude-new', 'detected'),
]
export const accountsByAccount = { by: 'account', accounts: accountList }
export const accountsByProvider = {
  by: 'provider',
  providers: {
    claude: accountList.filter((a) => a.provider === 'claude'),
    codex: accountList.filter((a) => a.provider === 'codex'),
  },
}
// HUN-116: /api/accounts `status_line` (shape from the status-line data task). "Now" in tests: 2026-10-29T10:00:00Z.
export const statusLine = (over = {}) => ({
  email: null, plan: null, organization: null, last_model: null, last_active_utc: null,
  tokens_today: 0, tokens_7d: 0, limits: null, ...over,
})
const win = (used_percentage, resets_at, stale = false) => ({ used_percentage, resets_at, stale })
const withStatus = (a, status_line) => ({ ...a, status_line })
const statusAccounts = [
  withStatus(acct(1, 'claude', 'Claude default', '/home/o/.claude', 'confirmed', ['work']), statusLine({
    email: 'a@b.c', plan: 'stripe_subscription', organization: 'Acme Org', last_model: 'claude-opus-5-5',
    last_active_utc: '2026-10-29T08:00:00.000000Z', tokens_today: 1234, tokens_7d: 56789,
    limits: { five_hour: win(42.5, '2026-10-29T11:20:00Z'), seven_day: win(75, '2026-11-01T14:00:00Z'), written_at: '2026-10-29T09:55:00Z', stale: false },
  })),
  withStatus(acct(2, 'claude', 'Claude personal', '/home/o/.claude-personal', 'confirmed'), statusLine({
    email: 'me@home.test', last_model: 'claude-sonnet-5-5', last_active_utc: '2026-10-29T09:59:30Z', tokens_today: 10, tokens_7d: 20,
    limits: { five_hour: win(92, '2026-10-29T10:30:00Z'), seven_day: win(10, '2026-11-02T10:00:00Z'), written_at: '2026-10-29T09:55:00Z', stale: false },
  })),
  withStatus(acct(3, 'claude', 'Claude bare', '/home/o/.claude-bare', 'confirmed'), statusLine()),
  withStatus(acct(4, 'codex', 'Codex', '/home/o/.codex', 'confirmed'), statusLine({ tokens_today: 5, tokens_7d: 6 })),
  withStatus(acct(6, 'claude', 'Claude old', '/home/o/.claude-old', 'confirmed'), statusLine({
    limits: { five_hour: win(88, '2026-10-29T09:00:00Z', true), seven_day: win(null, null), written_at: '2026-10-29T08:00:00Z', stale: true },
  })),
  withStatus(acct(7, 'claude', 'Claude skew', '/home/o/.claude-skew', 'confirmed'), statusLine({
    limits: { five_hour: win(30, '2026-10-29T09:59:00Z'), seven_day: null, written_at: '2026-10-29T09:50:00Z', stale: false },
  })),
]
export const accountsStatus = { by: 'account', accounts: statusAccounts }
export const accountsStatusByProvider = {
  by: 'provider',
  providers: {
    claude: statusAccounts.filter((a) => a.provider === 'claude'),
    codex: statusAccounts.filter((a) => a.provider === 'codex'),
  },
}
export const workspaceList = {
  workspaces: [
    { id: 1, name: 'orphan', is_orphan: true },
    { id: 2, name: 'work', is_orphan: false },
    { id: 3, name: 'personal', is_orphan: false },
  ],
}
// HUN-69: Workspaces page shapes (GET /api/workspaces with repos, GET /api/connectors with workspace_connectors).
const ws = (id, name, extra = {}) => ({ id, name, color: null, icon: null, description: null, email: null, is_orphan: false, repos: [], ...extra })
export const workspacesFull = {
  workspaces: [
    ws(1, 'orphan', { is_orphan: true }),
    ws(2, 'company', { color: '#0b5fd6', icon: 'C', email: 'me@company.test', description: 'Day job', repos: ['/work/company', '/work/company-web'] }),
    ws(3, 'side'),
  ],
}
export const connectorsFull = {
  ...connectors,
  workspace_connectors: [
    { id: 'c1a2b3c4', alias: 'company-slack', provider: 'slack', workspace: 'company' },
    { id: 'discord', alias: 'discord', provider: 'discord', workspace: 'orphan' },
    { id: 'slack', alias: 'slack', provider: 'slack', workspace: 'orphan' },
  ],
}
export const accountsFull = {
  by: 'account',
  accounts: [
    acct(1, 'claude', 'Claude company', '/home/o/.claude', 'confirmed', ['company']),
    acct(2, 'claude', 'Claude personal', '/home/o/.claude-personal', 'confirmed', []),
    acct(4, 'codex', 'Codex', '/home/o/.codex', 'confirmed'),
  ],
}
export const legacyOne = { legacy: [{ id: 'slack', keychain: true, claude: true, foreign: false }] }
/** Overrides that give the Workspaces page its full dataset. */
export const workspaceOverrides = (extra = {}) => ({
  workspaces: workspacesFull,
  connectors: connectorsFull,
  accounts: accountsFull,
  ...extra,
})

// HUN-70: Usage filter options (UsageView tests pass these as overrides).
export const usageWorkspaces = {
  workspaces: [
    { id: 'orphan', name: 'orphan', is_orphan: true, repos: [] },
    { id: 'w1', name: 'Acme', is_orphan: false, repos: ['/work/acme'] },
    { id: 'w2', name: 'Empty', is_orphan: false, repos: [] },
  ],
}
export const usageAccounts = {
  accounts: [
    { id: 1, provider: 'claude', label: 'Claude company', status: 'confirmed' },
    { id: 2, provider: 'claude', label: 'Claude detected', status: 'detected' },
    { id: 3, provider: 'codex', label: 'Codex', status: 'confirmed' },
  ],
}

const firstRunStep = (id, done, hint) => ({ id, done, hint })
/** GET /api/first-run on a fresh home: all four steps not done. */
export const firstRun = {
  steps: [
    firstRunStep('first_ingest', false, 'easy-personal ingest'),
    firstRunStep('ingest_timer', false, 'easy-personal schedule install'),
    firstRunStep('accounts_confirmed', false, 'Open Agents and confirm an account'),
    firstRunStep('first_workspace', false, 'Open Workspaces and create one'),
  ],
}

// HUN-222: shaped like HUN-221's GET /api/reports and GET /api/reports/{id}.
export const reportList = {
  reports: [
    { id: 2, saved_utc: '2026-11-05T01:40:00Z', workspace: null, account: null, fired_count: 1, summary_first_line: 'Token use rose 218% from more sessions, not bigger ones.' },
    { id: 1, saved_utc: '2026-10-29T08:00:00Z', workspace: 'Acme Co', account: null, fired_count: 0, summary_first_line: 'All clear for Acme.' },
  ],
}
const fired = (measured, threshold, hit = {}) => ({ state: 'fired', measured, threshold, fired: true, ...hit })
const clear = (measured, threshold) => ({ state: 'clear', measured, threshold, fired: false })
// HUN-224 (HUN-223 shape): a rule that fired at save time keeps its full warning hit in `before`.
export const jumpHit = {
  rule_id: 'tokens_jump', label: 'aware', priority: 2, measured: 2.18, threshold: 0.5, window_days: 7, title: 'Token use jumped',
  why: 'A sudden rise is easy to miss.', fix: 'Decide if that pace is intended.', diagnosis: 'more_sessions', cache_read_share: 0.9691,
  summary: 'Token use rose 218% in the last 7 days against the 7 days before; target 50% or less',
  steps: ['The rise comes from more sessions (81 → 396), not bigger ones.', 'Biggest rise: alpha. Decide if that pace is intended.'],
  causes: [
    { kind: 'project', name: 'alpha', new: false, text: 'alpha: 476.4k → 443.1M tokens, 2 → 11 sessions' },
    { kind: 'project', name: 'fresh-repo', new: true, text: 'fresh-repo: 0 → 12.5M tokens, 0 → 3 sessions' },
  ],
}
export const hugeHit = {
  rule_id: 'session_huge_no_compact', label: 'improve', priority: 3, measured: 212345, threshold: 150000, window_days: 7, title: 'Sessions grow too large',
  why: 'Long sessions re-read a large context every turn.', fix: 'Compact earlier.', steps: ['Start a new session per task.'],
  summary: 'One session reached 212,345 context tokens; target 150,000 or less',
}
export const reportOne = {
  id: 2,
  saved_utc: '2026-11-05T01:40:00Z',
  server_version: '0.4.0',
  workspace: null,
  account: null,
  summary: 'Token use rose 218% from more sessions, not bigger ones.\nUse <b>smaller</b> sessions.',
  fixes: [{ text: 'Start a new session per task.', tool: 'session_outliers', number: 645301 }, { text: 'Compact earlier.' }],
  as_of_utc: '2026-11-05T01:40:00Z',
  now_as_of_utc: '2026-11-05T09:00:00Z',
  rules: [
    { rule_id: 'cache_hit_low', title: 'Low cache reuse', before: fired(0.31, 0.5, warnings.hits[0]), now: clear(0.4, 0.5) },
    { rule_id: 'context_index_stale', title: 'Code index is out of date', before: { state: 'abstained', reason: 'easy-context is down' }, now: { state: 'abstained', reason: 'easy-context is down' } },
    { rule_id: 'session_huge_no_compact', title: 'Sessions grow too large', before: fired(212345, 150000, hugeHit), now: clear(98000, 150000) },
    { rule_id: 'tokens_jump', title: 'Token use jumped', before: fired(2.18, 0.5, jumpHit), now: fired(2.231, 0.5) },
    { rule_id: 'tool_errors_high', title: 'Many tool calls fail', before: clear(0.02, 0.1), now: { state: 'not_measured', reason: 'not measured now' } },
    { rule_id: 'top_project_share', title: 'One project uses most of your tokens', before: clear(0.238, 0.8), now: clear(0.237, 0.8) },
  ],
}
// A report saved before HUN-223: a fired rule's `before` has label, priority, why, fix and window_days from the rule config; no steps, title or summary.
export const reportOld = {
  ...reportOne,
  rules: [
    { rule_id: 'tokens_jump', title: 'Token use jumped', before: fired(2.18, 0.5, { label: 'aware', priority: 3, why: 'A sudden rise is easy to miss.', fix: 'Check which project drove the rise.', window_days: 7 }), now: clear(0.4, 0.5) },
    { rule_id: 'cache_hit_low', title: 'Low cache reuse', before: clear(0.969, 0.5), now: clear(0.971, 0.5) },
  ],
}

// HUN-239: GET /api/kit/workspaces (shape of tasks/TASK_GUIDE_HUN-238.md).
export const workspaceKit = {
  workspaces: [
    {
      name: 'acme',
      color: '#0b5fd6',
      repos: 3,
      verifier: { status: 'ok', repos_scored: 2, repos_total: 3, mean: 70.0, lowest: { project: 'api', value: 60.0 }, newest_utc: '2026-11-04T12:00:00.000000Z' },
      ui: { status: 'ok', sessions: 2, calls: 4, last_utc: '2026-11-06T12:00:00.000000Z' },
    },
    {
      name: 'beta',
      color: null,
      repos: 1,
      verifier: { status: 'no data', repos_scored: 0, repos_total: 1, mean: null, lowest: null, newest_utc: null },
      ui: { status: 'not used', sessions: 0, calls: 0, last_utc: null },
    },
  ],
  ui_checks: { status: 'ok', sessions: 3, passed: 2, failed: 1, other: 0, actions: 9, first_utc: '2026-11-01T10:00:00.000000Z', last_utc: '2026-11-03T10:00:00.000000Z' },
}

// HUN-241: GET /api/kit/reports (shape of tasks/TASK_GUIDE_HUN-240.md). Same workspace names as `workspaceKit`.
export const kitReports = {
  workspaces: [
    {
      name: 'acme',
      folders: [
        { repo: 'app', repo_no: 0, folder: 'reports', files: 12, files_capped: false, easy_ui_sessions: 3, newest_utc: '2026-11-05T12:00:00.000000Z' },
        { repo: 'app', repo_no: 0, folder: 'smoke-reports', files: 1, files_capped: false, easy_ui_sessions: 0, newest_utc: '2026-11-04T12:00:00.000000Z' },
      ],
    },
    { name: 'beta', folders: [] },
  ],
}

// HUN-243: GET /api/kit/report-files (shape of tasks/TASK_GUIDE_HUN-242.md). mtime_utc is null for a time the server cannot represent.
export const kitReportFiles = {
  files: [
    { path: 'score.html', size: 12288, mtime_utc: '2026-11-05T12:00:00.000000Z', openable: true },
    { path: 'sub/notes.md', size: 300, mtime_utc: '2026-11-04T12:00:00.000000Z', openable: true },
    { path: 'data.bin', size: 2097152, mtime_utc: null, openable: false },
  ],
  truncated: false,
}

// The route's flows (PRD FR-117): the page holds no copy of them, so tests feed them from here.
const kitStep = (id, name, parts, agents, stages, skills) => ({
  id, name, parts, agents, signals: { stages, skills, agents: agents.filter((a) => a !== 'Supervisor'), tools: [], commands: [] },
})
const plainStep = (id, name, agents, signals) => ({ id, name, parts: [], agents, signals: { stages: [], skills: [], agents, tools: [], commands: [], ...signals } })
export const workflow = {
  flows: [
    {
      id: 'easy-kit',
      name: 'Easy kit',
      steps: [
        kitStep('0', 'Stage 0 · Define', ['Requirements', 'Grilling', 'Direction'], ['Supervisor'], ['0.5'], ['brainstorming', 'ideate']),
        kitStep('1', 'Stage 1 · Set up', ['Environment', 'Agent team'], ['Supervisor', 'common-infrastructure'], ['1', '1.5'], ['git-guardrails-claude-code', 'map-codebase', 'craft-agent']),
        kitStep('2', 'Stage 2 · Plan', [], ['Supervisor'], ['2'], ['grill-with-docs', 'to-issues']),
        kitStep('3', 'Stage 3 · Execute', [], ['common-infrastructure', 'backend-developer', 'frontend-developer'], ['3'], ['tdd', 'bugfix', 'diagnose', 'craft-spawn-prompt', 'migration-safety']),
        kitStep('4', 'Stage 4 · Review', [], ['Supervisor', 'qa-expert'], ['4'], ['code-review', 'security-review', 'blast-radius', 'html-report']),
        kitStep('5', 'Stage 5 · Integrate', [], ['qa-expert', 'Supervisor'], ['5'], ['verify', 'ship', 'delivery-report']),
      ],
      gates: [
        { after: '2', before: '3', text: 'No TASK_GUIDE, no Stage 3' },
        { after: '3', before: '4', text: 'Ready for Review starts the reviews' },
        { after: '4', before: '5', text: 'Reviews before verify' },
        { after: '5', before: null, text: 'Verify passes before merge' },
      ],
    },
    {
      id: 'plain',
      name: 'Plain prompts (no kit)',
      steps: [
        plainStep('understand', 'Understand', ['Explore'], { tools: ['Read', 'Grep', 'Glob', 'WebSearch', 'WebFetch'] }),
        plainStep('plan', 'Plan', ['Plan'], { tools: ['EnterPlanMode', 'ExitPlanMode', 'TodoWrite'] }),
        plainStep('change', 'Change', [], { tools: ['Edit', 'Write', 'MultiEdit', 'NotebookEdit'] }),
        plainStep('check', 'Check', [], { commands: ['cargo', 'npm', 'npx', 'pnpm', 'yarn', 'pytest', 'python', 'python3', 'go', 'make', 'uv', 'jest', 'vitest'] }),
        plainStep('ship', 'Ship', [], { commands: ['git', 'gh'] }),
      ],
      gates: [],
    },
  ],
  projects: {},
}
// T109 (FR-119): one own flow, in the full shape the route serves it.
const ownStep = (id, name, signals = {}) => ({ id, name, parts: [], agents: [], signals: { stages: [], skills: [], agents: [], tools: [], commands: [], ...signals } })
export const ownFlow = {
  id: 'my-flow',
  name: 'My flow',
  steps: [
    { ...ownStep('1', 'Think', { tools: ['Read', 'Grep'] }), parts: ['Read', 'Ask'], agents: ['Explore'] },
    ownStep('2', 'Do', { commands: ['cargo'] }),
  ],
  gates: [{ after: '1', before: '2', text: 'Agree first, then do' }],
}

// T092: GET /api/agent-run, as `rust/crates/app/src/agent_routes.rs` answers it; `last` is the outcome record of the run before.
export const agentRunOff = { enabled: false, account: null, claude_found: true, running: false, started: null, last: null }
export const agentRunOn = (over = {}) => ({
  enabled: true, account: { id: '2', label: 'Claude personal', status: 'confirmed' }, claude_found: true, running: false, started: null, last: null, ...over,
})
export const agentLast = (outcome, report_id = null) => ({
  job: 'investigate', started: '2026-11-17T03:00:00Z', ended: '2026-11-17T03:04:10Z', outcome, report_id,
})
/** An agent-run route answer that is an error: the body holds markup, which the page must never draw. */
export const agentRunError = (status) => ({ status, body: { error: '<script>window.__pwned = 1</script><b>server text</b>' } })

export function fakeFetch(overrides = {}) {
  const calls = []
  const fn = async (url, init = {}) => {
    calls.push({ url: String(url), init })
    const u = new URL(String(url), 'http://127.0.0.1')
    const path = u.pathname
    let body
    if (path === '/api/usage/summary') body = overrides.summary ?? summary
    else if (path === '/api/usage/breakdown' && u.searchParams.has('until'))
      body = overrides.previousDay ?? previousDay
    else if (path === '/api/usage/breakdown') body = (overrides.breakdowns ?? breakdowns)[u.searchParams.get('by')]
    else if (path === '/api/usage/outliers') body = overrides.outliers ?? outliers
    else if (path === '/api/usage/sessions') body = overrides.sessions ?? sessions
    else if (path === '/api/warnings') body = overrides.warnings ?? warnings
    else if (path === '/api/reports') body = overrides.reports ?? { reports: [] }
    else if (path.startsWith('/api/reports/')) {
      const found = overrides.report ?? reportOne
      if (found === 404) return { ok: false, status: 404, json: async () => ({ error: 'no such report' }) }
      body = found
    } else if (path === '/api/plan') body = overrides.plan ?? plan
    else if (path === '/api/kit') body = overrides.kit ?? kit
    else if (path === '/api/kit/workflow') body = overrides.workflow ?? workflow
    else if (path === '/api/kit/flow-names') body = overrides.flowNames // T167: no names given: 404, the editor keeps the flows' values
    else if (path.startsWith('/api/kit/flows/') || path === '/api/kit/flow-projects') {
      // `overrides.flowWrite(method, path, body)`: the new GET body, or `{status, body}` for a refusal. Absent: 404.
      const answer = overrides.flowWrite?.(init.method, path, init.body ? JSON.parse(init.body) : undefined)
      if (answer?.status) return { ok: false, status: answer.status, json: async () => answer.body }
      body = answer
    }
    else if (path === '/api/board') body = overrides.board // no board given: 404, as before
    else if (path === '/api/kit/workspaces') body = overrides.workspaceKit ?? workspaceKit
    else if (path === '/api/kit/report-files') {
      const given = overrides.kitReportFiles
      if (typeof given === 'number') return { ok: false, status: given, json: async () => ({}) }
      body = given ?? kitReportFiles
    } else if (path === '/api/kit/report-file') {
      const given = overrides.kitReportFile
      if (typeof given === 'number') return { ok: false, status: given, json: async () => ({}) }
      return { ok: true, status: 200, headers: { get: (h) => (h.toLowerCase() === 'content-type' ? 'text/html; charset=utf-8' : null) }, arrayBuffer: async () => new TextEncoder().encode('<h1>report</h1>').buffer }
    } else if (path === '/api/kit/reports') body = overrides.kitReports ?? kitReports
    else if (path === '/api/agent-run' || path.startsWith('/api/agent-run/')) {
      // `overrides.agentRun`: a GET answer, or `(method, path, body) => answer` (an answer is a body, or `agentRunError(status)`). Absent: 404.
      const given = overrides.agentRun
      const answer = typeof given === 'function' ? given(init.method ?? 'GET', path, init.body ? JSON.parse(init.body) : undefined) : init.method ? undefined : given
      if (answer?.status) return { ok: answer.status < 400, status: answer.status, json: async () => answer.body }
      body = answer
    } else if (path === '/api/first-run') body = overrides.firstRun ?? firstRun
    else if (path === '/api/accounts' && !init.method)
      body = (u.searchParams.get('by') === 'provider' ? overrides.accountsByProvider : overrides.accounts) ?? (u.searchParams.get('by') === 'provider' ? accountsByProvider : accountsByAccount)
    else if (path === '/api/workspaces' && !init.method) body = overrides.workspaces ?? workspaceList
    else if (path === '/api/workspaces/unassigned' && !init.method) body = overrides.unassigned ?? { repos: [] }
    else if (path === '/api/connectors/legacy' && !init.method) body = overrides.legacy ?? { legacy: [] }
    else if (path === '/api/connectors' && !init.method) body = overrides.connectors ?? connectors
    if (overrides.status) return { ok: false, status: overrides.status, json: async () => ({ error: 'forbidden' }) }
    if (body === undefined) return { ok: false, status: 404, json: async () => ({}) }
    return { ok: true, status: 200, json: async () => body }
  }
  fn.calls = calls
  return fn
}

// T112 (FR-122): a Live session with a Stop-hook hold (`pending_reply`), the snapshot around sessions, and the hold itself.
export const replyHold = (over = {}) => ({ id: 'r1', until: Date.now() / 1000 + 80, marked: false, last: 'Waiting on you for the next step.', ...over })
export const holdSession = (id, over = {}) => ({
  session_id: id,
  account: 'Claude work',
  project: 'alpha',
  last_ts: new Date().toISOString(),
  tool_calls: 0,
  tokens_in: 0,
  tokens_out: 0,
  cost_usd: 0,
  pending_reply: replyHold(),
  ...over,
})
export const snapshotOf = (sessions) => ({ active_window_s: 300, last_id: 0, sessions })
