# TASK_REVIEW — T178: UX fixes 3 — empty states that say what to do next, with a link or button

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158), `env -i`, `PATH=<fake bin>:/usr/bin:/bin`, a fake
> `easy-brain`, `easy-note`, `claude`, `systemctl` and `crontab` in that fake bin. Never run the installed `easy-brain`. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T178.md`. "Supervisor's test-first steps", "Supervisor's real run" and "Supervisor's UX check" are by the
> Supervisor (who wrote the code); the rest is filled by the reviewer (fresh context).

---

## Supervisor's test-first steps

- Baseline on `main` `c43a4183` (T177 merged): the suite was green there.
- `303f23a0` (tests only): new `web/src/emptyStates.test.jsx` (UX-12 ×3, UX-07 ×5, UX-08, UX-09/31 ×3, UX-11) and changed tests in
  `MemoryView.test.jsx`, `WatchView.test.jsx` (×2), `BoardView.test.jsx`, `KitView.test.jsx`, `AgentsView.test.jsx`.
  Run before any code: `Test Files  6 failed | 59 passed (65)`, `Tests  6 failed | 2365 passed` (`emptyStates.test.jsx` fails as a whole at
  the missing `Empty.jsx` import; the other five are the changed pins).
- `466c097e` (code): new `web/src/Empty.jsx`; `App.jsx`, `BoardView.jsx`, `KitView.jsx`, `MemoryView.jsx`, `WatchView.jsx`, `UsageView.jsx`,
  `Breakdown.jsx`, `ChangesView.jsx`, `AgentsView.jsx`, `AnswerBridge.jsx`, `SettingsView.jsx`, `app.css`. Same commit: fixes to my own new
  tests' fixtures (AgentsView needs the toast host; Usage-in-a-scope and Changes needed workspaces that carry `repos`; Settings needed an
  `/api/hooks` answer) and the `AgentsView.test.jsx` AC6 order pin flipped (see below).
- Verification Command on `466c097e`: `npm test` `Test Files  65 passed (65)`, `Tests  2384 passed (2384)`; `npm run build` `✓ built`.
  One earlier full run had `FlowEditor.test.jsx` "asks once before it deletes" fail and pass on the next run, with no FlowEditor change:
  the flaky FlowEditor test of T163.
- `python3 scripts/lane_check.py tasks/TASK_GUIDE_T178.md main...HEAD`: `lane: C2, 19 files, 453 lines, EXCEEDS (files 19 > 14)` (warn only):
  7 are test files, 1 the board, this review file; 11 code files plus `app.css`.

Pinned texts changed on purpose (all in `303f23a0`, the AC6 flip in `466c097e`):
- `BoardView.test.jsx`: `No projects with usage on this machine.` → starts `No projects with usage on this machine yet.`
- `MemoryView.test.jsx` (2): `No memory notes found.` → starts with it, now with a next step and `Open First run`.
- `WatchView.test.jsx`: `No plan limits yet.` and `No tasks yet.` → start with them, now with `Open Agents` / `Open Workspaces`.
- `KitView.test.jsx`: easy-ui `no data` → `No easy-ui checks yet.` (the details table's per-cell `no data` stays).
- `AgentsView.test.jsx`: `Plan limits: add the status-line snippet (README)` → `Plan limits: add one line to your status-line script…`;
  AC6 (T132) "the form sits above the list" → "below the list" (UX-31 asks for the list first).

Files outside the guide's predicted list: `Breakdown.jsx` (the five Usage breakdown cards' empty line), `AnswerBridge.jsx` (the second
Settings card's line lives there), `App.jsx` (new `onOpenFirstRun`, `onClearScope`, focus to the heading). Nothing on the must-not-touch list
changed (`BrainView.jsx`, `brain.css`, `JobsView.jsx`, `FlowEditor.jsx`, `rust/`, `src/`, settings, hooks, skills).

Choices the reviewer should check:
- **UX-12, one look**: `Empty.jsx` renders `<p className="muted empty-state">` + text + an optional inline `link-button`. CSS `.empty-state
  .link-button` is the same inline-link rule as `.settings .link-button` (inline, 44 px tap area under 40rem). No new colour.
- **Empty for real vs because of the scope** (edge case): `NoProjects` (Board, Kit) and `NoUsage` (Usage Totals) say "in this scope" with
  **Show all workspaces and accounts** (App's `choose(NO_SCOPE)`) when a workspace or account is chosen, else "on this machine yet" / "in this
  period" with **Open First run** (the ingest steps). Memory is not filtered by scope (its view takes no scope), so it has one text.
- **Usage**: the Totals card carries the next step and link; the five breakdown cards keep one muted line with no link (six links on one empty
  page would repeat). The "No repos in this workspace" line now links to Workspaces too.
- **Focus** (edge case): App's `openTab(id)` sets the tab and bumps `headingAsk`; an effect focuses `#view h1` (tabIndex -1). Used by every
  view's `onOpenAgents`, `onOpenWorkspaces`, `onOpenFirstRun`, `onOpenUsage`, so First run's Open Agents/Open Workspaces now also move focus.
  Show all keeps the tab and focuses its heading (the link it was on disappears).
- **UX-09**: Agents with no listed account (none found, or all removed) shows "No agent account found on this machine. Sign in to Claude Code
  once, or make one: **New account**", which focuses the name field; Removed is still shown under it.
- **UX-31**: the list comes before the New account form; the status-line hint shows the line from README "Plan limits on the Agents page"
  (copied into `LIMITS_LINE`, the same text) in a closed `<details>` **Show the line**, with the existing `CopyLine` (Copy button).
- **UX-11**: Settings' second card (`AnswerBridge`) gets `onOpenAgents` and links "Agents" like the first; both lines use `Empty`.

## Supervisor's real run (2026-12-09, built page of `466c097e`; before shots on the built page of `c43a4183`)

Rust `serve` of T175's debug build (`.../T175/rust/target/debug/easy-personal-rs`, server code as on `main` since the T175 merge; T178
changes no server code) with `/tmp/claude-1000/s/972422396583/scratchpad/t178rig/start.sh`: `env -i PATH=<tmp>/bin:/usr/bin:/bin
HOME=<tmp>/fake-home EASY_PERSONAL_HOME=<tmp>/home` (empty) `EASY_PERSONAL_AGENT_ROOT=<tmp>/agents` (empty); fake `easy-brain`, `easy-note`,
`claude`, `systemctl`, `crontab` (each `exit 1`). Driver: headless Chrome (`shoot.mjs`, T177's driver) clicks each nav item at 1280x900 and
375x812; `shot.sh` stops the server by PID after. The installed `easy-brain` was never run.

Pictures: `/tmp/claude-1000/s/972422396583/scratchpad/t178rig/before/`, `.../after/` (`<tab>-<width>.png`), `before-acc/` (Agents with a
fake `~/.claude` folder: not listed by the server, so the filled Agents page could not be shot). Not in the repo.

| Check | Before | After |
|---|---|---|
| `scrollWidth` at 375 | 375 on all 8 tabs | 375 on all 8 tabs |
| Memory empty | "No memory notes found." bright white, no step | muted line, next step, **Open First run** |
| Kit empty | "No projects with usage on this machine." no step; easy-ui "no data" bright white | both muted with a step; **Open First run**, **Open Workspaces** |
| Agents, none found | only the New account form | "No agent account found…" + **New account** above the form |
| Board, Changes, Settings | no link (Board, Changes); Settings card 2 plain "Agents" | links shown |
| Watch, Usage empty lines | below the fold in a viewport shot | below the fold: pinned by page tests, not seen in a picture |

## Supervisor's UX check (`ux-evaluate`, pictures read with Read)

| # | Finding | Verdict | Evidence |
|---|---|---|---|
| UX-07 | Board, Memory, Watch, Kit, Usage | fixed | `after/memory-375.png`, `after/kit-1280.png`, `after/board-*`; Watch/Usage by page tests |
| UX-08 | Changes link | fixed | `after/changes-*.png`; `emptyStates.test.jsx` UX-08 |
| UX-09 | Agents none found | fixed | `after/agents-375.png` |
| UX-11 | Settings "Agents" link | fixed | `after/settings-*.png`; `emptyStates.test.jsx` UX-11 |
| UX-12 | one muted style | fixed | `before/memory-375.png` (white) vs `after/memory-375.png` (muted); `before/kit-1280.png` vs `after/kit-1280.png` |
| UX-31 | list first; status-line line | fixed by code and test; **not shot filled** (rig found no account) | `emptyStates.test.jsx` UX-31 ×2, `AgentsView.test.jsx` AC6 |

### Cut list (seen while fixing, not fixed here)

- `JobEditor.jsx:190` "Add a repo to a workspace on the Workspaces page…" and `FlowEditor.jsx:427` (same words) are plain text, not links:
  Scheduled (T173) and the flow editor (T166/T168) are must-not-touch here.
- The Watch and Usage empty lines sit below the fold on an empty store; a short top line could point to them (design question).

### Supervisor's code-review (`code-review` Skill, 2026-12-09, diff `main...4418f1d8`, Risk Low: no security-review)

Scope: the 12 code files and `app.css` of `466c097e`, their tests, and the callers in `App.jsx`. Lane: `lane: C2, 19 files, 453 lines,
EXCEEDS (files 19 > 14)` (warn only; 7 test files, the board, this file). Entry points (the eight tabs) are reached from the nav. Conditional
reviewers: ux-evaluate (done above, pictures); security, performance, migration, api: not activated (texts and links only, no request,
no route); over-engineering: `Empty.jsx` has 11 callers, `NoProjects` 2, `NoUsage` 1 (kept beside its twin so both scope rules sit together).

| # | Sev | File | Finding | Conf | Action |
|---|---|---|---|---|---|
| 1 | P1 | `web/src/WatchView.jsx` (no-tasks line) | Said tasks show for "board tasks in a workspace repo" and linked Workspaces; a task is a branch whose name holds a task id (`rust/crates/core/src/effectiveness.rs:4`), read by the ingest | 100 | fixed: test `c2c240b5`, code `bd76d2b6`: names the branch id, links **Open First run** |
| 2 | P2 | `web/src/AgentsView.jsx` (`Accounts`) | With every account removed the line said "No agent account found on this machine", but Removed lists them | 100 | fixed: "No agent account in use. Removed accounts are under Removed." (test `c2c240b5`, code `bd76d2b6`) |
| 3 | P3 | `web/src/Empty.jsx` `NoUsage` | "Pick a longer period" also shows on All time | 75 | left: harmless; the ingest half still applies |
| 4 | P3 | `docs/design/graphite-mint/Agents.dc.html:124` | design artboard still has the old "(README)" hint | 100 | left: a design reference, not the app |

After the fixes (`bd76d2b6`): `npm test` `Test Files  65 passed (65)`, `Tests  2385 passed (2385)`; `npm run build` `✓ built`. No HTML report
rendered (no recent task keeps one in `reports/`). 0 P0, 1 P1 (fixed), 1 P2 (fixed), 2 P3 (left).

## Evidence (reviewer, fresh context, 2026-12-09, commit `4536a623`)

| # | Check | Command / how | Result |
|---|---|---|---|
| 1 | Verification Command | `(cd web && npm test && npm run build)` | `Test Files  65 passed (65)`, `Tests  2385 passed (2385)`, `Duration  34.76s`; build `✓ built in 708ms` (only the usual 500 kB chunk warning). Tree clean after (built page is git-ignored). |
| 2 | Lane | `python3 scripts/lane_check.py tasks/TASK_GUIDE_T178.md main...4536a623` | `lane: C2, 19 files, 463 lines, EXCEEDS (files 19 > 14)` (warn only; same count as the Supervisor's, plus the review fixes) |
| 3 | Must-not-touch | `git diff --name-only main...4536a623` against the guide's list | none of `rust/`, `src/`, `BrainView.jsx`, `brain.css`, `JobsView.jsx`, `FlowEditor.jsx`, `.claude/`, `skills/` is in the diff. Board file and this review file only besides `web/src` |
| 4 | Pin-test pre-flight | grep of every old text across `web/src`, `web/test`, README, `site`, `docs`, `agents` | old texts remain only in `FlowEditor.jsx:427` + its test (must-not-touch, Supervisor's cut list), `docs/design/graphite-mint/Agents.dc.html:124` (design artboard); the changed pins in the six test files all pass |
| 5 | LIMITS_LINE equals README | compared `AgentsView.jsx:13` with README.md:373 by eye, same line | same text |
| 6 | Entry points | nav buttons Board, Memory, Watch, Kit, Usage, Changes, Agents, Settings reached in the real run | all 8 open, each shows its empty state |
| tests | ☑ pass | reviewed commit `4b81ddc9` (review 2, `ac0b2142`), `(cd web && npm test && npm run build)`: `Test Files  65 passed (65)`, `Tests  2386 passed (2386)`, `✓ built in 305ms` (reviewer); Supervisor on `4ac4bfb0`: `Tests  2386 passed (2386)`, `✓ built`; tree clean after |
| UI: Visual regression | ☑ pass | BEFORE/AFTER at 375 and 1280 (Supervisor `t178rig/before`, `after`, `after2`; reviewers `t178qa`, `t178qa2`): only the empty-state lines, their links and the Agents order changed |
| UI: Design-system compliance | ☑ pass | no new colour or token: `.empty-state` reuses `muted` and the existing `link-button` inline rule; `details.limits-line` uses `--color-link` |
| UI: Responsiveness | ☑ pass | `scrollWidth` 375 and 1280 on all 9 empty tabs, 0 targets under 44 px at 375 (review 2); filled Agents 621 px from the older sign-in `<code>` is P3-4, same before the change |
| verify | ☑ pass | auto-run by hook, session 4973de29-7ed2-4fb1-9cbe-c8365916a111, commit 218572ce549024c07b7c31913494aaa1b023b690, log .claude/verify-runs/T178-218572ce5490.log — pass; done not moved: Gate 5: the tests row is not `☑ pass` with pasted output; Gate 6: the `UI: Responsiveness` row has no evidence; Gate 5: no test run in memory/event-trace/T178.jsonl |

Red checks (one code file back to `main`, its tests kept; related files: `emptyStates AgentsView BoardView KitView MemoryView WatchView SettingsView AnswerBridge UsageView Breakdown ChangesView`; restored with `git checkout 4536a623 -- <file>`; run by `/tmp/claude-1000/s/972422396583/scratchpad/t178qa/red.sh`):

| File reverted | Result with the file on `main` | Failing tests (first ones) |
|---|---|---|
| `App.jsx` | `5 failed` | Board for real (focus on heading) and scoped; Kit; Usage x2 (no `onOpenFirstRun` / `onClearScope`) |
| `BoardView.jsx` | `3 failed` | `BoardView.test` "says so when there are no projects"; `emptyStates` Board x2 |
| `KitView.jsx` | `2 failed` | `KitView.test` easy-ui "no data"; `emptyStates` Kit |
| `MemoryView.jsx` | `1 failed` | `MemoryView.test` "muted empty-state line, opens First run" |
| `WatchView.jsx` | `2 failed` | `WatchView.test` no tasks; no Claude account |
| `UsageView.jsx` | `2 failed` | `emptyStates` Usage x2 |
| `Breakdown.jsx` | `1 failed` | `emptyStates` Usage "other cards keep one muted line" |
| `ChangesView.jsx` | `1 failed` | `emptyStates` UX-08 |
| `AgentsView.jsx` | `6 failed` | `AgentsView.test` AC5, AC6; `emptyStates` none found, all removed, list first, status-line line |
| `AnswerBridge.jsx` | `1 failed` | `emptyStates` UX-11 |
| `SettingsView.jsx` | `1 failed` | `emptyStates` UX-11 |
| `app.css` | `1 failed` | `emptyStates` UX-12 CSS pin |
| `Empty.jsx` (removed) | `11 failed (11)` files, `no tests` | import error everywhere |

Every code file fails at least one test when put back; the tree was clean after each restore (`git status` empty before my review file edit).

Real run (my own folder `/tmp/claude-1000/s/972422396583/scratchpad/t178qa`, Chrome debug port 9871; `env -i PATH=<fake bin>:/usr/bin:/bin`, temp `HOME`, empty `EASY_PERSONAL_AGENT_ROOT`, temp `EASY_PERSONAL_HOME`, fake `easy-brain`/`easy-note`/`claude`/`systemctl`/`crontab` each `exit 1`; T175's debug server `serve --static-dir <copy of the built page>`; stopped by PID, `ps` shows none left; the installed `easy-brain` never ran). Pictures in `shots-after/`, `shots-before/` (before page = the Supervisor's `static-before`, built from `c43a4183`: its bundle has no "Open First run", mine has it), `shots-afteragents-filled/`, `shots-beforeagents-filled/`; driver `drive.mjs`. The viewport is 2200 px tall so below-the-fold lines show.

| Row | 1280 | 375 |
|---|---|---|
| `scrollWidth`, 9 tabs (Board, Memory, Watch, Kit, Usage, Changes, Agents, Settings, First run), empty store | 1280 on all | 375 on all |
| Targets under 44 px inside `#view` at 375 (buttons, links, summaries, inputs) | n/a | 0 on all 9 tabs; empty-state links 46 px high |
| Empty-state text colour (computed) | `rgb(140, 149, 144)` (the muted token) on all, 16 px | same |
| Link click moves focus to the tab heading | Board, Memory, Kit, Usage, Watch "Open First run" -> `H1:First run`; Watch "Open Agents" -> `H1:Agents`; Kit/Changes "Open Workspaces" -> `H1:Workspaces`; Settings both "Agents" -> `H1:Agents`; Agents "New account" -> `INPUT:new-account-name` | not clicked (the handler is the same) |
| Filled Agents (account made through the New account form in the temp HOME) | list first (`Agent accounts`), `New account` after; hint "Plan limits: add one line to your status-line script…" with **Show the line** (opens to the README line and a Copy button) | same order; summary and Copy are not under 44 px; **`scrollWidth` 611**, see P3-2 (same 611 on the `before` page) |
| Scope-empty ("in this scope" + Show all), Changes with a scope | not run (needs workspaces with repos in the throwaway home): pinned by the page tests only | same |

### UX check (`ux-evaluate`, every image opened with Read; the `Skill` tool is not available in this context, so I followed its file by hand)

Rows of the guide's UI table and the baseline checks, `after` pictures: `shots-after/{board,memory,watch,kit,usage,changes,agents,settings}-{375,1280}.png`, `shots-afteragents-filled/agents-filled{,-open}-{375,1280}.png`.

| # | Flow / state | Width | Verdict | Reason |
|---|---|---|---|---|
| R1 | know what to do on an empty tab | 375 / 1280 | pass | every empty tab has one or two muted lines and a link (Board "Open First run", Memory "Open First run", Watch "Open Agents" + "Open First run", Kit "Open First run" + "Open Workspaces", Usage "Open First run" in Totals, Changes "Open Workspaces", Agents "New account", Settings "Agents" x2). Caveat P1-1 (position on Usage and Watch) |
| R2 | find my accounts (Agents, filled) | 375 / 1280 | pass | list card first, New account form after it |
| B-a | one action in view without scrolling | 375 / 1280 | fail | Board, Memory, Kit, Changes, Agents, Settings: link in the first screen. Watch (Plan limits link at y~1650 at 375) and Usage (Totals link at y~1130 at 1280, ~2080 at 375) below the fold: P1-1 (a baseline `fail` on changed lines is P1 in `code-review`'s table) |
| B-b | hierarchy | both | pass | h1, then the line, then the link; Agents: list before form |
| B-c | spacing | both | pass | no cramped gaps in the 8 empty pictures |
| B-d | targets 44 px at 375 | 375 | pass | measured: 0 under 44 px on all 9 tabs and on filled Agents |
| B-e | readable | both | pass | 16 px, muted token on the dark page |
| B-f | state says what to do and shows its button | both | pass, with P1-1 and P2-1 | see findings |
| B-g | feedback | both | pass | focus moves to the heading or the field after a link |
| B-h | 375 layout | 375 | pass on 9 empty tabs; **fail (older)** on filled Agents with a just-made account | `scrollWidth` 611 from the sign-in command `<code>`, same on the `before` page: P3-2 |
| B-i | one visual language | both | pass | same muted line and link in all views; no new colour |

ux-evaluate: 9 pass, 2 fail (B-a; B-h older), 0 not checked, 0 not checkable. Overall: fail (B-a is P1-1, B-h older is P3-2).

Findings of the guide against the real page:

| ID | Verdict | Evidence |
|---|---|---|
| UX-07 | fixed (Usage and Watch with caveat P1-1) | after pictures above; `before/memory-375.png` shows the bare "No memory notes found." |
| UX-08 | fixed | `after/changes-375.png`: line plus "Open Workspaces" |
| UX-09 | fixed | `after/agents-375.png`: "No agent account found on this machine. Sign in to Claude Code once, or make one: New account" above the form |
| UX-11 | fixed | `after/settings-375.png`: "Agents" is a link in both cards; the first `before` Settings line was white |
| UX-12 | fixed | computed colour `rgb(140, 149, 144)` on all empty lines after; before: Memory and Kit "no data" and the Settings card-2 line were `p` without `.muted` (white) |
| UX-31 | fixed | `after/agents-filled-1280.png`, `agents-filled-open-375.png`: list first; hint now shows the line to copy |

## Demonstration (before / after, real page, 375 and 1280)

| Screen | Before (`c43a4183` page) | After (`4536a623` page) |
|---|---|---|
| Memory, empty | white "No memory notes found." and nothing else | muted "No memory notes found. Notes show here for projects the ingest has read that keep memory files." + **Open First run** (focus goes to First run's heading) |
| Board, empty | "No projects with usage on this machine." no step | "…yet. The first ingest reads your Claude Code sessions." + **Open First run** |
| Kit, empty | "No projects with usage…" and white "no data" under easy-ui | two muted lines: **Open First run**, **Open Workspaces** |
| Watch, empty | "No plan limits yet." / "No tasks yet." bare | **Open Agents** / **Open First run** with the task-id rule named |
| Usage, empty | six "No usage recorded in this period." lines, no step | the Totals card line carries **Open First run**; five cards keep the bare line (P1-1) |
| Changes, empty | "…on the Workspaces page" plain text | "Add a repository to a workspace…" + **Open Workspaces** |
| Agents, none found | only the New account form | "No agent account found…" + **New account** (focuses the name field) |
| Agents, filled | New account form above the list; hint "(README)" | list first, form after; "Show the line" opens the line and a Copy button |
| Settings | card 2 "Agents" plain white text | muted line, "Agents" is a link in both cards |

### Findings (code-review, reviewer pass; confidence gate 75)

## P0 — Must Fix
None.

## P1 — Should Fix
| # | File | Line | Finding | Conf | Action |
|---|---|---|---|---|---|
| P1-1 | `web/src/UsageView.jsx` (Totals `empty`), `web/src/WatchView.jsx` | UsageView:392; WatchView:172, 236 | ux-evaluate B-a `fail` on changed lines (`code-review` maps it to P1). Usage: the only next step of an empty page is in the sixth card (Totals), about y=1130 at 1280 and y=2080 at 375, under By day, By model, By project and Outliers, which still read the bare "No usage recorded in this period." (UX-07 named these six cards). Watch: the Plan limits and Effectiveness links are below the Machine card (y~1650 at 375). The Supervisor's decision 3 and cut list record this as a design choice; see the pictures `shots-after/usage-{375,1280}.png`, `watch-375.png` | 75 | one step line at the top of Usage when `summary.messages === 0` (NoUsage already knows the scope), and a short pointer at the top of Watch, or the Supervisor waives B-a for these two data pages in writing |

## P2 — Recommended
| # | File | Line | Finding | Conf | Action |
|---|---|---|---|---|---|
| P2-1 | `web/src/ChangesView.jsx` | 392, 402 | The guide's edge case "empty because of a filter vs empty for real: say which" is missed in Changes: `repoChoices(…, scope)` drops every workspace but the chosen one (line 34), so with a workspace picked that has no repo, while others do, the page says "Add a repository to a workspace to read its changes here" with **Open Workspaces**, not "in this scope" with **Show all**. Board, Kit and Usage do say which. Read from the code, not run (the throwaway home has no repos) | 100 | when `scope.workspace` is set, use the scope wording and `onClearScope`; add a page test next to UX-08 |

## P3 — Optional
| # | File | Line | Finding | Conf | Action |
|---|---|---|---|---|---|
| P3-1 | `web/src/MemoryView.jsx` | 313 | "Notes show here for projects the ingest has read that keep memory files" names half the cause: `memgraph.rs` `sources` reads Claude memory from confirmed accounts' `projects/*/memory` and easy-memory notes without the ingest; First run covers both through its confirmed-accounts step, so the link is right | 75 | optionally: "…or accounts you confirmed" |
| P3-2 | `web/src/CopyCommand.jsx` `SignInCommand` (not in the diff) | n/a | fail (older): at 375 a filled Agents page with a just-made account has `scrollWidth` 611, caused by the `CLAUDE_CONFIG_DIR=<long path> claude` `<code>` (my temp path is long; a real `/home/<user>/.claude-x` is shorter, but the line cannot wrap). Same 611 on the `before` page. AC "scrollWidth 375" was measured by the Supervisor on empty Agents only | 75 | new ticket: let the code wrap (`overflow-wrap: anywhere`) |
| P3-3 | `web/src/Empty.jsx` `NoUsage` | 41 | confirmed the Supervisor's #3: "Pick a longer period" also shows on All time (no period is passed) | 75 | none |
| P3-4 | `docs/design/graphite-mint/Agents.dc.html` | 124 | confirmed the Supervisor's #4: design artboard keeps "(README)" | 100 | none |

## Needs validation
| File | Line | Lead | Missing fact | Safe check |
|---|---|---|---|---|
| `web/src/App.jsx` | 259 to 271 | **Show all** (`onClearScope`) focuses the heading through `headingAsk`; the real run could not set a scope | whether the heading, not the removed link's neighbour, takes focus on a real scoped page | rig with a workspace that has a repo, choose it, open Board, click **Show all workspaces and accounts**, read `document.activeElement` |
| `tasks/TASK_REVIEW_T178.md` | 112 | the "Auto decisions" section was added to this file in the worktree, uncommitted, while I worked (not by me); my commit of this file carries it | whether the Supervisor wants it in this commit | none: it is the Supervisor's text, unchanged |

Checked and fine (no finding): the Supervisor's two code-review fixes (Watch tasks line names the branch id; Agents "No agent account in use…" when every account is removed) pass their tests and the Watch line reads true against `effectiveness.rs`; `Empty` hides its link when `onAction` is missing, and every parent passes it (App gives the same props to every view); the focus effect finds `#view h1` because no view is lazy.

**Verdict: FAIL** — 0 P0, 1 P1 (P1-1: Usage and Watch next steps below the fold, B-a), 1 P2 (P2-1: Changes does not say empty-by-scope), 4 P3, 2 Needs validation. The code works: the Verification Command is green, every code file fails a test when reverted, all six findings are fixed on the real page at both widths, focus moves to the heading. The FAIL is the one baseline `fail` that `code-review`'s table calls P1; it flips to PASS when P1-1 is fixed (a top-of-page step line on Usage, a pointer on Watch) or the Supervisor waives B-a for these two data pages in writing, and P2-1 (the guide's own edge-case row) is fixed or waived. A change to code after this review needs a new review.

## Auto decisions

Mode: auto

Tag `[admin]`, Risk Low: the Supervisor decides alone, each with its reason.

| # | Decision | How | Reason |
|---|---|---|---|
| 1 | One `Empty.jsx` component (`muted empty-state`), its link inline like Settings' | RULE | the guide: one component/class, existing tokens only |
| 2 | Scoped views say "in this scope" with **Show all workspaces and accounts**; else **Open First run** | FACT | the guide's edge case; the ingest is what fills Board, Kit, Usage and Memory |
| 3 | Usage: the link on the Totals card only; the five breakdown cards keep one muted line | SIMPLER OPTION | six identical links on one empty page repeat |
| 4 | Status-line hint shows the README line itself (`CopyLine`), not a link to the README | SIMPLER OPTION | the app has no in-app README page; the guide allows "shows the snippet" |
| 5 | Every in-view tab link moves focus to the new tab's heading (App `openTab`) | RULE | the guide's edge case |
| 6 | Fix the code-review P1 (Watch tasks wording) and P2 (Agents all removed) before the fresh reviewer | RULE | any code change after a review needs a new review |
| 7 | Leave `JobEditor.jsx`/`FlowEditor.jsx` "Workspaces page" texts (cut list) | RULE | must-not-touch files of T173/T166 |

Memory: `memory/learnings.md` — 2026-12-09 T178 entry (next step on the first screen; read the data source before writing a hint; scoped views need both texts)
Paused: done not moved — Gate 5: the tests row is not `☑ pass` with pasted output; Gate 6: the `UI: Responsiveness` row has no evidence; Gate 5: no test run in memory/event-trace/T178.jsonl; report incomplete: decision line; report incomplete: Checks:; report incomplete: Not done:

## Supervisor's fixes after review 1 (FAIL on `4536a623`, review commit `418b9abd`)

| Review finding | Fix | Test first | Code |
|---|---|---|---|
| P1-1 Usage/Watch next steps below the fold (B-a) | Usage: `NoUsage` under the period buttons, above the cards; Totals keeps one plain muted line. Watch: the Plan limits and tasks steps under the intro line; the parts keep "No plan limits yet." / "No tasks yet." | `30e58fb2` (4 failing) | `4ac4bfb0` |
| P2-1 Changes not scope-aware | `scopedOut` (a workspace chosen, it holds no repo, another does) → "No repository in this scope." + **Show all workspaces and accounts** (`onClearScope`) | `30e58fb2` | `4ac4bfb0` |
| P3 Memory names half the cause | "They show here for kit memory, Claude Code memory of a confirmed account and easy-memory notes; the first ingest adds your projects." | none (text only; the line's start is pinned) | `4ac4bfb0` |
| P3 "Pick a longer period" on All time; design artboard "(README)"; Agents 611 px sign-in line (fail older) | left, as recorded | | |

On `4ac4bfb0`: `npm test` `Test Files  65 passed (65)`, `Tests  2386 passed (2386)`; `npm run build` `✓ built`. Real run (same rig, built page of
`4ac4bfb0`): `/tmp/claude-1000/s/972422396583/scratchpad/t178rig/after2/` — `usage-375.png` shows the step and **Open First run** right
under the period buttons; `watch-375.png` shows both steps above the Machine card; `scrollWidth` 375 / 1280 on Usage, Watch, Memory, Changes.
A new fresh reviewer runs on the new commit (decision 8 below).

| # | Decision | How | Reason |
|---|---|---|---|
| 8 | Fix review 1's P1-1 and P2-1 (and the Memory P3) rather than waive B-a, then a new `Reviewer: T178` | RULE | B-a is a baseline UX check; the Changes edge case is the guide's own row; any code change needs a new review |

## Review 2 (Reviewer: T178) on 4b81ddc9

Fresh context, 2026-12-09, diff `main...4b81ddc9` (whole diff, with extra care on the fix commits `30e58fb2` tests and `4ac4bfb0` code). Risk Low: no security-review. The `Skill` tool is not available in this context: `code-review` and `ux-evaluate` were followed by hand from their files. Review 1's findings were re-checked, not trusted.

### Evidence

| # | Check | Command / how | Result |
|---|---|---|---|
| 1 | Verification Command | `(cd web && npm test && npm run build)` | `Test Files  65 passed (65)`, `Tests  2386 passed (2386)`, `Duration  24.24s`; build `✓ built in 305ms` (only the usual 500 kB chunk warning). The tree stayed clean (the built page is git-ignored) |
| 2 | Lane | `python3 scripts/lane_check.py tasks/TASK_GUIDE_T178.md main...4b81ddc9` | `lane: C2, 19 files, 488 lines, EXCEEDS (files 19 > 14)` (warn only; as in review 1, plus the fixes) |
| 3 | Must-not-touch | `git diff main...4b81ddc9 --name-only` filtered for `rust/`, `src/`, `BrainView`, `brain.css`, `JobsView`, `FlowEditor`, `.claude/`, `skills/` | no line. Only `web/src`, the board, this file |
| 4 | Pin-test pre-flight | grep of the changed texts ("on the Workspaces page", "Notes show here for projects", "No tasks yet", "No plan limits yet") in `web/src`, `web/test`, README, docs, site, agents | the old Changes text remains only in `FlowEditor.jsx:427` and `JobEditor.jsx:190` (must-not-touch, Supervisor's cut list); nothing in `web/test`; all changed pins pass |
| 5 | Fix commits are pinned | code of `4ac4bfb0` put back to `30e58fb2` for `ChangesView`, `MemoryView`, `UsageView`, `WatchView` (tests kept), run by `/tmp/claude-1000/s/972422396583/scratchpad/t178qa2/red2.sh` | `4 failed`: Watch "no Claude account", Watch "no tasks", Usage "next step sits at the top", Changes "a chosen workspace with no repo, while another has one". The Memory wording is a text-only change, pinned only by its start |
| 6 | Entry points | nav buttons of the 8 tabs plus First run, real run | all open, each empty state shows |

Red checks (one code file back to `main`, its tests kept; files `emptyStates AgentsView BoardView KitView MemoryView WatchView SettingsView AnswerBridge UsageView Breakdown ChangesView`; restored with `git checkout 4b81ddc9 -- <file>`; script `/tmp/claude-1000/s/972422396583/scratchpad/t178qa2/red.sh`):

| File on `main` | Result | Failing tests (first ones) |
|---|---|---|
| `App.jsx` | `6 failed` | Board for real and scoped, Kit, Usage x2, Changes scope |
| `BoardView.jsx` | `3 failed` | `BoardView.test` no projects; `emptyStates` Board x2 |
| `KitView.jsx` | `2 failed` | `KitView.test` easy-ui no data; `emptyStates` Kit |
| `MemoryView.jsx` | `1 failed` | `MemoryView.test` muted empty-state line, opens First run |
| `WatchView.jsx` | `2 failed` | no Claude account; no tasks |
| `UsageView.jsx` | `2 failed` | Usage next step at the top; Usage in a scope |
| `Breakdown.jsx` | `1 failed` | Usage "cards keep one muted line" |
| `ChangesView.jsx` | `2 failed` | UX-08 link; review P2-1 scope |
| `AgentsView.jsx` | `6 failed` | `AgentsView.test` AC5, AC6; `emptyStates` none found, all removed, list first, status-line line |
| `AnswerBridge.jsx` | `1 failed` | UX-11 |
| `SettingsView.jsx` | `1 failed` | UX-11 |
| `app.css` | `1 failed` | UX-12 CSS pin |
| `Empty.jsx` (moved away) | `2 of 2 files failed`, `no tests` | import error |

Every code file fails at least one test when put back. `git status` was empty after each restore and at the end; `Empty.jsx` is tracked and unchanged.

Real run (own folder `/tmp/claude-1000/s/972422396583/scratchpad/t178qa2`, Chrome debug port 9873; `env -i PATH=<fake bin>:/usr/bin:/bin`, temp `HOME`, empty `EASY_PERSONAL_AGENT_ROOT`, temp `EASY_PERSONAL_HOME`, fake `easy-brain`, `easy-note`, `claude`, `systemctl`, `crontab` each `exit 1`; T175's debug server `serve --static-dir <copy of the page built from 4b81ddc9>`; stopped by PID, `ps` shows none of mine left; the installed `easy-brain` never ran; no gate refusal). Pictures: `shots-after/` (9 tabs x 2 widths, viewport 2200 px tall), `shots-scope/` (scope set to a workspace with no repo, a second workspace holding a throwaway git repo made in the temp folder), `shots-afteragents-filled/`. Drivers `drive.mjs`, `scope.mjs`, `go.sh`.

| Row | 1280 | 375 |
|---|---|---|
| `scrollWidth`, empty store, 9 tabs | 1280 on all | 375 on all |
| Targets under 44 px in `#view` at 375 | n/a | 0 on all 9 tabs; links 46 px high |
| Empty-state colour (computed) | `rgb(140, 149, 144)`, 16 px, on every `.empty-state` | same |
| Link click moves focus to the tab heading | Board, Memory, Kit, Usage, Watch "Open First run" -> `H1:First run`; Watch "Open Agents" -> `H1:Agents`; Kit and Changes "Open Workspaces" -> `H1:Workspaces`; Settings x2 "Agents" -> `H1:Agents`; Agents "New account" -> `INPUT:new-account-name` | same handler, not clicked |
| Review P1-1, next step above the fold | Usage: step line right under the period buttons (y about 320); Watch: both steps under the intro line (y about 200 to 265) | Usage: "Open First run" at y about 522; Watch: "Open Agents" at y 338, "Open First run" at y 442; both inside an 812 px phone screen |
| Review P2-1, scoped (workspace without repo, another with one) | Changes: "No repository in this scope." + **Show all workspaces and accounts**; click -> scope `""`, `activeElement` `H1:Changes`, repository list shows `repoa (with-repo)` | same text, `scrollWidth` 375 |
| Scope-empty, other tabs | Board and Kit: "No projects with usage in this scope." + Show all; Usage: "No usage recorded in this period for this scope." + Show all (and "No repos in this workspace… Open Workspaces"); after Show all, scope `""`, focus on the tab's `H1`, and the text becomes the "yet" / "First run" wording | same text, `scrollWidth` 375 |
| Filled Agents (account made through the New account form) | order `Agent accounts` list, then `New account`; the hint with **Show the line** opens to the line and a Copy button | same order; the new line wraps (it is not among the wide elements); `scrollWidth` 621 from the sign-in `<code>` (P3-4, older) |

### UX check (`ux-evaluate` by hand, every image opened with Read)

Pictures: `shots-after/{board,memory,watch,kit,usage,changes,agents,settings}-{375,1280}.png`, `shots-scope/scope-{board,kit,usage,changes}-{375,1280}.png` and `-1280-after.png`, `shots-afteragents-filled/agents-filled{,-open}-{375,1280}.png`.

| # | Flow / state | Width | Verdict | Reason |
|---|---|---|---|---|
| R1 | know what to do on an empty tab | 375 / 1280 | pass | every empty tab has one or two muted lines and a link, in the first screen: Board, Memory, Kit, Changes, Agents, Settings, and now Usage ("Open First run" under the period buttons) and Watch ("Open Agents", "Open First run" under the intro) |
| R2 | find my accounts (Agents, filled) | 375 / 1280 | pass | `agents-filled-open-1280.png`: the account card first, `New account` after |
| B-a | one action in view without scrolling | 375 / 1280 | pass | `usage-375.png`, `watch-375.png`: the link is on the first phone screen; review 1's fail is gone |
| B-b | hierarchy | both | pass | h1, line, link; Agents list before form |
| B-c | spacing | both | pass | no cramped gaps in the 8 pictures |
| B-d | targets 44 px at 375 | 375 | pass | measured: 0 under 44 px on 9 tabs |
| B-e | readable | both | pass | 16 px, muted token |
| B-f | state says what to do and shows its button | both | pass | also for the scoped states (`scope-changes-375.png`, `scope-usage-375.png`, `scope-board-1280.png`) |
| B-g | feedback | both | pass | focus lands on the heading or the field after a link (measured) |
| B-h | 375 layout | 375 | pass on 9 empty tabs; fail (older) on filled Agents with a just-made account | `scrollWidth` 621 from the sign-in `<code>` in `CopyCommand.jsx`, not in the diff: P3-4 |
| B-i | one visual language | both | pass | same muted line and link everywhere, no new colour |

ux-evaluate: 10 pass, 1 fail (older), 0 not checked, 0 not checkable. The one fail is on a part of the screen the diff did not change.

Guide findings against the real page: UX-07 fixed on all five tabs (Usage and Watch now above the fold); UX-08 fixed (and scope-aware); UX-09 fixed; UX-11 fixed (both Settings lines link "Agents", `settings-375.png`); UX-12 fixed (one computed colour on every empty line); UX-31 fixed (list first, line to copy in a closed `<details>`).

## Demonstration (review 2, real page, 375 and 1280)

| Screen | Before (`c43a4183` page, review 1's `shots-before`) | After (`4b81ddc9` page) |
|---|---|---|
| Usage, empty | six bare "No usage recorded in this period." lines | one step line under the period buttons with **Open First run**, above the cards; the cards keep one muted line |
| Watch, empty | "No plan limits yet." / "No tasks yet." bare, far down | **Open Agents** and **Open First run** right under the intro line, above the Machine card |
| Changes, empty by scope | plain text "on the Workspaces page" | "No repository in this scope." + **Show all workspaces and accounts**; click shows the other workspace's repo and focuses the heading |
| Changes, empty for real | plain text | "Add a repository to a workspace… **Open Workspaces**" |
| Board, Kit, Usage, empty by scope | bare lines | "…in this scope." + **Show all**; click goes to the "yet" / **Open First run** wording |
| Memory, Board, Kit, Agents, Settings | as in review 1 | unchanged since review 1 except the Memory wording ("kit memory, Claude Code memory of a confirmed account and easy-memory notes; the first ingest adds your projects") |

## P0 — Must Fix
None.

## P1 — Should Fix
None. Review 1's P1-1 (Usage and Watch next steps below the fold, B-a): fixed and seen on both widths.

## P2 — Recommended
None. Review 1's P2-1 (Changes not scope-aware): fixed, pinned by a failing-first test, seen on the real page.

## P3 — Optional
| # | File | Line | Finding | Conf | Action |
|---|---|---|---|---|---|
| P3-1 | `web/src/WatchView.jsx` | 172, 239, 285 to 295 | The empty parts keep "No plan limits yet." and "No tasks yet." under the new top lines that say the same first words (`watch-375.png`): the page repeats itself on an empty store. Deliberate (Supervisor's fix table: "the parts keep one short line") | 75 | none, or drop the first sentence from the top lines |
| P3-2 | `web/src/UsageView.jsx` | 364 to 377 | A chosen workspace with no repo shows two stacked lines before the cards: "No repos in this workspace… Open Workspaces" and "No usage recorded in this period for this scope. Show all…" (`scope-usage-375.png`). Both true, both have a link | 75 | none |
| P3-3 | `web/src/ChangesView.jsx` | 393 | A workspace is chosen and no workspace holds any repo: `scopedOut` is false and the line is the "Add a repository… Open Workspaces" text. Right by the code, but no page test pins this branch | 75 | optional page test next to the P2-1 test |
| P3-4 | `web/src/CopyCommand.jsx` `SignInCommand` (not in the diff) | n/a | fail (older): at 375 a filled Agents page with a just-made account has `scrollWidth` 621 from the unwrapped `CLAUDE_CONFIG_DIR=<path> claude` `<code>` (my temp path is long; the same on the page before the change). The guide's `scrollWidth` 375 row was measured on empty tabs | 75 | new ticket: let the code wrap (`overflow-wrap: anywhere`) |
| P3-5 | `web/src/Empty.jsx` `NoUsage` | 41 | "Pick a longer period" also shows on All time (no period is passed). Review 1's P3, left by the Supervisor | 75 | none |
| P3-6 | `docs/design/graphite-mint/Agents.dc.html` | 124 | the design artboard keeps "(README)". Review 1's P3, left by the Supervisor | 100 | none |

## Needs validation
None. Review 1's lead (**Show all** focus on a real scoped page) is validated: with the scope set to a workspace, on Board, Kit, Usage and Changes the click clears the scope and `activeElement` is the tab's `H1`.

Checked and fine (no finding): the new `scopedOut` has no effect when a session is the target (a source exists), reads `repoChoices(…, NO_SCOPE)` so it is true only when another workspace holds a repo; `NoUsage` shows only when the summary is `ready` with `messages === 0` and `Totals` keeps one plain muted line; the Watch top lines are shown only when the read is `ready`, so a failed refresh hides them with the data kept (`useWatched`); `Empty` hides its link when `onAction` is missing and every parent passes it; the Memory wording matches `memgraph.rs` sources as review 1 read them.

**Verdict: PASS** — 0 P0, 0 P1, 0 P2, 6 P3, 0 Needs validation. The Verification Command is green (2386 tests, build ok), every code file fails a test when put back to `main` (the four fix tests fail on the pre-fix code), review 1's P1-1 and P2-1 are fixed and seen on the real page at 375 and 1280 (steps on the first screen, scope wording with working **Show all** and focus), all six guide findings are fixed, must-not-touch files are untouched. The one `ux-evaluate` fail is older (P3-4). I did not tick any `verify` row.
