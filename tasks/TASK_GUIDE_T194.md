# TASK_GUIDE — T194: `adoption` command — weekly sessions that used easy-personal
**Date**: 2026-12-20
**Complexity Level**: C1
**Risk Level**: Low
**Priority**: P2 · **Model**: `claude-opus-5-5` (session model)
**Assigned agent**: Supervisor
**Agent guide**: `agents/implementer.md`

---

## Mandatory Startup (Do Not Skip)

Before writing any code:
1. Read `PROJECT_SPEC.md`
2. Read the memory slice in your spawn prompt (`<!-- memory-slice -->`). Read `memory/MEMORY.md` in full only if your work reaches a file, hook, skill or decision the slice does not cover
3. Read this file completely
4. Read `agents/implementer.md`
5. Note the **Complexity Level** above and apply the matching process from the Complexity matrix in `agents/implementer.md`
6. C1: one command, one query. `memory/codebase-map.md` not needed.

Read relevant files from `docs/legacy/` before making any code changes. (This repo has no `docs/legacy/`; `PROJECT_SPEC.md` stands in.)

---

## Requirement (Pillar 1 — Adapt the requirement)

Owner, 2026-12-20, verbatim: "let do all" and "do all and test in final", which approve the plan from the usability investigation that day. Step 6 of that plan: "**Measure for 2 weeks:** how many labels and notifications you act on, and how often you open the app."

What the store can prove: sessions per week, and sessions whose tool calls include an `mcp__easy-personal__*` tool. It cannot prove app opens or actions on a toast (no record of either; adding one is a new store write and is cut). Baseline 2026-12-20: 9 of 1,102 sessions in 30 days.

**Restated intent**:
> `easy-personal-rs adoption [--weeks N] [--json]` prints, per week (Monday, UTC), the number of sessions and the number and share that used an easy-personal MCP tool, and the tools used, so the 2-week check is one command.

**Out of scope**:
- Counting app opens or toast clicks (no data; a new store write; cut).
- An MCP tool or dashboard page for it (the tool surface is frozen).

**Requirement Refs**: PRD "Main goal from 2026-11-02 (owner): Easy Kit performance … Claude reads the findings by itself". FR-165 (new).

### Requirement Fidelity Gate (sign off BEFORE implementation)

- [x] Restated intent confirmed to match the user's request (Supervisor, 2026-12-20)
- [x] Domain terms align with `PROJECT_SPEC.md` glossary
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] Requirement Refs exist in `PRD.md` (FR-165 added by this task)

---

## Dependencies & Reachability

**Depends on**: None
**Entry point**: `adoption`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | `adoption` reads the store read-only and prints one line per week for the last `--weeks` (default 4) weeks, newest first: `2026-12-14  312 sessions  4 used easy-personal (1.3 %)` | "measure for 2 weeks" |
| 2 | `--json` prints `{weeks: [{week, sessions, used, share, tools: {name: calls}}]}` | scriptable |
| 3 | A week with no sessions prints `0 sessions`. An empty or missing store prints the store's usual message and exits non-zero | edge |
| 4 | `--weeks 0` or a non-number is refused by the argument parser | guard |

---

## Evaluation & Acceptance (How we know the agent worked correctly)

### Success Criteria (observable, pass/fail)

| # | Given (input/state) | Expect (output/behavior) | How it's checked |
|---|---------------------|--------------------------|------------------|
| 1 | temp store with 3 sessions in a week, 1 calling `mcp__easy-personal__warnings` | `3 sessions  1 used easy-personal (33.3 %)` | unit test |
| 2 | `--json` on the same | tools `{warnings: 1}` | unit test |

### Verification Command (exact, runnable)

```bash
python3 scripts/agent_ws.py run -- cargo test --manifest-path rust/Cargo.toml -p easy-personal-app adoption
```

### Evidence (filled by reviewer at Stage 4/5)

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T194.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T194.md`.

---

## Approach

**Pattern reference**: `cli_cmds::machine` (text or `--json`, `finish(put_lines…)`), `cli_cmds::open_read` (read-only store).
**Vital slice**: one SQL over `events` (`ts_utc`, `session_id`, `tool_names`) grouped by week, and the printing.
**Cut list**: app opens, toast actions, per-project split.

---

## Edge Case Checklist

- [ ] `tool_names` is a comma list: match the `mcp__easy-personal__` prefix per name, not a substring of another server (`mcp__easy-personal-app__` must not count)
- [ ] Week boundary in UTC
- [ ] Pin-test pre-flight: tests that list every CLI subcommand (`--help` snapshots)
- [ ] Stale references: README command list

---

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/app/src/main.rs` | `Adoption` subcommand |
| `rust/crates/app/src/cli_cmds.rs` | `adoption()` and tests |
| `README.md`, `PRD.md` | one line, FR-165 |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| the store schema | read-only command |

---

## Test Plan

Unit tests on a temp store (test first). The full suite runs at the end.

---

## Completion Checklist

- [ ] Implementation done
- [ ] Self-review: `Skill({ skill: "code-review" })` run
- [ ] Lint passes
- [ ] Tests written AND pass, output pasted into `tasks/TASK_REVIEW_T194.md`
- [ ] `Skill({ skill: "verify" })` run
- [ ] Supervisor notified: task ready for Stage 4 review
