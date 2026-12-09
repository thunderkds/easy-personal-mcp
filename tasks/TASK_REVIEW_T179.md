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

---

## Review 1 (Reviewer: T179) on ebb8bb35

Startup reads: `PROJECT_SPEC.md`, `tasks/TASK_GUIDE_T179.md`, `tasks/TASK_REVIEW_T179.md`, `.claude/skills/code-review/SKILL.md`, `.claude/skills/ux-evaluate/SKILL.md` (`agents/qa-expert.md` and `.claude/agents/qa-expert.md` do not exist in this repo; the role text came from the spawn prompt).
Fresh context, from the repo only. The Supervisor's sections above were read as claims and re-checked; none was copied. Risk Low: no security-review.

## Evidence (Review 1, Reviewer: T179, on `ebb8bb35`)

| Check | Command (real) | Result |
|---|---|---|
| Verification Command | `python3 scripts/agent_ws.py run -- sh -c "cd web && npm test && npm run build"` | `Test Files  66 passed (66)`, `Tests  2402 passed (2402)`; build `✓ built in 209ms` (usual chunk-size warning only). Output goes to the git-ignored `src/easy_personal/dashboard/static/`; `git status` clean after |
| Lane check | `python3 scripts/lane_check.py tasks/TASK_GUIDE_T179.md main...ebb8bb35` | `lane: C2, 13 files, 259 lines, FITS` |
| Must-not-touch | `git diff --name-only main...ebb8bb35` filtered on `rust/`, `src/`, `BrainView`, `brain.css`, `JobsView`, `FlowEditor`, `.claude/`, `skills/` | no hit (grep exit 1). The 15 changed files: `PROJECT_KANBAN.md`, this file, 9 `web/src` code files, `app.css`, 4 test files (one new) |
| Pin-test pre-flight | grep of the changed texts/classes (`will not do`, `Repository`, `Command`, `Copy a Claude command`, `copy-command-title`, `solid`, `board-reason`, `Add this repo to a workspace`) over `web/src` (there is no `web/test/`) and the whole repo outside `node_modules`/`target`/`static` | only tests the diff already changes carry the old texts; the whole suite passes. Repo-wide hits are old task files (T131, HUN-245) = history. `.copy-command-title` is still used by `CopyCommand.jsx:149` ("Sign in to the new account"), so no orphan CSS |
| Entry points | real run, each tab clicked in the nav at 1280 and 375 | Live, Workspaces, Agents, Usage, Warnings and plan, Board, Changes, Memory all reached; also Workflow, Scheduled jobs, First run (they use `.solid`) |
| Startup-reads check | implementer = Supervisor (DDR-0011), no spawn | n/a |
| Stale-reference sweep | grep for the old wording | no doc outside task files names the old labels; PRD FR-038 wording = Supervisor's P3 #1, agreed |
| tests | ☑ pass | reviewed commit `ebb8bb35`, `(cd web && npm test && npm run build)`: `Test Files  66 passed (66)`, `Tests  2402 passed (2402)`, `✓ built in 209ms` (reviewer); Supervisor on `9239e624` and again on `76edb5f2`: `Test Files  66 passed (66)`, `Tests  2402 passed (2402)` |
| UI: Visual regression | ☑ pass | BEFORE (`b6469996`) / AFTER at 375 and 1280 (Supervisor `t179rig/before`, `after`; reviewer's own rig): only the main-action buttons, the two section frames, the Board reason line, column name and Done header, the filter labels and the Workspaces card changed |
| UI: Design-system compliance | ☑ pass | no new colour or token: `.solid` is the existing First run/Workflow/Jobs rule made page-wide; `.card`, `.primary`, `--fs-section`, `--fs-cell`, `--color-secondary` reused |
| UI: Responsiveness | ☑ pass | `scrollWidth` 375 on all 15 reviewer states and on the Supervisor's 10 shots at 375, 1280 at 1280; no changed control under 44 px at 375 (older ones, not in the diff: reviewer P3) |
| verify | ☑ pass | auto-run by hook, session 715a539b-7a17-411f-9ccd-03452caae990, commit 9eb028eb68698e05b7f131ee1afa26f3e1f4bc0a, log .claude/verify-runs/T179-9eb028eb6869.log — pass; done not moved: Gate 5: the tests row is not `☑ pass` with pasted output; Gate 5: no test run in memory/event-trace/T179.jsonl |

Real-run rig (new folder under the session scratchpad, removed at the end): `env -i`, temp `HOME`, temp `EASY_PERSONAL_HOME` / `EASY_MEMORY_HOME` / `XDG_CONFIG_HOME`, an empty `EASY_PERSONAL_AGENT_ROOT`, `PATH=<fake bin>:/usr/bin:/bin` with fake `easy-brain`, `easy-note`, `claude`, `systemctl`, `crontab` (each `exit 1`), `serve --no-ingest --static-dir <built page>`; a copy of `rust/parity/store-v11.sqlite` with its project moved to a temp git repo `alpha` that holds a made-up `PROJECT_KANBAN.md` (3 Todo, 1 In Progress, 2 Done, 1 Closed), a second made-up board, workspace `acme`. Server binary: a debug `easy-personal-rs` built by an earlier task (T167); T179 changes no Rust. "After" = the page built from `ebb8bb35` (the worktree); "before" = `web/` of `b6469996` taken with `git archive` and built in the rig. Headless Chrome on CDP port 19555, full-page images at 375x812 and 1280x900, each opened with Read. The installed `easy-brain` was never run; the server and Chrome were stopped by PID; the rig folder is removed, so the images are not kept.
States shot: agent run off, agent run on with the repo in a workspace, agent run on with the repo in no workspace (reason `Add this repo to a workspace to run it`), Board with one project and with All projects, Usage All time (filled), Agents with a confirmed account and a name typed.

### UX check (`ux-evaluate`, by hand, images read)

| # | Finding / row | Flow / state | Width | Verdict | Evidence (rig image) | Reason |
|---|---|---|---|---|---|---|
| UX-13 / AC1 | Main actions | Live, Workspaces, + Add workspace form, Agents (name typed) | 375 / 1280 | pass | `after/live-1280`, `after/workspaces-375`, `after/workspaces-add-375`, `after/agents-typed-*` | New session, + Add workspace, Save, Create (when enabled: computed background `rgb(60,245,168)`, before: transparent) are all the one filled accent; Create is plain while its name is empty (the disabled look, as Workflow/Jobs). Before: all four grey or outline |
| UX-14 / AC2 | Sections | Usage All time, Warnings | 375 / 1280 | pass | `after/usage-all-1280`, `after/warnings-saved-1280` vs `before-noref/warnings-saved-1280` | Session timeline, Saved reports, Outlier sessions are cards with the heading size of By day / Totals / By tool / Agent run. Before: bare "Saved reports" heading. Warnings' "Not checked" fold is a bordered fold, left as the Supervisor said |
| UX-23 / AC3 | Board | one project, repo in no workspace, agent run on | 375 / 1280 | pass | `after-noref/board-run-on-1280` | the reason is one muted line above the columns; the cards hold only Run; column `Closed, will not do (1)` |
| UX-23 / AC3 | Board | agent run off | 375 / 1280 | pass | `after/board-1280`, `after/board-375` | only the "App sessions are off" line; Run buttons disabled, no card text |
| UX-23 / AC3 | Board | All projects | 1280 | pass (note P3 #2) | `after-noref/board-run-on-all-1280` | each card says its own reason, no page line: "page line or card, not both" holds |
| UX-23 / AC3 | Board | Done header | 375 / 1280 | pass with P3 #1 | `after/board-1280`, crop of the header row | no box, a chevron, mono like the others, `aria-expanded` kept; but its text sits about 7 px lower than the neighbour headers (see P3 #1) |
| UX-24 / AC4 | Filter labels | Board, Changes, Live Past | 1280 | pass | `after/board-1280`, `after/changes-1280`, `after/live-past-1280` | all read `Project`, one sans label look (before: Board `project` mono, Changes `Repository`, Live Past mono) |
| UX-24 / AC4 | Filter labels | Memory | 1280 | not checked: Memory has no data in the rig (empty state, no picker); the code is unchanged (already `Project`, `.field` look), pinned by `oneLook.test.jsx` |
| UX-32 / AC5 | Workspaces card | filled | 375 / 1280 | pass | `after/workspaces-1280`, `after/workspaces-375` vs `before/workspaces-1280` | one label `Copy a Claude command` over the select (before: title + `Command`); New session is the card's one green button; + Add workspace the page's one filled button |
| B-a | one main action in view | all screens above | both | pass | as above | one filled button per screen, in view without scrolling |
| B-b, B-c | hierarchy, spacing | all | both | pass | as above | title, content, actions; no cramped gaps (the 7 px Done offset is P3 #1) |
| B-d | targets >= 44 px at 375 | every tab, plus the filled states | 375 | pass for the diff; fail (older) for 3 untouched controls | probe in the run | the changed controls are all >= 44 px (Create 44, Done toggle 44). Not changed by T179 and equal before and after: Usage `Scratch (1 folder)` row button 301x30 (filled Usage only), Agents account checkbox 20x20, colour picker 40x44 (see P3 #3) |
| B-e, B-f, B-g | text, states, feedback | all | both | pass | as above | body text 16 px; empty states keep their action |
| B-h | phone layout | all 15 tab states | 375 | pass | probe | `scrollWidth` = 375 on every shot, before and after |
| B-i | one visual language | all | both | pass | as above | two green looks remain by design: filled `.solid` (the screen's main action) and green outline `.primary` (a card's action such as New session, Run); no new colour |

ux-evaluate: 12 pass, 0 fail (3 older P3 on untouched controls), 1 not checked (Memory label in the real app), 0 not checkable. Overall: pass.

### Demonstration (before = `b6469996`, after = `ebb8bb35`, rig images read)

| Finding | Before | After |
|---|---|---|
| UX-13 | + Add workspace and Save grey outline, New session green outline, Create plain | all four filled accent; Create plain only while the name is empty |
| UX-14 | Saved reports a bare heading; Outlier sessions heading larger than its neighbours | cards, one heading size |
| UX-23 | Run reason under each of 4 Run buttons (and the off line); `Closed (will not do) (1)` wrapping; `Done (2)` in a bordered box | the reason once above the columns (one project) or the off line; `Closed, will not do (1)` on one line; Done as a header with a chevron |
| UX-24 | Board `project` mono, Changes `Repository`, Live Past mono labels | `Project`, one sans label look |
| UX-32 | `Copy a Claude command` title + `Command` label, no main button on the card | one label, New session is the main button |
| Success row 4 | `scrollWidth` 375 / 1280 on all 15 states | the same; the three small controls above are unchanged |

### Acceptance criteria

| AC | Verdict | Evidence |
|---|---|---|
| AC1 `.solid` on New session, Add workspace, Create, Save | pass | `LiveView.jsx:892`, `WorkspacesView.jsx:520,730`, `AgentsView.jsx:410`, rule `app.css:494`; images; `oneLook.test.jsx` |
| AC2 Usage and Warnings sections as cards, one heading size | pass | `Timeline.jsx:88`, `SavedReports.jsx:139`, `app.css:189`; images |
| AC3 Board reason once, column name, alike headers, toggle role kept | pass (P3 #1) | `BoardView.jsx:19,107,133-136,229,272`, `app.css:592-595`; `aria-expanded` and `button` kept; tests in `BoardView.test.jsx` |
| AC4 one filter label look and the word Project | pass for Board, Changes, Live Past (real run); Memory by test only | `app.css:572`, `BoardView.jsx:241`, `ChangesView.jsx:418` |
| AC5 Workspaces card, one label per control, one main button | pass | `CopyCommand.jsx:59-61`, `WorkspacesView.jsx:629-637` |
| Success row 1 each finding fixed or "not reproduced" | pass | all five fixed |
| Success rows 2, 3 | pass | `oneLook.test.jsx` (10 tests) and the changed pins listed above; 2402 pass |
| Success row 4 | pass for the diff | `scrollWidth` 375 everywhere; the three small controls are older (P3 #3) |

Edge Case Checklist: Done toggle keeps `aria-expanded` (DOM and test); T174 not merged here, BoardView lines touched are only the findings' (diff read); pin-test pre-flight done (table); only the findings' lines changed in files also planned by T166-T175.

### Findings

**P0**: None.

**P1**: None.

**P2**: None.

**P3**

| # | File:line | Finding | Conf | Action |
|---|---|---|---|---|
| 1 | `web/src/app.css:592-595` (`.board-column .board-toggle`) | The Done header is a `main button` and keeps its `min-height: 32px` (44 px under 40rem), so its text sits about 7 px lower than Closed / Blocked in the same row and its column box is taller; AC3 says "all column headers alike". Seen in `after/board-1280` (text at y 800 vs 793) and `board-375` | 100 | optional: `min-height: 0` above 40rem (keep 44 at 375, as now) or align the neighbour headers; not a blocker |
| 2 | `web/src/BoardView.jsx:133,136` | In the All projects view every card still repeats its reason (4 identical lines with one project listed). Correct under AC3 ("page line or card, not both") and by the Supervisor's choice; the repetition the owner saw remains in that one view | 75 | left to the owner; no change asked |
| 3 | `web/src/UsageView.jsx` (Scratch row button), `AgentsView.jsx` (account checkbox), `WorkspacesView.jsx` (colour picker) | Controls under 44 px at 375 that exist before and after (`Scratch (1 folder)` 301x30, checkbox 20x20, colour picker 40x44); the Supervisor's run did not meet them because its states were empty. Guide success row 4 says "no target under 44px" | 100 | `fail (older)`: a new finding for a later ticket, not fixed here |
| 4 | `web/src/WorkflowView.jsx` (empty "My flows" text) | Two buttons named `New flow` on Workflow with no own flows: a plain one in the empty-state text and the filled one in the toolbar (T169, not T179) | 75 | `fail (older)`, later ticket |
| 5 | Supervisor's P3 #1-3 (`PRD.md:140`, `main button:hover` on the Done toggle, `ChangesView` "repository" notes) | Agreed, same reading | 75-100 | as the Supervisor left them |

Process note (not a finding on the code): my first rig-writing command was refused by the `pre_bash` gate: `[hook:pre_bash] Auto-mode gate — cannot push/merge: • cannot tell: the command may run git push, merge or pull in a hidden form (a `$`, brace, glob, quote, backslash, redirect or backtick between or in the git word and its verb, or before it in a wrapper chain such as `env` or `timeout`; ...)`. It held a JS heredoc with `small.push(...)` and no git command (a false match, as in memory `pre-bash-gate-false-match`). I did not retry it as a shell command; I wrote the two script files with the Write tool and ran them by path.

Verdict: PASS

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
Paused: auto-mode check failed — no test run in memory/event-trace/T179.jsonl — write /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T179/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID with the task ID (minimal-track step 1): `mkdir -p /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T179/.claude/hooks/.state/active_task.d && printf '%s\n%s\n' "T179" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T179/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID`, then rerun the task's tests so the trace records them under the task, then stop [report 7e3d00c30f50]
Resumed: active task set to T179, web tests rerun under it (`Tests  2402 passed (2402)`), Auto decisions and Memory line written.
Paused: done not moved — Gate 5: the tests row is not `☑ pass` with pasted output; Gate 5: no test run in memory/event-trace/T179.jsonl; report incomplete: decision line; report incomplete: Checks:; report incomplete: Not done:
