# TASK_GUIDE — T145: Brain page 3 — Open the brain chat in Live
**Date**: 2026-12-02
**Complexity Level**: C1
**Risk Level**: Low
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/backend.md`, `agents/frontend.md`

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `docs/ddr/0012-brain-page-files-only.md`, PRD FR-145, and the file format in the sibling repo: `easy-brain/docs/format.md`. Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

"Owner go-ahead 2026-12-02 for the proposed Brain page" and the owner's answers of the same day (PRD question 50).

**Restated intent**:
> From the Brain page the owner opens the brain chat that already runs, in the Live view, and types to it there.

**Out of scope**: starting a brain chat; new chat code; changes to the reply, queue or answer bridge rules.

**Requirement Refs**: FR-145, US-046.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's answers (AskUserQuestion, 2026-12-02)
- [x] Terms align with the glossary (*brain chat*, *loop turn*, *brain window*)
- [x] Every criterion traces to the requirement
- [x] Refs exist in `PRD.md`

---

## Dependencies & Reachability

**Depends on**: T143 — `GET /api/brain` and the Brain page
**Entry point**: `Open the brain chat`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|----------------------|-----------|
| 1 | `GET /api/brain` gives the id of the live session whose folder is `~/.easy-brain/home`, the newest one when there are several, else null | FR-145 |
| 2 | The button opens Live with that session selected | FR-145 |
| 3 | With no such session the page says "No brain chat seen in Live" and shows `easy-brain chat` to copy; it runs nothing | FR-145 |
| 4 | A session in another folder named `home` is never matched | FR-145 |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|-------|--------|------------------|
| 1 | a live session with that folder | its id | route test |
| 2 | a live session in `/x/home` | null | route test |
| 3 | two matches | the one with the newest record | route test |
| 4 | a click on the button | Live is active and the session is selected | page test |

### Verification Command

```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py) && (cd web && npm test && npm run build)
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T145.md`.

## UI / Design Acceptance Criteria

Existing tokens and work-view styles only; no new colour. Checked with `ux-evaluate` screenshots at 375px and 1280px.

| User story | User goal | Flow / state | Pass condition (observable) |
|------------|-----------|--------------|-----------------------------|
| US-046 | talk to the brain | the chat is live | the button shows near the state; one click lands on the open session at 375px and 1280px |
| US-046 | start it myself | no chat seen | the sentence, the command and a copy button |

## Approach

**Pattern reference**: `live_session_origin` and `live_last_in_project` in `rust/crates/app/src/api.rs` (match on the full folder); `openChanges` and `wantedId` in `web/src/App.jsx`; `web/src/CopyCommand.jsx`.
**Vital slice**: one id in the response and one button.
**Cut list**: telling "not running" from "its account is not followed" (the page says only what Live sees).

Match on the resolved project folder, never on the short project name. This field is the one exception to T143's "no session id" rule: it is the id Live already shows. Keep T143's leak test for the checkpoint's session ids.

## Edge Case Checklist

- [ ] The home folder itself is a git repo: the resolved project is then the home folder, not `~/.easy-brain/home`; match on the session's own folder if so
- [ ] The session leaves the live list between the read and the click: Live opens and selects nothing, with no error
- [ ] Stale references: README and `PROJECT_SPEC.md` tab or route lists

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/core/src/live.rs`, `rust/crates/app/src/api.rs`, tests | find the session by folder |
| `web/src/{BrainView,App}.jsx`, tests | button, copy line, select in Live |
| Pre-existing pin tests | the T143 route shape test: add the field |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `~/.easy-brain/`, the `easy-brain` repo | Owned by easy-brain; tests use a temp home |
| `.claude/`, `skills/` | Kit-managed |
| `schema_v11.sql`, the MCP tool list | Nothing is stored; no new tool |

## Test Plan

Route and page tests, then the real app with the owner's running brain chat: open it only, send nothing.

## Completion Checklist

- [ ] Implementation done, test first
- [ ] `code-review` run; `security-review` run (optional, Low risk)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T145.md`
- [ ] `verify` run on the real app
- [ ] New learnings flagged to the Supervisor
