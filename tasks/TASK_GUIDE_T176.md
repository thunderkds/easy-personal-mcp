# TASK_GUIDE — T176: UX fixes 1 — layout: phone width, wide tables and the top bar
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
> Every finding below about layout is fixed: nothing is cut at the right edge at 375 or 1280, wide tables stay readable, the top bar keeps its parts in one place, and the phone menu reads as a menu over the page.

**Out of scope**: the Scheduled jobs table (UX-18, in T173); the Brain restarts table (UX-22, in T171); texts and wording (T177).

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [x] Every criterion traces to a finding

---

## Findings (UX scan, 2026-12-08)

Scan run on `main` (about `6cd8ddbd`) by a read-only scan helper: Rust `serve` in a throwaway home (env -i, temp `HOME`, empty agent root, temp store, fake `easy-brain`/`easy-note`/`claude`/`systemctl`/`crontab`), headless Chrome at 375x812 and 1280x900, empty (E) and made-up filled (S, S2, S3) data. Screenshots under `/tmp/claude-1000/s/633179455875/scratchpad/uxscan/shots` (scratch, may be gone: re-shoot at Stage 3 before fixing). Each finding is re-checked on the app before its fix; one that no longer shows is marked "not reproduced" in the review file.

| ID | Screen | Width | Check | Evidence (scratch) | What is wrong |
|---|---|---|---|---|---|
| UX-01 | Top bar on tabs with a scope line (Board, Changes, Memory, Usage, Warnings, Kit, Workflow) | 375 | consistency / B-c | `E/changes-375.png, E/memory-375.png vs E/live-375.png` | The Note button sits right after the title and moves with the title's length; on other tabs it is at the right edge |
| UX-03 | Top bar status chips | 375 | B-h | `E/live-375.png, S/live-375.png` | The chip row is cut at the right edge ("0 activ", "no tim"); the chips run to x=608 in a strip that scrolls sideways |
| UX-15 | Usage KPI tiles | 1280 | B-c | `E/usage-1280.png, S3/usage-1280.png` | 4 tiles in a 3-column grid leave "Cache hit ratio" alone in its row next to two empty cells |
| UX-16 | Usage tables | both | B-h / B-c | `S3/usage-375.png, S3/usage-1280.png` | "By model" breaks claude-sonnet-4-5 over 3 lines; "By tool" is cut at the right ("API-equ…") even at 1280; the session timeline breaks the model name at 375 |
| UX-17 | Watch, Effectiveness table | 1280 | B-c | `S2/watch-1280.png` | The table is cut at the right at desktop width (last header "Do…") |
| UX-19 | Live session card | 375 | B-h | `S/live-375.png, S3/live-new-375.png` | The attention badge is cut ("needs attention: Read · hung or wa…") |
| UX-34 | Menu drawer | 375 | B-h | `S3/menu-375-fold.png` | The drawer opens with no dimming behind it; cut page text stays visible beside it |

---

## Dependencies & Reachability

**Depends on**: None

**Notes**: UX scan findings UX-01, 03, 15, 16, 17, 19, 34; UX-18 is in T173, UX-22 in T171

**Entry point**: the top bar (`App.jsx`), Usage, Watch, Live tabs

---

## Acceptance Criteria

| # | Criterion (testable) | Findings |
|---|---|---|
| 1 | The Note button has one fixed place in the top bar on every tab, at both widths | UX-01 |
| 2 | The status chips wrap or fold at 375; nothing is cut | UX-03 |
| 3 | KPI grids have no lone tile next to empty cells (column count follows the tile count) | UX-15 |
| 4 | Usage and Watch tables: model and tool names do not break inside a word; a table wider than its card scrolls inside its own frame with a visible cue, or becomes label/value rows at 375 | UX-16, UX-17 |
| 5 | The Live attention badge wraps or shows its full text on focus/tap | UX-19 |
| 6 | The phone menu dims the page behind it; a tap on the dim area closes it; focus stays in the menu while open | UX-34 |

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

> Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T176.md`.

---

## Demonstration

> See `tasks/TASK_REVIEW_T176.md`.

---

## UI / Design Acceptance Criteria

Existing tokens only; no new colour. `ux-evaluate` at 375px and 1280px, one before/after pair per finding.

| User goal | Flow / state | Pass condition (observable) |
|---|---|---|
| use the app on a phone | any tab at 375 | no text cut at the right; chips readable |
| read a table | Usage, Watch at 1280 | names on one line; the whole table reachable |
| open the menu | menu at 375 | the page is dimmed; one tap outside closes it |

## Approach

**Pattern reference**: Brain's label/value tables at 375 (`brain.css`), `.table-wrap table-frame` in `JobsView.jsx`/`app.css`, the top bar in `App.jsx`.
**Vital slice**: the findings listed above, nothing else.
**Cut list**: other polish noticed while fixing (add it to the review file as a new finding, do not fix it here).

## Edge Case Checklist

- [ ] Very long project and model names
- [ ] Reduced motion for the drawer
- [ ] Keyboard: Escape closes the drawer and returns focus to the menu button
- [ ] Pin-test pre-flight: grep the changed texts and class names in `web/src/*.test.jsx` and `web/test/`
- [ ] Files also planned by T166–T175: touch only the lines of these findings

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/App.jsx` | top bar, menu drawer |
| `web/src/app.css` | top bar, chips, grid, tables, drawer |
| `web/src/UsageView.jsx` | tiles, tables |
| `web/src/WatchView.jsx` | effectiveness table |
| `web/src/LiveView.jsx` | attention badge |
| `web/src/*.test.jsx` | tests of the changed parts |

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
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T176.md`
- [ ] UI Evidence rows filled
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
