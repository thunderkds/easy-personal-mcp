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
