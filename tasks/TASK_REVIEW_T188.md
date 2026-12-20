# TASK_REVIEW — T188: Dashboard rebuild to the approved prototype

> Sibling of `tasks/TASK_GUIDE_T188.md`. Everything here is **filled by the reviewer at Stage
> 4/5** — it is deliberately NOT in the guide, because the implementing agent re-reads the guide on
> every turn and never fills these two sections.
>
> Consumers resolve each section **guide first, this file second** (`.claude/hooks/lib/guide_sections.py`):
> a legacy guide that still carries these sections inline keeps working unchanged, and a stray
> review file can never override an inline section.

---

<!-- Optional: the final report, only for a task run in auto mode (the user's `[auto]` or `[admin]` tag; with `[admin]`, the `Not done:` line names `merge (admin: after the auto verify pass)`,
`docs/claude-md/tracks.md` `## Auto mode`). To use it, copy the block below out of this comment, to this
place, and replace every <...>. Keep `Mode: auto` as its first line, exactly as written: T182's hook reads
it. Write it to this file before the run ends; the chat message is a copy, not the report. The same
block is the Supervisor's final chat message. It is not the `delivery-report` page and not
Evidence. A taste decision (what the user wants) also ends with the flag. Write `DEBATED` only when ≥2
Advocate `Agent` calls ran for that question, naming each Advocate's option. A decision with no Advocates is
labelled `RULE`, `FACT` or `SAFER OPTION`, never `DEBATED`. A decision flagged `⚠ decided for you` is a choice, and is never labelled `FACT`. A
safety action a rule requires (for example the backup before a delete) is `RULE` without the flag.
At Risk Medium or High, a `RULE:` counts only when it names a written rule (`path:line`,
`path § <heading>`, or `docs/claude-md/tracks.md` `### <section>`), and a `FACT:` needs a Citation
(`path:line "quoted text"`); without one it is a choice and must be `DEBATED`. Good: `2. backed up the CSV
— RULE: `docs/claude-md/tracks.md` `### Stops that stay``. Bad: `1. kept recurring.csv — RULE: Surgical Changes`.
`Memory:` records the diff-driven memory pass you run before you stop: each entry written, or `nothing new`.
After an auto verify pass the hook, never you, adds `Closed: row moved to Done <date> — …` and moves the row,
or adds `Paused: done not moved — <reason>`. It moves the row only when this block holds `Mode: auto`, a
numbered decision, `Checks:`, `Memory:`, the `Not done:` auto verify slot with its result, and `Not done:`
naming the merge — no `<...>` left (`docs/claude-md/tracks.md` `### Auto close-out`).
With `/verify (yours)`, your pass goes in the `verify` row below: Result `☑ pass`, Notes `/verify by the user, session <id>, commit <sha>`.

## Auto decisions

Mode: auto
1. <what was decided> — RULE: <the rule>
2. <what was decided> — FACT: <path>:<line> "<quoted text>"
3. <what was decided> — DEBATED: <option> (Advocate 1: <its proposal>; Advocate 2: <its proposal>) ⚠ decided for you — please review
4. <what was decided> — SAFER OPTION: <why> ⚠ decided for you — please review
Paused: <only when a stop that stays paused the task: which one, and why>
Checks: tests `<command>` — <result>; reviews <skill — result>; real run `<command>` — printed `<what it printed>` (auto-checked, not /verify)
Memory: <each entry the memory pass wrote, as `file — entry` | nothing new>
Not done: merge (yours); <auto verify: running (T182) | auto verify: <result> | /verify (yours), with [admin] only after the one retry also ended blocked>

-->

## Auto decisions

Mode: auto
1. Figures the prototype shows that no endpoint gives: the brain's total slots, the loop countdown and a window's last lines are left out (the header says "slots N in use", "loop every N min"); repo colors stay a client-side style; the prototype's "Today" period is added on the client as "Last 24 hours" — DEBATED: add Last 24 hours, leave the other three out (Advocate 1: leave all three out and leave Today out too, per FR-064 / AC 2; Advocate 2: leave the three out, add Today, fix AC 2 to Coverage row 61; Advocate 3: leave the three out, add Today on the client, AC 2 gains it) ⚠ decided for you — please review
2. Fixed the reviewer's P2-1 (Usage › Overview lost the "no plan limits" next step with *Open Agents*) and P3-2 ("last 1 days"), P3-7 (stale README Brain text) and the stale "Answer it below." — RULE: `skills/code-review/SKILL.md` § Severity Scale ("P2 | Code quality, maintainability, non-critical test gap | Recommended")
3. Left P3-3, P3-4, P3-5, P3-6 and the dead `Rail.jsx` exports for a follow-up — RULE: `skills/code-review/SKILL.md` § Severity Scale ("P3 | Style, minor improvement, documentation | Optional")
Checks: tests `cd web && npx vitest run` — 70 files, 2549 tests passed; build `npm run build` — built (existing chunk-size warning only); reviews Reviewer: T188 — PASS (0 P0, 0 P1, 1 P2 fixed, 6 P3), security-review — no findings (`reports/security-review_T188_20261220T130500.html`), code-review — see `reports/code-review_T188_20261220T133000.html`; real run `serve --no-ingest` on a temp HOME (`PATH=/usr/bin:/bin`, fake easy-brain) — 38 AFTER shots, every page and tab at 375 and 1280, scrollWidth = clientWidth on each (auto-checked, not /verify)
Memory: nothing new
Not done: merge (yours); auto verify: ☑ pass (session bc78a09a-3eb5-42d2-b40b-2cbb5cb0ac76, commit cbf6666a1b5e172c3a518edd53673e5c2e0059f7, log .claude/verify-runs/T188-cbf6666a1b5e.log)
Paused: auto-mode check failed — no test run in memory/event-trace/T188.jsonl — write /home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID with the task ID (minimal-track step 1): `mkdir -p /home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp/.claude/hooks/.state/active_task.d && printf '%s\n%s\n' "T188" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > /home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID`, then rerun the task's tests so the trace records them under the task, then stop [report a357e60acace]
Paused: done not moved — the verify result is not confirmed by its run record (the merge gate's rule); Gate 5: the tests row is not `☑ pass` with pasted output; Gate 6: the `UI: Visual regression` row is blank; Gate 6: the `UI: Design-system compliance` row is blank; Gate 6: the `UI: Responsiveness` row is blank; Gate 5: no test run in memory/event-trace/T188.jsonl

## Evidence

Reviewer: fresh-context reviewer, 2026-12-20, commit `1ac01d1cdd708202e2510f84c562ae97f82cf1b8` (branch T188), from the repo only.

**Verdict: PASS** (0 P0, 0 P1, 1 P2, 6 P3). Findings are listed after the Demonstration.

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | New: `web/src/UsageNow.test.jsx` (6), `web/src/TodayView.test.jsx`, `web/src/BrainCommands.test.jsx` (31), `web/src/HostedViews.test.jsx`; added cases in `App.test.jsx` (six pages, tabs, `?live=`, chips, widget order), `PastSessions.test.jsx`, `NewSessionSheet.test.jsx`, `TermPanel.test.jsx`, `MemoryView.test.jsx`, `UsageView.test.jsx` (Last 24 hours). Of the guide's 6 Success Criteria rows, 1, 2, 3, 5 have a test at the level named; row 4 (Today's *Open session →* opens Sessions with the row selected) is tested only as a callback (`TodayView.test.jsx:71-83`), not through `App` (see P3-5). Row 6 (screenshots) is the implementer's. |
| Verification command run | ☑ pass | `python3 scripts/agent_ws.py run -- bash -c 'cd web && npx vitest run'` -> `Test Files  70 passed (70)` / `Tests  2548 passed (2548)`; after the P2-1 fix on `cbf6666a`: `Test Files  70 passed (70)` / `Tests  2549 passed (2549)` (Supervisor, same command). Build: `npx vite build --outDir <my folder>/dist --emptyOutDir` (outDir moved so the built static folder of the worktree stays untouched) -> `✓ built in 281ms`, only the existing chunk-size warning (`index-*.js 646.44 kB`). `npm run build` itself was not run (it writes `src/easy_personal/dashboard/static` and a stamp). |
| Negative cases hold | ☑ pass | 10 one-line mutations, each `git diff --stat` = `1 file changed, 1 insertion(+), 1 deletion(-)`, each reverted with `git checkout -- <file>` (worktree afterwards: only `PRD.md`, `README.md` modified, which were already modified by someone else, see finding 7). Caught (7): M1 `TodayView.jsx` `q.state === 'open'` -> `!== 'zz'`: 4 failed; M3 `BrainView.jsx` `/answer` owner-only guard removed: 1 failed (`/answer refuses an owner-only question…`); M4 `/stop` running guard removed: 1 failed (`/stop of a window that is already stopped sends nothing`); M5 `period.js` `days: 1` -> `2`: 1 failed (`Last 24 hours … asks the same routes from one day back`); M7 `App.jsx` `openSession` no longer sets the wish: 1 failed (`T145 … opens Live with that session selected`); M9 `UsageNow.jsx` account choice no longer stored: 1 failed (`…is remembered`); M10 `App.jsx` 5 h chip opens Kit instead of Usage: 1 failed (`the chips open their pages`). **Survived (2 real):** M2 `UsageNow.jsx` `limitAccounts` without `a.status === 'confirmed'`: 6/6 pass (P3-4); M8 `App.jsx` Today tile *Start a session* opens Sessions without the blank sheet (`openApp({})` -> `show('sessions')`): 108/108 pass (P3-5). M6 (`startsWith` -> `includes` in `matching`) is an equivalent mutant (every command starts with `/`, the only `/` in a draft is at 0). |
| verify | ☑ pass | auto-run by hook, session bc78a09a-3eb5-42d2-b40b-2cbb5cb0ac76, commit cbf6666a1b5e172c3a518edd53673e5c2e0059f7, log .claude/verify-runs/T188-cbf6666a1b5e.log — pass; done not moved: Gate 5: the tests row is not `☑ pass` with pasted output; Gate 6: the `UI: Visual regression` row is blank; Gate 6: the `UI: Design-system compliance` row is blank; Gate 6: the `UI: Responsiveness` row is blank; Gate 5: no test run in memory/event-trace/T188.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Read in full: `App.jsx`, `UsageNow.jsx`, `TodayView.jsx`, `period.js`, `pages.css`, `BrainCommands.js`, `Hosted.jsx`, `test/pages.js`, the `useCommands` and chat-box code of `BrainView.jsx`; read the diff of `SessionPanel.jsx`, `LiveView.jsx`, `TermPanel.jsx`, `PastSessions.jsx`, `NewSessionSheet.jsx`, `UsageView.jsx`, `WatchView.jsx`, `MemoryView.jsx`, `StatusChips.jsx`, `Rail.jsx`, `SubAgents.jsx`, `sessions.css`, `hosted.css`. Skipped: the unchanged `nested`-only edits of 11 hosted views (5-line diffs), `Settings`/`Records` code of `BrainView.jsx`, `brain.css` detail. Callers checked: `WorkspaceKit.jsx` (reads `PERIODS`), `Rail.jsx` (now unused by the shell). |
| Full smoke suite still green (no regression) | ☑ pass | Same run as above: 70 files / 2548 tests, 0 failed (main's last review count was 66 / 2454). Deleted tests: 59 `it(` removed, 126 added (`git diff main...1ac01d1c -U0 -- '*.test.jsx'`). I checked the removed ones: nav-label/rail pins repointed through `test/pages.js` (`open(view)`, `viewIs(view)`), the BrainView CSS-layout pins of the old full-window first screen replaced by pins of the two-column layout (`BrainChat.test.jsx` criterion 6), `Brain: ON` text pins repointed to `● brain on`. The removed rail tests (`AC5 the rail shows its three cards`, `AC6 the rail asks for the chosen scope`, `on Watch the rail leaves out its Plan limits card`) have no equal: the rail no longer exists, and the scope pin lives on in the Usage tests (`AC3: Usage requests include workspace= and account=`). No `.skip`/`.todo` added. One scroll pin was relaxed (`scrolled` 3 -> 2 calls, no cards-area scroll) with its reason in the comment. |
| **Companion score (easy-verifier)** | ☑ N/A | Not run. |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | Read 16 shots of `docs/design/redesign-v2/shots/`: `after-today-{375,1280}`, `after-sessions-{375,1280}`, `after-sessions-past-1280`, `after-brain-375`, `after-brain-commands-1280`, `after-usage-overview-{375,1280}`, `after-kit-kit-health-375`, `after-kit-memory-1280`, `after-setup-accounts-1280`, `before-live-1280`. Layout follows the prototype's structure: sidebar = six pages, scope selects, `// usage now` box, family links; page title row with a tab pill group on the right (Usage, Kit, Setup) and Live/Past + *New session* (Sessions); Today = kicker, h1, line of counts, *Do this first* card, six tiles in 3x2 (1280) or one column (375); Brain = title row with state line + Pause, chat left, *Asks you* / *Windows* / *Ready tickets* right (stacked under the chat at 375). No horizontal scroll, no clipped text at either width. Cosmetic: at 1280 the top-bar scope text wraps in three lines on Usage and Kit (`after-usage-overview-1280`, `after-kit-memory-1280`); the `/` command list overlays the last lines of the log by design (`after-brain-commands-1280`); the *Effectiveness* table at 375 is a scroll box with a fade (as before). **Not shown by any shot:** an open session panel (the new detail tabs), the New session sheet, the widget with limit bars and the account picker (every shot has "No plan limits yet."), a terminal panel. I did not start a server or a browser. |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | `pages.css`, `sessions.css`, `hosted.css`: only `var(--…)` tokens, no color literal (`oneLook.test.jsx` is green in the full run). Radius/border as the guide asks (cards 8 px via `--radius`, 1 px border). |
| **UI: Responsiveness at target viewports** | ☑ pass | By screenshots only (see above): 375 shows the menu button + title + chips in two lines, tabs wrapping (`Fix plan` on a second row at 375), two columns stacked. CSS: `.sess-pane[hidden], .term-pane[hidden] { display: none }` (`sessions.css`) so the `hidden` attribute is not overridden by `display: flex`; the xterm box has a `ResizeObserver` (`TermPanel.jsx:109`) that fits again when its pane is shown. |

### Scope checks

- **No file under `src/`, `rust/`, `easy-personal-rs/` changed:** `git diff --stat main...1ac01d1c -- src rust easy-personal-rs web/src/api.js` printed nothing. Files outside `web/src` and `docs/design/redesign-v2`: only `tasks/TASK_GUIDE_T188.md`.
- **No new endpoint:** the set of `/api/…` strings in non-test `web/src` on `main` (79) and on the commit (80) differs by one line, `/api/usage/breakdown?`, which is the new `UsageNow.jsx:67` call to the existing `GET /api/usage/breakdown?by=day&since=<local midnight>&account=<id>` (same route and parameters `UsageView.jsx` already sends). New *reads* of existing routes: `/api/brain` from `TodayView.jsx:73`, `/api/accounts?by=account` from `UsageNow.jsx:92` and `Rail.jsx` `usePlanAccounts`, `/api/machine` and `/api/limits/history` from Usage › Overview. Commands that act go through the existing `runBrain`/`runBrainWindow`/`answerBrainQuestion`/`addBrainRequest` calls; no new `fetch` call site.
- **Text as HTML:** `grep dangerouslySetInnerHTML|innerHTML` in non-test `web/src` = none. Command output (`LocalItem`, `BrainView.jsx` ~line 700) renders `part.text` as React text in `<pre>`/`<p>`.
- **Confirm steps kept:** Stop / Force stop (`SessionPanel.jsx:101-170`, `stop` unchanged and drawn at the controls row), Steer bypass second confirm (`SessionPanel.jsx:~250`), `PendingAnswer` reused on Today (same component, `TodayView.jsx:120`), every acting `/` command goes through `offer(...)` -> `CommandAsk` -> `Ask` (`BrainView.jsx:2506-2530`, `718`): `/off` `/on`, `/chat`, `/notify`, `/stop` (careful, with `check` for a window that changed), `/start` (careful), `/send` (careful, shows the whole text), `/answer` (careful, `check` that the question is unchanged). `/clear` and `/help` are local; `/status`, `/next`, `/questions`, `/requests`, `/report`, `/restarts`, `/read` only show data (`/next` calls the existing `brainNext()`).

### Feature coverage: 48 rows traced to code, 16 more by their unchanged component (spread over Sessions, Brain, Usage, Kit, Setup, shell)

Row numbers are the table rows of `Coverage.dc.html` (row 1 = Session list). Each is reachable in its named home; the cite is the place that draws it.

| Row | Feature | Home | Code |
|-----|---------|------|------|
| 1, 15, 16 | Session list + filters; Past filters (kind, account, model, project); Resume / Fork / Continue folder | Sessions › Live / Past | `LiveView.jsx` `FilterBar`; `PastSessions.jsx:275` (Account, Model, client-side on the loaded pages), `:171` (Continue folder -> `NewSessionSheet` `continueProject`) |
| 2, 3 | All-session totals; tool calls newest first | Sessions strip | `LiveView.jsx:870` (*Show tool calls* -> `Feed`, `sort(b.id - a.id)`) |
| 4 | New session sheet | Sessions › New session | `LiveView.jsx:905`; Today tile via `openApp({})` (`App.jsx:385`) |
| 5, 6, 7, 8, 9 | Panel facts, Rename, Steer, Interrupt / Stop / Force stop with confirm, Context meter | Sessions › detail | `SessionPanel.jsx:501, 513, 101, 510` |
| 10 | Prompt cards | Today › Do this first; Sessions › detail | `TodayView.jsx:120`; `SessionPanel.jsx` `session-prompts` |
| 11 | Conversation, reply, file drop, hand back | Sessions › Conversation | `SessionPanel.jsx:574` (`Composer`, `ReplyBox.jsx:166`) |
| 12, 13, 14 | Terminal; Sub-agents; Changed files | Sessions › Terminal / Sub-agents / Changed files | `LiveView.jsx:999` `TermPanel` (tabs Terminal / Changed files); `SessionPanel.jsx:429-430` |
| 17, 18, 19, 20 | Asks you (+ Other answer); requests and `/requests`; Pause; `/chat start|stop` | Brain | `BrainView.jsx:2771, 2822, 2592` |
| 21, 22, 23 | Windows; `/report`; `/restarts` | Brain | `BrainView.jsx:2737, 2571, 2573` |
| 24, 25 | Machine graphs; Plan limits per account 24 h | Usage › Overview | `UsageView.jsx:367, 366` |
| 26 | Effectiveness | Kit › Kit health | `App.jsx:400` (`WatchView section="effectiveness"`) |
| 27, 28 | Board per project, filter, projects without a board file | Kit › Board | `App.jsx:393` |
| 29, 30 | Changes | Kit › Changes | `App.jsx:395` |
| 31 | Scheduled jobs | Setup › Scheduled jobs | `App.jsx:406` |
| 32, 33, 34 | Memory notes, selected note, easy-memory hit rate | Kit › Memory | `MemoryView.jsx:289` (`NoteList`, new), `:291` (`EasyMemoryPanel`) |
| 35 | Period 24 h / 7 d / 30 d / all | Usage | `period.js:1-6`, `UsageView.jsx:444` |
| 36, 37, 38 | Key figures with change vs previous, tokens by day, totals | Usage › Overview | `UsageView.jsx` `Overview` |
| 39, 40 | By model / project / tool / you and agents; outliers and timeline | Usage › Breakdown / Sessions | `UsageView.jsx:388, 460` |
| 41, 42 | Cache reuse, lowest model; next actions | Usage › KPIs, By model; Fix plan | `UsageView.jsx:381`; `App.jsx:392` (`WarningsPlanView`) |
| 43-47 | Fix list, not-checked, copy investigate, agent run, saved reports | Usage › Fix plan | `App.jsx:392` (view unchanged apart from `nested`) |
| 48 | Kit by workspace / project, easy-ui | Kit › Kit health | `App.jsx:399` |
| 49-51 | Workflow, new / copy / delete, editor | Kit › Workflow | `App.jsx:394` |
| 52-56 | Workspaces, repos, connectors, orphan, delete | Setup › Workspaces | `App.jsx:404` |
| 57-59 | Accounts | Setup › Accounts | `App.jsx:405` (screenshot `after-setup-accounts-1280`) |
| 60, 61, 62 | Get started; agent-run account; answer bridge | Setup | `App.jsx:403, 407` |
| 63 | Top bar chips, each a button | Top bar | `StatusChips.jsx:46`; `App.jsx` `onOpenLive/Usage/Setup`; test `the chips open their pages` |
| 64 | Workspace and account selects, family links | Sidebar | `App.jsx:440`, `FAMILY` |

Not traced one by one (their views were not touched beyond `nested`): rows 43-47, 49-59 rely on the unchanged component plus `HostedViews.test.jsx` (each hosted view: alone an h1, nested an h2). Row 25's empty-state action is **lost**, see P2-1.

### Real run by the reviewer

None. No server or browser was started; the screenshots are the implementer's, read as given. Tests, build (to my own folder), mutations and grep/diff checks above are real output.

## Demonstration

> Anchors what this task delivered to an observable before/after pair.

**BEFORE** (the guide's Demonstration, `main` at `18f14cb1`): 15 views in five collapsible groups, a right rail, opens on Usage; `docs/design/redesign-v2/shots/before-{usage,live,brain,kit}-{375,1280}.png`. I read `before-live-1280.png`: nav of 15 items under `// work`, `// usage`, `// kit`, `// connect`, `// system`; right rail with *Cache hit ratio*, *Next actions (0)*, *Plan limits*.

**AFTER** (reviewer, worktree `wt-T188` on `1ac01d1c`, 2026-12-20):

```
$ cd web && npx vitest run
 Test Files  70 passed (70)
      Tests  2548 passed (2548)
$ npx vite build --outDir <reviewer folder>/dist --emptyOutDir
✓ built in 281ms
$ git diff --stat main...1ac01d1c -- src rust easy-personal-rs web/src/api.js
(no output)
```

**DELTA**: the app opens on Today; the sidebar lists Today, Sessions, Brain, Usage, Kit, Setup (badges: waiting sessions, brain asks, first-run steps left), scope selects, the `// usage now` box and family links; Usage, Kit and Setup carry their tabs under the page title; the right rail is gone; Brain is two columns with `/` commands.

**WITNESS**: fresh-context reviewer, 2026-12-20, ran the vitest run, the build and all 10 mutations itself on `1ac01d1c`; `memory/event-trace/T188.jsonl` was not looked for.

---

## Review findings (code-review and security-review, by the reviewer)

Verdict: **PASS** on `1ac01d1cdd708202e2510f84c562ae97f82cf1b8`, 0 P0, 0 P1, 1 P2, 6 P3. Acceptance criteria: AC 1 (six pages, opens on Today, `?live=` opens Sessions) pass; AC 2 (tabs and the four periods) pass; AC 3 (widget, account menu remembered, family links) pass; AC 4 (Today) pass, with the wiring of the first tile untested through `App` (P3-5); AC 5 (Brain two columns, `/` commands) pass; AC 6 (64 rows) pass for the rows traced above, with one empty-state next step lost (P2-1); AC 7 (chips are buttons) pass; AC 8 (no `src/`/`rust/`/`easy-personal-rs`, no new endpoint) pass; AC 9 pass except that the open session panel, the New session sheet and the widget with bars have no screenshot (P3-6). The `code-review` and `security-review` skills were applied by hand against the diff.

| # | Sev | File:line | Finding |
|---|-----|-----------|---------|
| 1 | P2 | `web/src/WatchView.jsx:292-296`, `web/src/UsageView.jsx:321-340` (`PlanLimitsCard`) | The empty-state next step of the plan limits is lost. On `main`, the Watch view (`WatchView` `all`) shows, above the fold, `Empty action="Open Agents"` with "No plan limits yet. Add the status-line line on Agents." (T178 review P1-1, UX-07, pinned by `WatchView.test.jsx:216-218`). The app no longer mounts `WatchView` in that mode (`App.jsx:400` uses `section="effectiveness"`, where `limits` is `idle`), and the new `PlanLimitsCard` in Usage › Overview, and the sidebar widget (`UsageNow.jsx:163`), print only `NO_LIMITS`. Scenario: a new user with no status-line line opens Usage › Overview (the home that Coverage row 25 names): sees "No plan limits yet." and "Bars turn amber at 70%, red at 90%." with no button to Setup › Accounts and no hint what to add (`after-usage-overview-1280.png` shows this). The pin test still passes because it renders `WatchView` alone. Fix: one `Empty action="Open Agents" onAction={onOpenAgents}` in `PlanLimitsCard` (the prop is already passed to `UsageView`), and a test through `App`. |
| 2 | P3 | `web/src/WorkspaceKit.jsx:279` | With the new period `Last 24 hours` (`days: 1`), Kit › Kit health says "easy-ui use in the last 1 days (the period is set on Usage)". `UsageView.jsx:164` was fixed for `days === 1` ("24 hours"), this line was not. Also `Rail.jsx:38` and `WorkspaceKit.jsx:22` fall back to `PERIODS[0]`, which was the 7-day period and is now the 24-hour one (unreachable with a valid id, but a changed default). |
| 3 | P3 | `web/src/App.jsx:183, 385`; `web/src/TodayView.jsx:75-77` | The Brain badge in the sidebar is set only by `TodayView` (`onBrain` is the only `setBrain` caller). Scenario: the app opens on `/?live=<id>` (Sessions) and Today is never mounted, so the badge never shows although the brain has open questions; or the owner answers the last question on the Brain page and the badge stays "1" until Today is opened again. |
| 4 | P3 | `web/src/UsageNow.jsx:39-43`, `UsageNow.test.jsx:18` | Mutation M2 (drop the `status === 'confirmed'` condition of `limitAccounts`) leaves 6/6 tests green: the test named "a bare, a stale or a Codex account is not offered" has no ignored or unconfirmed Claude account with a fresh limit. An ignored account would then appear in the picker. The filter itself is right today. |
| 5 | P3 | `web/src/App.jsx:385` | Mutation M8 (Today's *Start a session* tile opens Sessions without the blank New session sheet) leaves 108/108 green: `TodayView.test.jsx` checks only that `onNewSession` is called, and there is no `App` test for it or for *Open session →* selecting the row (guide Success Criteria row 4 asks for an automated test of that flow; M7 on the same flow through `setWantedId` is caught only by the older T145 test). |
| 6 | P3 | `docs/design/redesign-v2/shots/` | Evidence gap for AC 9: the 48 shots are page-level; none shows an open session panel (facts, controls, detail tabs, context meter), a terminal panel with its new tabs, the New session sheet, or the `// usage now` widget with limit bars and the account menu. These are the most changed components (`SessionPanel.jsx` +322 lines, `TermPanel.jsx`) and the main part of AC 3. |
| 7 | P3 | worktree `PRD.md`, `README.md` | Process: the worktree holds uncommitted edits to `PRD.md` (new FR-162) and `README.md` (the six-page paragraph) that are not in `1ac01d1c` and are not in the guide's Files list; I did not make them. If they belong to the task they need a commit (they say what AC 2 says, including *Last 24 hours*); the README paragraph that follows still describes the old Brain first screen ("the open questions as cards above the box") and the old tab list. No commit message carries an `Outside the list:` line for them yet. |

Minor, not counted: the timeline item of an open question says "Answer it below." (`BrainView.jsx:411`) but the card is now in *Asks you* beside the chat (below it only on a phone); `Rail.jsx` default export, `NextActions` and `CacheCard` are no longer mounted anywhere (dead code kept with its tests); *Past* Account and Model filter only the pages already loaded (the route has no such query; said in the code comment `PastSessions.jsx` docblock).

Security-review (Risk High by the guide, no server change): no finding. All text from files, brain output and the live stream is React text; no `dangerouslySetInnerHTML`; `/send`, `/start`, `/stop`, `/answer`, `/off`, `/on`, `/chat`, `/notify` each need a click on a separate confirm step (the typed command alone sends nothing; a `/` line is never sent as a request, `BrainView.jsx` `send`); hidden (secret-looking) names stay hidden in the command output (`plain()`, `named()`), `windowOf` never matches a hidden name; `/answer` refuses a hidden or owner-only question; the answer check (`check`) compares the question hash seen at command time. No token, secret or owner data on the screenshots read (made-up `web-shop`, T9-T16, a `/tmp/.../T188-rig/h/.claude` account path). No new route, no write to `localStorage` beyond the existing scope key and the new `easy-personal-usage-now` account id (one account id string, same kind of data as `easy-personal-scope`).
