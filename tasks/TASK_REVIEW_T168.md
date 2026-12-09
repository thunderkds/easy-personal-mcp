# TASK_REVIEW — T168: Workflow 3 — guided New flow and Copy: start choice, direction, help and examples

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158), `PATH=/usr/bin:/bin`. Never run the installed
> `easy-brain`. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T168.md`. "Supervisor's test-first steps", "Supervisor's real run" and "Supervisor's UX check" are by the
> Supervisor (who wrote the code); the rest is filled by the reviewer (fresh context).

---

## Supervisor's test-first steps

- Branch `T168` from `main` `cec2d4db`.
- `web/src/FlowEditor.test.jsx`: new `describe('Guided New flow (T168)')` (10 tests), plus the changed existing tests. Run against the old
  `FlowEditor.jsx`: `Tests  23 failed | 9 passed (32)` (the 10 new tests, every existing test that opens New flow, the move test and the
  tests that read the Repositories group).
- `fc534ed6` (code + board): `web/src/FlowEditor.jsx`, `web/src/PickList.jsx` (one prop: `describedBy`), `web/src/app.css`.
- Verification Command on `fc534ed6`: `npm test` `Test Files  63 passed (63)`, `Tests  2332 passed (2332)`; `npm run build` exit 0
  (only the usual chunk-size warning); `git status --short` clean after it.

Test helpers and pinned texts changed on purpose (guide SC 5):
- `newFlow(start)`: New flow, optionally a start radio, then Continue (New flow now opens on the start choice). The Cancel test now cancels
  on the start choice and still checks the focus goes back to New flow.
- `Move left`/`Move right` are now `Move up`/`Move down` (UX-28), names and focus keys.
- The Repositories box is now named by its section heading: `4. Repositories (optional)` (constant `REPOS`).
- The Flow name hint text changed (it now holds an example); the old general hint line moved into section 2's hint and was reworded.
- `WorkflowView.test.jsx`: no change.

Choices the reviewer should check:
- The start choice is its own small form: Enter on a radio submits Continue (real Chrome: Down, Enter works). Blank is chosen and focused
  when it opens. Each flow is one radio named by the flow's name, in a nested group "Or start from a flow".
- "Start from" a flow is `firstDraft('copy', flow, flows)`: the same as Copy to my flows (name "<name> copy", new id at save). The title
  stays "New flow".
- `firstDraft` now blanks a gate end that names no step of the flow (guide edge case "own flow with gates whose steps are missing"); it
  also runs for Edit, where a stored flow passed the server's `validate`, so it changes nothing there.
- Checks before Save are only the three the guide names (empty flow name, nameless step, gate without After step). After a Save they
  caught something, they follow every change (`tried`), so the summary and the field errors shrink as the owner fixes them.
- The summary is `role="alert"`, `tabIndex=-1`, takes the focus; its links have `href="#<field id>"` but `preventDefault` and focus
  the field, because the page's hash holds the token and the route (test asserts the hash is kept).
- The server's one-line refusal stays where it is today (the sticky Save bar), unchanged. The guide's AC 4 says "shown at the top as
  today"; today it is in the Save bar at the foot, so I kept "as today" and did not move it. Reviewer: say if you read it the other way.
- Signals fold: `<details>` whose `open` is set once per step from the step it started from (`showSignals`, a form-only key that
  `toFlow` does not send), so toggling it by hand is never undone by a re-render. A new step starts closed.
- Hints: Parts and Agents are labels only (the live service reads only `signals`, `rust/crates/core/src/workflow.rs:455`), so their
  hints say so and do not claim they place sessions; the intro says "whose signals match".

## Supervisor's real run

Built page (`src/easy_personal/dashboard/static`) served by the main checkout's `easy-personal-rs serve` (debug build; no server
change in this task) with `env -u` of the Claude/agent folders, a temp `HOME`, an empty `EASY_PERSONAL_AGENT_ROOT`, a temp
`EASY_PERSONAL_HOME` holding a copy of `rust/parity/store-v11.sqlite`, `PATH=/usr/bin:/bin`; headless Chrome over CDP with real
key and mouse events. The installed `easy-brain` was never run. Rig: scratchpad `ux/run.sh` + `ux/shoot.mjs` (not committed).

| Check | 1280 | 375 |
|---|---|---|
| New flow: focus on open | `Blank: one empty step` | same |
| real Down, then Enter | Down moved to `Easy kit`; Enter = Continue; focus `Flow name`, value `Easy kit copy` | same |
| Blank, real click on Save flow | focus on `.flow-problems`, links `Flow name: give the flow a name.` / `Step 1: give the step a name.` | same |
| click the Step 1 link | focus on Step name, hash kept | same |
| Save bar covers a focused field (every field focused in turn, Signals closed and open) | 0 | 0 |
| sideways scroll | `scrollWidth 1265` (innerWidth 1280) | `scrollWidth 375` |
| Copy of Easy kit, page height | 7578 px | 12683 px |

UX-30 note: the Signals fold starts open when the step holds a signal, as the guide says. Every Easy kit step holds signals, so the
Easy kit copy stays long, and the new hint lines make it taller than the scan's "about 4600 px at 1280". A Blank flow and a new step
start with Signals folded (Blank form 1437 px at 1280 with the error summary).

## Supervisor's UX check (ux-evaluate, 375 and 1280)

Screenshots read: `start-375.png`, `errors-375.png`, `signals-open-1280.png` (scratchpad `ux/tmp.CUdyLSOydx/shots`).

| Row / check | Verdict | Reason |
|---|---|---|
| know how to start | pass | `start-375`: "How do you want to start?", Blank chosen, "Or start from a flow" with Easy kit and Plain prompts, one primary Continue (accent) and Cancel |
| know what a field wants | pass | `signals-open-1280`: a hint with "e.g." under Step name, Parts, Agents and each signal |
| fix a mistake | pass | `errors-375`: red box "Fix 2 things before saving" with two links at the top; "Give the flow a name." under Flow name, red border |
| phone: one column, no sideways scroll | pass | `scrollWidth 375`; fields one column at 375 |
| UX-28 | fixed | buttons read Move up / Move down |
| UX-30 | fixed as written | Signals fold "Signals (optional)", open when a signal is set; no focused field under the Save bar (0 at both widths). See the height note above |
| B-a … B-i | pass | one primary action per screen (Continue, Save flow); existing tokens only (`--color-red`, accent, radius-sm); focus moves are visible |

---

## Reviewer

_(fresh context; to be filled)_
