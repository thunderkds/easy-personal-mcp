# TASK_GUIDE — T174: Board tab — move a task to another column by drag or "Move to…", only where the kit flow allows
**Date**: 2026-12-08
**Complexity Level**: C3
**Risk Level**: High
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/backend.md`, `agents/frontend.md`

> Track: extended — C3, Risk High (writes the kit projects' boards; must never bypass a kit gate). Tag: `[ticket]`.
> Changes PRD FR-037 ("Nothing is written"): needs a PRD amendment and a DDR.
> **Open decisions D1–D2 below must be answered by the owner before Stage 3.**

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/backend.md`, `agents/frontend.md`, `memory/codebase-map.md`, PRD FR-037, NFR-003, `rust/crates/core/src/board.rs`, `web/src/BoardView.jsx`, `BoardView.test.jsx`, `scripts/board_sync.py` (`push status`, local vs online mode), `docs/claude-md/tracks.md` (`### Auto close-out`, the merge gate) and the memory note "Board mode is local". Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-08, via the brain: "from the board in personal, allow me to drag the task to suitable column and update state following". The brain: drag a card to another column and update the state in its real source; a keyboard and menu way ("Move to…"); optimistic move with rollback and a plain error line; guard the moves the kit flow forbids (e.g. to Done without a passed review and verify, or skipping steps): show why and refuse, never bypass a gate; allow only the moves the flow allows; a confirm only for Done and Closed; consistent look.

**Restated intent**:
> On the Board tab the owner moves a task by drag or by "Move to…" to a column the kit flow allows from its current one. The move is written to that project's board source the same way the kit writes it; a move the flow forbids is refused with its reason before anything is written.

**Out of scope**: editing titles or creating tasks; Linear API calls from the app (FR-037: the kit's own pull/push); moving rows of the `## Blocked` table.

### Open decisions (owner)

- **D1. Which moves the app may make.** The kit moves a task to Ready for Review and Done only through its review and auto verify records, and its hooks move rows on their own. Recommended allowed set: Todo → In Progress (only "started": no worktree is made), In Progress → Todo, any open column → Closed (will not do) with confirm, Closed → Todo. Moves into **Ready for Review** and **Done** are refused with "The kit moves this after a fresh review / an auto verify pass" — unless the task already has a review PASS and a verify pass on its current commit (read from `tasks/TASK_REVIEW_<ID>.md` and `.claude/verify-runs/`), then Done is allowed with confirm. Alternative: allow only Closed/Todo moves.
- **D2. How the write happens.** (A, recommended) run the project's own `python3 scripts/board_sync.py push status <ID> <state>` in that repo (argument list, no shell, time limit), so the kit's code edits its board and syncs online boards; the app writes no file itself. Needs a kit command that also moves rows in local mode and handles Closed — if it does not today, that is a kit-side change (`push status` with `closed`, and a local-mode move), reported to the owner, not done here. (B) the app edits `PROJECT_KANBAN.md` itself — leaves an uncommitted change in the repo's main checkout and duplicates kit rules; not recommended.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [ ] D1, D2 answered; PRD FR-037 amendment and DDR written

---

## Dependencies & Reachability

**Depends on**: None

**Entry point**: the Board tab (`web/src/BoardView.jsx`), a new `POST /api/board/move`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | A card can be dragged to a column (pointer and touch) and moved by keyboard: a "Move to…" menu button on each card lists only the allowed columns, the others shown disabled with their reason | owner |
| 2 | The server checks the move again (current state read anew, D1 rules) before writing; a forbidden or stale move is refused with a one-line reason and nothing is written | owner: never bypass a gate |
| 3 | The page moves the card at once and puts it back with the reason when the write fails | owner: optimistic + rollback |
| 4 | Done and Closed ask one confirm; other moves do not | brain |
| 5 | The write is D2's way only; no shell; one move at a time per project (409) | safety |
| 6 | Screen reader: drag has the same result via the menu; the move is announced in a live region | brain |

## Evaluation & Acceptance

### Success Criteria

> Completed after D1/D2. At least: a core test per allowed and refused move, a route test that a refused move runs nothing, a page test of the optimistic move and its rollback, a real run on a throwaway copy of a kit project (never the owner's repos).

### Verification Command

```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py) && (cd web && npm test && npm run build)
```

### Evidence

> Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T174.md`.

---

## Demonstration

> See `tasks/TASK_REVIEW_T174.md`.

---

## UI / Design Acceptance Criteria

| User goal | Flow / state | Pass condition (observable) |
|---|---|---|
| move a task | drag Todo → In Progress | the card moves; the source file shows it after a refresh |
| a forbidden move | drag to Done with no verify | the card returns; the reason is shown |
| keyboard | Move to… → Closed | confirm, then moved |
| phone | 375px | Move to… works; drag optional |

## Approach

**Pattern reference**: `board.rs` (the read), the runner of `brain_routes.rs`, the confirm pattern of `WorkflowView.jsx`.
**Vital slice**: after D1/D2.
**Cut list**: reordering within a column; Blocked table moves; multi-select.

## Edge Case Checklist

- [ ] The board file changed between the read and the move (stale move)
- [ ] An online-mode project whose push fails: the card returns, the reason says the board is unreachable
- [ ] A task in a project with no `scripts/board_sync.py`: no moves, with the reason
- [ ] Pin-test pre-flight: `BoardView.test.jsx`, `board.rs` tests, parity goldens for `/api/board`

## Files to Change (Predicted)

| File | Change |
|---|---|
| `rust/crates/core/src/board.rs` | allowed-move rules |
| `rust/crates/app/src/board_routes.rs` (new), `api.rs`, tests | the route |
| `web/src/BoardView.jsx`, tests, `app.css` | drag, menu, rollback |
| `PRD.md` (FR-037), `docs/ddr/00xx-board-moves.md` | amendment and decision |

## Files Must NOT Touch

| File | Reason |
|---|---|
| any real kit project's `PROJECT_KANBAN.md` in tests and runs | throwaway copies only |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Standing owner rule |

## Test Plan

Tests first, red. Real run on a throwaway copy of a kit project registered in a temp `HOME`'s workspaces. Never move a task of the owner's real repos. Push nothing.

## Completion Checklist

- [ ] D1, D2 answered; PRD and DDR updated
- [ ] Implementation done, test first
- [ ] `code-review` and `security-review` run (High)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T174.md`
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
