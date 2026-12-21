# TASK_GUIDE — T195: A session started by another session is shown under it
**Date**: 2026-12-21
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P1 · **Model**: `claude-opus-5-5` (session model)
**Assigned agent**: Supervisor (writes the code), `Reviewer: T195` (one fresh-context review)
**Agent guide**: `agents/implementer.md`

> Read relevant files from `docs/legacy/` before making any code changes. (This repo has no `docs/legacy/`; `PROJECT_SPEC.md` stands in.)

---

## Requirement (Pillar 1 — Adapt the requirement)

Owner, 2026-12-21, verbatim: "You can check the personal about the issue that when the session run the sub-agent, or the sub progress, it show as a new agent, not belong to the main agent, let check and update"

Evidence (transcripts of one account, 2026-12-18 to 2026-12-21, read-only):
- Claude Code's own sub-agents (`<session>/subagents/agent-*.jsonl`) carry the parent's `sessionId` (516 of 516 records read): they are already shown inside their session.
- A `claude` process a session starts (the `/verify` run of the kit's Stop hook, a `claude -p` in Bash) writes its own top-level transcript with its own id: 38 of 50 recent sessions. The app lists each as a separate session.
- Claude Code writes the parent in such a transcript: `{"type":"derived-from","v":1,"sessionId":<child>,"sessions":[{"type":"claude_code_session","id":<parent>,"via":"subprocess","started":<child>}]}`, one of the first 6 lines. 510 sessions have one, no cycles. The app does not read it.
- The same record is used for `via: "compact"` (id = itself) and `via: "clear"` (the session before `/clear`), and with `type: "unknown"`, `id: null`. None of these is a parent.

**Restated intent**:
> The app reads who started a session from that record. In Sessions, Live and Past, such a session is drawn under the session that started it, and says who started it. Today's "running" count does not count it as one more running session while its parent runs.

**Out of scope**:
- Usage figures, the store and its schema (v11 is frozen): the parent is read from the transcript, never stored.
- The tray, alerts and herdr sink.
- Hiding child sessions. They stay listed, open and filter as before.

**Requirement Refs**: FR-128 (one Live panel), FR-126 (past sessions); new FR-166.

### Requirement Fidelity Gate (sign off BEFORE implementation)

- [x] Restated intent matches the owner's request (Supervisor, 2026-12-21; assumption: "sub progress" = sub-process)
- [x] Domain terms align with `PROJECT_SPEC.md` glossary
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] Requirement Refs exist in `PRD.md` (FR-166 is added by this task)

---

## Dependencies & Reachability

**Depends on**: None
**Entry point**: `parent_session`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | A transcript with a `subprocess` record whose `started` is its own id gives `parent_session: <parent id>` in the live snapshot; the page is sent a snapshot when such a session first appears | "not belong to the main agent" |
| 2 | `compact`, `clear`, `type: unknown`/null id, a `started` of another session, a self id and a malformed record give no parent; of several valid entries the last one counts | the record's other uses |
| 3 | After a restart (warm replay) the parent is still known, also when the replay window starts after the head of the file | restart |
| 4 | Live list: a child is drawn straight after its parent, indented, with "started by <parent name>"; a grandchild sits in the same family; a family is ordered by its most urgent, then newest, member | "belong to the main agent" |
| 5 | A child whose parent is not listed (gone, filtered out, another account's group) is a normal row, and still says who started it (the name, else the short id) | no lost row |
| 6 | Past list: `GET /api/sessions/past` gives `parent_session` (or null) per session, read only from a file under a confirmed account's folder; a child is drawn under its parent when both are on the loaded pages | "show as a new agent" |
| 7 | Today's "N running" and the top bar's "N active" do not count a child while its parent is itself running; a child of a quiet parent counts | "show as a new agent" |
| 8 | Existing Rust and web tests pass; the Python parity goldens are unchanged | no regression |

---

## Evaluation & Acceptance (How we know the agent worked correctly)

### Success Criteria (observable, pass/fail)

| # | Given (input/state) | Expect (output/behavior) | How it's checked |
|---|---------------------|--------------------------|------------------|
| 1 | head record, then an assistant record | `parent_session` set, `state_version` moved | `rust/crates/core/tests/live_parent.rs` |
| 2 | each refused shape | no `parent_session` | same file |
| 3 | restart with the store cursor at the end of the file | same parent | same file |
| 4, 5 | snapshot rows with `parent_session` | order, indent, label | `web/src/Parents.test.jsx` |
| 6 | past store rows pointing in and out of the account folder | parent / null | `transcript_route.rs` test |
| 7 | parent and child live | "1 running" | `web/src/TodayView.test.jsx` |

### Verification Command (exact, runnable)

```bash
python3 scripts/agent_ws.py run -- cargo test --manifest-path rust/Cargo.toml -j 4 -p easy-personal-core
python3 scripts/agent_ws.py run -- cargo test --manifest-path rust/Cargo.toml -j 4 -p easy-personal-rs
cd web && npx vitest run && npm run build
```

### Evidence (filled by reviewer at Stage 4/5)

> In `tasks/TASK_REVIEW_T195.md`.

---

## Demonstration

> See `tasks/TASK_REVIEW_T195.md`.

---

## Approach

**Options weighed**: (A) read `derived-from` (chosen: Claude Code's own word, exact); (B) guess from the process tree (`/proc`: gone once the child ends, wrong after a restart); (C) guess from folder and time (wrong with parallel tasks).
**Pattern reference**: `agents` in the snapshot (T113), `session_names::attach` for the past list (T117), `past()`'s root check (T115).
**Vital slice**: one record parser in `core::live`, one snapshot key, one past-list key, one grouping helper used by both lists.
**Cut list**: no store column; a parent known only by a store row older than the loaded page shows as a short id.

---

## Edge Case Checklist

- [ ] The record comes before the first record that creates the session, and has no `timestamp`
- [ ] A cycle in the data must not hang the page
- [ ] Rows held under the pointer keep their place (T121)
- [ ] A child that needs the owner is not buried under an idle parent
- [ ] A row pointing outside the account folders is not opened

---

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/core/src/live.rs` | read the record, keep and publish the parent |
| `rust/crates/app/src/live_feed.rs` | `parent_session` in `SESSION_KEYS` |
| `rust/crates/app/src/transcript_route.rs`, `api.rs` | parent of each past session |
| `web/src/parents.js` (new), `LiveView.jsx`, `PastSessions.jsx`, `TodayView.jsx`, `app.css` | grouping, label, count |
| `PRD.md` | FR-166 |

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

- [ ] Implementation done
- [ ] Lint passes (`cargo clippy`, `cargo fmt --check`)
- [ ] Tests written and pass
- [ ] UI looked at in 375 px and 1280 px
- [ ] `Reviewer: T195` run
