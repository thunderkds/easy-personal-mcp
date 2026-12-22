# TASK_GUIDE — T198: Chat text goes into the herdr pane, so commands and skills run
**Date**: 2026-12-22
**Complexity Level**: C3
**Risk Level**: High
**Priority**: P1 · **Model**: `claude-opus-5-6` (session model)
**Assigned agent**: Supervisor (writes the code), `Reviewer: T198` (one fresh-context review)
**Agent guide**: `agents/implementer.md`

> Read relevant files from `docs/legacy/` before making any code changes. (This repo has no `docs/legacy/`; `PROJECT_SPEC.md` stands in.)

---

## Requirement (Pillar 1 — Adapt the requirement)

Owner, 2026-12-22, verbatim: "checking the personal session, the chat is not like the claude or herder too much, skill or command can not type from the personal app". Options shown; answer: "run all, I will check the final result".

**Restated intent**:
> What I type in the chat of a session that runs in herdr goes into Claude's own prompt at once, so a slash command or a skill runs as if I typed it there.

**Out of scope**: the `/` menu (T199); the look (T200); terminals outside herdr (they keep the Stop hook); remote herdr machines.

**Requirement Refs**: FR-121, FR-122, FR-124, FR-125, FR-156, FR-164; new FR-168. DDR-0015.

### Requirement Fidelity Gate (sign off BEFORE implementation)

- [x] Restated intent matches the owner's request (approach approved, 2026-12-22)
- [x] Domain terms align with `PROJECT_SPEC.md` glossary
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] Requirement Refs exist in `PRD.md` (FR-168 is added by this task)

---

## Dependencies & Reachability

**Depends on**: T196 (merged `c1eae1d2`)
**Entry point**: `/api/live/sessions/{id}/send`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | A text sent to a Claude session in a herdr pane arrives in that pane's prompt with Enter; a built-in and a project command run | "skill or command can not type" |
| 2 | It works while the session is idle and while it works, and with the answer bridge off | "not like the claude" |
| 3 | The pane is the one whose foreground processes hold the session's pid; with no such pane nothing is sent | safety |
| 4 | While Claude asks something, a menu is open or the terminal's prompt holds an unsent draft, nothing is typed, and the page says what to do first | safety |
| 5 | A body without `confirmed: true`, an empty text, one over 8,000 characters or with control characters is a 400; an unknown session 404; an app session or one outside herdr 409 | NFR-008 |
| 6 | The text is in no argument list, log or file of the app; an answer lost after sending is not retried | NFR-002 |
| 7 | A herdr session is not held at its turn end; a session outside herdr is held, replied to and queued as before | no regression |
| 8 | Outside herdr, a text that starts with `/` gets a line that commands do not run from here | honest box |
| 9 | Existing Rust and web tests pass | no regression |

---

## Evaluation & Acceptance (How we know the agent worked correctly)

### Success Criteria (observable, pass/fail)

| # | Given (input/state) | Expect (output/behavior) | How it's checked |
|---|---------------------|--------------------------|------------------|
| 3–6 | a fake herdr socket | the calls made, the answers | tests in `rust/crates/app/src/herdr_send.rs` |
| 7 | a bridge with a herdr session | no hold | `answer_bridge.rs` tests |
| 2, 4, 8 | snapshots and answers | the box | `web/src/HerdrBox.test.jsx` |
| 1, 2 | an own herdr server with a real Claude | the command's output | live check, `TASK_REVIEW_T198.md` |

### Verification Command (exact, runnable)

```bash
python3 scripts/agent_ws.py run -- cargo test --manifest-path rust/Cargo.toml -j 4 -p easy-personal-core -p easy-personal-rs --no-fail-fast
cd web && npx vitest run && npm run build
```

### Evidence (filled by reviewer at Stage 4/5)

> In `tasks/TASK_REVIEW_T198.md`.

---

## Demonstration

Live check, 2026-12-22, on a herdr 0.9.5 server started for the test and Claude Code 2.1.354 in its panes (never the owner's herdr). `/eptest` is a command of the test project that answers `PONG-<argument>`.

- **BEFORE** (main): a text for a terminal session waits for its `Stop` hook and is read as feedback; `/eptest` is never run, and an idle session gets nothing.
- **AFTER**:
  | Sent to `POST /api/live/sessions/<id>/send` | Answer | Terminal |
  |---|---|---|
  | `/eptest FIXED`, idle | `{"ok":true}` 200 | `❯ /eptest FIXED`, `● PONG-FIXED` |
  | `say QUEUED` while Claude works | 200 | answered `QUEUED` after the turn |
  | any text while `/config` is open | 409, a menu is open | unchanged |
  | any text over a draft | 409, unsent text | unchanged |
  | `MUST-NOT` over a draft whose first line is empty (review P2-1) | 409, unsent text | unchanged, the draft still there |
  | empty, a control character, not confirmed | 400 | unchanged |
  | an unknown id | 404 | - |
- **Not shown live**: `agent_blocked` through the app; herdr itself gave it at the trust dialog.

---

## Approach

**Options weighed**: (A) herdr's socket `agent.prompt` (chosen); (B) `herdr agent prompt` (the text is in the argument list); (C) resume the session as an app session (a second process on one conversation; loses the owner's terminal); (D) keep the Stop hook and add a `/` menu (commands still do not run).
**Regression risks**: text into the wrong pane (AC 3); a dialog answered by accident (AC 4); the hold of sessions outside herdr (AC 7).
**Cut list**: no sending to remote machines; no Interrupt for a herdr session.

---

## Edge Case Checklist

- [ ] A pane moved to another workspace (its old id is in the environment)
- [ ] Claude suspended, another program in front
- [ ] A dead or foreign socket path in the environment
- [ ] A process file whose pid was reused
- [ ] A hold taken before the process file was read is released before the text is typed
- [ ] Two quick sends

---

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/app/src/herdr_send.rs` (new), `main.rs`, `api.rs` | the route |
| `rust/crates/app/src/session_procs.rs`, `answer_bridge.rs`, `live_feed.rs` | `herdr` of a process, no hold |
| `web/src/Composer.jsx`, `ReplyBox.jsx`, `LiveView.jsx`, `api.js` | the box |
| `rust/parity/leak_rust.py`, `rust/README.md`, `PRD.md` | the route in the leak gate; docs |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `rust/crates/app/src/herdr.rs` | the alert sink does not change |
| `rust/crates/core/src/schema_v11.sql` | the store schema is frozen |

---

## Test Plan

Tests first, then the verification command, then the live check on an own herdr server (never the owner's panes).

---

## Completion Checklist

- [x] Implementation done
- [x] Lint passes (`cargo clippy`, `cargo fmt --check`)
- [x] Tests written and pass
- [x] Live check on an own herdr server
- [ ] `Reviewer: T198` run
