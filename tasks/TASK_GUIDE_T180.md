# TASK_GUIDE — T180: UX fixes 5 — Workflow graph: gate labels readable at both widths, no hover-only hint
**Date**: 2026-12-08
**Complexity Level**: C1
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
> On the Workflow tab's flow graph, gate labels are readable and never overlap steps or lines, and the hint works on a phone.

**Out of scope**: the editor (T166/T168), the action bar (T169).

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [x] Every criterion traces to a finding

---

## Findings (UX scan, 2026-12-08)

Scan run on `main` (about `6cd8ddbd`) by a read-only scan helper: Rust `serve` in a throwaway home (env -i, temp `HOME`, empty agent root, temp store, fake `easy-brain`/`easy-note`/`claude`/`systemctl`/`crontab`), headless Chrome at 375x812 and 1280x900, empty (E) and made-up filled (S, S2, S3) data. Screenshots under `/tmp/claude-1000/s/633179455875/scratchpad/uxscan/shots` (scratch, may be gone: re-shoot at Stage 3 before fixing). Each finding is re-checked on the app before its fix; one that no longer shows is marked "not reproduced" in the review file.

| ID | Screen | Width | Check | Evidence (scratch) | What is wrong |
|---|---|---|---|---|---|
| UX-26 | Workflow graph | both | B-h / B-c | `E/workflow-375.png, E/workflow-1280.png` | Gate labels are cut ("Ready for Review starts the…"); at 375 they also sit on top of step boxes and connector lines |
| UX-27 | Workflow hint | 375 | labels | `E/workflow-375.png` | "hover it to see who": a phone cannot hover; a click pins the step (WorkflowView.jsx:97) |

---

## Dependencies & Reachability

**Depends on**: T169

**Notes**: UX scan findings UX-26, 27; after T169 because both change WorkflowView.jsx

**Entry point**: Workflow tab, the flow graph

---

## Acceptance Criteria

| # | Criterion (testable) | Findings |
|---|---|---|
| 1 | Gate labels show their full text (wrapped, or full on focus/tap) and never overlap a step box or line, at 375 and 1280 | UX-26 |
| 2 | The hint says "tap or hover" (or the word that matches the device) | UX-27 |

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

> Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T180.md`.

---

## Demonstration

> See `tasks/TASK_REVIEW_T180.md`.

---

## UI / Design Acceptance Criteria

Existing tokens only; no new colour. `ux-evaluate` at 375px and 1280px, one before/after pair per finding.

| User goal | Flow / state | Pass condition (observable) |
|---|---|---|
| read a gate | graph at 375 and 1280 | full text, nothing overlaps |
| see who works on a step | tap a step at 375 | the panel opens; the hint said so |

## Approach

**Pattern reference**: `Line` and `curve` in `WorkflowView.jsx`.
**Vital slice**: the findings listed above, nothing else.
**Cut list**: other polish noticed while fixing (add it to the review file as a new finding, do not fix it here).

## Edge Case Checklist

- [ ] A flow with many gates between the same two steps
- [ ] Long gate texts from own flows
- [ ] Pin-test pre-flight: grep the changed texts and class names in `web/src/*.test.jsx` and `web/test/`
- [ ] Files also planned by T166–T175: touch only the lines of these findings

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/WorkflowView.jsx` | gate labels, hint |
| `web/src/app.css` | label layout |
| `web/src/WorkflowView.test.jsx` | tests |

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
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T180.md`
- [ ] UI Evidence rows filled
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
