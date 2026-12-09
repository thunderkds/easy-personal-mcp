# TASK_REVIEW — T169: Workflow 4 — clear, consistent flow actions and an empty state for own flows

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158), `PATH=/usr/bin:/bin`. Never run the installed
> `easy-brain`. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T169.md`. "Supervisor's test-first steps", "Supervisor's real run" and "Supervisor's UX check" are by the
> Supervisor (who wrote the code); the rest is filled by the reviewer (fresh context).

---

## Supervisor's test-first steps

- Branch `T169` from `main` `1228927e`.
- `web/src/FlowEditor.test.jsx`: new `describe('T169: flow groups, one action bar and the empty My flows')` (7 tests). Run against the
  old `WorkflowView.jsx`: `Tests  7 failed | 32 passed (39)`.
- `64a25621`: `web/src/WorkflowView.jsx`, `web/src/FlowEditor.jsx` (prop `section`), `web/src/app.css`, README, PRD FR-120.
- After the real run (below), two more tests red first (Assign scrolls Repositories to the top; the empty-state New flow is not `solid`):
  `Tests  2 failed | 37 passed (39)`; fixed in `048d3b59`.
- Verification Command on `048d3b59`: `npm test` `Test Files  63 passed (63)`, `Tests  2353 passed (2353)`; `npm run build` `✓ built`
  (only the usual chunk-size warning); `python3 scripts/check_static.py` `check_static: ok`.

Pinned tests changed on purpose (guide edge case "Pin-test pre-flight"):
- `Copy to my flows` is now `Copy` (clicks and test names in `FlowEditor.test.jsx`).
- "shows Edit and Delete on an own flow, Copy to my flows on a built-in" now checks enabled/disabled: the bar is the same for every flow.
- "asks once before it deletes": after the delete of the last own flow there are two New flow buttons (bar and empty state); the focus
  check reads the bar's.
- own_error test: every button of the bar is off with the warning as its description (was New flow and Copy to my flows).
- `WorkflowView.test.jsx` picker test reads the `Built-in` group (the outer `Flow` group now also holds the empty state's button).

Choices the reviewer should check:
- The outer `role="group" aria-label="Flow"` stays round both groups (many tests and the pressed-button lookup use it); each group is a
  `section role="group"` labelled by its `h2` ("Built-in", "My flows"), styled as a small label. The chosen flow's name stays an `h2`.
- Assign to repositories is `edit` mode with `section='repos'`: the editor focuses the Repositories heading (`tabIndex=-1`) and scrolls it
  to the top. It is off on a built-in (an edit of a built-in would be refused by the server), with the same reason as Edit and Delete.
- Disabled reason: `own_error` wins (every write button, also both New flow buttons, described by the warning); otherwise on a built-in
  Edit, Assign and Delete are described by the visible line "Built-in: copy it to change it."
- Cancel puts the focus back on the button that opened the editor (`editing.back`: `new`, `first`, `copy`, `edit`, `assign`).
- The empty-state New flow is a plain button so the bar's New flow stays the one primary (B-a, found on the real run).
- Copy on an own flow uses the same `copy` mode as on a built-in (name "<name> copy", new id at save).

## Supervisor's real run

Built page (`src/easy_personal/dashboard/static`) served by a copy of the main checkout's `easy-personal-rs serve --no-ingest` (debug
build; no server change in this task) under `env -i` with a temp `HOME`, an empty `EASY_PERSONAL_AGENT_ROOT`, a temp
`EASY_PERSONAL_HOME` holding a copy of `rust/parity/store-v11.sqlite` and no `flows.json`, `PATH=/usr/bin:/bin`; headless Chrome over
CDP. The installed `easy-brain` was never run. Rig: scratchpad `t169/run.sh` + `t169/drive.mjs` (not committed).

| Check (on `048d3b59`) | 1280 | 375 |
|---|---|---|
| bar, built-in chosen | `New flow \| Copy \| Edit(off) \| Assign to repositories(off) \| Delete(off)` | same |
| empty My flows | text + New flow | same |
| New flow from the empty state → Continue → name, step → Save | `Flow saved.`, own flow chosen, bar all on, same order | same |
| Assign to repositories | focus `4. Repositories (optional)`, section in view above the Save bar | same |
| Cancel | focus `Assign to repositories` | same |
| Delete → Delete flow | empty My flows again, focus on the bar's `New flow` | same |
| buttons of the picker and bar under 44 px | (desktop: 32 px, as the rest of the app) | none |
| sideways scroll | false | false |

## Supervisor's UX check (ux-evaluate, 375 and 1280)

Screenshots read: `builtin-empty-{375,1280}.png`, `own-{375,1280}.png`, `assign-{375,1280}.png`, `confirm-375.png`.
First pass found two fails, fixed in `048d3b59` and shot again: Assign left Repositories under the Save bar (1280) / not scrolled (375);
the empty state showed two solid New flow buttons (B-a).

| Row / check | Verdict | Reason |
|---|---|---|
| find the actions (any flow) | pass | one bar, same order for built-in and own; New flow the only solid accent button |
| start my first flow (no own flows) | pass | "No flows of your own yet. An own flow is …" and New flow under My flows |
| phone 375: bar wraps, targets ≥ 44 px | pass | bar on two lines; probe: no button under 44 px |
| B-a … B-i | pass | one primary; title, groups, bar, flow; "Built-in: copy it to change it." and "Flow saved." visible; no sideways scroll |

ux-evaluate: 12 pass, 0 fail, 0 not checked, 0 not checkable. Overall: pass

---

## Reviewer

(fresh context — to be filled)
