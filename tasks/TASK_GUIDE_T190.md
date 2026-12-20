# TASK_GUIDE — T190: Read Claude Code's `call-started` records (metadata type)
**Date**: 2026-12-20
**Complexity Level**: C1
**Risk Level**: Low
**Priority**: P1 · **Model**: `claude-opus-5-5` (session model)
**Assigned agent**: implementer
**Agent guide**: `agents/implementer.md`

---

## Mandatory Startup (Do Not Skip)

Before writing any code:
1. Read `PROJECT_SPEC.md`
2. Read the memory slice in your spawn prompt (`<!-- memory-slice -->`). Read `memory/MEMORY.md` in full only if your work reaches a file, hook, skill or decision the slice does not cover
3. Read this file completely
4. Read `agents/implementer.md`
5. Note the **Complexity Level** above and apply the matching process from the Complexity matrix in `agents/implementer.md`
6. C1, two known files and their tests: `memory/codebase-map.md` not needed.

Read relevant files from `docs/legacy/` before making any code changes. (This repo has no `docs/legacy/`; `PROJECT_SPEC.md` stands in.)

---

## Requirement (Pillar 1 — Adapt the requirement)

Owner, 2026-12-20, verbatim: "let do all" and "do all and test in final", which approve the plan from the usability investigation that same day. Step 1 of that plan: "Fix the parser first … read `call-started` records, so the numbers can be trusted again."

Evidence: the only warning in the store is `records_unreadable`: 21.2% of Claude Code records in the last 7 days could not be read, all 1,503 of them with `record_type = call-started` (`select record_type, count(*) from events where abstained=1 and ts_utc>=date('now','-7 day')`).

**Restated intent**:
> A Claude Code `call-started` line is a known metadata line in both parsers (Rust `rust/crates/core/src/ingest/claude_code.rs` and Python `src/easy_personal/sources/claude_code.py`), so it is no longer abstained and the `records_unreadable` rule stops firing on it.

**Out of scope**:
- A store migration that clears `abstained` on rows already stored. The rule looks at the last 7 days only, so old rows age out. A Python migration 12 would also need the Rust store gate (`KNOWN_MIGRATION`) to move. Recorded in the cut list.
- Reading any field of `call-started` other than what a metadata line keeps (type, version, time, session).

**Requirement Refs**: FR-003 / US-003 (warnings the owner can trust). The `records_unreadable` rule.

### Requirement Fidelity Gate (sign off BEFORE implementation)

- [x] Restated intent confirmed to match the user's request (Supervisor, 2026-12-20)
- [x] Domain terms align with `PROJECT_SPEC.md` glossary (*metadata line*, *abstained*)
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] Requirement Refs exist in `PRD.md`

---

## Dependencies & Reachability

**Depends on**: None
**Entry point**: `METADATA_TYPES`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | Rust: a `{"type":"call-started", "sessionId":…, "timestamp":…}` line parses as a metadata event, `abstained = false`, and keeps no field beyond type, version, time and session | "read `call-started` records" |
| 2 | Python: the same line gives the same result in `sources/claude_code.py` | both parsers stay in step (parity) |
| 3 | A line of an unknown type (e.g. `"type":"made-up-type"`) is still abstained in both | the guard stays |
| 4 | Every existing test passes: the Rust core crate and the Python tests that cover the parser and parity | no regression |

---

## Evaluation & Acceptance (How we know the agent worked correctly)

### Success Criteria (observable, pass/fail)

| # | Given (input/state) | Expect (output/behavior) | How it's checked |
|---|---------------------|--------------------------|------------------|
| 1 | a `call-started` line | metadata event, not abstained | Rust unit test |
| 2 | the same line | the same in Python | pytest |
| 3 | an unknown type | abstained | existing tests + one new negative test |

### Verification Command (exact, runnable)

```bash
python3 scripts/agent_ws.py run -- cargo test --manifest-path rust/Cargo.toml -p easy-personal-core
uv run pytest -q tests -k "claude_code or parity or abstain"
```

### Evidence (filled by reviewer at Stage 4/5)

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T190.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T190.md`.

---

## Approach

**Pattern reference**: HUN-175 / HUN-166: how `api-request` and `api-request-shape` were added to both `METADATA_TYPES` lists, and their tests.
**Vital slice**: one entry in each `METADATA_TYPES` list (the Rust array length moves from 19 to 20), and tests.
**Cut list**: no migration for rows already stored (they age out of the 7-day rule window).

Add `"call-started"` to both lists with a one-line comment (new in Claude Code, December 2026). Write the tests first.

---

## Edge Case Checklist

- [ ] A Rust test that pins the array length or the list order
- [ ] Python parity goldens that list the metadata types (grep `rust/parity/` and `tests/` for `api-request-shape`)
- [ ] Pin-test pre-flight: grep `tests/` and `rust/` for `"bridge-session"` (the current last entry)
- [ ] Stale references: README / docs that list the metadata types

---

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/core/src/ingest/claude_code.rs` | add `call-started` to `METADATA_TYPES`, and a test |
| `src/easy_personal/sources/claude_code.py` | add `call-started` to `METADATA_TYPES` |
| `tests/` (parser test file) | a test for the line |
| Pre-existing pin tests | grep for `bridge-session` and `METADATA_TYPES`; repoint any length pin |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `src/easy_personal/core/migrations/*` | no migration (cut list) |
| `rust/crates/app/src/alerts.rs`, `rust/crates/app/src/tray.rs` | T191/T192 work there in parallel |
| `web/` | T193 works there in parallel |

---

## Test Plan

Unit tests in both languages (test first), then the verification command.

---

## Completion Checklist

- [ ] Implementation done
- [ ] Self-review: `Skill({ skill: "code-review" })` run
- [ ] Lint passes (`cargo clippy -p easy-personal-core`, `uv run ruff check src tests`)
- [ ] Tests written AND pass, output pasted into `tasks/TASK_REVIEW_T190.md`
- [ ] `Skill({ skill: "verify" })` run
- [ ] Supervisor notified: task ready for Stage 4 review
