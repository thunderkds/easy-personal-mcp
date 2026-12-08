# TASK_GUIDE — T170: Brain page stability — reproduce and fix flicker, lost state, stale data and control glitches
**Date**: 2026-12-08
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P1
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`, `agents/backend.md`

> Track: extended — C2, a bug hunt across the Brain page and its routes.
> Risk Medium: the page's start/stop, request and approval controls act on the owner's brain (DDR-0012).

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/frontend.md`, `agents/backend.md`, `memory/codebase-map.md` (C2), `docs/ddr/0012-brain-page-files-only.md`, `web/src/BrainView.jsx` (`useBrain`, the 30 s read, `Switch`, `Chat`, `RequestBox`, `NeedsYou`, `NeedsMe` of T165, `Windows`), `web/src/brain.css`, `rust/crates/app/src/brain_routes.rs`, `rust/crates/core/src/brain.rs`, and the memory note "Never run the real easy-brain". Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-08, via the brain: "for the brain in the personal, I saw it does not stable as is. let recheck and update". The brain: find and fix what makes the Brain page unstable (flicker, lost state, errors, stale data, failed start/stop, request box or approval box glitches). Reproduce first on the real app with a throwaway home, write a failing test first, then fix. List each problem found in the guide.

**Restated intent**:
> Every instability of the Brain page that can be reproduced on the app with a throwaway home and a fake easy-brain is listed below with its reproduction, gets a failing test, and is fixed, without changing the page's safety rules.

**Out of scope**: the chat-like rework (T171); changes in the `easy-brain` repo (write what it needs in the review file instead); new features.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [x] Every criterion traces to it

---

## Dependencies & Reachability

**Depends on**: None

**Entry point**: the Brain tab (`web/src/BrainView.jsx`), `GET /api/brain` and the `POST /api/brain/*` routes

---

## Problems found

Stage 3 step 1 fills this table **before any fix**: one row per problem, with its reproduction on the real app (temp `HOME`, fake `~/.easy-brain`, fake `easy-brain` first on `PATH`). Candidate areas to check, from the code read on 2026-12-08 (not yet reproduced; each becomes a row only when reproduced):

- the 30 s read replacing the whole data object: lost focus, scroll, typed text, open confirm steps, open `<details>` ("Show full text")
- a read in flight while a control's POST answers: the older answer overwriting the newer state (stale data, the switch flipping back)
- loading/error states drawn in place of the page on each read (flicker)
- Start/Stop chat and window controls: states after a timeout, a 409, or a slow `easy-brain`
- request box and approval box: double send, text lost after an error, a card jumping while a confirm step is open
- the T165 "Needs me" list and *Needs you* disagreeing after a read

| # | Problem | Reproduction (steps, data) | Failing test | Fix | Status |
|---|---|---|---|---|---|
| P1 | A failed read inserts the line "Could not load the brain: … Below is the last good answer." **above** the page: every card moves down about 44 px, and back up when a read works again (a jump each time reads fail and recover) | rig 2026-12-08 (temp `HOME`, fake `easy-brain`, `PATH=<fake>:/usr/bin:/bin`): page open at 1280, server killed, Refresh: the *Needs me* card moved from y=152 to y=196 (screenshot `down-down-1280.png`); DOM: one node added under `main.brain` | `BrainView.test.jsx` "a failed read adds nothing between the head and the page …" | the line stands in the head, under *Last read*, in a slot that does not change the page's height | fixed |
| P2 | A read that does not answer blocks every later read, with no sign: Refresh and the 30 s read send nothing while it is open, and *Last read* stays old with no error; a read that never answers stops the page for good (`getJson` has no time limit) | rig 2026-12-08: server frozen with `SIGSTOP` after the first read; Refresh at 2 s sent one GET, a second Refresh at 5 s and the 30 s read sent none; for 36 s no line said anything; after `SIGCONT` the hung read answered at 38.7 s | `BrainView.test.jsx` "a read that does not answer in 20 s counts as failed …" | the read has a 20 s limit, then it is a failed read (P1's line) and the next read can go; the late answer is dropped, the request is not aborted (an abort would change the `fetch` call that an existing test pins, AC 5) | fixed |

Checked on the rig and **not** reproduced (no row, cut): typed request text, caret, focus, an open "Other answer" confirm with its text, an open *Show full text* and the scroll position over a 35 s wait with one automatic read (only 6 time texts changed); a 9 s Pause with four Refresh clicks during it (the switch never flipped back, OFF after); a request sent with a 3 s fake program and a second text typed meanwhile (one request, the new text stays).

Problems that need an easy-brain change go to the review file under "easy-brain needs", with the exact command/format change; this ticket does not change easy-brain.

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | Every reproduced problem has a row above, a test that was red before its fix, and is fixed | owner |
| 2 | A background read never clears typed text, focus, scroll, an open confirm step or an open `<details>` | owner: lost state |
| 3 | An older read never overwrites the result of a newer control action (request sequence or version check) | owner: stale data |
| 4 | A read that fails keeps the last good page with a small "could not refresh" line; no blank page, no flicker | owner: flicker, errors |
| 5 | The safety rules of DDR-0012, T144–T150 and T165 are unchanged (the existing brain tests pass unchanged) | safety |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | each problem row | its test red before, green after | page/route tests |
| 2 | the existing `BrainView.test.jsx`, `brain_routes.rs` tests | pass unchanged | test run |
| 3 | the real app with a temp `HOME`, fake easy-brain, 10 minutes of reads with a confirm step and typed text open | nothing lost, no flicker in the 375/1280 screenshots | real run |

### Verification Command

```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py) && (cd web && npm test && npm run build)
```

### Evidence

> Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T170.md`.

---

## Demonstration

> See `tasks/TASK_REVIEW_T170.md`.

---

## UI / Design Acceptance Criteria

| User goal | Flow / state | Pass condition (observable) |
|---|---|---|
| type a request while the page refreshes | type, wait 35 s | text, focus and caret unchanged |
| answer a question while it refreshes | open confirm, wait 35 s | the confirm step stays |
| refresh fails | server stopped | the last page stays, with a "could not refresh" line |

## Approach

**Pattern reference**: `useBrain` and `useLoad.js`; the "a read under it never changes what it sends" rule of `NeedsYou`.
**Vital slice**: the reproduced problems only.
**Cut list**: anything not reproduced; visual redesign (T171).

## Edge Case Checklist

- [ ] Fake easy-brain that is slow (9 s), times out, and exits 1 but writes the file
- [ ] Two tabs open on the page
- [ ] Laptop sleep: a read after a long gap
- [ ] Pin-test pre-flight: brain tests that pin the read interval or texts

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/BrainView.jsx`, `BrainView.test.jsx`, `brain.css` | the fixes and tests |
| `web/src/useLoad.js` (only if the fix belongs there; it is shared: check callers) | keep last good data |
| `rust/crates/app/src/brain_routes.rs` | only for a reproduced server-side problem |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `~/.easy-brain/`, the `easy-brain` repo | Owned by easy-brain |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Standing owner rule |

## Test Plan

Reproduce on a server started with a temp `HOME`, a fake `easy-brain` in it, `PATH=<fake>:/usr/bin:/bin`, an empty `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME`. **Never run the real `easy-brain`** and never touch the live brain. Then a failing test per problem, then the fix. Push nothing.

## Completion Checklist

- [x] Problems table filled before any fix
- [x] Implementation done, test first
- [x] `code-review` and `security-review` run (Medium)
- [x] Verification Command passes, output in `tasks/TASK_REVIEW_T170.md`
- [x] Auto verify run passed
- [x] easy-brain needs (if any) written in the review file and reported
- [x] New learnings flagged to the Supervisor
