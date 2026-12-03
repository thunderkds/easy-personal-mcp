# TASK_GUIDE — T143: Brain page 1 — read-only page over easy-brain's files
**Date**: 2026-12-02
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P1
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/backend.md`, `agents/frontend.md`

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `docs/ddr/0012-brain-page-files-only.md`, PRD FR-142, FR-143, and the file format in the sibling repo: `easy-brain/docs/format.md`. Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

"Owner go-ahead 2026-12-02 for the proposed Brain page" and the owner's answers of the same day (PRD question 50).

**Restated intent**:
> In the app the owner opens *Brain* and sees whether easy-brain is on, when its loop last ran, how many items wait, the last report, the brain windows, the restarts and the registered repos.

**Out of scope**: the on/off switch (T144); the chat button (T145); running any easy-brain command; inbox items, decisions, policy; `watch-reported.json`; tray, popup, MCP or CLI output.

**Requirement Refs**: FR-142, FR-143, US-046.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's answers (AskUserQuestion, 2026-12-02)
- [x] Terms align with the glossary (*brain chat*, *loop turn*, *brain window*)
- [x] Every criterion traces to the requirement
- [x] Refs exist in `PRD.md`

---

## Dependencies & Reachability

**Depends on**: None
**Entry point**: `GET /api/brain`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|----------------------|-----------|
| 1 | `GET /api/brain` answers the FR-142 fields from the four files, and refuses a request without the token | FR-142 |
| 2 | Each file is `ok`, `missing`, `unsupported` or `unreadable` on its own; a missing folder is a 200 with "not set up" | FR-142 |
| 3 | A symlinked or foreign-owned folder or file, and a file over 1 MiB, is `unreadable` | FR-142 |
| 4 | A missing `state` reads as on; a loop turn more than 600 s old reads as stopped | FR-142 |
| 5 | A report that matches the secret check, also past character 4,000, is not in the response; the rest is | FR-143 |
| 6 | Session ids, folders, commits and `loop.json` `last` are never in the response | FR-142 |
| 7 | The *Brain* tab sits after *Live* and shows every FR-143 part, the report as text only with its own time | FR-143 |
| 8 | The page reads again every 30 s only while open and visible, and on *Refresh* | FR-143 |
| 9 | The report text reaches no store row, log, `/api/alerts`, tray, popup, MCP tool or CLI output | NFR-002 |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|-------|--------|------------------|
| 1 | the four files with the shapes of `docs/format.md` | all fields of FR-142 | route test on a temp home |
| 2 | `checkpoint.json` with `"v": 2`, the others good | `unsupported` for it, the others `ok` | route test |
| 3 | a secret-shaped text at character 5,000 of the report | hidden flag, no report text | route test |
| 4 | a marker in the report, `last`, `cwd` and `session_id` | only the report marker, only on `GET /api/brain` | leak test |
| 5 | `restarts.jsonl` with a broken line and a last line with no newline | the good whole lines, newest 10 | core test |

### Verification Command

```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py) && (cd web && npm test && npm run build)
```

### Evidence

Filled by the reviewer in `tasks/TASK_REVIEW_T143.md`.

## UI / Design Acceptance Criteria

Existing tokens and work-view styles only; no new colour. Checked with `ux-evaluate` screenshots at 375px and 1280px.

| User story | User goal | Flow / state | Pass condition (observable) |
|------------|-----------|--------------|-----------------------------|
| US-046 | see the brain at a glance | all files good | state, loop time, waiting count and report show without scrolling at 1280px; no sideways page scroll at 375px |
| US-046 | know it stopped | loop turn older than 10 minutes | "Loop stopped" with the last time, in words and not by colour alone |
| US-046 | know why it is empty | no `~/.easy-brain/` | "easy-brain is not set up" and no empty tables |
| US-046 | trust the page | one file not supported or unreadable | that block says so; the others show data |
| US-046 | a secret stays off screen | report hidden | the FR-143 sentence in place of the report |

## Approach

**Pattern reference**: `rust/crates/core/src/easymem.rs` (`report`: capped, versioned read of a sibling's file); `web/src/WatchView.jsx` (a work view that refreshes).
**Vital slice**: one reader, one route, one page.
**Cut list**: inbox, decisions, policy (no files yet); slots and Desktop sessions (command only); live push (a 30 s read is enough for a 5-minute loop).

A new core reader takes the home folder and the clock, so tests need no real `~/.easy-brain/`. Run `looks_secret` on the whole report before the cut. Reuse the existing visible-escape helper instead of adding another. Design options were settled by the owner (DDR-0012), so no separate brainstorming log is needed.

## Edge Case Checklist

- [x] `running` is null (tmux not asked); `ticket`, `branch` and `uncommitted` can be null
- [x] `lost` windows read as lost, not as running
- [x] The checkpoint is older than the loop turn (no tmux): each block shows its own time
- [x] A time in the future or not RFC 3339 does not crash or read as fresh
- [ ] The file is replaced by a rename during the read (safe by design, one open handle per file; no test)
- [x] Stale references: README and `PROJECT_SPEC.md` tab or route lists

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/core/src/brain.rs`, `lib.rs` | new reader |
| `rust/crates/app/src/api.rs`, `api_tests.rs` | `GET /api/brain` |
| `rust/parity/leak_rust.py` or the Rust leak test | planted markers |
| `web/src/BrainView.jsx`, `BrainView.test.jsx`, `brain.css`, `App.jsx`, `api.js` | page and tab |
| Pre-existing pin tests | `web/src/App.test.jsx` pins the tab list in two places: add *Brain* after *Live*; check route-list tests in `api_tests.rs` |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `~/.easy-brain/`, the `easy-brain` repo | Owned by easy-brain; tests use a temp home |
| `.claude/`, `skills/` | Kit-managed |
| `schema_v11.sql`, the MCP tool list | Nothing is stored; no new tool |

## Test Plan

Core tests per file state, route tests, the leak test, page tests per state, then the real app beside the real `~/.easy-brain/`. The owner looks at the page before merge (owner 2026-12-02: start this ticket with `[ticket]`, never merge it without that look).

## Completion Checklist

- [x] Implementation done, test first
- [x] `code-review` run; `security-review` run (Medium risk)
- [ ] Verification Command passes (all but `edge_store_python_values`, which fails only under a hidden folder), output in `tasks/TASK_REVIEW_T143.md`
- [x] `verify` run on the real app
- [x] New learnings flagged to the Supervisor
