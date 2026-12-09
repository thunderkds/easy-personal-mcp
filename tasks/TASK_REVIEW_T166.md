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

Reviewer: fresh context, commit `ba7047d1`, 2026-12-09. `Skill({ skill: "code-review" })` was not used as a tool: I read `skills/code-review/SKILL.md` and `skills/ux-evaluate/SKILL.md` and followed them by hand (always-on reviewers: correctness, testing, maintainability, standards; over-engineering; ux-evaluate; security-review not run, Risk Low and no auth/input-to-shell path; the server stays the validator). Lane check: `lane: C2, 5 files, 405 lines, FITS; unpredicted: web/src/FlowEditor.test.jsx` (the guide lists that file by bare name, so this is a path-format miss, not an unpredicted file). Entry point `FlowEditor` is present in the diff (reachable). Startup-reads check: not applicable (the Supervisor wrote the change, DDR-0011).

### Verification Command (run by me, in the worktree, on `ba7047d1`)

```
(cd web && npm test && npm run build)
 Test Files  62 passed (62)
      Tests  2295 passed (2295)
../src/easy_personal/dashboard/static/assets/index-Czz7yclw.js   555.78 kB | gzip: 165.93 kB
✓ built in 216ms
```
The build printed only the usual chunk-size warning. `git status --short` empty after it. (The `Not implemented: Window's focus() method` lines are jsdom notices from `PickList.focus()`, not failures.)

### Real run (my own rig, not the Supervisor's)

`rust/target/debug/easy-personal-rs serve --no-ingest --static-dir <this worktree>/src/easy_personal/dashboard/static` started with `env -i`, a temp `HOME`, an empty `EASY_PERSONAL_AGENT_ROOT`, a temp `EASY_PERSONAL_HOME` holding a copy of `rust/parity/store-v11.sqlite`, `PATH=/usr/bin:/bin`. Headless Chrome over CDP with real key and mouse events (`Input.dispatchKeyEvent`, `Input.dispatchMouseEvent`). The installed `easy-brain` was never run; the two temp folders and both processes were removed afterwards. Workflow > Easy kit > Copy to my flows.
- 1280: `scrollWidth 1265` (innerWidth 1280); options 36 px; chip remove button 26x28. Keys: ArrowDown, ArrowDown, Enter picked `common-infrastructure` (the 2nd option; `Supervisor` already chosen so not offered); typed `my-agent` + Enter added a chip; ArrowDown, Escape closed the list (`aria-expanded` false) and the form stayed open; Backspace removed the last chip and the focus stayed in the input; typing `p1, p2,` added both.
- 375: `scrollWidth 375`; chip remove button 44x44; options 44 px; the open list lies over the fields below it, not clipped (screenshot read: `open-375.png`).
- Typed `zzz-pending` in Agents, no Enter, real mouse click on the sticky Save flow: the editor closed and Edit then showed chips `Supervisor`, `zzz-pending` (blur-adds-text works with a real click, which no page test covers).
- Edit, typed `bad value!`, Enter, Save: alert `flow easy-kit-copy: step 1: agents has an entry that is not valid`; the form stayed open with chips `Supervisor`, `zzz-pending`, `bad value!` kept (criterion 6).

### ux-evaluate (375 and 1280, my screenshots `kbd-1280.png`, `open-375.png`, `copy-1280.png`)

| Row / check | Verdict | Reason |
|---|---|---|
| pick a known value | pass | Real Down, Down, Enter on the built page picked the 2nd known agent; the list shows known agents, chosen ones left out; the active option is highlighted with the accent |
| add a new value | pass | `my-agent` + Enter became a chip (real Chrome) |
| remove a value | pass | Backspace removed the last chip, focus stayed in the input; remove button is named `Remove <value>` (page tests) |
| phone: chips wrap, no sideways scroll, targets >= 44px | pass | `scrollWidth 375` = viewport; chip button 44x44, option 44 px high |
| UX-29 values cut at 1280 | fixed | `common-infrastructure` and long values show whole in chips (screenshot read) |
| B-a ... B-i (baseline) | pass | primary action (Save flow, sticky) unchanged and not covered by the open list; one accent, existing tokens and radius; focus ring visible on the input; no new colour |

### Findings

#### P0 - Must Fix
None.

#### P1 - Should Fix
None.

#### P2 - Recommended
| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| `PRD.md` | 222 | FR-120 still says the editor edits "name, parts, agents, signals as comma-separated lists". After this change they are pick-or-type chip lists (Enter or comma adds). Failure: the requirement text a later reader or reviewer checks the editor against is wrong. Stale-reference sweep hit outside the guide's Files to Change | 90 | Reword FR-120 (Supervisor's call; PRD is not in this task's file list) |

#### P3 - Optional
| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| `web/src/PickList.jsx` | 100 (`key={v}`), 37-40 (`remove`) | Duplicates are only prevented on add. A hand-edited `flows.json` with `"parts": ["Read","Read"]` passes `validate` (no duplicate check in `rust/crates/core/src/workflow.rs`) and `stepDraft` keeps both. Failure: Edit shows two chips with the same React key (console warning, unstable list), and the first x click removes both (`values.filter(v => v !== value)`). Before, `join` showed them as text. Rare, no data written wrongly except the lost twin | 75 | De-duplicate in `strings()` (`FlowEditor.jsx:17`) so the form never holds a duplicate |
| `web/src/PickList.jsx` | 22-26, 37-40 | No live region: a screen-reader user who picks or removes a value hears nothing except the focus staying put; the chip list is not announced. The guide's criterion 5 (ARIA combobox pattern) is met as written, so this is an improvement, not a miss | 75 | Optional: a visually hidden `aria-live="polite"` line ("Added x", "Removed x") |
| `web/src/FlowEditor.jsx` | 17, 46-48 | `strings()` silently drops non-string stored values, so an Edit then Save would delete them. The server (`flows.json` read through `validate`) only holds strings, so this cannot happen from a valid file; recorded because the Supervisor asked the reviewer to check the choice | 75 | None needed; the choice is sound |

Observations below the gate (not counted): a mousedown on the list's own scrollbar might blur the input in some browsers and so add the half-typed text as a chip and close the list (Chrome headless was not tried with a scrolled list; confidence 25). The options are read once at form open, as the Supervisor says; typing a value in step 1 does not offer it in step 2 until the form is reopened (a stated choice, not a defect).

P0 0, P1 0, P2 1, P3 3 (one of them a "no action").

### Supervisor's choices (asked to check), result

| Choice | Result |
|---|---|
| Known values taken once at open from `flows` | ok; `FlowEditor.test.jsx` "no new request" asserts only `/api/workspaces` is fetched after opening Edit |
| Blur adds the text; option click keeps focus | ok, also proved with a real mouse click on Save (above) |
| Enter not prevented when nothing to add | ok; `lets Enter submit the form when there is nothing to add` passes (`fireEvent.keyDown` returned true) |
| Escape closes an open list only | ok in jsdom and real Chrome |
| Listbox kept in DOM, `hidden` | ok; `aria-controls` names an element; `aria-expanded` false when no options show |
| `toFlow` sends chip arrays as they are | ok; unchanged Edit PUT body equals `ownFlow` (test `saves the chips in their order ...`) |

### Acceptance Criteria evidence

| # | Criterion | Status | Evidence |
|---|---|---|---|
| 1 | One shared component replaces the comma text box of the seven fields, same in 3 modes | pass | `PickList.jsx` used by `pickList()` in `FlowEditor.jsx` for `parts`, `agents` and the five `signal-*` keys; test `is the same control in New flow, Edit and Copy to my flows` counts 7 comboboxes per mode; npm test 2295 passed |
| 2 | Options: union over every flow, sorted, minus chosen; no new request | pass | `known()` (`FlowEditor.jsx:21`); test `offers the values every flow holds ...` checks exact sorted Agents, Tools, Parts lists and that only `/api/workspaces` is requested; real run listed the known agents without `Supervisor` once chosen |
| 3 | Typing filters; Enter or comma adds; paste `a, b, c` adds three; no duplicate | pass | `PickList.test.jsx` `filters the options while typing`, `adds typed text on Enter or a comma, three from a paste, and each value once`; real Chrome: `p1, p2,` added two chips and a repeat was not added twice |
| 4 | Chip with `Remove <value>` button; Backspace in an empty input removes the last | pass | test `removes a chip with its named button and keeps the focus`; real Chrome: Backspace removed `my-agent`, focus stayed in input |
| 5 | ARIA combobox: `role`, `aria-expanded`, `aria-controls`, `aria-activedescendant`; Up/Down, Enter, Escape (not closing the form); label tied | pass | test `is an ARIA combobox tied to its label ...` (`input.labels` length 1) and the keyboard test (outer `onKeyDown` never sees Escape); real Chrome: Escape closed the list, `.flow-editor` still present |
| 6 | Refused value: server's one line on Save, form keeps everything | pass | test `keeps the chips when the server refuses a value ...`; real server: `flow easy-kit-copy: step 1: agents has an entry that is not valid`, chips kept |
| 7 | Saved body same shape as `toFlow`: string arrays in chip order | pass | `toFlow` (`FlowEditor.jsx:~64`) sends `s.parts`, `s.agents`, `s.signals` arrays; test `saves the chips in their order ...` (unchanged Edit PUT equals `ownFlow`; remove then re-add `Read` gives `['Ask','Read']`) |
| UX-29 | Long values whole, wrap in the chip | pass | `.chip-text { overflow-wrap: anywhere }`, `.chip { max-width: 100% }`; `copy-1280` screenshot shows `common-infrastructure` whole |
| EC | Stages and Commands same control; IME; focus stays after add/remove; 375 wrap | pass | seven comboboxes incl. Stages and Commands; test `does not add during IME composition`; focus asserted after pick and remove; `scrollWidth 375` |

| SC # | Given | Expect | Result |
|---|---|---|---|
| 1 | flows with agents a, b, own c | options a b c, after picking a: b c | pass (`offers only the values not chosen yet`, and the editor test) |
| 2 | `ne` Enter; `x, y` paste; `a` twice | chips ne, x, y, a once | pass (`adds typed text ...`) |
| 3 | Down, Down, Enter, Escape, Backspace | 2nd option picked, list closed, form open, last chip gone | pass (jsdom test and real Chrome) |
| 4 | Edit of own flow, nothing changed, Save | PUT body equals today's | pass (`writes(f)[0]` equals `['PUT', '/api/kit/flows/my-flow', ownFlow]`) |
| 5 | existing `FlowEditor.test.jsx`, `WorkflowView.test.jsx` pass; helpers changed on purpose | pass | `npm test` 62 files, 2295 tests passed. Helpers changed: `add()` (text then Enter) replaces `type()` for list fields; the Edit test reads `chipsOf` instead of the input value `'Read, Ask'`; `WorkflowView.test.jsx` untouched. Confirmed by `git diff main...ba7047d1 -- web/src/FlowEditor.test.jsx` |

Test review (testing-reviewer): the new tests assert exact lists and bodies, not only presence, and cover the negative cases (duplicate, IME, empty Enter, server refusal). One gap: no page test for "text left in the input is kept when Save is clicked" at the FlowEditor level (only `PickList` blur is tested); I proved it by hand in real Chrome, so it is a P3-level gap, not a finding.

Files outside the guide: none changed (`rust/`, `src/`, `.claude/`, `skills/` untouched; `PROJECT_KANBAN.md` is the board row move).

Verdict: PASS

---

## Supervisor's fixes after the first review (on `43858e05`)

- P2 `PRD.md` FR-120: reworded: list fields are pick-or-type lists of chips (Enter or a comma adds one), no longer comma-separated text.
- P3 duplicate values: new page test `shows a value a hand-edited file holds twice as one chip, and one × removes it (review P3)`,
  run red first (`expected [ 'Read', 'Read', 'Ask' ] to deeply equal [ 'Read', 'Ask' ]`), then `strings()` in `FlowEditor.jsx` keeps
  each stored value once. An unchanged Edit of such a hand-edited flow now saves the list without the repeat (the server takes both).
- Verification Command: `npm test` `Test Files  62 passed (62)`, `Tests  2296 passed (2296)`; `npm run build` exit 0; `git status` clean after it.
- Left open (P3, owner's to pick up): no live region announcing an added or removed chip (criterion 5 is met as written);
  `strings()` dropping non-string stored values (the server stores strings only: no action).

## Demonstration

- **BEFORE** (`main` `ec1ce0cd`, built into the scratchpad and shot with the same rig, temp HOME): Copy of Easy kit at 1280 shows each
  list field as one comma text box ("Requirements, Grilling, Direction", "Supervisor, common-infrastructure"), no known values offered,
  hint "Separate list entries with commas."
- **AFTER** (`4da4d620` and later): the same screen shows each value as a chip with a "Remove <value>" button; focusing Agents and
  opening it lists the known agents not chosen yet; long values (`git-guardrails-claude-code`) are shown whole (UX-29).
- **DELTA**: 7 list fields per step changed from comma text to pick-or-type chip lists; known values come from the flows already
  loaded (no new request); saved body shape unchanged (SC 4).
- **WITNESS**: page tests (`PickList.test.jsx` 9, `FlowEditor.test.jsx` T166 block 5), the Supervisor's and the reviewer's real Chrome runs above.

## Auto decisions

Mode: auto

Tag `[admin]`, Risk Low: the Supervisor decides alone (no Debate), each with its reason.

| # | Decision | How | Reason |
|---|---|---|---|
| 1 | Text left in the input is added on blur | SAFER OPTION | a click on Save must not lose a typed value |
| 2 | Enter with nothing to add is not prevented | RULE | keeps the form's implicit submit, as before (guide: "as today") |
| 3 | List opens on click, typing or Down, not on focus | SAFER OPTION | tabbing through 7 fields per step would pop 7 lists; WAI-ARIA allows either |
| 4 | Fix review P2 (FR-120 text) and P3 duplicates now, with a new reviewer | RULE | small, in scope; any code change after a review needs a new review |
| 5 | Leave review P3 live region open | SAFER OPTION | criterion 5 met as written; an announcement is new scope (owner's call) |
| 6 | The first reviewer did `code-review` by hand (qa-expert has no Skill tool); the Supervisor also runs the `code-review` Skill on the fix commit | RULE | Stage 4 requires code-review; the trace needs its Skill call |

Memory: nothing new (the hidden-folder and merge-gate notes already cover this run; no new pattern).
