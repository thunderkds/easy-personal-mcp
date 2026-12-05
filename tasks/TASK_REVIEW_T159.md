# TASK_REVIEW — T159: The tests that copy and run /bin/sh never fail with "Text file busy"

> **Safety rule for every run of this task, also `/verify`**: the tests start only copies of the shell in temp folders.
> Never run the installed `easy-brain`. Leave the owner's running app alone. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T159.md`. "Auto decisions" and "Supervisor's runs" are by the Supervisor (who wrote the code);
> the rest is filled by the reviewer (fresh context).

---

## Auto decisions

Mode: admin (the owner's `[admin]`, 2026-12-05, "Work only ticket T159")
1. The fix is a retry of the start on `ErrorKind::ExecutableFileBusy` only (up to 100 tries, 10 ms apart), in both helpers. A hard link of `/bin/sh` fails across file systems (`/tmp` and `/bin`), and a symlink makes the process `/bin/sh` (or `dash`) by name, so the name checks of the app would no longer see `claude` — RULE: `tasks/TASK_GUIDE_T159.md § Acceptance Criteria` (2)
2. The red is shown by a new test in each place that starts 8 x 25 dummies in parallel threads, not only by a loop of runs — RULE: `tasks/TASK_GUIDE_T159.md § Edge Case Checklist` (red first)
3. The board note "held: no new ticket starts before 2026-12-06 about 12:00" was set aside by the owner's own request for T159 with `[admin]` — RULE: the owner's words
4. `edge_store_python_values` is left alone: it fails in worktrees under a hidden folder and is not this ticket — RULE: `tasks/TASK_GUIDE_T159.md § Edge Case Checklist`
Refused commands of the Supervisor: (1) the first loop of runs, as one shell line with `$(…)`: "Auto-mode gate — cannot push/merge: • cannot tell"; reported, then run as a script file in the scratchpad with the owner's yes.

## Supervisor's runs (2026-12-05)

Loop script: `/tmp/claude-1000/s/048387131272/scratchpad/loop.sh <test binary> <runs>` (default threads; counts failed runs and runs with "Text file busy").

| Run | Before (`8a6a445f`) | After (`c5412ab9`) |
|---|---|---|
| `answer_bridge` test binary, default threads | 20 runs: 7 failed, 7 with "Text file busy" (all at `answer_bridge.rs:1647`) | 30 runs: 0 failed |
| new `dummies_start_while_other_threads_start_processes`, `answer_bridge` | FAILED: 7 of 8 threads panicked at `answer_bridge.rs:1647:18` | ok |
| new `session_procs::tests::dummies_start_while_other_threads_start_processes` | FAILED: threads panicked at `session_procs.rs:505:14` | ok |
| bin unit tests, 10 runs, while `answer_bridge` runs 10 times beside them (`load.sh`) | | 0 of 10 failed; `answer_bridge` beside it 0 of 10 |
| `cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings` | | clean; clean |
| `cargo test --workspace --no-fail-fast` | | 1594 passed, 1 failed (`edge_store_python_values`, hidden-folder worktree), 30 ignored; no "Text file busy" |

`lane_check.py tasks/TASK_GUIDE_T159.md 8a6a445f...HEAD`: `lane: C1, 2 files, 75 lines, FITS`

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☐ pass / ☐ fail | |
| Verification command run | ☐ pass / ☐ fail | |
| Negative cases hold | ☐ pass / ☐ fail | |
| verify | ☐ pass | |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☐ pass / ☐ fail | |
| Full smoke suite still green (no regression) | ☐ pass / ☐ fail | |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☐ N/A | |

---

## Demonstration

**BEFORE**: (reviewer)

**AFTER**: (reviewer)

**DELTA**: (reviewer)

**WITNESS**: (reviewer)

## Findings

(reviewer)
