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

Reviewer: fresh context, commit `b0afe84d`, 2026-12-09.

### How code-review was run

`skills/code-review/SKILL.md` followed by hand (no `Skill` tool in this sub-agent context), scope `git diff cec2d4db..b0afe84d`:
`web/src/FlowEditor.jsx`, `FlowEditor.test.jsx`, `PickList.jsx`, `app.css`, `PROJECT_KANBAN.md`, this file; callers read:
`web/src/WorkflowView.jsx` (passes `flows`, sorted built-ins first; `own_error` disables New flow), `rust/crates/core/src/workflow.rs`
(`text_ok`, own-flow placement from `signals` only). Personas: correctness, testing, maintainability, standards; conditional:
ux-evaluate (UI diff), adversarial (> 50 lines), over-engineering (new `problems`, `HINT`, `describedBy`: each used, nothing
speculative). Security reviewer not activated (Risk Low, page only, server validates every save).
- Lane check: `lane: C2, 4 files, 370 lines, FITS; unpredicted: web/src/FlowEditor.test.jsx, web/src/PickList.jsx` (warn only; the
  test file is in the guide's first row, `PickList.jsx` is one new prop).
- Entry point `Workflow tab → New flow`: reachable (real run below).
- Startup-reads check: N/A, the Supervisor wrote the code itself (DDR-0011), no implementer spawn.
- Stale-reference sweep: `PRD.md:222` (P2-1 below). `README.md:167` and `rust/README.md:111` name only "New flow" / "Copy to my
  flows": still true. Older `tasks/TASK_*_T109.md` "Move left" lines are history.

### Verification Command

`(cd web && npm test && npm run build)` on `b0afe84d`:
```
 Test Files  63 passed (63)
      Tests  2332 passed (2332)
✓ built in 647ms
(!) Some chunks are larger than 500 kB after minification. (the usual warning)
build exit 0
```
`git status --short` after it: empty (the built `src/easy_personal/dashboard/static` matches the commit). The T163-flaky test
"sends the typed flow and the repo map, and picks the new flow" passed in this run.

### Reviewer's real run

Own rig in the scratchpad (not committed, removed afterwards): `easy-personal-rs serve --no-ingest --static-dir <worktree>/src/easy_personal/dashboard/static`
(main checkout's debug build) under `env -i` with a temp `HOME`, an empty temp `EASY_PERSONAL_AGENT_ROOT`, a temp `EASY_PERSONAL_HOME`
holding a copy of `rust/parity/store-v11.sqlite` and a `flows.json` with two own flows (a 64-character name with no space, a 64-character
name with spaces), `PATH=/usr/bin:/bin`. Headless `google-chrome` over CDP, real `Input.dispatchKeyEvent` / `Input.dispatchMouseEvent`;
at 375 the Workflow tab is opened through the Menu button. The installed `easy-brain` was never run. No gate refused a command.

| Check | 1280 | 375 |
|---|---|---|
| New flow: focus on open | `Blank: one empty step` (radio) | same |
| start list | Blank, Easy kit, Plain prompts (no kit), both own flows; legends `How do you want to start?`, `Or start from a flow`; one `.solid` button, `Continue` | same; the 64-char no-space name wraps inside its label (no label overflows, `scrollWidth 375`) |
| real Down, Enter | Down → `Easy kit`; Enter = Continue; focus `Flow name` = `Easy kit copy`; title stays `New flow`; headings `1. Name`, `2. Steps`, `3. Gates (optional)`, `4. Repositories (optional)` | same |
| every field has a hint with `e.g.` in its `aria-describedby` (Easy kit copy) | 0 missing | 0 missing |
| move buttons | `Move up`, `Move down`; after Move down on step 1 focus on `Move down: step 2` | same |
| real Tab through the Easy kit copy (136 stops): focused control under the Save bar | inputs/selects/buttons 0; the 6 `Signals (optional)` summaries 3 px under it (828–846, bar top 843) | inputs/selects/buttons 0; **the 6 summaries hidden under the bar** (828–872, bar top 831; `elementFromPoint` at its centre is the Save bar) → P1-1 |
| Signals fold: real click to close, type in Step name | stays closed; click again opens | same |
| own flow with the long name as start | name `Releaseflowforthebackendandfrontendwithreviewgatesandsignal copy` (cut to 64), gate `1 → 2` kept, folds `[open, closed]` | same |
| Blank, Enter | focus `Flow name`, one step, its fold closed; page 1295 px | page 1818 px |
| Add gate, real ArrowUp to `Choose a step`, real click Save flow | focus on `.flow-problems`; `Fix 3 things before saving`; links `Flow name: give the flow a name.`, `Step 1: give the step a name.`, `Gate 1: choose the step it comes after.`; the three field errors; no PUT | same |
| click the Step 1 link | focus Step name, hash kept; typing `Collect` leaves 2 links | same |
| name `Bad & name`, Save | client checks pass; server line `flow bad-name: name is missing or not valid` in the Save bar, in view | same |
| fixed name, Save | `Flow saved.`; stored body `{name, steps:[{agents,id,name,parts,signals:{agents,commands,skills,stages,tools}}], gates:[{after:"1",before:null,text}]}` (no `showSignals`) | same |
| sideways scroll | `scrollWidth 1265` / `1280` (innerWidth 1280) | `375` in every state |
| tap targets at 375 | — | start labels 309x44, Continue 99x44, Cancel 82x44, fold summary 309x44; **error-summary links 251x20, 218x20** → P1-2 |
| `flows.json` refused (`own_error`, a fixture name of 66 characters) | New flow and Copy to my flows disabled, the one warning line shown | — |

### ux-evaluate (375 and 1280)

Screenshots (scratch, removed after the review): `ux/env/shots/start-{375,1280}.png`, `errors-{375,1280}.png`, `server-375.png`,
`summary-focus-{375,1280}.png`, `kit-{375,1280}.png`.

| # | Row / check | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | know how to start | New flow | 375 / 1280 | pass | start-375, start-1280 | "How do you want to start?", Blank chosen, "Or start from a flow" with every flow, one accent Continue |
| 2 | know what a field wants | any field | 375 / 1280 | pass | summary-focus-375, errors-1280 | a muted hint with "e.g." under Step name, Parts, Agents, Flow name; 0 fields without one (measured) |
| 3 | fix a mistake | Save with gaps | 375 / 1280 | pass | errors-375, errors-1280 | red box "Fix 3 things before saving" with three links at the top; "Give the flow a name." under the red-bordered field |
| 4 | phone | 375 | 375 | pass | start-375, errors-375 | one column; `scrollWidth 375` in every state |
| UX-28 | move buttons | Edit / New | 375 / 1280 | pass | run table (measured) | `Move up` / `Move down` |
| UX-30 | Signals fold, Save bar never covers a focused field | Easy kit copy | 375 / 1280 | **fail** | summary-focus-375 | fold works; but a focused `Signals (optional)` summary is fully under the Save bar at 375 (only 3 px of its focus ring above the bar) |
| B-a | one primary action | start, form | both | pass | start-*, errors-* | Continue / Save flow the only accent buttons, in view (sticky bar) |
| B-b | hierarchy | form | both | pass | errors-* | Workflow → New flow → summary → intro → numbered sections |
| B-c | spacing | form | both | pass | errors-*, start-* | one grid, fields grouped per step |
| B-d | touch targets ≥ 44 px at 375 | error summary | 375 | **fail** | errors-375 | the summary links are 20 px tall (others ≥ 44) |
| B-e | readable text | all | 375 | pass | start-375 | labels, hints and intro 16 px; muted hint still readable |
| B-f | named states | error, server refusal | both | pass | errors-*, server-375 | plain "Give the …" texts; refusal line by Save |
| B-g | feedback | Save | both | pass | errors-*, run table | summary takes focus; "Flow saved." after a save |
| B-h | phone layout | 375 | 375 | pass | start-375, errors-375 | no squeezed layout, no sideways scroll, long names wrap |
| B-i | one visual language | all | both | pass | all | one accent, one button style, `--radius-sm` |

ux-evaluate: 13 pass, 2 fail, 0 not checked, 0 not checkable. Overall: fail

### Findings

#### P0 — Must Fix
None.

#### P1 — Should Fix
| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| `web/src/app.css` | 639 (with `FlowEditor.jsx:353-354`) | P1-1 (UX-30 fail): the scroll margin rule `.flow-editor :is(input, select, button)` leaves out the new `<summary>`. Tab to any `Signals (optional)` at 375: the summary is at 828–872 px, the Save bar starts at 831, so the focused control is hidden behind the bar (WCAG 2.4.11); 3 px at 1280. All 6 summaries of the Easy kit copy. The Supervisor's "0 covered" counted fields only | 100 | `.flow-editor :is(input, select, button, summary) { scroll-margin-bottom: 8rem; }` |
| `web/src/app.css` | 647 | P1-2 (B-d fail): the error-summary links are 20 px tall at 375 (251x20, 218x20): under the 44 px target | 100 | e.g. `.flow-editor .flow-problems a { display: inline-flex; align-items: center; min-height: 44px; }` |

#### P2 — Recommended
| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| `PRD.md` | 222 | P2-1: FR-120 still says steps "(add, remove, move left/right; …)"; the buttons are now Move up / Move down, and FR-120 does not name the start choice (blank or from a flow) the New flow now opens on | 100 | "move up/down"; add "New flow first asks how to start: blank, or from a built-in or own flow (as Copy)" |

#### P3 — Optional
| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| `web/src/FlowEditor.jsx` | 17-19 | P3-1: the old line "Names and parts: letters, digits, spaces and : . _ - ·, up to 64 characters" (`cec2d4db` line 209) now stands only under Flow name; Step name and Parts hints name no character rule though the server's `text_ok` (`workflow.rs:624`) applies to them: a step "Build & test" is only caught by the server's line at Save | 100 | add "same characters as the flow name" to the `name` and `parts` hints |
| `web/src/FlowEditor.jsx` | 304 | P3-2: the summary keeps `role="alert"` while `tried`, so each change of its text is a new announcement: typing a fix ("Fix 3 …" → "Fix 2 …"), and Add step after a failed Save at once adds "Step N: give the step a name." before the owner typed | 75 | drop `role="alert"` (the focus already moves to it on Save), or only re-check on the next Save |

#### Needs validation
None.

### Supervisor's choices

| Choice | Result |
|---|---|
| start choice is its own form; Enter submits; Blank chosen and focused; one radio per flow in nested group "Or start from a flow" | agree: real Down/Enter works at both widths; one `name` across both fieldsets, so arrows cross from Blank into the flows |
| "Start from" = `firstDraft('copy', …)`, title stays "New flow" | agree: name "Easy kit copy", new id `easy-kit-copy` (test), Copy to my flows skips the choice |
| `firstDraft` blanks a gate end naming no step (also for Edit) | agree: own flows pass `validate` on read, so Edit is unchanged; test and edge case cover it |
| only the three checks before Save, following every change after a failed Save | agree with the scope; see P3-2 for the alert noise |
| summary links `preventDefault` + focus, hash kept | agree: hash kept in the real run |
| server refusal kept in the sticky Save bar | agree: AC 4 says "at the top as today", but today it is in the Save bar; it is always in view (measured) and the client errors are at the top. Owner may want the guide wording fixed |
| Signals `<details open>` from `showSignals`, never re-set | agree: a closed fold stays closed while typing (real run); `toFlow` does not send `showSignals` (stored body) |
| Parts/Agents hints are labels only; intro says "whose signals match" | agree: own-flow placement reads only `signals` (`workflow.rs` `OwnStep`); the built-ins also match `signals.agents` |
| "0 fields under the Save bar" | does not hold for the new `summary` controls at 375: P1-1 |

### Acceptance Criteria evidence

| # | Criterion | Result | Evidence |
|---|---|---|---|
| 1 | start choice Blank / Start from (radio group); a flow fills as Copy; Copy skips the choice | pass | tests "opens on a start choice…", "a built-in flow fills the form as Copy does…", "an own flow can be the start too…"; real run start list and `Easy kit copy` |
| 2 | "How a flow works" intro and numbered headings | pass | test "says how a flow works…"; real run headings `1.`–`4.` |
| 3 | every field a hint with example, `aria-describedby` | pass | test SC 4 (all 20 fields of an Edit); real run 0 missing in the Easy kit copy |
| 4 | three errors caught before Save, by the field and in a linked summary; server line as today | pass | test SC 3; real run 3 links, field errors, no PUT, server line in the Save bar |
| 5 | radio group with legend; focus to first field after Continue, to summary after failed Save | pass | real run focus `Flow name` after Enter, `.flow-problems` after Save; legends read |
| 6 | saved body same shape | pass | stored body in the real run; T166 test "an unchanged edit sends the same body as before" passes |

### Success Criteria

| # | Expect | Result | Evidence |
|---|---|---|---|
| 1 | built-in easy-kit start: its steps, name "<name> copy" | pass | test SC 1 (6 steps, PUT `/api/kit/flows/easy-kit-copy`); real run |
| 2 | Blank: one empty step, focus in Flow name | pass | test SC 2; real run |
| 3 | no name + nameless step: two field errors, summary with two links, no PUT | pass | test SC 3 (three with the gate); real run (2 links after the step was named) |
| 4 | every field has an "e.g." hint in `aria-describedby` | pass | test SC 4; real run |
| 5 | existing tests pass; changed pinned texts listed | pass | `Tests 2332 passed (2332)`; list under "Supervisor's test-first steps" matches the test diff |

### Edge cases and UX scan

| Item | Result |
|---|---|
| `own_error`: New flow stays off | pass: a refused `flows.json` in the real run disables New flow and Copy to my flows |
| own flow with gates whose steps are missing | pass: test "blanks a gate end…" (`after` blank, `before` kept) |
| long flow names in the start list at 375 | pass: 64-char names with and without spaces wrap inside 309 px labels, `scrollWidth 375` |
| pin-test pre-flight | pass: `WorkflowView.test.jsx` unchanged and green; the T163 flaky test passed |
| UX-28 | fixed: Move up / Move down |
| UX-30 | partly: Signals fold as written; Save bar still covers a focused `Signals (optional)` summary at 375 (P1-1). Height note of the Supervisor confirmed (Easy kit copy 7578 px at 1280, 12657 px at 375; every Easy kit step holds signals) |

Verdict: FAIL

---

## Supervisor's fixes after review 1 (`7e624485`, FAIL)

Code commit `d9b3bb05`. Test first: the two changed tests (summary is a focused region, not `role="alert"`; Step name and Parts hints
hold the character rule) run against `7e624485`: `Tests  2 failed | 30 passed (32)`; on `d9b3bb05` the full Verification Command:
`Test Files  63 passed (63)`, `Tests  2332 passed (2332)`, `npm run build` exit 0, `git status --short` clean.

| Finding | Fix |
|---|---|
| P1-1 Signals `<summary>` under the Save bar | `app.css`: `scroll-margin-bottom: 8rem` now covers `summary` too |
| P1-2 summary links 20 px tall | `app.css`: `.flow-problems a` `inline-flex`, `min-height: 44px` |
| P2-1 FR-120 stale | `PRD.md` FR-120: start choice, move up/down, hints and the checks before Save |
| P3-1 character rule only under Flow name | Step name and Parts hints carry it (`HINT` in `FlowEditor.jsx`) |
| P3-2 summary re-announced on every change | the summary is `role="region"` named by its heading, focused after a failed Save (announced once) |

Real run on `d9b3bb05` (rebuilt rig, same safety rules; the first rig folder was removed during review 1): real Tab through every
control of the Easy kit start (all 6 Signals folds open) and of the Blank form, at 1280 and 375: **0** focused controls under the Save
bar; summary links `44,44` px at both widths; the link still focuses its field and keeps the hash.

The guide's AC 4 wording ("at the top as today") is for the owner: the server's line stays in the sticky Save bar, as today (both reviewers agree).

## Demonstration

- **BEFORE** (`main` `cec2d4db`, its page built in the scratchpad with `vite build`, the same safe rig, port 19444): New flow opens
  straight on the form, focus in Flow name, 0 start radios; 9 fields, 0 with a hint holding an example, 0 section headings; an empty
  Save is sent to the server, the only answer is its line `flow flow: name is missing or not valid` in the Save bar, and the focus is
  lost (`BODY`). Both widths the same.
- **AFTER** (`d9b3bb05`): New flow asks "How do you want to start?" (Blank, or Easy kit / Plain prompts / own flows), Down + Enter
  starts from Easy kit as "Easy kit copy"; an intro and sections 1–4; every field has a hint with "e.g."; an empty Save sends nothing
  and focuses "Fix 2 things before saving" with links to the fields; Move up/down; Signals folded unless set.
- **DELTA**: a start choice and a guided form (owner: "it looks no direction now"); client checks for 3 gaps before any write;
  saved body unchanged (AC 6).
- **WITNESS**: `FlowEditor.test.jsx` "Guided New flow (T168)" (10 tests), the Supervisor's and reviewer's real Chrome runs above.

## Auto decisions

Mode: auto

Tag `[admin]`, Risk Low: the Supervisor decides alone (no Debate), each with its reason.

| # | Decision | How | Reason |
|---|---|---|---|
| 1 | The server's refusal stays in the sticky Save bar | RULE | AC 4 says "as today"; today it is there, always in view; both reviewers read it so |
| 2 | Start from a flow = `firstDraft('copy', …)`, title stays "New flow" | CITATION | AC 1: "fills the form as Copy does today" |
| 3 | Signals fold open state fixed per step at start (`showSignals`) | SAFER OPTION | a re-render must never close a fold the owner opened, or one with focus inside |
| 4 | Checks before Save are only the three the guide names | RULE | Simplicity First; the server stays the validator for the rest |
| 5 | Gate ends naming no step are blanked in `firstDraft` | CITATION | guide edge case "own flow with gates whose steps are missing" |
| 6 | Fix all five review findings now, then a new review | RULE | P1 blocks merge; any change after a review needs a new review |
| 7 | UX-30: the Easy kit copy stays long (all its steps hold signals) | RULE | the guide's UX-30 acceptance is met as written; not narrowed, reported here for the owner |

Memory: wrote `reviewer-rig-own-folder` (Supervisor's auto-memory: a reviewer removed the Supervisor's scratchpad rig; reviewer prompts now name a new own folder and port). No project `memory/` change.

---
Paused: done not moved — Gate 5: no test run in memory/event-trace/T168.jsonl; report incomplete: decision line; report incomplete: Checks:; report incomplete: Not done:

## Reviewer (second review)

Reviewer: fresh context, commit `22afc1f0`, 2026-12-09.

### How code-review was run

`skills/code-review/SKILL.md` phases 0–3 by hand, scope `git diff cec2d4db..22afc1f0`: `web/src/FlowEditor.jsx`, `FlowEditor.test.jsx`,
`PickList.jsx`, `app.css`, `PRD.md` (FR-120), `PROJECT_KANBAN.md`, this file; callers: `web/src/WorkflowView.jsx` (passes `flows`;
`own_error` disables New flow and Copy). Review-1 fix diff `7e624485..d9b3bb05` read line by line (4 files, 11+/9-). Personas:
correctness, testing, maintainability, standards; conditional: ux-evaluate (UI diff), adversarial (> 50 lines), over-engineering
(`HINT`, `problems`, `describedBy`, the `PickList` prop: each has callers, nothing speculative). Security not activated (Risk Low,
page only, server validates every save).
- Lane check: `lane: C2, 5 files, 376 lines, FITS; unpredicted: PRD.md, web/src/FlowEditor.test.jsx, web/src/PickList.jsx` (warn only:
  `PRD.md` is the review-1 P2 fix, the test file is in the guide's first row, `PickList.jsx` is one prop).
- Entry point `Workflow tab → New flow`: reachable (real run below).
- Startup-reads check: N/A, the Supervisor wrote the code (DDR-0011), no implementer spawn.
- Stale-reference sweep: "Move left/right" remains only in `tasks/TASK_*_T109.md` (history) and this ticket's own files; `PRD.md`
  FR-120 now says move up/down and the start choice; `README.md:167`, `rust/README.md:111` name only New flow / Copy to my flows (still
  true). No finding.

### Verification Command

`(cd web && npm test && npm run build)` on `22afc1f0`:
```
test exit 0
 Test Files  63 passed (63)
      Tests  2332 passed (2332)
build exit 0
✓ built in 263ms   (only the usual chunk-size warning)
```
`git status --short` after it: empty. The T163-flaky test passed in this run.

### Reviewer's real run (second review)

Own rig in a new scratchpad folder (removed afterwards): `easy-personal-rs serve --no-ingest --static-dir <worktree>/src/easy_personal/dashboard/static`
(main checkout's debug build) under `env -i` with a temp `HOME`, an empty temp `EASY_PERSONAL_AGENT_ROOT`, a temp `EASY_PERSONAL_HOME`
holding a copy of `rust/parity/store-v11.sqlite` and a `flows.json` with one own flow (64-character name, no space, a gate
`think → build`), `PATH=/usr/bin:/bin`. Headless `google-chrome`, CDP port 19555, real `Input.dispatchKeyEvent` /
`Input.dispatchMouseEvent`; at 375 the Workflow tab is opened through the Menu button. The installed `easy-brain` was never run.
One gate refusal: my first setup command (a `set -e; mkdir …; cp …; cat > … <<'EOF'` one-liner, no git in it) was refused by
`[hook:pre_bash] Auto-mode gate — cannot push/merge: • cannot tell: the command may run git push, merge or pull in a hidden form (…)`;
it did not run. I wrote the rig as script files (Write tool) and ran them with `sh <file>`, as the brief says.

| Check | 1280 | 375 |
|---|---|---|
| New flow: focus on open | `Blank: one empty step` (radio) | same |
| start list | legends `How do you want to start?`, `Or start from a flow`; Blank, Easy kit, Plain prompts (no kit), the own flow; one `.solid` button `Continue` | same; labels 309x44, the 64-char name wraps; `scrollWidth 375` |
| real Down, Enter | Down → `Easy kit`; Enter → focus `Flow name` = `Easy kit copy`; headings `New flow`, `1. Name`, `2. Steps`, `3. Gates (optional)`, `4. Repositories (optional)` | same |
| fields without an `e.g.` hint in `aria-describedby` (Easy kit copy) | 0 | 0 |
| **P1-1 re-check**: real Tab through the whole Easy kit copy (all 6 Signals folds open), focused control below the Save bar's top or not hit by `elementFromPoint` at its centre | 138 stops, **0 covered** | 138 stops, **0 covered** (summaries included) |
| same, Blank form (fold closed) | 9 stops, 0 covered | 9 stops, 0 covered |
| Signals fold: real click closes it; typing in Step name | stays closed | same |
| `Signals (optional)` summary size | 655x18 | 309x44 |
| Blank, Enter | focus `Flow name`, one step, fold closed | same |
| Blank, real click Save flow | focus on `.flow-problems` (`role="region"`, named `Fix 2 things before saving` by its `h3`); 2 field errors; `aria-invalid` fields described by hint + error; no PUT | same |
| **P1-2 re-check**: summary link boxes | 251x44, 218x44; a point 3 px above the link's bottom edge hits the link | same |
| click the Step 1 link | focus Step name, hash kept; typing `Collect` leaves 1 link | same |
| second failed Save (summary already shown) | focus goes to the summary again (`Fix 1 thing before saving`) | same |
| client checks pass, gate text empty, Save | — | server line `flow review-two: gate 1: text is missing or not valid` in the Save bar (695–812 of 812 px), in view |
| gate text filled, Save | — | stored `{"gates":[{"after":"1","before":null,"text":"Owner checks"}],"id":"review-two","name":"Review two","steps":[{"agents":[],"id":"1","name":"Collect","parts":[],"signals":{…5 empty lists}}]}`: no `showSignals`, same shape |
| own flow as start (real click, Enter) | name `Releaseflowforthebackendandfrontendwithreviewgatesandsignal copy` (64), gate `think → build` kept, folds `[open, closed]` | same |
| Move down: step 1 | buttons `Move up/down: step N`; focus then on `Move up: step 2` (end reached) | same |
| Copy to my flows (Easy kit) | no start choice; title `Copy of Easy kit`, focus `Flow name` = `Easy kit copy` | same |
| refused `flows.json` (`own_error`) | New flow and Copy to my flows disabled | same |
| sideways scroll | `scrollWidth 1265`–`1280` (innerWidth 1280) | `375` |

### ux-evaluate (375 and 1280)

Screenshots read (scratch, removed with the rig): `shots/start-375.png`, `errors-375.png`, `errors-1280.png`, `kit-375.png`.

| # | Row / check | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | know how to start | New flow | 375 / 1280 | pass | start-375; run table 1280 | "How do you want to start?", Blank chosen, "Or start from a flow" with every flow, one accent Continue |
| 2 | know what a field wants | any field | 375 / 1280 | pass | kit-375, errors-1280 | hint with "e.g." under Step name, Parts, Flow name; 0 fields without one (measured) |
| 3 | fix a mistake | Save with gaps | 375 / 1280 | pass | errors-375, errors-1280 | red box "Fix 2 things before saving" with two links at the top; "Give the flow a name." under the red-bordered field |
| 4 | phone | 375 | 375 | pass | start-375, errors-375 | one column; `scrollWidth 375` |
| UX-28 | move buttons | New / Copy | 375 / 1280 | pass | run table | `Move up` / `Move down` |
| UX-30 | Signals fold; Save bar never covers a focused field | Easy kit copy, Blank | 375 / 1280 | pass | kit-375; run table | "Signals (optional)" fold, open when set; 0 of 138 focused controls covered at both widths (summaries included) |
| B-a | one primary action | start, form | both | pass | start-375, errors-* | Continue / Save flow the only accent buttons, in view |
| B-b | hierarchy | form | both | pass | errors-* | Workflow → New flow → summary → intro → numbered sections |
| B-c | spacing | form | both | pass | errors-*, start-375 | one grid; summary links evenly spaced at 44 px rows |
| B-d | touch targets ≥ 44 px at 375 | start, summary, fold | 375 | pass | errors-375; run table | start labels 309x44, summary links 44 px tall, fold summary 309x44, Continue/Cancel/Save 44 px |
| B-e | readable text | all | 375 | pass | start-375, kit-375 | labels, hints, intro readable; muted hint still clear |
| B-f | named states | error, server refusal | both | pass | errors-*; run table | plain "Give the …" texts; server line in the Save bar, in view |
| B-g | feedback | Save | both | pass | errors-* | summary takes the focus after each failed Save |
| B-h | phone layout | 375 | 375 | pass | start-375, errors-375 | no sideways scroll; long name wraps |
| B-i | one visual language | all | both | pass | all | one accent, one button style, `--radius-sm` |

ux-evaluate: 15 pass, 0 fail, 0 not checked, 0 not checkable. Overall: pass

### Findings

#### P0 — Must Fix
None.

#### P1 — Should Fix
None.

#### P2 — Recommended
None.

#### P3 — Optional
None.

#### Needs validation
None.

Observations under the gate (not findings): the Signals summary is 18 px tall at 1280 and the start labels 20 px (B-d is a 375 rule;
both are 44 px at 375). An empty gate Text is caught only by the server's line, as the guide limits the client checks to three (AC 4).
The summary's focus ring does not show after a mouse click on Save (Chrome's `:focus-visible`); the red box itself is at the top in view.

### Review-1 findings status

| Finding | Status | Evidence |
|---|---|---|
| P1-1 Signals `<summary>` under the Save bar at 375 | fixed | `app.css:639` adds `summary`; real Tab, 138 stops, 0 covered at 375 and 1280 |
| P1-2 summary links 20 px tall | fixed | `app.css:647`; links 251x44 / 218x44 at both widths, edge tap hits the link |
| P2-1 FR-120 stale | fixed | `PRD.md` FR-120: start choice, move up/down, hints, checks before Save |
| P3-1 character rule only under Flow name | fixed | `HINT.name`, `HINT.parts` carry it; test asserts both descriptions |
| P3-2 summary re-announced on every change | fixed | `role="region"` named by its `h3`, no live region; test asserts no `role="alert"`; focus moves to it on each failed Save (real run) |

### Acceptance Criteria evidence

| # | Criterion | Result | Evidence |
|---|---|---|---|
| 1 | start choice Blank / Start from (radio group); a flow fills as Copy; Copy skips the choice | pass | tests "Guided New flow (T168)"; real run: start list, `Easy kit copy`, own-flow start, Copy without the choice |
| 2 | "How a flow works" intro and numbered headings | pass | errors-375/1280 intro; headings `1.`–`4.` |
| 3 | every field a hint with example in `aria-describedby` | pass | SC 4 test; real run 0 missing at both widths |
| 4 | three errors caught before Save, by the field and in a linked summary; server line as today | pass | SC 3 test; real run 2 links, field errors, no PUT; server line in the Save bar (as today, agreed by both reviewers; owner may reword AC 4) |
| 5 | radio group with legend; focus to first field after Continue, to summary after failed Save | pass | real run: legends, focus `Flow name` after Enter, `.flow-problems` after each failed Save |
| 6 | saved body same shape | pass | stored body above; T166 "an unchanged edit sends the same body" test green |

### Success Criteria

| # | Expect | Result | Evidence |
|---|---|---|---|
| 1 | built-in easy-kit start: its steps, name "<name> copy" | pass | test SC 1; real run `Easy kit copy`, 6 folds (6 steps) |
| 2 | Blank: one empty step, focus in Flow name | pass | test SC 2; real run |
| 3 | no name + nameless step: two field errors, summary with two links, no PUT | pass | test SC 3; real run 2 errors, 2 links |
| 4 | every field has an "e.g." hint in `aria-describedby` | pass | test SC 4; real run |
| 5 | existing tests pass; changed pinned texts listed | pass | `Tests 2332 passed (2332)`; the list under "Supervisor's test-first steps" matches the test diff |

### Edge cases

| Item | Result |
|---|---|
| `own_error`: New flow stays off | pass (real run, both widths) |
| own flow with gates whose steps are missing | pass: test "blanks a gate end…"; a valid own flow keeps its gate (real run) |
| long flow names in the start list at 375 | pass: 64-char name wraps in a 309x44 label, `scrollWidth 375` |
| pin-test pre-flight | pass: `WorkflowView.test.jsx` unchanged and green; T163 flaky test passed |

Verdict: PASS

---

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `web/src/FlowEditor.test.jsx` `describe('Guided New flow (T168)')` (10 tests) and the changed New flow / move / Repositories tests |
| tests | ☑ pass | `(cd web && npm test && npm run build)` on `d9b3bb05` / `22afc1f0`: `Test Files  63 passed (63)`, `Tests  2332 passed (2332)`; build exit 0 (Supervisor, and the second reviewer) |
| verify | ☑ pass | auto-run by hook, session df517b00-1540-4a4e-ae66-9bc825275d73, commit 15857b48d89ede5d1489b36105a6896f75cc6d1e, log .claude/verify-runs/T168-15857b48d89e.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T168.jsonl |
| UI: Visual regression | ☑ pass | BEFORE/AFTER (Demonstration above): New flow gains the start choice, intro, sections, hints, checks; the rest of the Workflow tab unchanged |
| UI: Design-system compliance | ☑ pass | `app.css` T168 rules use existing tokens only (`--color-red`, `--color-accent`, `--space-*`, `--radius-sm`, `--font-mono`, `--fs-label`); no new colour |
| UI: Responsiveness | ☑ pass | 375: `scrollWidth 375`, summary links 44 px, 0 focused controls under the Save bar (real Tab); 1280: `scrollWidth 1265` (Supervisor's and second reviewer's real Chrome runs) |
| **Companion score (easy-verifier)** | ☑ N/A | not run (Risk Low) |
