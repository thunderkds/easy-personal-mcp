# TASK_GUIDE — T179: UX fixes 4 — one look for actions, sections and filters
**Date**: 2026-12-08
**Complexity Level**: C2
**Risk Level**: Low
**Priority**: P3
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
> Primary actions share one style and stand out, sections use one framing, filter labels share one style, and the Board and Workspaces cards say each thing once.

**Out of scope**: Brain's rows outside cards (UX-14 Brain part, in T171); the Workflow editor (T166/T168).

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [x] Every criterion traces to a finding

---

## Findings (UX scan, 2026-12-08)

Scan run on `main` (about `6cd8ddbd`) by a read-only scan helper: Rust `serve` in a throwaway home (env -i, temp `HOME`, empty agent root, temp store, fake `easy-brain`/`easy-note`/`claude`/`systemctl`/`crontab`), headless Chrome at 375x812 and 1280x900, empty (E) and made-up filled (S, S2, S3) data. Screenshots under `/tmp/claude-1000/s/633179455875/scratchpad/uxscan/shots` (scratch, may be gone: re-shoot at Stage 3 before fixing). Each finding is re-checked on the app before its fix; one that no longer shows is marked "not reproduced" in the review file.

| ID | Screen | Width | Check | Evidence (scratch) | What is wrong |
|---|---|---|---|---|---|
| UX-13 | Primary action buttons | both | B-i / B-a | `E/workflow-1280.png, E/live-1280.png, E/workspaces-1280.png, S3/workspaces-add-375.png` | Three styles: "New flow" filled green, "New session" green outline, "+ Add workspace", Agents "Create" and the new-workspace "Save" plain grey; there the main action is not the most prominent |
| UX-14 | Section framing (Usage, Warnings) | both | B-c | `E/usage-1280.png, E/warnings-plan-375.png` | Bare headings and cards mixed: Usage "Session timeline", Warnings "Saved reports"; Usage "Outlier sessions" heading bigger than its neighbours. (Brain part in T171) |
| UX-23 | Board, filled | both | consistency / labels | `S2/board-1280.png, S2/board-375.png` | Every card repeats "Add this repo to a workspace to run it" under a disabled Run while the page line gives a second reason; a column is "Closed (will not do) (0)"; the "Done (1)" header is styled as a button unlike the others |
| UX-24 | Filter and picker labels | 1280 | B-i | `S2/board-1280.png, S2/memory-1280.png, S3/changes-1280.png, S3/live-past-1280.png` | Three label styles: Board "project" (lowercase mono), Memory "Project" and Changes "Repository" (sans), Live Past "Project/Kind/From/To" (mono) |
| UX-32 | Workspaces card, filled | 1280 | labels / B-a | `S3/workspaces-1280.png` | One select has two labels ("Copy a Claude command" and "Command"); four stacked buttons with none marked as main |

---

## Dependencies & Reachability

**Depends on**: T178

**Notes**: UX scan findings UX-13, 14 (part), 23, 24, 32; after T178 because both touch the same views

**Entry point**: Live, Workspaces, Agents, Usage, Warnings, Board, Memory, Changes tabs

---

## Acceptance Criteria

| # | Criterion (testable) | Findings |
|---|---|---|
| 1 | One primary button style (`.solid`) for the main action of each screen: New session, Add workspace, Create, Save | UX-13 |
| 2 | Usage and Warnings sections all in cards with the same heading size | UX-14 |
| 3 | Board: the Run reason said once (page line or card, not both); column names without double brackets; all column headers alike (a toggle keeps its button role but looks like a header) | UX-23 |
| 4 | One filter-label style and one word ("Project") across Board, Memory, Changes, Live Past | UX-24 |
| 5 | Workspaces card: one label per control; one main button | UX-32 |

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

> Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T179.md`.

---

## Demonstration

> See `tasks/TASK_REVIEW_T179.md`.

---

## UI / Design Acceptance Criteria

Existing tokens only; no new colour. `ux-evaluate` at 375px and 1280px, one before/after pair per finding.

| User goal | Flow / state | Pass condition (observable) |
|---|---|---|
| find the main action | each screen | one filled button, most prominent |
| filter a list | Board, Memory, Changes, Live Past | same label look |

## Approach

**Pattern reference**: `.solid` on New flow (`WorkflowView.jsx`), the card + `h2` sections of Kit.
**Vital slice**: the findings listed above, nothing else.
**Cut list**: other polish noticed while fixing (add it to the review file as a new finding, do not fix it here).

## Edge Case Checklist

- [ ] Board's Done toggle keeps `aria-expanded`
- [ ] T174 (board moves) also changes BoardView: touch only these lines
- [ ] Pin-test pre-flight: grep the changed texts and class names in `web/src/*.test.jsx` and `web/test/`
- [ ] Files also planned by T166–T175: touch only the lines of these findings

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/app.css` | button, section, label styles |
| `web/src/LiveView.jsx, NewSession.jsx, WorkspacesView.jsx, AgentsView.jsx` | primary buttons |
| `web/src/UsageView.jsx, WarningsPlanView.jsx, SavedReports.jsx` | sections |
| `web/src/BoardView.jsx` | Run reason, headers |
| `web/src/MemoryView.jsx, ChangesView.jsx, PastSessions.jsx` | filter labels |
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
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T179.md`
- [ ] UI Evidence rows filled
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
