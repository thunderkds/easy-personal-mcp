# TASK_GUIDE — T177: UX fixes 2 — labels and wording: one name for one thing, no internal words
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
> Every finding below about labels is fixed: a value has one name everywhere, the nav and page titles match, no internal word reaches the page, and texts say what they mean.

**Out of scope**: Brain's Needs me / Needs you names (UX-21, in T171); empty-state direction (T178).

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [x] Every criterion traces to a finding

---

## Findings (UX scan, 2026-12-08)

Scan run on `main` (about `6cd8ddbd`) by a read-only scan helper: Rust `serve` in a throwaway home (env -i, temp `HOME`, empty agent root, temp store, fake `easy-brain`/`easy-note`/`claude`/`systemctl`/`crontab`), headless Chrome at 375x812 and 1280x900, empty (E) and made-up filled (S, S2, S3) data. Screenshots under `/tmp/claude-1000/s/633179455875/scratchpad/uxscan/shots` (scratch, may be gone: re-shoot at Stage 3 before fixing). Each finding is re-checked on the app before its fix; one that no longer shows is marked "not reproduced" in the review file.

| ID | Screen | Width | Check | Evidence (scratch) | What is wrong |
|---|---|---|---|---|---|
| UX-02 | Top bar on tabs with a scope line | 1280 | labels | `E/board-1280.png, E/kit-1280.png, S3/changes-1280.png` | The scope text is cut ("scope: All workspaces · Al…"), so the account part never shows |
| UX-04 | Rail vs Usage | 1280 | labels | `S3/usage-1280.png` | `cache_hit_ratio` has two names: "Cache reuse" (Rail.jsx:55) and "Cache hit ratio" (UsageView.jsx:156) |
| UX-05 | Watch | 1280 | consistency | `E/watch-1280.png` | "Plan limits" shows twice and says one state two ways: "no data" in the rail, "No Claude account yet." on the page |
| UX-06 | Nav label vs page title | both | labels | `E/scheduled-1280.png, E/kit-1280.png, E/warnings-plan-375.png` | "Scheduled" vs "Scheduled jobs", "Kit" vs "Easy Kit", "Warnings & plan" vs "Warnings and plan" |
| UX-10 | Workspaces, empty | 1280 | labels | `E/workspaces-1280.png` | With no repos: "Repos not in a workspace (0): Every repo with usage is in a workspace." reads like a success |
| UX-20 | Live and Usage cost cells | both | labels | `S/live-1280.png, S3/usage-1280.png` | The internal word "abstained" is shown: "abstained: unknown price", "no total / abstained: claude-sonnet-4-5" |
| UX-25 | Read-time labels | 1280 | consistency | `S3/changes-1280.png, S2/brain-1280-fold.png` | Two formats: "Read at 6:31:47 PM" (Changes) and "Last read 12/8/2026, 6:26:50 PM" (Brain). Change Changes to the shared format; Brain follows in T171 |
| UX-33 | New workspace form | 375 | labels | `S3/workspaces-add-375.png` | The Color placeholder is "#0b5fd6" but the swatch beside it is black |
| UX-35 | Kit by project, filled | 1280 | labels | `S3/kit-1280.png` | A "Healthy" badge on a project whose footer says "Not set up here: Agent kit, Verifier" |

---

## Dependencies & Reachability

**Depends on**: None

**Notes**: UX scan findings UX-02, 04, 05, 06, 10, 20, 25, 33, 35; UX-21 is in T171

**Entry point**: nav and top bar (`App.jsx`), Rail, Usage, Watch, Workspaces, Kit, Changes, Live

---

## Acceptance Criteria

| # | Criterion (testable) | Findings |
|---|---|---|
| 1 | The scope line shows workspace and account in full, wrapping if needed | UX-02 |
| 2 | One name for the cache value in rail and Usage | UX-04 |
| 3 | Plan limits shown once per screen, one wording for no data | UX-05 |
| 4 | Nav labels equal page titles | UX-06 |
| 5 | The empty Workspaces line says there are no repos yet | UX-10 |
| 6 | Cost cells say "price not known for <model>" in plain words; no "abstained" | UX-20 |
| 7 | One read-time format through one helper in `format.js` | UX-25 |
| 8 | The colour swatch shows the placeholder colour or the field has no misleading placeholder | UX-33 |
| 9 | The Kit badge matches the footer: not "Healthy" when parts are not set up | UX-35 |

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

> Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T177.md`.

---

## Demonstration

> See `tasks/TASK_REVIEW_T177.md`.

---

## UI / Design Acceptance Criteria

Existing tokens only; no new colour. `ux-evaluate` at 375px and 1280px, one before/after pair per finding.

| User goal | Flow / state | Pass condition (observable) |
|---|---|---|
| understand a number | rail and Usage | the same name |
| know where I am | any tab | nav label = page title |
| read a cost | Live, Usage | plain words, no internal terms |

## Approach

**Pattern reference**: `format.js` helpers, `Rail.jsx`, `App.jsx` nav table.
**Vital slice**: the findings listed above, nothing else.
**Cut list**: other polish noticed while fixing (add it to the review file as a new finding, do not fix it here).

## Edge Case Checklist

- [ ] The Kit badge rule: check what "Healthy" is computed from before changing it; say the rule in the review file
- [ ] Screen readers: changed visible labels keep their `aria-label`s in step
- [ ] Pin-test pre-flight: grep the changed texts and class names in `web/src/*.test.jsx` and `web/test/`
- [ ] Files also planned by T166–T175: touch only the lines of these findings

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/App.jsx` | nav labels, scope line |
| `web/src/Rail.jsx` | cache name, plan limits |
| `web/src/UsageView.jsx, Cost.jsx` | cache name, cost words |
| `web/src/WatchView.jsx` | plan limits |
| `web/src/WorkspacesView.jsx` | empty line, colour swatch |
| `web/src/KitView.jsx` | badge rule |
| `web/src/ChangesView.jsx, format.js` | read time |
| `web/src/*.test.jsx` | pinned texts |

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
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T177.md`
- [ ] UI Evidence rows filled
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
