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
- From review 1 (P2 1): `web/src/WorkspacesView.test.jsx:654-655` "AC4: the Confirm/Cancel plan comes after the form action buttons and gets
  focus", 1 failure in the reviewer's 20 full runs; T163's class (focus from an effect after a fetch-driven render); for the owner or the brain.

---

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass / ☐ fail | `web/src/BrainView.test.jsx:1294` "keeps the note of a click made right after a read, before that read is done drawing (T181)" (new; waits with a `MutationObserver` for the first `.brain-me button`, clicks with the target taken away, asserts the `status` text). The named test at `:1281` is unchanged (`git diff main...HEAD -- web/src/BrainView.test.jsx`: 20 lines added, 0 removed or changed). On `main`'s page the new test fails 3 of 3 (`Tests  1 failed \| 172 passed (173)`) and passes on the fixed page |
| Verification command run | ☑ pass / ☐ fail | in pieces, on `ec7bd0a4`'s tree: `cd web && npm test`: `Test Files  66 passed (66)`, `Tests  2403 passed (2403)`, exit 0; `npm run build`: `✓ built in 351ms`, exit 0; `python3 scripts/check_static.py`: `check_static: ok`, exit 0; `git status --short` empty after |
| Negative cases hold | ☑ pass / ☐ fail | my forced probe (red on `main`'s page, green on the fix) and 4 red checks on the fixed page, each file restored from a copy, `cmp` equal, `git status --short` empty after: see "Probe and red checks of my own" |
| tests | ☑ pass | `npx vitest run src/BrainView.test.jsx`: `Tests  173 passed (173)` 30 of 30; full `npx vitest run`: 19 of 20 `Tests  2403 passed (2403)`, 1 run `Tests  1 failed \| 2402 passed (2403)` in `src/WorkspacesView.test.jsx` (not this diff; P2 1) |
| verify | ☑ pass | auto-run by hook, session 364b54cf-155e-4394-aa72-e37aa8758c0b, commit 8faed84331863fab89d826206c5e67bead204b35, log .claude/verify-runs/T181-8faed8433186.log — pass; done not moved: Gate 6: the `UI: Visual regression` row has no reason; Gate 5: no test run in memory/event-trace/T181.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass / ☐ fail | scope = `NeedsMe` (the only user of the new `note` state; `BrainView.jsx:844`), its one caller (`BrainView.jsx:1292`, `<NeedsMe data={data} repos={repos} />`), `useBrain` (where `data` gets a new object: a read's answer `end({status:'ready', data})`, and `reread(change)`; a failed read keeps the same `data`), and the `the Needs me list (T165)` block. `BrainChat.test.jsx` also renders `BrainView` and was run in the full suite. The `note` in `BrainView.jsx:927-937` belongs to another component (`NeedsYou`'s own state, a different function), no shared name. `web/src/test/*`, `web/package.json`, `web/vite.config.*`, `rust/`, `src/`, `.claude/`: not in the diff (`git diff main...HEAD --name-only`: `PROJECT_KANBAN.md`, `tasks/TASK_REVIEW_T181.md`, `web/src/BrainView.jsx`, `web/src/BrainView.test.jsx`) |
| Full smoke suite still green (no regression) | ☑ pass / ☐ fail | 19 of 20 full runs green; the 1 miss is a different file and cause class (P2 1); no Rust or Python file in the diff, so `cargo` and `pytest` not run |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☑ N/A | not part of the guide's verification command |
| **UI: Visual regression (diff or verdict pasted)** | ☐ pass / ☐ fail / ☑ N/A | N/A because no markup or CSS changed: the same status paragraph with the same text, shown while the note's read is the current read; the app was not started |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☐ pass / ☐ fail / ☑ N/A | no CSS change |
| **UI: Responsiveness at target viewports** | ☐ pass / ☐ fail / ☑ N/A | no CSS or layout change |

### Probe and red checks of my own

**Forced probe** (`/tmp/claude-1000/s/556689340333/scratchpad/reviewer-T181/probe.sh`, `mkprobe.py`; a copy of `BrainView.test.jsx` as `web/src/T181rev.test.jsx` whose `show()` resolves at the earliest `MutationObserver` callback that sees the `Brain` region, i.e. after the first data commit and before its passive effects; run with `-t 'the Needs me list'`; the probe file removed after each run, `git status --short` empty):

| Page | Result |
|---|---|
| `main`'s `BrainView.jsx` | `× says when the target is gone at the click, and gives the focus to its heading 33ms`, `× keeps the note ... (T181) 18ms`; `Tests  2 failed \| 18 passed \| 153 skipped (173)` |
| the fix (`ec7bd0a4`) | `Tests  20 passed \| 153 skipped (173)` |

So the cause in the record (a pending effect of the first data render clears the note made by the click) is reproduced by me on the old page with the very test of the guide, and gone on the new page. I did not see the natural failure of the named test in my 30 + 20 runs (see "What I could not check").

**The new test alone on `main`'s page** (`oldpage-named.sh`: the page file replaced by `main`'s copy, the file run 3 times, restored, `cmp` equal): `× keeps the note of a click made right after a read, before that read is done drawing (T181)` 3 of 3, `Tests  1 failed | 172 passed (173)` each; the named test passed in those runs (quiet machine), so the new test is the one that gives red without a probe.

**Red checks on the fixed page** (`red.sh`; the page file restored from a copy after each, `cmp` equal, `git status --short` empty):

| # | Change in `NeedsMe` | Result |
|---|---|---|
| 1 | the note never ends: `const gone = note?.text ?? null` | `× says when the target is gone at the click...` (`expected <p role="status"></p> to be null`: the next read must end the note); `Tests  1 failed \| 172 passed (173)` |
| 2 | no note at all: `setNote(null)` in `go` | `× says when the target is gone...` and `× keeps the note ... (T181)` (`Unable to find an accessible element with the role "status"`); `Tests  2 failed \| 171 passed (173)` |
| 3 | the note made on the wrong read: `on: null` | the same two fail; `Tests  2 failed \| 171 passed (173)` |
| 4 | the note tied to a new object every render: `note?.on === { ...data }` | the same two fail; `Tests  2 failed \| 171 passed (173)` |

**Loops of my own** (script file `loops.sh`, `full2.sh`, one run after another, on a machine with other work, load average 2 to 6):

- SC 2: `npx vitest run src/BrainView.test.jsx` 30 times: **30 of 30** `Tests  173 passed (173)`.
- SC 3: the full `npx vitest run`: first 10 runs **9 of 10** `Test Files  66 passed (66)`, `Tests  2403 passed (2403)`; run 1 `× AC4: the Confirm/Cancel plan comes after the form action buttons and gets focus 162ms`, `Test Files  1 failed | 65 passed (66)`, `Tests  1 failed | 2402 passed (2403)` in `src/WorkspacesView.test.jsx` (not a `BrainView` test). Second 10 runs: **10 of 10** `Tests  2403 passed (2403)`. Together **19 of 20**; no `BrainView.test.jsx` failure in 20 full runs and 30 file runs plus the 10 + 10 + 3 verification runs. See P2 1.
- That miss is the same class as T163 (checked by my own forced probe, `wsprobe.sh`: `WorkspacesView.test.jsx:654-655` with the `findByRole('group', { name: 'Changes' })` wait replaced by a `MutationObserver` wait: `× AC4: the Confirm/Cancel plan ... gets focus`, `expect(element).toHaveFocus()` failed; the page's own `PlanBlock` focuses in an effect, `WorkspacesView.jsx:140`). The probe file was removed; `git status --short` empty.

---

## Independent review

**Reviewer**: qa-expert, fresh context, 2026-12-12, alone, from the repo only. **Commit reviewed**: `ec7bd0a4a78d6937ff0a98d9066a2c6d537ed47a` (`main...ec7bd0a4`: `PROJECT_KANBAN.md`, `tasks/TASK_REVIEW_T181.md`, `web/src/BrainView.jsx`, `web/src/BrainView.test.jsx`; the code change itself is `edb6cebd`, 3 lines of `NeedsMe` and one new test of 20 lines). The `Skill` tool was not used; `code-review` was followed by hand from `.claude/skills/code-review/SKILL.md`. `python3 scripts/lane_check.py tasks/TASK_GUIDE_T181.md main...ec7bd0a4`: `lane: C1, 2 files, 26 lines, FITS`. Risk Low: no `security-review`. Files-must-not-touch: none touched (`.claude/`, `rust/`, `src/`, `web/vite.config.*`, `web/package.json`, `web/src/test/*`). Pin-test pre-flight: `show()` and `stub()` are not changed; the new test has its own wait.

**Verdict: PASS.** P0: 0, P1: 0, P2: 1, P3: 2, needs validation: 0. Phase 4 (apply fixes): not done; nothing at P0 or P1, and the P2 is outside this diff (a later ticket by the guide's AC 4). SC 3 as the guide writes it (10 of 10 with 0 failures) was **9 of 10** in my first loop, because of that other file; my second loop was 10 of 10. I report it as it is.

### Findings

| # | Sev | File:line | Finding | Conf | Action |
|---|-----|-----------|---------|------|--------|
| 1 | P2 | `web/src/WorkspacesView.test.jsx:654-655` | Another flaky test, same class as T163, outside this diff: "AC4: the Confirm/Cancel plan comes after the form action buttons and gets focus" failed once in my 20 full runs (`expect(plan).toHaveFocus()`; 162 ms). `findByRole('group', { name: 'Changes' })` resolves on the commit of the save answer (a fetch, outside `act`), the focus is given by `PlanBlock`'s effect (`WorkspacesView.jsx:140`), so the assert can run first. My forced probe (the wait resolved by a `MutationObserver`) fails it on today's code. Not in the `the Needs me list (T165)` block, so AC 4 lists it as a later ticket, not fixed here. It makes the guide's SC 3 "0 failures in 10 full runs" fail by chance in a loop | 90 | Board row for the owner or the brain: wait for the focus with `waitFor` as in T163 (`WorkspacesView.test.jsx:654-655`); the guide's cut list (a sweep of web tests for an assert right after a `findBy*` that reads an effect's result) fits it |
| 2 | P3 | `PROJECT_KANBAN.md:15` (the T181 row) | The row still says "cause by reading, not proven: a list read landing between the click and the assert ends the note". The record proves another cause (the late effect of the read the note was made on). Stale text until the close-out | 100 | Supervisor updates the row at the close; the T163 notes stay as history. Also `memory/learnings.md` could add that a state tied to a read by identity needs no effect (Supervisor's write) |
| 3 | P3 | `web/src/BrainView.test.jsx:1305` | The new test's 5 s `setTimeout` is not cleared when the item shows; it fires later, calls `watch.disconnect()` and `reject` on a promise already settled (no effect, no failure seen). The timer outlives the test by up to 5 s | 75 | Optional: `clearTimeout` in the observer callback; not needed |

### Acceptance Criteria

| # | Verdict | Evidence (mine) |
|---|---|---|
| 1 | pass | the cause is written in the record ("Cause (AC 1)"); I reproduced it on `main`'s page with my own probe, red for the named test and for the new test, green on the fix (table above). Not shown by a natural failure (see "What I could not check") |
| 2 | pass | the named test (`:1281-1292`) is not in the diff; it still asserts the `status` text `Q1 · a · T5 is gone from the page.`, the *Questions* heading focus, and `queryByRole('status')` null after Refresh. Red check 1 fails its last assert when the note never ends; red check 2 its first. 30 of 30 runs green |
| 3 | pass | the cause is in the page (a note ended by a late effect of an earlier read), the fix is in `NeedsMe` only (`BrainView.jsx:845-846, 852`), and keeps "the next read ends the note": a new read gives a new `data` object (`useBrain` `end({... data})` and `reread`'s `{ ...s.data, ...change(...) }`), so `note.on === data` is false; red check 1 and the named test's Refresh step bite. A failed read keeps the same `data` object, as the old `[data]` effect did not fire either: no behaviour change. No `useEffect` is left in `NeedsMe`; the one fewer render the old effect needed is gone |
| 4 | pass | the probe with **every** `show()` of the file at the earliest commit: `Tests  20 passed` for the Needs me block on the fix, and on `main`'s page only the named test and the new one fail; so no other test of the block shares the cause. The other flake found (P2 1) is another file, listed |
| 5 | pass | `git diff main...HEAD -- web/src/BrainView.test.jsx`: 20 added, 0 removed; no timeout, retry or config change; the new test's 5 s is a guard on a wait that resolves at once, not a widened one |

### Success Criteria

| # | Verdict | Evidence (mine) |
|---|---|---|
| 1 | pass | red on `main`'s page and green on the fix with my own probe; the forcing step is kept as a named test (the new test, red 3 of 3 on `main`'s page without a probe) |
| 2 | pass | 30 of 30, `Tests  173 passed (173)` |
| 3 | not met literally, see P2 1 | first 10 full runs 9 of 10 (the miss in `WorkspacesView.test.jsx`, another cause site), second 10 of 10; no `BrainView.test.jsx` failure in 20 runs. The Supervisor's own 10 of 10 and mine together say the BrainView flake is not seen after the fix; the caveat of the record (a 1-in-10 flake is not proven by 10 runs) stands, the forced test is the proof |

### Edge Case Checklist

| Case | Verdict | Evidence |
|---|---|---|
| A test that waits must still fail when the page is really broken | pass | the new test requires the `status` with its text (red checks 2 and 3 fail it); the named test unchanged |
| The "next read ends the note" assert still fails if a new read does not end the note | pass | red check 1: `expected <p role="status"></p> to be null` |
| No fake timers needed; no test hangs | pass | no fake timers added; the new test's `MutationObserver` wait ends at once (18 ms on the old page, where it fails) |
| The fix runs the same alone and in the full suite | pass | alone 30 of 30; full 19 of 20 with the one miss elsewhere; also the probe run with `-t` |
| Pin-test pre-flight (`show()`/`stub()`) | pass | neither changed; `BrainChat.test.jsx` (also renders `BrainView`) green in all 20 full runs |
| Stale references: grep the board and records for "T181" and "BrainView.test.jsx:1287" | pass with P3 2 | `BrainView.test.jsx:1287` appears only in `tasks/TASK_REVIEW_T163.md` (history), `memory/learnings.md:862` (history), the T181 board row and guide; "T181" in `PROJECT_KANBAN.md`, the two T181 files and `TASK_REVIEW_T163.md`/`HUN-37` (history). The row's "cause by reading" text is stale (P3 2) |

### What I could not check

- A natural failure of the named test before the fix: none seen on `main`'s page in 3 runs of the file, so the cause rests on forced timing (my probe), as in T163.
- That the late-effect race can reach a real user: the guide says only within the frame between a read's paint and its effects; I did not run the app (page tests only, the safety rule).
- The `verify` row (the auto verify run, not mine), `npm run lint` (no such script in `web/package.json`), `cargo` and `pytest` (no Rust or Python file in the diff).
- Whether the machine load of my loops matches the one where the flake came; load average was 2 to 6 during my runs.
- A gate refusal: one of my commands (a script written with `git -C "$W" show main:...` in a heredoc plus a here-script call) was refused by `pre_bash`: "Auto-mode gate — cannot push/merge: cannot tell: the command may run git push, merge or pull in a hidden form (a `$`, brace, glob, quote, backslash, redirect or backtick between or in the git word and its verb ...)". I rewrote it as a script file with no `git -C $VAR` and it ran; nothing was bypassed.

## Supervisor code-review (`code-review` Skill, after review 1; `main...ec7bd0a4`)

Scope: `web/src/BrainView.jsx` (`NeedsMe`), `web/src/BrainView.test.jsx`, plus this record and the board row. `lane: C1, 2 files, 26 lines, FITS`.
Entry point `cd web && npx vitest run src/BrainView.test.jsx`: runs both tests. Stale-reference sweep: no `setGone` left; `BrainView.test.jsx:1287`
only in T163's records and `memory/learnings.md` (history), the T181 guide and the board row (updated at close, review 1's P3 2).
Correctness: `data` is `useBrain`'s `state.data`; it gets a new object only from a read (`end({ status: 'ready', data, ... })`) or an action's
`reread` (`{ ...s.data, ...change }`); a failed read keeps `...s`, so the same `data`, as the old `[data]` effect also did not fire. So "the next
read ends the note" holds as before. `useEffect` is still used elsewhere in the file. Conditional reviewers: none (no API, security,
data or new function). Findings: P0 0, P1 0, P2 0, P3 0 new; review 1's P2 1 (another file) is a later ticket, P3 2 handled at close, P3 3
left (harmless, and a test change now would need a new review). No fix applied.

## Demonstration

- **BEFORE** (on `1ca1fd8a`, the base, before `edb6cebd`): the forced-timing probe (every `show()` at the earliest commit):
  `× says when the target is gone at the click, and gives the focus to its heading`, `Unable to find an accessible element with the role
  "status"`; the new named test red 3 of 3 (`Tests  1 failed | 19 passed | 153 skipped (173)` for the block).
- **AFTER** (`edb6cebd`): the same probe, whole file: `Tests  173 passed (173)`; the file 30 of 30 (Supervisor and reviewer); full suite
  10 of 10 (Supervisor) and 19 of 20 (reviewer; the miss in `WorkspacesView.test.jsx`, another file, P2 1).
- **DELTA**: `NeedsMe` keeps the read with its note and shows it only while that read is current (3 lines, no effect); one new test forces
  the timing; no assert removed, no timeout or config changed.
- **WITNESS**: review 1 (`57a050b9`), fresh context, its own probe, 4 red checks and loops.

## Auto decisions

Mode: auto

Tag `[admin]`, Risk Low: the Supervisor decides alone, each with its reason.

1. Fix the page (`NeedsMe`), not the test — RULE: `tasks/TASK_GUIDE_T181.md` § Acceptance Criteria, AC 3 (the note was ended by a late effect of the read it was made on, proven by the forced probe)
2. Tie the note to the read by identity instead of a `[data]` effect — SAFER OPTION: no effect means no effect ordering to race; same rule "the next read ends the note", 3 lines; red checks 1-4 bite
3. Keep the forcing step as a named test — RULE: `tasks/TASK_GUIDE_T181.md` § Success Criteria, SC 1 ("keep the forcing step as a named test if it is cheap"): a plain MutationObserver wait, no page internals
4. Leave `WorkspacesView.test.jsx:654-655` (review 1 P2 1) to a later ticket; no board row added by this session — RULE: `tasks/TASK_GUIDE_T181.md` AC 4 (other causes are listed, not fixed) and the owner's "Work only ticket T181" ⚠ decided for you — please review
5. Leave review 1's P3 3 (the uncleared 5 s guard timer) — SAFER OPTION: harmless, and any test change now needs a new review

Checks: `npx vitest run src/BrainView.test.jsx` 30 of 30 (Supervisor and reviewer); full web suite 10 of 10 (Supervisor) and 19 of 20 (reviewer; the miss in `WorkspacesView.test.jsx`, not this diff); `npm run build` ok; `check_static: ok`; forced probe red on the base, green on `edb6cebd`; red checks on a broken page; `code-review` (Supervisor) and review 1 PASS on `ec7bd0a4` (0 P0, 0 P1, 1 P2 elsewhere, 2 P3); no real run of the app (page tests only), auto-checked, not /verify
Memory: `memory/learnings.md` entry "2026-12-12 — a note tied to the read it was made on needs no effect (T181)"
Not done: merge (admin: after the auto verify pass; from this worktree the merge gate refuses, memory `admin-merge-gate-worktree-bug`); push (none: `[admin]` allows only after the merge); auto verify: pass on `8faed843` (log `.claude/verify-runs/T181-8faed8433186.log`); later ticket for the owner or the brain: `web/src/WorkspacesView.test.jsx:654-655` "AC4: the Confirm/Cancel plan ... gets focus" (T163's class, wait for the focus effect); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)
Paused: done not moved — Gate 6: the `UI: Visual regression` row has no reason; Gate 5: no test run in memory/event-trace/T181.jsonl; report incomplete: auto verify slot
