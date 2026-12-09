# TASK_REVIEW — T179: UX fixes 4 — one look for actions, sections and filters

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158), `env -i`, `PATH=<fake bin>:/usr/bin:/bin`, a fake
> `easy-brain`, `easy-note`, `claude`, `systemctl` and `crontab` in that fake bin. Never run the installed `easy-brain`. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T179.md`. "Supervisor's test-first steps", "Supervisor's real run" and "Supervisor's UX check" are by the
> Supervisor (who wrote the code); the rest is filled by the reviewer (fresh context).

---

## Supervisor's test-first steps

- Baseline: `main` `b6469996` (T178 merged), branch `T179` from it; board row `3f3bde4f`.
- `e0f3f1a9` (tests only): new `web/src/oneLook.test.jsx` (UX-13 ×4, UX-14 ×3, UX-24 ×1, UX-32 ×2) and changed tests in
  `BoardView.test.jsx` (UX-23 ×3 new, label pins), `CopyCommand.test.jsx` (UX-32 label), `ChangesView.test.jsx` (UX-24 label).
  Run before any code (`npx vitest run` on the four files): every new test failed; all BoardView tests failed (they wait for the
  `Project` label), the CopyCommand and ChangesView tests that use the new label failed.
- `9239e624` (code): `app.css`, `LiveView.jsx`, `WorkspacesView.jsx`, `AgentsView.jsx`, `Timeline.jsx`, `SavedReports.jsx`,
  `CopyCommand.jsx`, `ChangesView.jsx`, `BoardView.jsx`. Same commit: one more pin in `BoardView.test.jsx` (the AMBIGUOUS reason is now
  said once above the columns, like NO_REPO).
- Verification Command on `9239e624`: `npm test` `Test Files  66 passed (66)`, `Tests  2402 passed (2402)`; `npm run build` built (only
  the usual chunk-size warning).
- `python3 scripts/lane_check.py tasks/TASK_GUIDE_T179.md main...HEAD`: `lane: C2, 13 files, 259 lines, FITS`.

Pinned texts changed on purpose:
- `BoardView.test.jsx`: label `project` → `Project` (10 places); column `Closed (will not do)` → `Closed, will not do`; "the reason is
  visible text on its cards" → said once on the page, not in a card, and is each Run button's description; orphan-only and AMBIGUOUS
  tests: the reason once on the page.
- `CopyCommand.test.jsx`: the command select's label `Command` → `Copy a Claude command` (the old title is now the label).
- `ChangesView.test.jsx`: the picker's label `Repository` → `Project` (6 places).

Files outside the guide's predicted list: `Timeline.jsx` (the Usage "Session timeline" section lives there), `CopyCommand.jsx` (the
Workspaces card's two-label select lives there). Predicted but not changed: `NewSession.jsx`, `WarningsPlanView.jsx`, `MemoryView.jsx`
(already "Project" with the `.field` look), `PastSessions.jsx` (already "Project"; its look comes from `.board-filter` in `app.css`).
Nothing on the must-not-touch list changed (`rust/`, `src/`, `BrainView.jsx`, `brain.css`, `JobsView.jsx`, `FlowEditor.jsx`, settings,
hooks, skills).

Choices the reviewer should check:
- **UX-13**: `.solid` is now global (`main button.solid:not(:disabled), main.first-run button.solid`), the same filled accent rule First run,
  Workflow and Jobs had. The four named main actions use it: Live **New session**, **+ Add workspace**, Agents **Create**, the workspace form
  **Save**. A disabled `.solid` keeps the plain disabled look (Create before a name is typed), as Workflow and Jobs had. Other `.primary`
  buttons (Run, Send, Choose, …) are not a screen's main action and stay as they are.
- **UX-14**: Usage "Session timeline" and Warnings "Saved reports" are now `.card` sections; `.card > .card-head > h2` gets the card heading
  size, so "Outlier sessions" matches its neighbours. The KPI tiles and Warnings' "Not checked" fold are not headed sections and stay.
- **UX-23**: one project open → every card has the same reason, so it is one muted line above the columns (`#board-run-reason`), and each
  disabled Run points to it with `aria-describedby`; app sessions off → only the off line, no card reason. All projects → each card keeps its
  own reason (they differ by project). The Done toggle keeps `button`, `aria-expanded` and the chevron but loses its box: no border, no
  padding, the heading's font; 44 px tall only under 40rem. The kit's status name stays `Closed (will not do)`; only the shown name is
  `Closed, will not do`.
- **UX-24**: `.board-filter` (Board, Live list and Live Past filters) now has the `.field` label look (sans, `--fs-cell`,
  `--color-secondary`), as Memory and Changes. Board's label `project` and Changes' `Repository` say `Project`.
- **UX-32**: the Workspaces card's command select has one label, `Copy a Claude command` (the old title); the card's main button is New
  session (`.primary`), or Open when there is no New session. `.solid` stays for the page's one main action (+ Add workspace).

## Supervisor's real run (2026-12-09, built pages of `b6469996` (before) and `9239e624` (after))

Rig `/tmp/claude-1000/s/058393721999/scratchpad/t179rig/` (`start.sh`, `shot.sh`, `shoot.mjs`, `build.sh`): T167's debug
`easy-personal-rs` copied into the rig, `serve --no-ingest --static-dir <built page>` under `env -i PATH=<tmp>/bin:/usr/bin:/bin
HOME=<tmp>/fake-home EASY_PERSONAL_HOME=<tmp>/home EASY_PERSONAL_AGENT_ROOT=<tmp>/agents` plus temp `EASY_MEMORY_HOME`,
`XDG_CONFIG_HOME`; fake `easy-brain`, `easy-note`, `claude`, `systemctl`, `crontab` (each `exit 1`). Filled data, all made up: a copy of
`rust/parity/store-v11.sqlite` with its project moved to a temp repo `alpha` holding a `PROJECT_KANBAN.md` (3 Todo, 1 In Progress,
2 Done, 1 Closed), and one workspace `acme` with two temp repos. App sessions off (no agent run account). Headless Chrome on CDP port
19333 opens each tab at 1280x900 and 375x812 (full-page shots); the server is stopped by PID after. The installed `easy-brain` was never run.

Pictures: `.../t179rig/before/`, `.../t179rig/after/` (`<tab>-<width>.png`). Not in the repo.

| Check | Before | After |
|---|---|---|
| `scrollWidth` at 375 / 1280 | 375 / 1280 on all 10 shots | 375 / 1280 on all 10 shots |
| Controls under 44 px at 375 (`main` buttons, selects, inputs, summaries, links) | none | none |
| UX-13 | + Add workspace, Save grey outline; Live New session green outline; Create grey | all four filled accent (`.solid`); Create plain while disabled |
| UX-14 | Session timeline and Saved reports bare headings; Outlier sessions heading larger | all in cards, one heading size |
| UX-23 | "Add this repo to a workspace to run it" under each of 4 Run buttons plus the off line; `Closed (will not do) (1)`; Done in a box | only the off line; `Closed, will not do (1)`; Done a header with a chevron |
| UX-24 | Board `project` mono, Changes `Repository`, Live Past mono | all `Project`, one sans label look |
| UX-32 | `Copy a Claude command` title + `Command` label; Open, New session plain | one label; New session marked main |

## Supervisor's UX check (`ux-evaluate`, pictures read with Read)

| # | Finding | Verdict | Evidence |
|---|---|---|---|
| UX-13 | Primary action buttons | pass | `after/workspaces-1280.png`, `after/live-past-1280.png`, `after/workspaces-add-workspace-375.png`, `after/agents-1280.png` |
| UX-14 | Section framing | pass | `after/usage-1280.png`, `after/warnings-and-plan-1280.png` |
| UX-23 | Board, filled | pass | `before/board-1280.png` vs `after/board-1280.png`, `after/board-375.png` |
| UX-24 | Filter labels | pass | `after/board-1280.png`, `after/changes-1280.png`, `after/live-past-1280.png` |
| UX-32 | Workspaces card | pass | `before/workspaces-1280.png` vs `after/workspaces-1280.png` |
| B-a..B-i | baseline checks | pass | one filled main button per screen, no sideways scroll, no target under 44 px at 375, existing tokens only |

### Cut list (seen while fixing, not fixed here)

- Agents with a listed account was not shot (the server lists no bare fake `~/.claude`, as in T178).
- The Board header toggle still takes `main button:hover`'s raised background on hover (the other headers have no hover).
- Other `.primary` buttons that start something (NewSession's Review/Start, Settings Choose) were not moved to `.solid`; the guide names
  four actions.
- Changes' `Project` picker lists repos, while its own notes still say "repository" (`ChangesView.jsx` filters line).

### Supervisor's code-review (`code-review` Skill, 2026-12-09, diff `main...1f0a1b60`, Risk Low: no security-review)

Scope: the 9 code files and `app.css` of `9239e624`, their tests, and the callers (`App.jsx` gives Live, Workspaces, Agents, Usage, Warnings,
Board, Changes their props; `Timeline` and `SavedReports` are used once each). Lane: `lane: C2, 13 files, 259 lines, FITS`. Entry points:
the eight tabs are reached from the nav (real run). Conditional reviewers: ux-evaluate (done above, pictures); security, performance,
migration, api: not activated (classes, texts and one page line; no request, no route); over-engineering: one new constant (`SHOWN`, one
entry) and one prop (`quiet`), no new module. Other `.solid` users (First run, Workflow, Jobs, flow and job editors) all sit in `main`, so
the wider rule changes none of them. Stale-reference sweep: no doc names the old `project`/`Repository` labels, the `Command` label or the
`Closed (will not do) (N)` header; PRD FR-037 and PROJECT_SPEC list the kit status `Closed (will not do)`, which is unchanged.

| # | Sev | File | Finding | Conf | Action |
|---|---|---|---|---|---|
| 1 | P3 | `PRD.md:140` (FR-038) | FR-038 says the columns are "named by those statuses (the kit's terms, not new ones)"; the Closed column now shows `Closed, will not do` (same words, a comma for the brackets, as the guide's AC3 asks) | 75 | left for the owner: a one-word FR note if wanted |
| 2 | P3 | `web/src/app.css` (`main button:hover`) | the Done header toggle still gets the raised hover background of every `main` button | 100 | left: cut list |
| 3 | P3 | `web/src/ChangesView.jsx` | the `Project` picker lists repos; the page's own notes still say "repository" | 75 | left: cut list |

No HTML report rendered (as T178: no recent task keeps one in `reports/`). 0 P0, 0 P1, 0 P2, 3 P3 (left).

## Auto decisions

Mode: auto

Tag `[admin]`, Risk Low: the Supervisor decides alone, each with its reason.

| # | Decision | How | Reason |
|---|---|---|---|
| 1 | Make `.solid` a page-wide rule (`main button.solid:not(:disabled)`) and put it on the four named main actions only | RULE | the guide's AC1 names `.solid` and the four actions; other `.primary` buttons are not a screen's main action |
| 2 | Board shows the Closed column as `Closed, will not do`; the kit status name stays | RULE | the guide's AC3 ("column names without double brackets"); FR-037 parsing unchanged; FR-038 note left to the owner (P3) |
| 3 | One project open: the Run reason is one page line; All projects: per card | SIMPLER OPTION | with one project every card has the same reason; in All projects the reasons differ |
| 4 | Workspaces card: New session is the main button (`.primary`), Open when there is no New session; `.solid` stays for + Add workspace | SIMPLER OPTION | one filled button per screen (guide UI table), one marked button per card (AC5) |
| 5 | Changes' picker label `Repository` → `Project` | RULE | the guide's AC4 ("one word, Project") |
| 6 | No HTML report kept in `reports/` | FACT | as T178 and recent tasks; findings are in this file |
| 7 | Real run on a copy of the parity store with made-up data, T167's server build | SIMPLER OPTION | the scan's seed scripts were gone; no server change in T179 |

Memory: `memory/learnings.md` — 2026-12-09 T179 entry (filled real-run rig from the parity store, `## Board` heading; a reason every card shares is said once)
