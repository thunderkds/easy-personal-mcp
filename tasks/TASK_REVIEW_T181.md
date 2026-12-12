# TASK_REVIEW — T181: The flaky page test "says when the target is gone at the click" in `BrainView.test.jsx`

> **Safety rule for every run of this task, also `/verify`**: page tests only. If the app is started, use a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME`, `PATH=/usr/bin:/bin`, on made-up data. Never run the installed `easy-brain`.
> Leave the owner's running app and its port alone. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T181.md`. "Cause", "Supervisor's test-first steps" and "Supervisor's loops" are by the Supervisor (who wrote
> the change, `edb6cebd`); the rest is filled by the reviewer (fresh context).

---

## Cause (AC 1)

The guide's first candidate, proven by forcing the timing; not the T163 Supervisor's reading (a list read between the click and the assert).

- `NeedsMe` ended the note with `useEffect(() => setGone(null), [data])`. The first data render comes from a fetch answer, outside `act`, so
  React commits it and runs its passive effects in a later task (T163's learning). `show()`'s `findByRole('region', { name: 'Brain' })` can
  resolve on the commit, before that task.
- The click is handled inside `act`. Before React renders the click's `setGone(text)`, it flushes the still-pending passive effects of the
  first data render; that effect's `setGone(null)` is queued **after** the click's update, so the note is gone at the assert
  (`Unable to find an accessible element with the role "status"`, as in T163's run 9).
- So the note was ended by a late effect of the read it was made on, not by a new read: AC 3's page case. A real user could hit it only by
  clicking within the frame between a read's paint and its effects; tiny, but the same bug.

**Fix** (`web/src/BrainView.jsx`, `NeedsMe`, 3 lines): the note keeps the read it was made on (`setNote({ text, on: data })`) and shows only
while `data` is still that read (`note?.on === data`). No effect, so no effect can end it late. Any new read (a poll, Refresh, or an action's
`reread`, all of which give a new `data` object) still ends it, as before.

## Supervisor's test-first steps (SC 1, on `1ca1fd8a` = `main` `1f385455` + board row)

- Probe (not committed; scratch `T181probe.test.jsx`, put in `web/src/`, run, removed): a copy of `BrainView.test.jsx` whose `show()` waits
  with a MutationObserver callback (right after the commit, before the passive effects) instead of `findByRole`. On today's page:
  `× says when the target is gone at the click, and gives the focus to its heading`, `Unable to find an accessible element with the role
  "status"`; `Tests  1 failed | 18 passed | 153 skipped (172)` for the block. The same error as the flake; no other test of the block failed.
- Named test kept (guide SC 1, cheap: no page internals, a plain MutationObserver wait): `web/src/BrainView.test.jsx` "keeps the note of a
  click made right after a read, before that read is done drawing (T181)". Red on today's page 3 of 3 runs (`× keeps the note ... (T181)`,
  `Tests  1 failed | 19 passed | 153 skipped (173)`).
- After the fix (`edb6cebd`): `npx vitest run src/BrainView.test.jsx` 3 of 3 `Tests  173 passed (173)`.
- AC 4: the probe with **every** `show()` of the file at the earliest commit, on the fixed page: `Tests  173 passed (173)`. No other test of
  the file shares the cause; nothing listed as a later ticket from this file.

**Red checks** (page file changed, test run, file restored from a copy, `cmp` equal, `git status --short` showed only the change under work):

| # | Change | Result |
|---|--------|--------|
| 1 | the note never ends: `const gone = note?.text ?? null` | `× says when the target is gone at the click...` at line 1291 `queryByRole('status')).toBeNull()` (the next read ends the note): `Tests  1 failed \| 19 passed` |
| 2 | no note at all: `setNote(null)` in `go` | `× says when the target is gone...` and `× keeps the note ... (T181)`: `Tests  2 failed \| 18 passed` |

The existing test is unchanged: its three asserts (the note text, the focus on *Questions*, the next read ends the note) stay as they were.

## Supervisor's loops (on `edb6cebd`'s tree)

Script file `loops.sh` in the Supervisor's scratch folder, one run after another:

- SC 2: `npx vitest run src/BrainView.test.jsx` 30 times: **30 of 30** `Tests  173 passed (173)`.
- SC 3: the full `npx vitest run` 10 times in a row: **10 of 10** `Test Files  66 passed (66)`, `Tests  2403 passed (2403)` (2402 + the new
  test); no failing name.
- Caveat (as T163's P3 1): the flake was 1 in 10 full runs before, so 10 of 10 alone does not prove the fix; the forced test does.

- Verification Command pieces: `npm run build` `✓ built in 227ms`; `python3 scripts/check_static.py` `check_static: ok`, exit 0.

## Later ticket (cut list)

- None from this file (the probe above). The guide's cut list stays: a sweep of other web test files for a click right after `show()`.

---

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☐ pass / ☐ fail | |
| Verification command run | ☐ pass / ☐ fail | |
| Negative cases hold | ☐ pass / ☐ fail | |
| tests | ☐ pass | |
| verify | ☐ pass | |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☐ pass / ☐ fail | |
| Full smoke suite still green (no regression) | ☐ pass / ☐ fail | |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Visual regression (diff or verdict pasted)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Responsiveness at target viewports** | ☐ pass / ☐ fail / ☐ N/A | |

---

## Independent review

(fresh-context reviewer)

## Demonstration

(after the review)
