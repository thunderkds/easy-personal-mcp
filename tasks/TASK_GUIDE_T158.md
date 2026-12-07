# TASK_GUIDE — T158: The verify recipe never reads the owner's real agent folders
**Date**: 2026-12-04
**Complexity Level**: C1
**Risk Level**: Low
**Priority**: P1
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/qa.md`

> Track: extended, because a guide exists. One recipe file and one test. Risk Low: no app code changes.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/qa.md`, `skills/verify/SKILL.md` and `rust/crates/app/src/ingest_cmd.rs` (`startup`, `run_ingest`). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The verify runs of T150 and T156 (2026-12-04) followed the recipe, and `app --self-test` read the owner's real agent folders into a temporary store (16,874 events, 7 accounts). The owner, 2026-12-04, "yes to all", to: "I also have the verify recipe fixed."

**Restated intent**:
> Every command of the recipe that starts the app gets a throwaway `HOME` and an empty folder as `EASY_PERSONAL_AGENT_ROOT`, so a verify run reads made-up data only, with nothing to remember.

**Out of scope**: a change of the app (its start-up ingest is wanted); `.claude/hooks/` and the settings files; the two old verify runs.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [x] Every criterion traces to it

---

## Dependencies & Reachability

**Depends on**: None

**Entry point**: `skills/verify/SKILL.md`, read by `/verify` and by the auto verify run

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | In the Rust section every start of `$B` (`--version`, `store-info`, `serve`, `mcp`, `ingest`, `app --self-test`) runs with `HOME` and `EASY_PERSONAL_AGENT_ROOT` in the run's own `$T` | intent |
| 2 | The Python section (`$B`, `mcp`, `mcp --transport http`) does the same | intent |
| 3 | `EASY_PERSONAL_AGENT_ROOT` names an existing empty folder, never an empty text: the app treats an empty value as unset and goes back to `HOME` | intent |
| 4 | `EASY_PERSONAL_CLAUDE_PROJECTS`, `EASY_PERSONAL_UI_REPORTS` and `EASY_PERSONAL_VERIFIER_REPORTS` of the caller do not reach the app | intent |
| 5 | The build commands (`uv`, `cargo`) still find their tools: they keep the real `HOME` | it must work |
| 6 | After `serve` and after `app --self-test` the store holds the event and account numbers it had before | intent |
| 7 | The gotchas say why: `serve` and `app` ingest before they start | intent |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | the recipe's shell blocks | no start of `$B` without the two variables | new test, red on today's recipe |
| 2 | a made-up "real" home with one made-up transcript that holds a canary, set as the caller's `HOME`; the recipe's `serve`, `mcp` and self-test steps | the canary's session is in no store and no output | real run; today's recipe shows it in the store |
| 3 | `store-info` before and after `serve` and the self-test | the same numbers | real run |
| 4 | the window step | `self-test: ok`, exit 0 | real run, when a display is there |

### Verification Command

```bash
uv run pytest tests/test_verify_recipe.py -q
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T158.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T158.md`.

---

## Approach

**Pattern reference**: the recipe's own `ingest` step (a subshell with its own `EASY_PERSONAL_HOME` and `EASY_PERSONAL_AGENT_ROOT`); `rust/crates/app/tests/window.rs` (the self-test with a temp `HOME`).

**Vital slice**: None — the whole surface is the slice.
**Cut list**: `--no-ingest` in place of the temp folders. It would skip a part that a verify run should start, and the live feed would still use `HOME`.

Facts by code read on 2026-12-04 (`main` at `e6e7ebf0`), not by a run:
- `app` (window build) and `serve` both call `ingest_cmd::startup()` first (`rust/crates/app/src/main.rs`). Its agent root is `EASY_PERSONAL_AGENT_ROOT`, else `HOME`. The recipe sets neither, so its `serve` step has the same fault as the self-test.
- `store-info` reads only the store under `EASY_PERSONAL_HOME`, which the recipe sets. It reads no agent folder.
- `mcp` with `usage_summary` reads that store too. It comes after `serve`, so it can print real numbers that `serve` put there. `kit_summary` reads the kit projects' own files; the recipe does not call it.
- The start-up ingest also looks for the easy-ui and easy-verifier reports through `HOME`. So the agent root alone is not enough.

Set the variables for the app only, for example with one wrapper per section that every step uses. Do not export `HOME` for the shell: `cargo` and `uv` need the real one.

## Edge Case Checklist

- [x] The caller has `CLAUDE_CONFIG_DIR` set (a Claude Code session has)
- [x] The window step needs the display's own variables (`XAUTHORITY`, `XDG_RUNTIME_DIR`): with a new `HOME` it still opens
- [x] `serve` in the background: `$P` is still the PID of the app, so the stop by PID works
- [x] zsh and bash both run the blocks
- [x] Stale references: grep `rust/README.md` for a copy of the recipe

## Files to Change (Predicted)

| File | Change |
|---|---|
| `skills/verify/SKILL.md` | the two variables for every start of the app; the gotcha |
| `tests/test_verify_recipe.py` | new: reads the shell blocks, Success Criterion 1 |
| Pre-existing pin tests | `tests/test_kit_local_edits.py`: check whether it pins this skill |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `.claude/settings*.json`, `.claude/hooks/` | Standing owner rule |
| `rust/`, `src/`, `web/` | No app change |

## Test Plan

The test first, red on today's recipe. Then the recipe. Then the real run of Success Criteria 2 to 4 with a made-up caller `HOME`.

**Safety, also for the auto verify run**: start the app only with a temp `HOME`, an empty folder as `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME`, also when you show the old fault. Never run the installed `easy-brain`. Leave the owner's running app alone. Push nothing.

## Completion Checklist

- [x] Implementation done, test first
- [x] `code-review` run (Risk Low: no `security-review`)
- [x] Verification Command passes, output in `tasks/TASK_REVIEW_T158.md` (Hard-Stop Gate 5)
- [x] Auto verify run passed
- [x] New learnings flagged to the Supervisor
