# TASK_REVIEW — T166: Workflow 1 — pick-or-type list control for the flow editor fields

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158), `PATH=/usr/bin:/bin`. Never run the installed
> `easy-brain`. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T166.md`. "Supervisor's test-first steps", "Supervisor's real run" and "Supervisor's UX check" are by the
> Supervisor (who wrote the code); the rest is filled by the reviewer (fresh context).

---

## Supervisor's test-first steps

- Branch `T166` from `main` `ec1ce0cd`.
- New `web/src/PickList.test.jsx` (9 tests) and `web/src/FlowEditor.test.jsx` `describe('Pick-or-type list fields (T166)')` (4 tests),
  plus the changed New flow and Edit tests. Run against the old `FlowEditor.jsx` and an empty `PickList` stub:
  `Failed Tests 15` (all 9 PickList tests, the 4 new editor tests, the New flow and Edit tests); the other 15 passed.
- `4da4d620` (code + board): `web/src/PickList.jsx` (new), `web/src/FlowEditor.jsx`, `web/src/app.css`.
- Verification Command on `4da4d620`: `npm test` `Test Files  62 passed (62)`, `Tests  2295 passed (2295)`;
  `npm run build` exit 0 (`check_static.py --write-stamp`); `git status --short` clean after it (the build output is ignored).

Test helpers changed on purpose (guide SC 5): `FlowEditor.test.jsx` types list fields with `add()` (text, then Enter) instead of
`type()` into a comma text box; the Edit test reads chips (`chipsOf`) instead of the input value `'Read, Ask'`. `WorkflowView.test.jsx`
needed no change.

Choices the reviewer should check:
- Known values are taken once, when the form opens, from the `flows` prop (no new request); a value typed in this form is not offered
  in other steps until the form is opened again.
- Text left in the input is added as a chip when the input loses focus (so a click on Save keeps it). An option keeps the focus in the
  input (`mousedown` default prevented), so picking does not blur.
- Enter adds the typed text or the active option; with nothing to add it is not prevented, so the form's implicit submit still works.
- Escape closes an open list and stops there (`stopPropagation`); with the list closed it does nothing.
- The listbox stays in the DOM (`hidden`) so `aria-controls` always names an element; `aria-expanded` is true only with options shown.
- `toFlow` sends the chip arrays as they are (they are trimmed and de-duplicated when added). Values from a stored flow that are not
  strings are dropped by `strings()` (before: `join` made them text).

## Supervisor's real run

Built page (`src/easy_personal/dashboard/static`) served by the main checkout's `easy-personal-rs serve` (no server change in this task)
with a temp `HOME`, an empty `EASY_PERSONAL_AGENT_ROOT`, a temp `EASY_PERSONAL_HOME` holding `rust/parity/store-v11.sqlite`,
`PATH=/usr/bin:/bin`; headless Chrome over CDP. Workflow → Easy kit → Copy to my flows, then the Step 1 Agents list opened.
Rig: scratchpad `ux/run.sh` + `ux/shoot.mjs` (not committed).

- 1280: `scrollWidth 1265` (no sideways scroll); chip remove button 26×28, option 36 px tall.
- 375: `scrollWidth 375`; chip remove button 44×44, option 44 px; the open list lies over the fields below it.

## Supervisor's UX check (ux-evaluate, 375 and 1280)

| Row / check | Verdict | Reason |
|---|---|---|
| pick a known value | pass | `open-list-375.png`: the Agents list shows the known agents (backend-developer, common-infrastructure, Explore, ...), Supervisor (chosen) not offered |
| add a new value | pass (page test) | jsdom test `adds typed text on Enter ...`; no screenshot of typing |
| remove a value | pass (page test) | jsdom tests for the × button and Backspace |
| phone: chips wrap, no sideways scroll, targets ≥ 44px | pass | `copy-375`: scrollWidth 375; measured 44×44 buttons, 44 px options |
| UX-29 values cut at 1280 | fixed | `copy-1280.png`: `git-guardrails-claude-code`, `craft-spawn-prompt` shown whole in chips |
| B-a … B-i | pass | no change to the primary action (Save flow, sticky) or the page layout; one accent, one radius, existing tokens |

---

## Reviewer

> Filled by the fresh reviewer.
