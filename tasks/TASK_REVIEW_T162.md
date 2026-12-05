# TASK_REVIEW — T162: T157 follow-up — the flaky "waits" test of `TermBox.test.jsx`, and T157's four P3 findings

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158), `PATH=/usr/bin:/bin`, on made-up data. Never run the installed
> `easy-brain`. Send, queue, answer or stop nothing in a real session of the owner. Leave the owner's running app and its port alone. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T162.md`. "Supervisor's test-first steps", "Supervisor's loops" and "Supervisor's real run" are by the
> Supervisor (who wrote the code); the rest is filled by the reviewer (fresh context).

---

## Supervisor's test-first steps (on `5c532d80`, before any fix)

- SC 1: the "waits" test with `vi.useFakeTimers({ toFake: ['Date'] })` and `vi.setSystemTime(Date.now() + 2000)` added before it, on today's file: **failed**, the box showed `Claude waits for you: 1m 18s more` (`WAITS` made its `until` when the file loaded). After the fix (the hold is made when the test opens the session): passes. The step is kept in the test, so it checks a slow run every time.
- SC 3: the test of line 166 with `findByText('run the tests', { selector: '.session-log *' })` added: passes; with the conversation's text removed from the fake page: **failed** (`Unable to find an element with the text: run the tests, which matches selector '.session-log *'`, after 4 s); fake page restored.
- AC 5 and 6: two new tests (`T162: a phone (375 px)`) failed before the change (no `.box-more` span; no `--fs-note` rule below 40rem), pass after.

## Supervisor's loops (SC 2, on `f7c6ad74`)

- `npx vitest run src/TermBox.test.jsx` 30 times in a row: **30 of 30 passed**, `Tests  27 passed (27)` each time (0 failed runs).
- the full `npm test` 10 times in a row: 8 runs `Tests  2203 passed (2203)`; 2 runs `Tests  1 failed | 2202 passed (2203)`, and in neither was it a test of `TermBox.test.jsx`: `src/LiveTerm.test.jsx` "the page asked to open a started terminal session (wantedApp term:<id>): its panel opens once it is listed" (line 169) once, and `src/FlowEditor.test.jsx` "sends the typed flow and the repo map, and picks the new flow" (line 57) once. These are the two flaky tests named **out of scope** in the guide; this branch does not touch either file (`git diff --stat 5c532d80` of both is empty). So SC 2 holds for T162's tests (0 of 40 runs failed in `TermBox.test.jsx`); the full-suite count is 2 of 10 because of these out-of-scope tests, which are left for a later ticket.
- Verification Command on `f7c6ad74`: `npm test` 58 files, 2203 passed; `npm run build` built; `python3 scripts/check_static.py` `check_static: ok`.

## Supervisor's real run (2026-12-05, built page of `f7c6ad74` and of the base `5c532d80`)

Driver: `/tmp/claude-1000/s/138030162989/scratchpad/ui/fake.mjs` (a fake server: a built page and made-up Live snapshots, one session per state; copied from T157's driver) and `drive.mjs` (headless Chrome over its debug port, with measures of the box's `.actions` row and the line's computed `font-size` added). Not the Rust server. Nothing real was read or sent. Pictures in `out/` (this branch) and `out-main/` (base) beside the driver, each read with Read. Page exceptions: none in either world. No process of mine left (`ps` checked).

| State | 375 x 667, branch | 375 x 667, base | 1280 x 800 |
|---|---|---|---|
| waits | *Hand back* (name "Hand back to terminal", text "Hand back"), *Reply from the app*, Send: all `top 602`, 44 px high; Send `left 306 right 350`; box `12..363` (window 375); line 16px | *Hand back to terminal* alone at `top 550`, the other two at `602`; line 14px | branch = base, `ImageChops.difference(...).getbbox()` `None`; line 14px |
| works | *Reply from the app* and Send at `602`; line and queue hint 16px | line and hint 14px | `(527, 231, 533, 237)`: a 6 x 6 px box, the "Claude is working" dots (animated); rows equal |
| queued | same as base | — | `None` |
| a permission card and a hold (`card`, `card-typed-375`) | *Hand back* and Send at `602`, 44 px, inside the window; no sideways scroll | *Hand back to terminal* and Send at `602` | `None` |

---

## Evidence

> Filled by the reviewer.
