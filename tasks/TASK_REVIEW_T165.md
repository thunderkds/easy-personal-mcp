# TASK_REVIEW — T165: Brain page: a "Needs me" list at the top, each item a link to its card or report line

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158), `PATH=/usr/bin:/bin`, a fake `easy-brain` and a fake
> `~/.easy-brain` in the temp `HOME`. Never run the installed `easy-brain`. Click no Send, Pause, Start or Stop. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T165.md`. "Supervisor's test-first steps", "Supervisor's real run" and "Supervisor's UX check" are by the
> Supervisor (who wrote the code); the rest is filled by the reviewer (fresh context).

---

## Supervisor's test-first steps

- `d54fbb30` (tests only, on `main` `42c015f2`): `describe('the Needs me list (T165)')` in `web/src/BrainView.test.jsx`, 13 tests.
  `npx vitest run src/BrainView.test.jsx`: `Tests  13 failed | 151 passed (164)`, every failure one of the 13 new tests.
- `d020caaa` (code): `NeedsMe` and `waitingItems` in `web/src/BrainView.jsx`, ids and `tabIndex={-1}` on the question cards, the report
  lines and the card headings, styles in `web/src/brain.css`, the Brain sentence of `README.md`. Two test fixes on the way, both in the
  tests: the default `REPORT` has a waiting line of its own (`easy-personal-mcp: waiting for the owner: ...`), now expected as an item;
  the "gone" test's `getElementById` mock now hides only the target id (a full mock also hid the region's name).
  `Tests  164 passed (164)`.
- Verification Command on `d020caaa`: `npm test`: `Test Files  58 passed (58)`, `Tests  2238 passed (2238)`. `npm run build`: exit 0
  (with `check_static.py --write-stamp`). `git status --short` empty after it.

Choices the reviewer should check:
- **Order** (AC 2): the server's list order, which is what *Needs you* shows except while a confirm step is open (then *Needs you*
  holds its own order for a moment). The block does not copy that short reorder.
- **Enter** (AC 4): the items are `<button>`s; `onKeyDown` Enter calls the same `go` and `preventDefault`s, so no second click follows.
  No `#` links: the token is in the URL fragment.
- **Gone** (AC 4): the target is looked up by id at the click; a missing one, or a report line whose text is not the item's line, gives
  `"<item> is gone from the page."` (`role="status"`) and the focus goes to the section heading.
- **Reduced motion**: `scrollIntoView({ block: 'start' })` with no `behavior`; the app has no `scroll-behavior: smooth`, so it never moves smoothly.
- **Hidden report or unknown shape**: the hidden report always gives the one item; an unknown shape gives it only when its text holds
  `waiting for the owner` (else every free-text report would name something). A cut report adds the line
  "Only the first 4,000 characters of the last report were read." and never "Nothing waits".

## Supervisor's real run (2026-12-08, built page of `d020caaa`)

Rust `serve` (`target/debug/easy-personal-rs`, default build) with `--static-dir src/easy_personal/dashboard/static`, through a wrapper:
`HOME=<tmp>/fake-home`, `EASY_PERSONAL_HOME=<tmp>/home` (a copy of `rust/parity/store-v11.sqlite`), `EASY_PERSONAL_AGENT_ROOT=<tmp>/agents`
(empty), `PATH=/usr/bin:/bin`, a fake `easy-brain` in `fake-home/.local/bin` (prints a line and exits 1; never called: nothing clicked).
`fake-home/.easy-brain`: 3 repos (one with a long name), Q1 `easy-kit`/T41 and Q2 long repo/long ticket (open), a checkpoint with 4
`report_lines`: a waiting line for `easy-kit` T41, a waiting line for the long repo with the long ticket, `notes: waiting for the owner: ...`,
`notes: no change`. Driver: headless Chrome over its debug port (`shoot.mjs` in the session scratchpad), with focus emulation on (a
headless page has no window focus, so `:focus` would never match). Server stopped after (PID checked).

| Check | 375 | 1280 |
|---|---|---|
| first section of `main.brain` | `brain-me` | `brain-me` |
| items | `Q1 · easy-kit · T41`, `Q2 · <long repo> · <long ticket>`, `notes: waiting for the owner: pick a name for the new folder` (the two lines named by Q1 and Q2 left out) | same |
| item height / right edge | 44 / 211, 98 / 338, 58 / 338 (window 375) | 44, 58, 44 |
| sideways scroll | `scrollWidth 375 = clientWidth 375` | `1265 = 1265` |
| click item 1, 2, 3 | focus `brain-q-Q1`, `brain-q-Q2`, `brain-line-2-0`; target top 136 px (under the top bar); outline `solid 2px` | same ids; top 76, 76, 241 (the page ends) |
| Enter on item 1 | focus `brain-q-Q1` | same |
| empty (no question, report `notes: no change`) | "Nothing waits for you." | same |

## Supervisor's UX check (`ux-evaluate`, pictures read with Read)

Pictures: `/tmp/claude-1000/s/650064951294/scratchpad/ux.dpcZ/shots/` (`top`, `full`, `click0..2`, `enter` at 375 and 1280) and
`.../ux.dpcZ/empty/` (`top`, `full`). Not in the repo.

| # | Goal | Flow / state | Width | Verdict | Reason |
|---|------|--------------|-------|---------|--------|
| 1 | see all that waits | open the page | 375 / 1280 | pass | "Needs me" is the first card under the title, above the tiles; 3 items, one per question and one per unasked line |
| 2 | go to one | click an item | 375 / 1280 | pass | `click0`: Q1 card at the top under the bar with an accent ring; `click2`: the `notes` line ringed |
| 3 | nothing waits | empty | 375 / 1280 | pass | `empty/top`: one line "Nothing waits for you.", no list |
| 4 | long texts | long repo and ticket at 375 | 375 | pass | `top-375`: the Q2 item wraps in 3 lines inside the card; no sideways scroll |
| B-a | primary action in view | default | 375 / 1280 | pass | the Needs me items are the first actions under the title at both widths |
| B-b | hierarchy | default | 375 / 1280 | pass | title, then Needs me, then tiles and the rest |
| B-c | spacing | default | 375 / 1280 | pass | items on one left edge, the card padding of the other cards |
| B-d | touch targets | default | 375 | pass | item heights 44, 98, 58 px (measured), full width taps |
| B-e | readable text | default | 375 | pass | item font 16px (computed); light text on the dark card |
| B-f | named states | empty, list | 375 / 1280 | pass | list and empty shown; the not-readable lines are covered by page tests only (no picture) |
| B-g | feedback | click | 375 / 1280 | pass | the page scrolls and the target is ringed |
| B-h | phone layout | default | 375 | pass | one column, no sideways scroll, nothing clipped |
| B-i | one visual language | default | 375 / 1280 | pass | the app's button style and radius; ring in `--color-accent` |

ux-evaluate: 13 pass, 0 fail, 0 not checked, 0 not checkable. Overall: pass

---

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☐ pass / ☐ fail | |
| Verification command run | ☐ pass / ☐ fail | |
| Negative cases hold | ☐ pass / ☐ fail | |
| verify | ☐ pass / ☐ fail | |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☐ pass / ☐ fail | |
| Full smoke suite still green (no regression) | ☐ pass / ☐ fail | |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Visual regression (diff or verdict pasted)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Responsiveness at target viewports** | ☐ pass / ☐ fail / ☐ N/A | |

## Demonstration

| | |
|---|---|
| BEFORE | The Brain page starts with the tiles; what waits is spread over *Needs you* and the *Last report* lines. |
| AFTER | A "Needs me" card stands first: one button per open question and per unasked waiting line; a click or Enter scrolls to it and focuses it. |
| DELTA | One card, ids and `tabIndex={-1}` on cards, lines and headings; no route, no request, no server change. |
| WITNESS | (reviewer) |

## Findings

(reviewer)

Reviewer: (fresh reviewer's ID, on the exact commit)
