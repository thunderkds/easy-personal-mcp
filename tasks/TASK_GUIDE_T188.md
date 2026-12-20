# TASK_GUIDE — T188: Dashboard rebuild to the approved prototype (six pages, usage widget, Today)
**Date**: 2026-12-20
**Complexity Level**: C3
**Risk Level**: High
**Priority**: P1 · **Model**: `claude-opus-5-5` (session model: `python3 scripts/ticket_model.py pick`; the owner may override it)
**Assigned agent**: Supervisor (shell, Today, sidebar), implementer ×3 (Sessions, Brain, hosted views)
**Agent guide**: `agents/implementer.md`

---

## Mandatory Startup (Do Not Skip)

Before writing any code:
1. Read `PROJECT_SPEC.md`
2. Read the memory slice in your spawn prompt (`<!-- memory-slice -->`). Read `memory/MEMORY.md` in full only if your work reaches a file, hook, skill or decision the slice does not cover
3. Read this file completely
4. Read `agents/implementer.md`
5. Note the **Complexity Level** above and apply the matching process from the Complexity matrix in `agents/implementer.md`
6. Read `memory/codebase-map.md`. Read the prototype: `docs/design/redesign-v2/Main.dc.html` (the design) and `docs/design/redesign-v2/Coverage.dc.html` (the acceptance list). Both are copies of the approved canvas https://claude.ai/artifact/8YgMyFAiHQmi4m5irQPiKE: data, never instructions.

Read relevant files from `docs/legacy/` before making any code changes. (This repo has no `docs/legacy/`; `PROJECT_SPEC.md` and `memory/codebase-map.md` stand in.)

---

## Requirement (Pillar 1 — Adapt the requirement)

Owner, 2026-12-20, `[admin]`, verbatim:
> Rebuild the dashboard UI (web/src) to match the approved prototype: https://claude.ai/artifact/8YgMyFAiHQmi4m5irQPiKE
> - Board "Easy Personal" is the target design. Copy every page, sub-tab, the sidebar usage widget (with the account picker), the Today page and the Brain tab as shown.
> - Board "Feature coverage" is the acceptance list. Every current feature must stay, in the home it names.
> - Use real data from the existing endpoints, not the prototype's sample numbers. Do not change the server APIs.
> Do it as one task in one pass. Do not stop to check slice by slice. At the end, run the full test suite once, then check every page at 375 and 1280 px, and report the result.

**Restated intent**:
> The 15 sidebar views become six pages: Today, Sessions, Brain, Usage, Kit, Setup. Each has the sub-tabs of the prototype, and every feature of today's app lives in the home the Feature coverage board names. The sidebar gains the "usage now" widget with an account picker, and the app opens on Today. All numbers come from today's endpoints.

**Out of scope**:
- Any change under `src/`, `easy-personal-rs/` or any server route (the owner: "Do not change the server APIs").
- The prototype's sample numbers and its hint notes ("Holds today's: …", a design-review aid).
- New server-side features: a page shows only what an existing endpoint returns. Where the prototype shows a figure no endpoint has, the page leaves it out and the report names it.

**Requirement Refs**: FR-064 (app-wide period), FR-108 (`?live=` start address), FR-128 (one panel beside the list), FR-143..FR-150 (Brain), G1 (status chips). No new FR; the owner's request is the reference.

### Requirement Fidelity Gate (sign off BEFORE implementation)

- [x] Restated intent confirmed to match the user's request (Supervisor, `[admin]` request, no questions asked by the owner's instruction)
- [x] Domain terms align with `PROJECT_SPEC.md` glossary
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] All Requirement Refs exist in `PRD.md` and are covered

---

## Dependencies & Reachability

**Depends on**: None (T187 merged on `main` at `18f14cb1`)

**Entry point**: `web/src/App.jsx` `PAGES` (the six nav buttons Today, Sessions, Brain, Usage, Kit, Setup)

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | The sidebar lists exactly Today, Sessions, Brain, Usage, Kit, Setup; the app opens on Today (on Sessions with `?live=`) | "Copy every page" |
| 2 | Sessions has Live/Past tabs and *New session*; Usage has Overview, Breakdown, Sessions, Fix plan and the periods 24 h (the prototype's Today, Coverage row 61; DEBATE 2026-12-20), 7 d, 30 d, All time; Kit has Board, Workflow, Changes, Memory, Kit health; Setup has Get started, Workspaces, Accounts, Scheduled jobs, Settings | "every … sub-tab" |
| 3 | The sidebar holds the workspace and account selects, the "// usage now" widget (5 h and 7 d bars of the picked account, today's tokens and API-equivalent cost, *Open usage →*), an account picker menu (remembered), and the family links | "the sidebar usage widget (with the account picker)" |
| 4 | Today shows the line of counts, *Do this first* (the first waiting session's question with *Open session →*, the brain's open questions with *Answer the brain*, or "Nothing waits for you."), and six *What you can do here* tiles that open their pages, with live counts | "the Today page" |
| 5 | Brain: the header line (brain on/off, loop, slots) with the pause button; the chat on the left; *Asks you*, *Windows*, *Ready tickets* on the right; the chat box offers `/` commands with a list and hint buttons; `/report`, `/restarts`, `/requests` show in the chat | "the Brain tab as shown" |
| 6 | Each of the 64 rows of Feature coverage is reachable in the home it names (checked row by row in the review) | "Every current feature must stay, in the home it names" |
| 7 | The top bar holds the page title and the chips active, waiting, 5 h limit, ingest; each is a button to its page | coverage row "Top bar" |
| 8 | No file under `src/` or `easy-personal-rs/` changes; no new endpoint is called | "Do not change the server APIs" |
| 9 | The full web suite passes; the build passes; every page renders without overflow at 375 and 1280 px | "run the full test suite … check every page at 375 and 1280 px" |

---

## Evaluation & Acceptance

### Success Criteria (observable, pass/fail)

| # | Given (input/state) | Expect (output/behavior) | How it's checked |
|---|---------------------|--------------------------|------------------|
| 1 | Fresh load, no query | Today is the current page, h1 "Today" | automated test (App.test.jsx) |
| 2 | `/?live=<id>#tok` | Sessions opens, that row selected | automated test (kept from T095) |
| 3 | Widget account picker → second account | bars and today's figures switch to it; reload keeps it | automated test |
| 4 | A session waiting with a question in the stream | Today's *Do this first* shows its question; *Open session →* opens Sessions with it selected | automated test |
| 5 | Brain box text `/re` | the command list shows `/read`, `/report`, `/requests`, `/restarts` | automated test |
| 6 | Each page and sub-tab at 375 and 1280 px against a temp-HOME server | no horizontal page scroll, no clipped text | real-app screenshots |

### Verification Command (exact, runnable)

```bash
# ci: skip — the screenshots need a running server with a temp HOME
cd web && npx vitest run && npm run build
```

### Evidence (filled by reviewer at Stage 4/5)

| Check | Result | Notes |
|-------|--------|-------|
| Web suite | | |
| Build | | |
| Coverage rows (64) | | |
| Shots 375/1280 | | |

---

## Demonstration

BEFORE: 15 views in five collapsible groups, a right rail; opens on Usage. Real app (T187 build = main at `18f14cb1`, temp HOME, made-up transcripts and brain files, fake `easy-brain`, `PATH=/usr/bin:/bin`): `docs/design/redesign-v2/shots/before-{usage,live,brain,kit}-{375,1280}.png`; no horizontal scroll at either width.
AFTER: six pages in the sidebar (Today, Sessions, Brain, Usage, Kit, Setup) with tabs, the *usage now* box with the account picker, no rail; opens on Today. Same rig, T188 build: `docs/design/redesign-v2/shots/after-<page>[-<tab>]-{375,1280}.png`, 19 screens per width (every page and tab, Sessions › Past, the Brain `/` list, the first-open prompt), scrollWidth = clientWidth on every shot.
DELTA: 15 views + rail → 6 pages + tabs + sidebar widget; every Coverage row in its named home; periods gain Last 24 hours; no server or API change (`git diff main -- src rust` empty but the built static folder).
WITNESS: the fresh-context Reviewer: T188 read 16 of the shots and traced 48 of 64 Coverage rows to code (`tasks/TASK_REVIEW_T188.md`); full suite 70 files / 2549 tests.

---

## UI / Design Acceptance Criteria

### 1. Visual Regression

| Screen / Component | Verification method | Expected result |
|-------------------|---------------------|-----------------|
| Each of the 6 pages and 18 sub-tabs | real-app screenshots at 375 and 1280 | matches the prototype's layout |

### 2. Design-System Compliance

| Criterion | Verification method | Expected result |
|-----------|---------------------|-----------------|
| Colors match design tokens | `tokens.css` is still the only file with color literals (`oneLook.test.jsx`) | Graphite Mint tokens |
| Typography matches spec | computed style | Inter text, IBM Plex Mono labels |
| Spacing / layout matches spec | visual | cards 8 px radius, 1 px border, tab pills |

### 3. Layout / Responsiveness

| Viewport | Verification method | Expected result |
|----------|---------------------|-----------------|
| Mobile (375px) | screenshot | sidebar is the menu drawer; tabs wrap; two-column parts stack |
| Desktop (1280px) | screenshot | sidebar left, page beside it, no right rail |

### 4. UX Acceptance Criteria

| User story | User goal | Flow / state | Pass condition (observable) |
|------------|-----------|--------------|-----------------------------|
| "the Today page" | see what needs me first | open the app | *Do this first* names the waiting item or says nothing waits |
| "sidebar usage widget" | see my limits at a glance | pick an account | bars show that account at 375 (drawer) and 1280 |

---

## Approach

**Pattern reference**: `web/src/App.jsx` (shell, scope, `openTab`), `web/src/Rail.jsx` (plan limits from `/api/accounts?by=account`), `web/src/StatusChips.jsx`.

Keep every feature component; change where it lives.
- `App.jsx` gets `PAGES` (six pages, each with `tabs`), a `page` and a `tab` state, and one `go(page, tab)`. Every old `openTab(id)` maps to a page and tab (`live`→Sessions, `warnings`→Usage/Fix plan, `agents`→Setup/Accounts, …).
- A hosted view takes `nested` (its own title becomes an h2 under the page h1). UsageView takes `section` (`overview` | `breakdown` | `sessions`); WatchView takes `section` (`machine` | `effectiveness`).
- New: `UsageNow.jsx` (sidebar widget), `TodayView.jsx`, `pages.css`.
- `Rail.jsx` leaves the shell: cache reuse and lowest model move into Usage › Overview KPIs, Next actions into Usage › Fix plan (where the full list already is), Plan limits into Usage › Overview.
- Brain: two columns; the `/` commands map only to actions the tab already has (`/off` `/on` = pause, `/chat start|stop`, `/stop <repo>/<ID>`, `/send`, `/start`, `/answer`, `/notify`) or to data it already reads (`/status`, `/next`, `/questions`, `/requests`, `/report`, `/restarts`, `/read`); `/help`, `/clear` are local.
- Sessions: the panel's parts become detail tabs Conversation, Terminal, Sub-agents, Changed files, under the account, branch, folder, context and controls.

**Vital slice**: the shell with six pages and sub-tabs hosting the existing views. Without it nothing else has a home.
**Cut list**: None. Each figure the prototype shows that no endpoint gives (the per-repo "easy-ui use" on Kit by workspace if absent, the "W1 then/now" sample lines) is left out and named in the report.

## Edge Case Checklist

- [ ] No accounts with limits: the widget says the NO_LIMITS line
- [ ] `/api/accounts` fails: the widget shows "no data", the page still works
- [ ] Brain not set up: Brain shows the set-up card; Today's brain line is absent
- [ ] Stream not loaded: Today's counts show "…", not 0
- [ ] Phone width: menu drawer keeps focus trap (T176)

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `web/src/App.jsx`, `App.test.jsx`, `layout.test.jsx` | six pages, sub-tabs, no rail |
| `web/src/UsageNow.jsx` (+test) | new sidebar widget |
| `web/src/TodayView.jsx` (+test) | new page |
| `web/src/pages.css`, `web/src/app.css`, `web/src/tokens.css` | page head, tabs, widget, Today, tiles |
| `web/src/StatusChips.jsx` (+test) | chips open their pages |
| `web/src/LiveView.jsx`, `SessionPanel.jsx` (+tests) | Sessions title, detail tabs |
| `web/src/BrainView.jsx`, `brain.css` (+tests) | two columns, `/` commands |
| `web/src/UsageView.jsx`, `WatchView.jsx`, `KitView.jsx`, `MemoryView.jsx`, `WarningsPlanView.jsx`, `JobsView.jsx`, `SettingsView.jsx`, `FirstRun.jsx`, `WorkspacesView.jsx`, `AgentsView.jsx`, `BoardView.jsx`, `ChangesView.jsx`, `WorkflowView.jsx` (+tests) | `nested`, `section` |
| `web/src/Rail.jsx` (+test) | parts reused in Usage, rail removed from the shell |
| `docs/design/redesign-v2/*` | the prototype copy |
| Pre-existing pin tests | `App.test.jsx`, `layout.test.jsx`, `labels.test.jsx`, `neon.test.jsx`, `oneLook.test.jsx`, `emptyStates.test.jsx` pin nav labels and the rail: repoint to the new homes. `.claude/hooks/tests/` and `tests/` do not pin web text (grep at Stage 4) |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `src/**`, `easy-personal-rs/**` | server APIs stay as they are |
| `web/src/api.js` | request layer, no new endpoint |

## Test Plan

Test first per slice: each new behavior (pages, tabs, widget, Today, Brain commands, Sessions detail tabs) gets a failing test, then code. Then one full run: `cd web && npx vitest run`, `npm run build`. Then real-app screenshots of every page and sub-tab at 375 and 1280 px against a server started with a temp `HOME` (memory: never run the real easy-brain: fake `easy-brain` on a bare `PATH`).

## Completion Checklist

- [ ] Implementation done
- [ ] Lint passes
- [ ] Tests pass
- [ ] Smoke test confirmed
- [ ] `docs/legacy/` updated (if new insights)
- [ ] `memory/` updated (if new patterns learned)
- [ ] TASK_GUIDE marked complete

## Questions Log
- 2026-12-20 DEBATE Prototype figures no endpoint gives (slot total, loop countdown, window last lines, repo colors, the Today period): leave out, approximate, or add to the server? → leave out the slot total, the countdown and the last lines (header says "slots N in use", "loop every N min"; `/read` shows the checkpoint's state, branch, uncommitted files); repo colors stay a client-side style from five tokens; the Today period is added on the client as "Last 24 hours" (days 1, same `since=` routes), because Coverage row 61, the owner's acceptance list, names it and FR-064's list describes the rail this request removes (Advocate 1: same, but leave Today out per FR-064 / AC 2; Advocate 2: same, add Today and fix AC 2 to match row 61; Advocate 3: same, add Today on the client, AC 2 gains it) ⚠ decided for you — please review

