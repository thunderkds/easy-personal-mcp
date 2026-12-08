# TASK_GUIDE — T178: UX fixes 3 — empty states that say what to do next, with a link or button
**Date**: 2026-12-08
**Complexity Level**: C2
**Risk Level**: Low
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`

> Track: extended — UI components across several views. Page only: no route, no server change.
> Risk Low: texts, styles and layout of existing views; no write, no data change.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/frontend.md`, `memory/codebase-map.md`, `.claude/skills/ux-evaluate/SKILL.md` (baseline checks B-a..B-i), and the files below. Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-08, via the brain: "a UI/UX scan of the whole easy-personal web app (all tabs, 375 and 1280 widths, real app with ux-evaluate): list the problems found (consistency, labels, empty states, direction, layout) and make fix tickets for them, grouped sensibly. Mark each finding in the ticket or guide."

**Restated intent**:
> Each empty state below says in one or two lines what is missing and what to do next, with a link or button to the place where it is done, in one text style.

**Out of scope**: Brain's "not set up" (in T171), Scheduled's empty state (in T173), the Workflow tab's own flows (T169).

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [x] Every criterion traces to a finding

---

## Findings (UX scan, 2026-12-08)

Scan run on `main` (about `6cd8ddbd`) by a read-only scan helper: Rust `serve` in a throwaway home (env -i, temp `HOME`, empty agent root, temp store, fake `easy-brain`/`easy-note`/`claude`/`systemctl`/`crontab`), headless Chrome at 375x812 and 1280x900, empty (E) and made-up filled (S, S2, S3) data. Screenshots under `/tmp/claude-1000/s/633179455875/scratchpad/uxscan/shots` (scratch, may be gone: re-shoot at Stage 3 before fixing). Each finding is re-checked on the app before its fix; one that no longer shows is marked "not reproduced" in the review file.

| ID | Screen | Width | Check | Evidence (scratch) | What is wrong |
|---|---|---|---|---|---|
| UX-07 | Empty states: Board, Memory, Watch, Kit, Usage | both | B-f | `E/board-1280.png, E/memory-375.png, E/watch-375.png, E/kit-1280.png, E/usage-375.png` | Each says what is missing but not what to do, with no button or link: Board "No projects with usage on this machine.", Memory "No memory notes found.", Watch "No Claude account yet." / "No tasks yet.", Kit "easy-ui checks (overall) no data", Usage six cards "No usage recorded in this period" with no pointer to ingest or First run. (Brain and Scheduled parts are in T171 and T173) |
| UX-08 | Changes, empty | both | B-f / consistency | `E/changes-375.png, S2/changes-1280.png` | Says to add a repo "on the Workspaces page" with no link; Kit and Settings do link |
| UX-09 | Agents with no account found | both | B-f | `E/agents-375.png, E/agents-1280.png` | No "none found" line or next step; only the New account form |
| UX-11 | Settings | both | consistency | `E/settings-1280.png` | "Agents" is a link in the first card but plain text ("Confirm one in Agents first.") in the second |
| UX-12 | Empty-state text colour | both | B-i | `E/memory-375.png vs E/changes-375.png, E/kit-1280.png` | Some empty texts are bright white (Memory, Kit "no data"), the rest muted grey |
| UX-31 | Agents, filled | both | B-b / direction | `S3/agents-375.png` | The New account form stands before the list of found accounts; "Plan limits: add the status-line snippet (README)" has no link |

---

## Dependencies & Reachability

**Depends on**: T177

**Notes**: UX scan findings UX-07 (part), 08, 09, 11, 12, 31; after T177 because both change texts in the same views

**Entry point**: Board, Memory, Watch, Kit, Usage, Changes, Agents, Settings tabs

---

## Acceptance Criteria

| # | Criterion (testable) | Findings |
|---|---|---|
| 1 | Board, Memory, Watch, Kit and Usage empty states each have a next step and a link or button (e.g. to Workspaces, First run, Agents) | UX-07 |
| 2 | Changes' empty text links to Workspaces | UX-08 |
| 3 | Agents with none found says so and what to do | UX-09 |
| 4 | Every in-app place name in a hint is a link (Settings) | UX-11 |
| 5 | One empty-state component/class, one muted style | UX-12 |
| 6 | Agents lists found accounts first, the New account form after; the status-line hint links to its README section or shows the snippet | UX-31 |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | each finding above | fixed, or "not reproduced" with a screenshot | `ux-evaluate` at 375 and 1280, before and after images in the review file |
| 2 | each criterion | a page test that pins the new text, element or class where testable | `npm test` |
| 3 | existing page tests | pass; pinned texts that change on purpose are listed | `npm test` |
| 4 | every tab at 375 | `scrollWidth` 375, no target under 44px (as the scan measured) | real run |

### Verification Command

```bash
(cd web && npm test && npm run build)
```

### Evidence

> Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T178.md`.

---

## Demonstration

> See `tasks/TASK_REVIEW_T178.md`.

---

## UI / Design Acceptance Criteria

Existing tokens only; no new colour. `ux-evaluate` at 375px and 1280px, one before/after pair per finding.

| User goal | Flow / state | Pass condition (observable) |
|---|---|---|
| know what to do on an empty tab | each empty tab | one or two lines and one link or button |
| find my accounts | Agents, filled | the list first |

## Approach

**Pattern reference**: Kit's "Open Workspaces" link, Settings' "Agents" link; the app's tab switch in `App.jsx`.
**Vital slice**: the findings listed above, nothing else.
**Cut list**: other polish noticed while fixing (add it to the review file as a new finding, do not fix it here).

## Edge Case Checklist

- [ ] A link to another tab moves focus to that tab's heading
- [ ] Empty because of a filter (scope) vs empty for real: say which
- [ ] Pin-test pre-flight: grep the changed texts and class names in `web/src/*.test.jsx` and `web/test/`
- [ ] Files also planned by T166–T175: touch only the lines of these findings

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/Empty.jsx (new, small) or a class in app.css` | one empty-state look |
| `web/src/BoardView.jsx, MemoryView.jsx, WatchView.jsx, KitView.jsx, UsageView.jsx, ChangesView.jsx` | texts and links |
| `web/src/AgentsView.jsx, SettingsView.jsx` | order, links |
| `web/src/*.test.jsx` | tests |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `rust/`, `src/` | No server change |
| `web/src/BrainView.jsx`, `brain.css` | Brain findings belong to T171 (T170 works there) |
| `web/src/JobsView.jsx` | Scheduled findings belong to T173 |
| `web/src/FlowEditor.jsx` | Editor findings belong to T166/T168 |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Standing owner rule |

## Test Plan

Re-shoot each finding on the app (the scan's throwaway-home recipe), then a failing page test where the fix is testable, then the fix, then the after images. **Never run the real `easy-brain`**, never start the server with the owner's real `HOME`. Push nothing.

## Completion Checklist

- [ ] Each finding fixed or marked "not reproduced"
- [ ] Implementation done, test first where testable
- [ ] `code-review` run (Risk Low)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T178.md`
- [ ] UI Evidence rows filled
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
