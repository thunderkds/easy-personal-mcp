# TASK_GUIDE — T159: The tests that copy and run /bin/sh never fail with "Text file busy"
**Date**: 2026-12-05
**Complexity Level**: C1
**Risk Level**: Low
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/qa.md`

> Track: extended, because a guide exists. Test helpers only, no app code. Risk Low: no app code changes.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/qa.md`, `memory/learnings.md` § "2026-12-05 — "Text file busy" in a test that copies and runs /bin/sh (T156)", `rust/crates/app/tests/answer_bridge.rs` (`Dummy::new`) and `rust/crates/app/src/session_procs.rs` (`mod tests`, `dummy`). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

During the local merges of T156 and T150 (2026-12-05), `cargo test --workspace` on `main` failed in this test:

```
---- stop_of_a_terminal_session_signals_only_a_checked_claude_process_and_leaks_nowhere stdout ----
thread '...' panicked at crates/app/tests/answer_bridge.rs:1647:18:
called `Result::unwrap()` on an `Err` value: Os { code: 26, kind: ExecutableFileBusy, message: "Text file busy" }
```

The failure is older than T156: 4 of 20 runs failed on `3d37986b` (before the merges), 9 of 20 on `08a6cf16` (T156 merged), 0 of 10 with `--test-threads=1`. `session_procs::tests::a_force_stop_sends_sigkill_after_the_same_checks` (`session_procs.rs:505`) failed once the same way under load. The owner counted it as a known flaky test for those merges and asked for this ticket (Q24, 2026-12-05, "yes").

**Restated intent**:
> The test helpers that copy `/bin/sh` and start the copy never fail with "Text file busy" (os error 26), also when the other tests of the same binary run in parallel.

**Cause (likely, by code read)**: the helper writes the copy and starts it at once. Another test thread may fork in that moment; its child keeps the copy's write end open until its own `exec`, so the `exec` of the copy fails with `ETXTBSY`.

**Out of scope**: any app code; `--test-threads=1` for the whole crate as the fix; `.claude/hooks/` and the settings files.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [x] Every criterion traces to it

---

## Dependencies & Reachability

**Depends on**: None

**Entry point**: `cargo test -p easy-personal-rs --test answer_bridge` and `cargo test -p easy-personal-rs --bin easy-personal-rs session_procs`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | `Dummy::new` in `tests/answer_bridge.rs` and `dummy` in `session_procs.rs` never fail with os error 26 | intent |
| 2 | The tests still check what they checked: the process is a copy of the shell with the test's name, so the name checks of the app see it | intent |
| 3 | No test of the crate needs `--test-threads=1` for this | intent |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | `cargo test -p easy-personal-rs --test answer_bridge`, default threads | 0 failures in 30 runs (today about 9 of 20 fail) | loop of runs, numbers pasted |
| 2 | `cargo test -p easy-personal-rs --bin easy-personal-rs` while another test run loads the machine | no os error 26 | run, output pasted |
| 3 | the whole workspace | `cargo test --workspace` as in the Verification Command | run |

### Verification Command

```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace)
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T159.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T159.md`.

---

## Approach

**Pattern reference**: the two helpers themselves; one shared way for both.

**Vital slice**: None — the whole surface is the slice.
**Cut list**: none.

Options to weigh (choose by a measured run, not by reading):
- Retry the start a few times on `ExecutableFileBusy` only, with a short wait.
- Write the copy so that no write end can be inherited (for example: open with close-on-exec, write, close; Rust's `fs::copy` already uses close-on-exec, so check first whether the race is in the window between `open` and `close` while another thread forks).
- Make the copies once per test binary, before any test starts a process.

## Edge Case Checklist

- [x] The race is shown red first: a loop of runs with the failure count, before the change (7 of 20)
- [x] `edge_store_python_values` fails in a worktree under a hidden folder: it is not this ticket (learnings)
- [x] Never run `cargo test` under `nohup` or from a background script (learnings, T150)
- [x] Stale references: comments beside both helpers

## Files to Change (Predicted)

| File | Change |
|---|---|
| `rust/crates/app/tests/answer_bridge.rs` | `Dummy::new` |
| `rust/crates/app/src/session_procs.rs` | `dummy` in `mod tests` |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `.claude/settings*.json`, `.claude/hooks/` | Standing owner rule |
| `rust/crates/app/src/` outside `mod tests`, `web/`, `src/` | No app change |

## Test Plan

The loop of runs first, with its failure count. Then the change. Then the same loop, 30 runs, and the Verification Command.

**Safety, also for the auto verify run**: the tests start only copies of the shell in temp folders. Never run the installed `easy-brain`. Leave the owner's running app alone. Push nothing.

## Completion Checklist

- [x] Implementation done, test first
- [x] `code-review` run (Risk Low: no `security-review`; done by hand by the reviewer, no `Skill` tool)
- [x] Verification Command passes, output in `tasks/TASK_REVIEW_T159.md` (Hard-Stop Gate 5; only the known `edge_store_python_values` fails in the worktree)
- [x] Auto verify run passed (`1cd1dc14`)
- [x] New learnings flagged to the Supervisor (`memory/learnings.md`, T159 entry)
