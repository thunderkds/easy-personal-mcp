# TASK_GUIDE — T196: Sessions as a tree: sub-agents and sub-processes inside their main session
**Date**: 2026-12-21
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P1 · **Model**: `claude-opus-5-5` (session model)
**Assigned agent**: Supervisor (writes the code), `Reviewer: T196` (one fresh-context review)
**Agent guide**: `agents/implementer.md`

> Read relevant files from `docs/legacy/` before making any code changes. (This repo has no `docs/legacy/`; `PROJECT_SPEC.md` stands in.)

---

## Requirement (Pillar 1 — Adapt the requirement)

Owner, 2026-12-21, verbatim: "di the application merge to show the sub-agent, sub-progress with the main thread instead of show all in the session list" and "if it in another sesssion, it is not child of any session, maybe we should show the session as the tree structure, when click on the main session, we can see the list of sub-agents or sub-progress inside that. is it possible". Design shown to the owner and approved: "yes, let build".

**Restated intent**:
> The Live and the Past list show main sessions only. A click on a main session opens its conversation, as today, and unfolds the tree of the sub-agents and sub-processes inside it. A click in the tree opens that one's own conversation.

**Out of scope**:
- The tray, alerts, herdr sink, usage figures.
- The store and its schema (v11 is frozen): everything new is read from the transcripts' names and heads, never stored.

**Requirement Refs**: FR-126 (past sessions), FR-128 (one Live panel), FR-129/FR-130 (sub-agent logs), FR-166 (T195: amended); new FR-167.

### Requirement Fidelity Gate (sign off BEFORE implementation)

- [x] Restated intent matches the owner's request (design approved by the owner, 2026-12-21)
- [x] Domain terms align with `PROJECT_SPEC.md` glossary
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] Requirement Refs exist in `PRD.md` (FR-167 is added by this task)

---

## Dependencies & Reachability

**Depends on**: T195 (merged `8df69d73`)
**Entry point**: `/api/live/sessions/{id}/processes`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | Live: a session another one started automatically (`sdk*` entrypoint) has no row of its own while its main session is listed; the main row says `N inside`, plus `M running` when some run; a session with nothing inside has no arrow | "instead of show all in the session list" |
| 2 | A session the owner typed in is a main session, also when it was opened from inside another one | "it is not child of any session" |
| 3 | A click on a main row opens its conversation and unfolds its tree: sub-agents and sub-processes, each with its kind and state; a sub-process shows its folder and its slash command; a child's child is one level further in | "when click on the main session, we can see the list" |
| 4 | A click on a sub-agent or a sub-process in the tree opens its own conversation in the panel, also when a sub-process left the live list; Back returns to the main session | design |
| 5 | A closed main row shows when something inside waits for the owner or fails, and its place in the list and the *Needs me* filter follow it | design |
| 6 | A child whose main session is not listed (gone, filtered out) keeps its own row, and says who started it | "never disappears" |
| 7 | A sub-process that ended its turn is `done`, not `running` | "1 running" in the design |
| 8 | Past: `GET /api/sessions/past` gives main sessions only, 50 a page, no session twice or lost over the pages; each with its counts; a child that matches the filters while its main session does not keeps its own row; the tree opens as in Live | "same for Past" |
| 9 | Only regular files inside a confirmed account's folder are read (no symlink), only the head of each; no prompt text leaves the server, only the name of a slash command | NFR-002 |
| 10 | A loop in the parent data hides no session and hangs nothing | robustness |
| 11 | Existing Rust and web tests pass (T195's row tests are replaced by this task's); the Python parity goldens are unchanged | no regression |

---

## Evaluation & Acceptance (How we know the agent worked correctly)

### Success Criteria (observable, pass/fail)

| # | Given (input/state) | Expect (output/behavior) | How it's checked |
|---|---------------------|--------------------------|------------------|
| 2, 7 | a typed child; an automatic child that ends its turn | no `parent_session`; `finished: true` and a new `state_version` | `rust/crates/core/tests/live_parent.rs` |
| 9, 10 | folders with children, sub-agents, symlinks, a loop | counts, order, command name, nothing lost | `rust/crates/core/tests/families.rs` |
| 8 | 120 sessions, half of them children | pages of mains, no repeat, no loss | `rust/crates/core/tests/past_sessions.rs` |
| 1, 8, 9 | the routes over a temp account | `inside`, `processes` | tests in `rust/crates/app/src/families.rs` |
| 1, 3–6, 8 | snapshots and answers | rows, tree, panel | `web/src/Inside.test.jsx` |

### Verification Command (exact, runnable)

```bash
python3 scripts/agent_ws.py run -- cargo test --manifest-path rust/Cargo.toml -j 4 -p easy-personal-core -p easy-personal-rs --no-fail-fast
cd web && npx vitest run && npm run build
```

### Evidence (filled by reviewer at Stage 4/5)

> In `tasks/TASK_REVIEW_T196.md`.

---

## Demonstration

> See `tasks/TASK_REVIEW_T196.md`.

---

## Approach

**Options weighed**: (A) an index of the transcript heads in the server, read again every few seconds (chosen: complete for children that left the live list, and for Past); (B) the page folds what it has (wrong counts, short Past pages); (C) a parent column in the store (schema v11 is frozen).
**Pattern reference**: `session_procs` refresh of the stream (T116), `list_agents` (T124), `Conversation` (T125).
**Vital slice**: one index in core, one route, one key in the snapshot, paging on mains, one tree component used by both lists.
**Cut list**: no state for sub-processes in Past (only when they last wrote); no search inside a tree; the tray and alerts still treat a child as a session.

---

## Edge Case Checklist

- [ ] A child whose own parent left the live list, while the grandparent is still listed
- [ ] A loop, a self parent
- [ ] Rows held under the pointer keep their place (T121)
- [ ] The address or the tray asks for a child: its main row opens, with the child in the panel
- [ ] A file that has no user record yet is read again later
- [ ] The scan does not block a runtime worker
- [ ] Many open pages: a stream that finds the tail in use tries again soon (found by the streaming test: up to 2.2 s late on `main`)

---

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/core/src/families.rs` (new), `lib.rs`, `live.rs` | the index; typed and finished sessions |
| `rust/crates/core/src/sessions.rs` | past pages of main sessions |
| `rust/crates/app/src/families.rs` (new), `main.rs`, `api.rs`, `live_feed.rs`, `transcript_route.rs` | refresh, route, snapshot keys, past answer |
| `web/src/Inside.jsx` (new), `parents.js`, `LiveView.jsx`, `PastSessions.jsx`, `SubAgents.jsx`, `api.js`, `app.css` | the tree |
| `rust/parity/leak_rust.py`, `rust/README.md` | the new route in the leak gate, with planted secrets; its description |
| `PRD.md` | FR-167, FR-166 amended |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `rust/crates/core/src/schema_v11.sql`, `src/easy_personal/core/migrations/*` | the store schema is frozen |
| `rust/parity/golden-live/*` | the Python part of the answer does not change |

---

## Test Plan

Tests first in each layer, then the verification command, then a look at the built page in a browser at 375 px and 1280 px.

---

## Completion Checklist

- [x] Implementation done
- [x] Lint passes (`cargo clippy`, `cargo fmt --check`)
- [x] Tests written and pass
- [x] UI looked at in 375 px and 1280 px
- [ ] `Reviewer: T196` run
