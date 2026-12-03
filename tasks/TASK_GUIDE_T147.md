# TASK_GUIDE — T147: Brain page 5 — Names that look like a secret are hidden
**Date**: 2026-12-03
**Complexity Level**: C1
**Risk Level**: Low
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/backend.md`, `agents/frontend.md`

> EP-2 of the Brain page plan (`~/.easy-brain/home/brain-page-plan.md`, section 6). This guide holds all that is needed from it.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `docs/ddr/0012-brain-page-files-only.md` (with its amendment), PRD FR-142 and FR-147, and `tasks/TASK_REVIEW_T143.md` (the open point on names). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The review of T143 left one question to the owner: window, branch and repo names have no secret check. The owner approved the check on 2026-12-03 ("yes for all", PRD question 51).

**Restated intent**:
> A key that stands in a window, branch, ticket or repo name never reaches the page. Everything else of the page still shows.

**Out of scope**:
- A change of the check itself (`looks_secret`) or of the report's check
- Any other page
- The `state` of a window and the `how` of a restart: fixed words that easy-brain writes, not names

**Requirement Refs**: FR-147, FR-142, NFR-002, US-047.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's answer (2026-12-03, PRD question 51)
- [x] Terms align with the glossary (*brain window*)
- [x] Every criterion traces to the requirement
- [x] Refs exist in `PRD.md`

---

## Dependencies & Reachability

**Depends on**: T146 — the report blocks, which use the repo names

**Entry point**: `Name hidden: it looks like it holds a secret`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|----------------------|-----------|
| 1 | A window, repo, ticket or branch name that looks like a secret is not in the answer of `GET /api/brain` at all, also as a window name of a restart and as a registered repo. The page shows "Name hidden: it looks like it holds a secret" in its place | FR-147 |
| 2 | Only that name is hidden. The other fields of the row, the other rows and the report still show | FR-147 |
| 3 | The check sees the whole name, before the 300-character cut, as written and with hidden characters left out | FR-147 |
| 4 | `rust/parity/leak_rust.py` plants a secret in each kind of name and finds none in the answer | NFR-002 |
| 5 | Normal names still show, such as `fix/t400-gate-score-any-column` and `personal-agentic-claude/T400` | FR-147 |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|-------|--------|------------------|
| 1 | a secret-looking value as window name, window repo, ticket, branch, restart window and registered repo, one at a time | that one is the hidden mark; all other values are as before | core test, one case per kind |
| 2 | a secret that starts after character 300; one split by a zero-width mark | hidden | core test |
| 3 | `ticket` or `branch` null | still null: "none" on the page, never "hidden" | core and page test |
| 4 | the names of criterion 5, and a branch with a short commit hash | shown | core test |
| 5 | an answer with a hidden name in each table and list | the sentence at each place; no crash and no empty row | page test |

### Verification Command

```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py) && (cd web && npm test && npm run build)
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T147.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T147.md`.

---

## UI / Design Acceptance Criteria

Existing tokens and work-view styles only; no new colour. Checked with `ux-evaluate` screenshots at 375px and 1280px, read one by one: no sideways scroll, and a page with normal names unchanged.

| User story | User goal | Flow / state | Pass condition (observable) |
|------------|-----------|--------------|-----------------------------|
| US-047 | share my screen safely | a branch name looks like a key | the sentence stands in the branch cell; the window's name, state and files still show |
| US-047 | know which row it is | a window name looks like a key | the row still shows with its other fields |

## Approach

**Pattern reference**: `report()` in `rust/crates/core/src/brain.rs` (the raw text and the text without hidden characters, before the cut).

**Vital slice**: the check in one place that every name passes, and one small page component for the mark.
**Cut list**:
- A way to show the name after all: the owner sees it in the terminal
- A narrower rule for long names: the check stays as it is (see the limit below)

Facts checked on 2026-12-03 at `875a4fb`:
- `name()` in `brain.rs` makes every name, and also `state` and `how`. Give the names their own function, so `state` and `how` stay plain.
- A hidden name is the object `{"hidden": true}` in place of the string. Null keeps its present meaning (no ticket; detached or not a git folder).
- A window's name is `<repo>/<ticket>`. Each field is checked by itself, so a secret ticket hides `name` and `ticket`, and `repo` still shows.
- Limit: `looks_secret` matches any run of 32 or more letters and digits, so a branch named after a full commit hash is hidden.
- T146 splits the report by the registered names: a hidden repo is not a name to split at.

For later tickets: a window with a hidden name gets no Stop and no Start button (T150 criterion 8), and a question's repo and ticket pass this same check (T149).

## Edge Case Checklist

- [ ] `repos_total` and `windows_total` count hidden ones too
- [ ] React keys and row headers when a name is an object
- [ ] Open review point of T143: the 300-character cut can end inside a visible escape. Touch it only if the new function makes it free
- [ ] Pin-test pre-flight: the row below is filled before work starts
- [ ] Stale references: `rust/README.md` "Brain page", the head comment of `brain.rs`

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/core/src/brain.rs` | the check on each name, tests |
| `rust/parity/leak_rust.py` | a secret in each kind of name |
| `web/src/BrainView.jsx`, `web/src/BrainView.test.jsx` | the sentence |
| `rust/README.md` | one line |
| Pre-existing pin tests | `brain.rs` `a_window_may_have_nulls_and_its_names_are_one_visible_line` and `the_four_files_give_the_shown_fields_and_nothing_else`: must stay as they are. `leak_rust.py` `BRAIN_SHOWN`: its canary names must not look like a secret |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `rust/crates/core/src/secret.rs` | The check itself does not change |
| `~/.easy-brain/`, the `easy-brain` repo | Owned by easy-brain; tests use a temp home |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Kit-managed; standing owner rule |
| `schema_v11.sql`, the MCP tool list | Nothing is stored; no new tool |

## Test Plan

Core tests first, red before the code, then the page tests and the leak run. Then the app from this branch on a server with a temp `HOME` and `PATH=/usr/bin:/bin`, with one secret-looking name of each kind. Never run the real `easy-brain`.

## Completion Checklist

- [ ] Implementation done, test first
- [ ] `code-review` run; `security-review` optional (Low risk)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T147.md` (Hard-Stop Gate 5)
- [ ] The three UI Evidence rows are filled (Hard-Stop Gate 6)
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
