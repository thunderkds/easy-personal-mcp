# TASK_GUIDE — T173: Scheduled jobs 2 — a usable Jobs screen: new job, presets, schedule preview, actions, empty state
**Date**: 2026-12-08
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`

> Track: extended — C2, a UI component.
> Risk Medium: the screen's buttons create, stop and run scheduled commands (through T172's routes).

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/frontend.md`, `memory/codebase-map.md` (C2), `tasks/TASK_GUIDE_T172.md` (its routes and decisions), `tasks/TASK_GUIDE_T166.md` (the pick-or-type control), `web/src/JobsView.jsx`, `JobsView.test.jsx`. Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-08, via the brain: "the scheduled jobs in the personal, I dont know the way to use it, no setting up, nothing to do". The brain: create a job from the UI — what to run (presets plus free input in one control, the workflow control of T166) and when (hourly, daily at a time, weekdays, weekly on a day, custom with a plain-words preview of the next runs); edit, pause/resume, delete (confirmed), run now; an empty state with one or two lines, one example and a "New job" button; each job shows last run, next run and result with a link to the output or error. Simple and consistent with the workflow editor; plain errors; keyboard and screen-reader friendly.

**Restated intent**:
> The Jobs screen explains itself when empty, offers New job, and for each job made by the app shows its state and actions. The New/Edit form picks what to run and when, and shows the next runs in plain words before Save.

**Out of scope**: server routes (T172); editing jobs the app did not make (shown read-only, as today).

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [x] Every criterion traces to it

---

## UX scan findings (2026-12-08)

From the UI/UX scan of the whole app (owner request (b), 2026-12-08), assigned to this ticket because it changes the same screen. Screenshots under `/tmp/claude-1000/s/633179455875/scratchpad/uxscan/shots` (scratch, may be gone: re-shoot before fixing). Each is fixed here or marked "not reproduced" in the review file.

| ID | Screen | Width | What is wrong | Evidence (scratch) |
|---|---|---|---|---|
| UX-18 | Scheduled jobs table | 375 | A squeezed desktop table: "Next" cut, the cron schedule wraps (Brain turns its tables into label/value rows at 375) | `S2/scheduled-375.png` |
| UX-07 (Scheduled part) | Scheduled, empty | both | "No agent jobs found." says what is missing, not what to do; no button | `E/scheduled-1280.png` |

Acceptance: covered by this guide's rows-become-cards at 375 and its empty state with New job.

---

## Dependencies & Reachability

**Depends on**: T166, T172

**Entry point**: the Jobs tab (`web/src/JobsView.jsx`)

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | Empty state: "Scheduled jobs run a command for you at set times, e.g. a daily summary of yesterday's sessions at 08:00." and a primary New job button | owner |
| 2 | New/Edit form: Name; What to run = a radio group of T172's presets (amended 2026-12-09 at review: the owner's D2 = A allows only presets, so T166's pick-or-type control would offer typing a command the server always refuses; the free input is the Prompt field), with the preset's own fields (repo, account, prompt); When = radio presets (Hourly, Daily at, Weekdays at, Weekly on … at, Custom) with time/day inputs; a "Next runs" preview of the next 3 runs in plain words, from the server | owner |
| 3 | Each own job row: name, what, when (plain words), next run, last run, last result (✓/✗ with code), "Output" link opening the last lines; actions Edit, Pause/Resume, Run now, Delete (confirmed); foreign jobs show "Made outside this app" and no actions | owner |
| 4 | Errors: field errors next to the field and one summary, as T168; a server refusal shown as its one line | owner, consistency |
| 5 | Keyboard and screen reader: radio groups with legends, actions with names that include the job name, focus after each action as `WorkflowView` does | brain |
| 6 | The same form layout, hint style and button order as the workflow editor (T166's control where a field is a list; this form has none) | brain: consistent |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | no jobs | the empty text and New job | page test |
| 2 | Daily at 08:00, Save | the POST body of T172 | page test |
| 3 | Custom with a bad schedule | the server's line by the field; no job | page test |
| 4 | Delete, then Keep it / Delete job | nothing / one DELETE, focus on New job | page test |
| 5 | real run with fake systemd tools (T172 recipe) | create, pause, run now, delete work at 375/1280 | real run |

### Verification Command

```bash
(cd web && npm test && npm run build)
```

### Evidence

> Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T173.md`.

---

## Demonstration

> See `tasks/TASK_REVIEW_T173.md`.

---

## UI / Design Acceptance Criteria

| User goal | Flow / state | Pass condition (observable) |
|---|---|---|
| understand jobs | empty | two lines, an example, New job |
| make a job | New job, fill, Save | the job in the list with its next run |
| check a job | a row | last run, result and Output link |
| phone | 375px | rows become cards; no sideways scroll |

## Approach

**Pattern reference**: `FlowEditor.jsx` (form, hints, errors after T168), `PickList.jsx` (T166), today's `JobsView.jsx` table.
**Vital slice**: empty state, form, own-job actions.
**Cut list**: calendar picker; job history page; failure alerts.

## Edge Case Checklist

- [ ] No user systemd: New job off with the server's reason
- [ ] A job that never ran: last run "never"
- [ ] Output with a secret-looking line: hidden by the server, said on the page
- [ ] Pin-test pre-flight: `JobsView.test.jsx` column texts

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/JobsView.jsx` (+ `JobEditor.jsx`), tests | screen and form |
| `web/src/api.js`, `app.css` | calls, small styles |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `rust/` | T172 owns the routes |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Standing owner rule |

## Test Plan

Page tests first, red. Real run with T172's throwaway-home recipe at both widths. Push nothing.

## Completion Checklist

- [ ] Implementation done, test first
- [ ] `code-review` and `security-review` run (Medium)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T173.md`
- [ ] UI Evidence rows filled
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
