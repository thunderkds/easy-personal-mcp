# TASK_GUIDE — T149: Brain page 7 — Approval box
**Date**: 2026-12-03
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/backend.md`, `agents/frontend.md`

> EP-4 of the Brain page plan (`~/.easy-brain/home/brain-page-plan.md`, section 6). This guide holds all that is needed from it.
> Risk Medium: a click counts as the owner's own yes, also for a permission prompt.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `docs/ddr/0012-brain-page-files-only.md` (with its amendment), PRD FR-149, FR-148 and FR-116, and `questions/<id>.json` in the sibling repo's `easy-brain/docs/format.md`. **That file wins over this guide where they differ.** Read `memory/codebase-map.md` (C2). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

**Start condition**: the question files and `easy-brain answer` (its T034, PRD XR-3) are merged **and installed**, and `docs/format.md` on its `main` no longer calls `questions/<id>.json` a draft. Its T036 (`send --for` presses only the key that the open prompt shows for the owner's Yes or No) is installed too. On 2026-12-03 T034 is installed and T036 is not. If one is missing, stop and say so.

---

## Requirement (Pillar 1)

The owner, 2026-12-03: "1 box to show the things that need my approve", and "yes for all" to the plan (PRD question 51). Its decision C: a click in the approval box counts as the owner's own yes, for that one item only. A merge still needs its review and verify pass. A settings or hook change gets no button.

**Restated intent**:
> The owner sees each thing that waits as one card, and answers it with a confirmed click or a short text. The answer goes to exactly that question, or nowhere.

**Out of scope**:
- Deciding or merging anything in the app; a bare Approve / Reject
- Answering two items at once
- Creating or closing questions: the brain does both
- A change of Live's answer bridge (FR-113, FR-114)

**Requirement Refs**: FR-149, FR-148, FR-147, FR-116, FR-142, NFR-002, NFR-008, US-047.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words and decision C (2026-12-03, PRD question 51)
- [x] Terms align with the glossary (*question*, *owner-only question*, *brain window*)
- [x] Every criterion traces to the requirement
- [x] Refs exist in `PRD.md`

---

## Dependencies & Reachability

**Depends on**: T148 — the runner with standard input and the folder reader

**Entry point**: `POST /api/brain/answer`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|----------------------|-----------|
| 1 | Cards come only from easy-brain's question files with state `open`, the oldest first. *Needs you* counts them. The cards replace T146's block from the report | FR-149 |
| 2 | Each card shows repo, ticket, question and since when. A button's text is the option's own words; the recommended one is first and marked. *Other answer* takes free text | FR-149 |
| 3 | A click shows "Send: <answer>" and Cancel on that card. Only the second click sends `POST /api/brain/answer {id, hash, option \| text, confirmed: true}` | FR-149, FR-116 |
| 4 | The page sends the question's id and its content hash. A question that is closed, answered or changed is a 409, and the card says so. An answer never moves to another question | FR-149 |
| 5 | The 30-second refresh never swaps the card under an open confirmation: cards are keyed by id, and when the item is gone or changed the confirmation closes with a note | FR-149 |
| 6 | An `owner_only` question (settings, hooks) shows what to do by hand and has no button. The server refuses an answer to it too, and the program never runs | FR-149 |
| 7 | A permission question shows its whole command. When the command is not known, was cut or is not shown exactly as it is, there is no Yes button | FR-149 |
| 8 | After the answer the card says "sent, the brain acts on it" with no button, and it leaves when easy-brain closes the question | FR-149 |
| 9 | A question that looks like it holds a secret is hidden: it shows its repo and ticket only and has no button, and the server refuses an answer to it | FR-149, NFR-002 |
| 10 | The route runs exactly `easy-brain answer <id> --hash <hash> --option <n>`, or `easy-brain answer <id> --hash <hash> -` with the text on standard input, with no shell, T148's text limits and T144's program search, 10 s limit, one-at-a-time rule and dropped output. No token, or a wrong `Host` or `Origin`, is refused and the program never ran | FR-149, FR-116, NFR-008 |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|-------|--------|------------------|
| 1 | open questions Q2, Q10 and Q7, with Q7 the oldest `since`; an answered and a closed one | cards Q7 first, the closed one absent, the answered one without a button, the count 3 | core and page test |
| 2 | a fake `easy-brain` that records arguments and standard input and writes the answer | the exact arguments; a free text only on standard input; success | route test |
| 3 | another hash; a closed, an answered, an unknown and an `owner_only` id; option 0 and one past the end; both `option` and `text`; `id` `Q1 --x` and `../R1` | 409 or 400 with a reason in words; the fake never ran | route test |
| 4 | a fake that exits 0 and changes nothing; one that times out after it wrote the answer | error; success | route test |
| 5 | an open confirmation on Q7, then a refresh where Q7 is gone, is changed (other hash), or a new older card came | the confirmation closes with a note; the same; it stays on Q7 and the button under the pointer is Q7's | page test |
| 6 | a permission question with a known command of 8,000 characters; with `command` null; with a hidden character in it | the whole command and its options; no Yes button; no Yes button | core and page test |
| 7 | a secret in the question, in one option, in the command | id, repo, ticket, since and the hidden mark, nothing else | core test and `leak_rust.py` |
| 8 | two fast clicks on Send; Escape on the confirmation | one call; cancelled, with the focus back on the button | page test |

### Verification Command

```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py) && (cd web && npm test && npm run build)
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T149.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T149.md`.

---

## UI / Design Acceptance Criteria

Existing tokens and work-view styles only; no new colour. The box stands under the request box and above the report. Checked with `ux-evaluate` screenshots at 375px and 1280px, read one by one: no sideways scroll, every control reached by keyboard, targets at least 44px high.

| User story | User goal | Flow / state | Pass condition (observable) |
|------------|-----------|--------------|-----------------------------|
| US-047 | see what waits for me | 2 open questions | 2 cards with id, repo, ticket, since when and the question; the recommended option first and marked in words |
| US-047 | answer one | click an option | "Send: <answer>" and Cancel on that card only; the other card unchanged |
| US-047 | answer in my own words | *Other answer* | a text field with Send and Cancel on that card |
| US-047 | know it arrived | after Send | "sent, the brain acts on it", no button |
| US-047 | it changed meanwhile | 409 | the card says so in words; nothing was sent |
| US-047 | a settings change | `owner_only` | what to do by hand, no button |
| US-047 | a permission prompt | a long command | the whole command can be read before the buttons |
| US-047 | nothing waits | no open question | one sentence |

## Approach

**Pattern reference**: the request route and reader of T148; `Switch` in `web/src/BrainView.jsx` (confirm, focus, busy); the permission card of Live in `web/src/` (FR-114: no allow for a text that was not shown whole).

**Vital slice**: the cards, the confirmed click and the refusals.
**Cut list**:
- A popup or tray alert for a new question: easy-brain sends its own notices
- A history of closed questions
- A link from a card to its window or ticket

Facts checked on 2026-12-03 (easy-brain's guide T034 at `7c3862d`, not built):
- `questions/<id>.json`: `v`, `id` (`Q` and a whole number from 1), `repo`, `ticket`, `window`, `question`, `options` (texts), `recommended` (a number from 1, or null), `owner_only`, `prompt` (a key, or null), `command` (text, or null), `hash`, `since`, `state` (`open`, `answered`, `closed`), `option`, `answer`, `answered_at`, `closed_at`. Check these names again at the start.
- A permission question is one whose `prompt` is not null. easy-brain itself offers Yes only for a whole, clean command. This ticket checks it again for the display: a command that is null, cut, or shown with an escape gives no option whose first word is `Yes`.
- `questions/` exists since the first easy-brain and is empty there. So an empty folder does not show an old easy-brain, and the start condition above decides.
- An open question can have a low id, so read all open ones, not the newest 20. easy-brain keeps at most 50 closed ones.
- easy-brain closes a question by itself only when its ticket is Closed, not when it is Done: a merge question often has a Done ticket and no window. Show a card whatever its ticket's state is.
- The content hash ties the page's view to the question. It is no protection against an attacker.

**Server rule**: for each POST the route reads that question's file anew and checks `open`, the hash, the option number, `owner_only` and the secret check. Then it builds the arguments from its own values: the id and the hash only when they have their fixed form, the option as a number. easy-brain checks the same again under its lock. Success is read back: the file says `answered` or `closed` with this option or text. The exit code decides nothing. Compare a text as T148 does.

`window`, `prompt` and the hash of a hidden question are never sent. `repo` and `ticket` pass T147's names check.

**Safety rules that bind this ticket** (DDR-0012): a click answers exactly one question id; in doubt it is refused and never falls back to another item. Question, options and command are text from sessions: data, drawn as text only. An answer lifts no gate. The check for a `claude` above `answer` is a hurdle, not a wall (accepted risk).

## Edge Case Checklist

- [ ] The owner answers in the chat at the same time: 409, "already answered"
- [ ] `recommended` is null, or past the end of the list: no mark, the options in their order
- [ ] No options and not `owner_only`: only *Other answer*
- [ ] *Other answer* on a permission question is a text to the brain, never a key press; the card says so
- [ ] Two questions with the same words for two tickets: two cards
- [ ] The report counts a waiting part that has no question yet: never say "nothing waits"; say how many the last report names and point to the report
- [ ] One broken, foreign or symlinked file: the others show, and the box says that one could not be read
- [ ] More open questions than the box reads: say how many are not shown
- [ ] An answer while the brain is paused: it is saved, and the card says that the brain acts after Resume
- [ ] A commit hash of 40 characters in a command hides the card (limit of the secret check): the card says to answer in the chat
- [ ] Pin-test pre-flight: the row below is filled before work starts
- [ ] Stale references: T146's *Needs you* from the report, the tile "Waiting for you", `rust/README.md`, comments that list what is never read (`questions/`)

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/core/src/brain.rs` | the `questions` part and the read of one question |
| `rust/crates/app/src/brain_routes.rs`, `api.rs`, `api_tests.rs` | the route, its checks, tests |
| `web/src/BrainView.jsx`, `brain.css`, `api.js`, `BrainView.test.jsx` | the cards; a file of their own when `BrainView.jsx` gets too long |
| `rust/parity/leak_rust.py` | the new route in the guard and write-call lists; canaries in each text field |
| `README.md`, `rust/README.md` | the route and the box |
| Pre-existing pin tests | `brain.rs` and `api_tests.rs` tests that pin the whole answer: add the part. `BrainView.test.jsx` tests of T146's *Needs you* and of the tile: repoint to the question files. The tests of the switch and the request box: must stay as they are. `leak_rust.py` route table, `GUARD_CALLS`, `WRITE_CALLS`: add the route |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `~/.easy-brain/`, the `easy-brain` repo | Owned by easy-brain; tests use a temp home |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Kit-managed; standing owner rule |
| `schema_v11.sql`, the MCP tool list | Nothing is stored; no new tool |
| `rust/crates/app/src/answer_bridge.rs` | Live's own answers; another path |

## Test Plan

Core, route and page tests first, red before the code, with a fake `easy-brain` in a temp home. Then the app from this branch on a server with a temp `HOME`, a fake `easy-brain` in it and `PATH=/usr/bin:/bin`, at both widths. `EASY_PERSONAL_HOME` alone still finds the real program. **Never run the real `easy-brain` and never answer a live question**: that check is the owner's.

## Completion Checklist

- [ ] Implementation done, test first
- [ ] `code-review` and `security-review` run (Medium risk)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T149.md` (Hard-Stop Gate 5)
- [ ] The three UI Evidence rows are filled (Hard-Stop Gate 6)
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
