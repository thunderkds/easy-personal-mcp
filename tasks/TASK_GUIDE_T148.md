# TASK_GUIDE — T148: Brain page 6 — Request box
**Date**: 2026-12-03
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/backend.md`, `agents/frontend.md`

> EP-3 of the Brain page plan (`~/.easy-brain/home/brain-page-plan.md`, section 6). This guide holds all that is needed from it.
> Risk Medium: a request counts as the owner's words, and the brain chat acts on them in every repo.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `docs/ddr/0012-brain-page-files-only.md` (with its amendment), PRD FR-148, FR-144 and FR-116, and `requests/<id>.json` in the sibling repo's `easy-brain/docs/format.md`. **That file wins over this guide where they differ.** Read `memory/codebase-map.md` (C2). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

**Start condition**: the request command of easy-brain (its T033, PRD XR-4) is merged **and installed**, and `docs/format.md` on its `main` describes `requests/`. If not, stop and say so.

---

## Requirement (Pillar 1)

The owner, 2026-12-03: "adding 1 box to input my request", and "yes for all" to the plan (PRD question 51).

**Restated intent**:
> The owner types a request on the Brain page and sends it to the brain. The page then shows from easy-brain's own file that it arrived, whether it was picked up, and the answer.

**Out of scope**:
- Typing into any terminal; Live's reply queue
- Starting the chat (T150); answering a question (T149)
- A copy of a request in the app's store
- Editing or cancelling a request: easy-brain has no such command

**Requirement Refs**: FR-148, FR-116, FR-142, FR-144, NFR-002, NFR-008, US-047.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words (2026-12-03, PRD question 51)
- [x] Terms align with the glossary (*request*, *brain chat*, *loop turn*)
- [x] Every criterion traces to the requirement
- [x] Refs exist in `PRD.md`

---

## Dependencies & Reachability

**Depends on**: T144 and T147 — the program runner and the names check

**Entry point**: `POST /api/brain/request`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|----------------------|-----------|
| 1 | `POST /api/brain/request {text, confirmed: true}` runs exactly `easy-brain request add -`, with no shell and the text on standard input only, with T144's program search, 10 s limit and one-at-a-time rule | FR-148 |
| 2 | An empty text (white space only), one over 8,000 characters, a missing `confirmed: true` or an unknown field is a 400. No token, or a wrong `Host` or `Origin`, is refused. In each case the program never ran | FR-148, FR-116, NFR-008 |
| 3 | After Send the page shows the request from easy-brain's own file, not from what was typed. When the run fails or times out, the text stays in the box, and the page says whether the request is in the list | FR-148 |
| 4 | States shown: sent, picked up, done with the answer. A request that still waits says why when it is known: the brain is paused, or the loop has stopped (so the chat may not be running) | FR-148 |
| 5 | `GET /api/brain` reads the request files read-only, the newest 20, under the same folder, owner, size and version rules as the other files. One bad file never hides the others | FR-148, FR-142 |
| 6 | Text and answer pass the secret check for display and are drawn as text only. They are in no log, store, MCP answer, alert or popup. `taken_by` is never sent | FR-148, NFR-002 |
| 7 | Enter sends and Shift+Enter makes a new line, as in Live. A double click, or Enter twice, sends one request | FR-148 |
| 8 | An easy-brain with no `request` command gives a clear "update easy-brain" line, and the box is off | FR-148 |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|-------|--------|------------------|
| 1 | a fake `easy-brain` that records its arguments and standard input and writes `requests/R1.json` | arguments `request add -`; the bytes of the text with line breaks, quotes, `$(id)` and a leading `-`; the answer is `{"id": "R1"}` | route test |
| 2 | a fake that exits 0 and writes nothing; one that exits 1 but writes the file; one that sleeps past a short limit, with and without the file | error; success; error with "not in the list"; success | route test |
| 3 | each refused case of criterion 2; 8,000 and 8,001 characters of four bytes each | the fake never ran; 8,000 works | route test |
| 4 | 25 files, one broken, one a symlink, one named `R2x.json`, one with `v` 2 | the newest 20 ids, each bad one marked as it is, the rest whole | core test |
| 5 | a secret in a text, and one in an answer | no such text in the answer of the route; the row still shows its id, time and state | core test and `leak_rust.py` |
| 6 | state `sent` with the brain off; with the loop stopped; with both fine | the reason; the reason; no reason | page test |
| 7 | no `requests/` folder | the line, the box off, and a POST is refused without a run | core, route and page test |
| 8 | Enter during an IME composition; Shift+Enter; Enter twice while the call is open | nothing; a new line; one call | page test |

### Verification Command

```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py) && (cd web && npm test && npm run build)
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T148.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T148.md`.

---

## UI / Design Acceptance Criteria

Existing tokens and work-view styles only; no new colour. The box stands between the tiles and *Needs you*. Checked with `ux-evaluate` screenshots at 375px and 1280px, read one by one: no sideways scroll, every control reached by keyboard, targets at least 44px high.

| User story | User goal | Flow / state | Pass condition (observable) |
|------------|-----------|--------------|-----------------------------|
| US-047 | send a request | type, Send | the request stands in the list as "sent" with its time, and the box is empty |
| US-047 | know what became of it | picked up; done | "picked up"; "done" with the answer under it |
| US-047 | know why nothing happens | sent, the brain is paused | the reason stands beside the request |
| US-047 | a failed send | the program fails | the typed text is still in the box, and an error says whether the request is in the list |
| US-047 | an old easy-brain | no `requests/` folder | a disabled box and the "update easy-brain" line |
| US-047 | nothing sent yet | empty list | one sentence, no empty table |

## Approach

**Pattern reference**: `Brain::turn` and its tests in `rust/crates/app/src/brain_routes.rs`; `part` and `object` in `rust/crates/core/src/brain.rs`; `isSend` in `web/src/Composer.jsx`.

**Vital slice**: one route, one more part in `GET /api/brain`, one box with its list.
**Cut list**:
- Reading the id that the command prints: the file tells it (see below)
- A check whether the chat that took a request still lives: the loop time says enough
- Older requests than the newest 20; a search

Facts checked on 2026-12-03 (this repo at `875a4fb`; easy-brain's T033 branch at `b04d4e6`, not merged):
- `Brain::turn` is the one runner. Widen it to an argument list, optional standard input and a check that tells success. Do not add a second runner: the lock must be shared with the switch.
- 8,000 characters are at most 32,000 bytes, less than a pipe holds (64 KiB on Linux), so one write before the wait loop cannot block. A program that does not read it gives a broken pipe: not an error by itself.
- `request add` removes control and reordering characters and the white space at the end. So the file's text can differ from the typed one.
- `requests/<id>.json`: `v`, `id` (`R` and a whole number from 1), `at`, `text`, `state` (`sent`, `taken`, `done`), `taken_at`, `taken_by`, `done_at`, `answer`. Ids only rise.
- easy-brain makes the `requests/` folder at the first command that takes its lock, so a missing folder means an easy-brain without the command, or a new one that has done nothing yet. No program needs to run to know it. The line also says that the box turns on by itself once the updated easy-brain has run.
- `request add` is refused when a `claude` stands above it. An app that was started from a Claude session is then always refused. The output is dropped, so the fixed error text names this as a possible reason, with "start the app from the menu".

**Success rule**: the route notes the highest id before the run. After it, also after a failure or the time limit, the request is *in the list* when a file with a higher id holds the same text, both compared without hidden characters and white space. The exit code decides nothing (as in T144). When the folder cannot be read after the run, the error says that it is not known, and to look at the list before sending again.

The text is compared on the server from the raw file, also when the display hides it as a secret.

**Safety rules that bind this ticket** (DDR-0012): the page names no program and no argument; the app writes no file of easy-brain; the text goes to a file that the brain reads and never into a terminal. The check for a `claude` above is a hurdle, not a wall (accepted risk).

## Edge Case Checklist

- [ ] The request arrives twice: the first run timed out but wrote the file. Then it is in the list and the box is emptied
- [ ] The same text sent twice on purpose: two requests, matched by the higher id
- [ ] A text that looks like a secret is sent as typed; only its display is hidden, and the page says so
- [ ] A request still `taken` while the loop has stopped: it comes back by itself; say the reason as for `sent`
- [ ] The switch runs at the same moment: 409, the text stays in the box
- [ ] The 30 s refresh does not clear or move the typed text, the focus or the scroll
- [ ] The folder `requests/` is a symlink or another user's: unreadable, not "update easy-brain"
- [ ] A folder with thousands of names: list the names once, parse only the newest 20
- [ ] Long texts and answers of 8,000 characters stay inside the card at 375px
- [ ] Pin-test pre-flight: the row below is filled before work starts
- [ ] Stale references: "four files" and "one action" in `README.md`, `rust/README.md`, comments of `brain.rs`, `brain_routes.rs`, `api.rs` and `BrainView.jsx`

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/core/src/brain.rs` | the `requests` part, the highest id, the search of a text |
| `rust/crates/app/src/brain_routes.rs`, `api.rs` | the wider runner and the route |
| `rust/crates/app/src/api_tests.rs` | route, guard and answer tests |
| `web/src/BrainView.jsx`, `brain.css`, `api.js`, `BrainView.test.jsx` | the box and the list; a file of its own when `BrainView.jsx` gets too long |
| `rust/parity/leak_rust.py` | the new route in the guard and write-call lists; canaries in text and answer |
| `README.md`, `rust/README.md` | the route and the box |
| Pre-existing pin tests | `brain_routes.rs` tests of the switch: must stay as they are. `brain.rs` `the_four_files_give_the_shown_fields_and_nothing_else` and `api_tests.rs` `brain_answers_the_shown_fields_of_the_four_files_and_reads_no_store`: add the part. `leak_rust.py` route table, `GUARD_CALLS`, `WRITE_CALLS`: add the route |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `~/.easy-brain/`, the `easy-brain` repo | Owned by easy-brain; tests use a temp home |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Kit-managed; standing owner rule |
| `schema_v11.sql`, the MCP tool list | Nothing is stored; no new tool |
| `web/src/Composer.jsx`, `web/src/ReplyBox.jsx`, the reply queue | Live's own; only the Enter rule is imitated |

## Test Plan

Core, route and page tests first, red before the code, with a fake `easy-brain` in a temp home. Then the app from this branch on a server with a temp `HOME`, a fake `easy-brain` in it and `PATH=/usr/bin:/bin`, at both widths. `EASY_PERSONAL_HOME` alone still finds the real program. **Never run the real `easy-brain` and never send a request to the live brain**: that check is the owner's.

## Completion Checklist

- [ ] Implementation done, test first
- [ ] `code-review` and `security-review` run (Medium risk)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T148.md` (Hard-Stop Gate 5)
- [ ] The three UI Evidence rows are filled (Hard-Stop Gate 6)
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
