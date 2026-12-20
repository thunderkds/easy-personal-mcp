# TASK_GUIDE — T193: Labs switch — the rail shows Today, Usage and Setup; the rest behind Labs
**Date**: 2026-12-20
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P1 · **Model**: `claude-opus-5-5` (session model)
**Assigned agent**: implementer
**Agent guide**: `agents/implementer.md`

---

## Mandatory Startup (Do Not Skip)

Before writing any code:
1. Read `PROJECT_SPEC.md`
2. Read the memory slice in your spawn prompt (`<!-- memory-slice -->`). Read `memory/MEMORY.md` in full only if your work reaches a file, hook, skill or decision the slice does not cover
3. Read this file completely
4. Read `agents/implementer.md`
5. Note the **Complexity Level** above and apply the matching process from the Complexity matrix in `agents/implementer.md`
6. C2: read `memory/codebase-map.md` for the `web/` layout.

Read relevant files from `docs/legacy/` before making any code changes. (This repo has no `docs/legacy/`; `PROJECT_SPEC.md` stands in.)

---

## Requirement (Pillar 1 — Adapt the requirement)

Owner, 2026-12-20, verbatim: "let do all" and "do all and test in final", which approve the plan from the usability investigation that day. Steps 4 and 5 of that plan: "Freeze the features that copy other tools: the Live terminal, answer bridge, Brain chat, Jobs, Workflow and Board. Hide them behind Labs; nothing gets deleted." and "Keep the dashboard as a weekly review: Today, Usage and Plan."

Context: the owner codes in herdr and chats in Claude. In 30 days, 0 sessions were started from the app. The rail has six pages and 13 tabs.

**Restated intent**:
> With Labs off (the default), the rail shows only **Today**, **Usage** (Overview, Breakdown, Sessions, Fix plan) and **Setup** (Get started, Workspaces, Accounts, Settings). Settings has a **Labs** switch, "Show Labs pages". Turned on, it brings back **Sessions**, **Brain**, **Kit** and the **Scheduled jobs** tab, as they are today. Nothing is deleted. A link or alert that opens a hidden page still opens it.

**Out of scope**:
- Removing or changing any view, route, API or test of the hidden pages.
- The answer bridge's own Settings switch (it stays as it is. It is off unless the owner turned it on).
- The Rust/Python backends.

**Requirement Refs**: FR-162 (T188 six-page dashboard, amended: Labs hides three pages and one tab by default).

### Requirement Fidelity Gate (sign off BEFORE implementation)

- [x] Restated intent confirmed to match the user's request (Supervisor, 2026-12-20)
- [x] Domain terms align with `PROJECT_SPEC.md` glossary
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] Requirement Refs exist in `PRD.md`

---

## Dependencies & Reachability

**Depends on**: None
**Entry point**: `Show Labs pages`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | First start, nothing in localStorage: the rail lists exactly Today, Usage, Setup; Setup's tabs are Get started, Workspaces, Accounts, Settings | "Today, Usage and Plan" |
| 2 | Settings shows a switch labelled "Show Labs pages", off by default, with a one-line note naming what it brings back | "behind Labs" |
| 3 | Switch on: the rail lists all six pages again, and Setup shows Scheduled jobs; the choice survives a reload (localStorage key `easy-personal.labs`) | "nothing gets deleted" |
| 4 | Labs off, something asks for a hidden page (an alert's "open session", a link to Kit/Board, `?page=` start): the page opens and works | hidden, not blocked |
| 5 | Labs off and the last page opened was a hidden one: after a reload the app opens on Today | no dead rail entry |
| 6 | Keyboard navigation of the rail (the existing roving focus) skips nothing and never reaches a hidden page | no regression |
| 7 | All web tests pass (`npx vitest run`) and `npm run build` succeeds. Tests that click a Labs page turn Labs on first (one helper), and say why | no regression |

---

## Evaluation & Acceptance (How we know the agent worked correctly)

### Success Criteria (observable, pass/fail)

| # | Given (input/state) | Expect (output/behavior) | How it's checked |
|---|---------------------|--------------------------|------------------|
| 1 | empty localStorage | rail = Today, Usage, Setup | vitest |
| 2 | click "Show Labs pages" | rail = 6 pages; reload keeps it | vitest |
| 3 | Labs off, `openSession(id)` | Sessions page shows that session | vitest |
| 4 | 375 px and 1280 px | rail and Settings switch readable | screenshots (ux-evaluate) |

### Verification Command (exact, runnable)

```bash
cd web && npx vitest run && npm run build
```

### Evidence (filled by reviewer at Stage 4/5)

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T193.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T193.md`.

---

## UI / Design Acceptance Criteria

### 1. Visual Regression

| Screen / Component | Verification method | Expected result |
|-------------------|---------------------|-----------------|
| Rail, Labs off and on | LLM vision on screenshots | three entries vs six, same style as today |
| Settings, Labs block | LLM vision on screenshots | switch in the style of the existing Settings switches |

### 2. Design-System Compliance

| Criterion | Verification method | Expected result |
|-----------|---------------------|-----------------|
| Colors match design tokens | CSS audit | only `tokens.css` variables, no new colour |
| Typography matches spec | visual | as the other Settings blocks |
| Spacing / layout matches spec | visual | as the other Settings blocks |

### 3. Layout / Responsiveness

| Viewport | Verification method | Expected result |
|----------|---------------------|-----------------|
| Mobile (375px) | screenshot | rail and switch fit, no overflow |
| Desktop (1280px) | screenshot | as today, fewer rail entries |

### 4. UX Acceptance Criteria

| User story | User goal | Flow / state | Pass condition (observable) |
|------------|-----------|--------------|-----------------------------|
| "Keep the dashboard as a weekly review" | open the app and see only what matters | first start | rail shows Today, Usage, Setup |
| "Hide them behind Labs; nothing gets deleted" | get a hidden page back | Settings → Show Labs pages | Sessions, Brain, Kit return in the rail at once |

---

## Approach

**Pattern reference**: `web/src/App.jsx` `readScope` / `STORAGE_KEY` (localStorage read with a safe fallback) and the switches in `web/src/SettingsView.jsx`.
**Vital slice**: a `labs` flag read from localStorage. `PAGES` entries and tabs get `labs: true`. The rail and the tab bar filter by it. One switch in Settings.
**Cut list**: no server-side setting (localStorage is enough for one owner on one machine); no per-page choice.

Mark `sessions`, `brain`, `kit` and the `jobs` tab `labs: true`. Filter only what the rail and the tab bar draw. `PAGES.find` for navigation stays unfiltered, so AC4 holds. On start with Labs off, if the remembered page is a Labs page, open Today (AC5). Write the tests first.

---

## Edge Case Checklist

- [ ] localStorage unreadable or holding junk: Labs is off, nothing throws
- [ ] Turning Labs off while on a Labs page: stay on it (no jump). The rail just drops the entry
- [ ] Setup's first tab is still `start` (FIRST_TAB) with Labs off
- [ ] Brain badge (`brain` state) is not computed for a hidden rail entry in a way that throws
- [ ] Pin-test pre-flight: grep `web/src/*.test.jsx` for `'Sessions'`, `'Brain'`, `'Kit'`, `Scheduled jobs` rail clicks, and `layout.test.jsx` / `Rail.test.jsx` / `App.test.jsx` counts of rail entries
- [ ] Stale references: README "six-page dashboard" and the `site/` pages: add one line that Labs hides three of them by default

---

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `web/src/App.jsx` | `labs` flag, filtered rail and tabs, start-page fallback |
| `web/src/SettingsView.jsx` | the "Show Labs pages" switch |
| `web/src/*.test.jsx` | new tests; existing Labs-page tests turn Labs on via one helper |
| `README.md` | one line on Labs |
| Pre-existing pin tests | see the checklist; repoint, never delete |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `rust/`, `src/` | T190/T191/T192 work there |
| the views of the hidden pages | frozen, not changed |

---

## Test Plan

vitest first (AC1–AC6), then the full suite and build, then 375/1280 screenshots with `ux-evaluate` against a dev server on a temp `HOME` (see the `verify` skill; never the owner's real easy-brain).

---

## Completion Checklist

- [ ] Implementation done
- [ ] Self-review: `Skill({ skill: "code-review" })` run
- [ ] Lint passes
- [ ] Tests written AND pass, output pasted into `tasks/TASK_REVIEW_T193.md`
- [ ] `Skill({ skill: "verify" })` run
- [ ] Supervisor notified: task ready for Stage 4 review
