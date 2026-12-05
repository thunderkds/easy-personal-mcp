# TASK_REVIEW — T159: The tests that copy and run /bin/sh never fail with "Text file busy"

> **Safety rule for every run of this task, also `/verify`**: the tests start only copies of the shell in temp folders.
> Never run the installed `easy-brain`. Leave the owner's running app alone. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T159.md`. "Auto decisions" and "Supervisor's runs" are by the Supervisor (who wrote the code);
> the rest is filled by the reviewer (fresh context).

---

## Auto decisions

Mode: auto (tag `[admin]`, 2026-12-05, the owner's words: "Work only ticket T159")
1. The fix is a retry of the start on `ErrorKind::ExecutableFileBusy` only (up to 100 tries, 10 ms apart), in both helpers. A hard link of `/bin/sh` fails across file systems (`/tmp` and `/bin`), and a symlink makes the process `/bin/sh` (or `dash`) by name, so the name checks of the app would no longer see `claude` — RULE: `tasks/TASK_GUIDE_T159.md § Acceptance Criteria` (2)
2. The red is shown by a new test in each place that starts 8 x 25 dummies in parallel threads, not only by a loop of runs — RULE: `tasks/TASK_GUIDE_T159.md § Edge Case Checklist` (red first)
3. The board note "held: no new ticket starts before 2026-12-06 about 12:00" was set aside by the owner's own request for T159 with `[admin]` — RULE: the owner's words
4. `edge_store_python_values` is left alone: it fails in worktrees under a hidden folder and is not this ticket — RULE: `tasks/TASK_GUIDE_T159.md § Edge Case Checklist`
Checks: see "Supervisor's runs" below; review — fresh-context `Reviewer: T159` on `c5412ab9`: PASS (0 P0, 0 P1, 0 P2, 4 P3); the `Skill` tool was not available to the reviewer, so it did the `code-review` steps by hand (its note in Findings)
Memory: `learnings.md` (the T156 entry on "Text file busy" gets its fix: retry on `ExecutableFileBusy`, T159) and `MEMORY.md` — on `main`, after the auto verify pass (the order the owner gave)
Not done: merge (admin: after the auto verify pass); auto verify: ☑ pass (session 8aebadad-65cc-4ec9-ab71-44381f43d910, commit 1cd1dc143bae1b2089f521da1de1882e2c1bc534, log .claude/verify-runs/T159-1cd1dc143bae.log); push (told not to); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)
Refused commands of the Supervisor: (1) the first loop of runs, as one shell line with `$(…)`: "Auto-mode gate — cannot push/merge: • cannot tell"; reported, then run as a script file in the scratchpad with the owner's yes.
Paused: auto-mode check failed — tasks/TASK_REVIEW_T159.md has no `## Auto decisions` section starting with `Mode: auto` [report a93250d436c4]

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

Reviewer: fresh context, 2026-12-05, from the repo only (commit `c5412ab9`; HEAD `c37643b8` differs only by this record). The `code-review` skill tool was not available in this spawn ("No such tool available: Skill"), so the review below is a manual read of the diff plus runs; no P-count is taken from a skill output.

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☒ pass / ☐ fail | `rust/crates/app/tests/answer_bridge.rs` (`Dummy::new` retry, new test `dummies_start_while_other_threads_start_processes`, 8 threads x 25 dummies) and `rust/crates/app/src/session_procs.rs` (`mod tests`: `dummy` retry, same-named new test). AC1: both helpers retry on `ExecutableFileBusy` only. AC2: still `fs::copy("/bin/sh", ..)` named `claude`, same args, so name checks see the copy. AC3: no `--test-threads` flag anywhere in the change. Mutation check (my scratch copy, guard turned into `if false &&`): both new tests go red, `answer_bridge.rs:1653:45` panics in 7 threads, `session_procs.rs:512:39` `Os { code: 26, kind: ExecutableFileBusy, message: "Text file busy" }`. |
| Verification command run | ☒ pass / ☐ fail | `cargo fmt --check` -> `FMT_OK`; `cargo clippy --workspace --all-targets -- -D warnings` -> `Finished`, no warning; `cargo test --workspace --no-fail-fast` -> `rc=101`, `passed=1594 failed=1 ignored=30`; the one failure is `edge_store_python_values` (`crates/core/tests/workspaces_parity.rs:795`), the known hidden-folder-worktree failure that the guide rules out of T159. No "Text file busy" anywhere in the output. Counted pass because the single failure is not this ticket; the command as written is not green in this worktree. |
| Negative cases hold | ☒ pass / ☐ fail | Retry only on `ErrorKind::ExecutableFileBusy`; any other `Err` falls to `child.unwrap()` and panics as before; after 100 x 10 ms it panics with `"<path> stayed busy"` (no endless loop). Mutation check above shows the new tests do fail without the retry. |
| verify | ☑ pass | auto-run by hook, session 8aebadad-65cc-4ec9-ab71-44381f43d910, commit 1cd1dc143bae1b2089f521da1de1882e2c1bc534, log .claude/verify-runs/T159-1cd1dc143bae.log — pass |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☒ pass / ☐ fail | 2 files, test helpers only (`mod tests` of `session_procs.rs`; `tests/answer_bridge.rs`). `git diff main...c5412ab9 --stat`: 64 insertions, 11 deletions. No app code, no hooks, no settings. grep for other `ExecutableFileBusy` / `copy("/bin/sh"` users: only these two. |
| Full smoke suite still green (no regression) | ☒ pass / ☐ fail | 1594 passed; only failure is the known `edge_store_python_values`. Own loop below: 0 of 30 failed. One unrelated flake under double load, see Findings F2. |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☒ N/A | not run (not asked for) |

Own loop script (`/tmp/claude-1000/s/048387131272/scratchpad/qa/loop.sh <test binary> <runs>`, default threads, counts failed runs and runs with "Text file busy"):

```
AFTER  (c5412ab9) answer_bridge-3060de4baa5c56c6, 30 runs:  runs=30 failed=0 text_file_busy=0
BEFORE (8a6a445f, git archive in scratchpad) same test, 20 runs:
  ... stop_of_a_terminal_session_signals_only_a_checked_claude_process_and_leaks_nowhere ... FAILED
  panicked at crates/app/tests/answer_bridge.rs:1647:18   (5 times)
  runs=20 failed=5 text_file_busy=5
LOAD (after): bin tests 10 runs beside answer_bridge 10 runs:
  bin:           runs=10 failed=1 text_file_busy=0   (term_routes test, see F2)
  answer_bridge: runs=10 failed=0 text_file_busy=0
```

---

## Demonstration

**BEFORE**: `8a6a445f`, `answer_bridge` test binary, 20 runs with default threads: `runs=20 failed=5 text_file_busy=5`, each at `answer_bridge.rs:1647:18` (`Dummy::new` `.unwrap()` on `Os { code: 26, kind: ExecutableFileBusy }`). With the new parallel test and the retry switched off (scratch copy): `dummies_start_while_other_threads_start_processes ... FAILED` in both places, `session_procs.rs:512:39` `Os { code: 26, kind: ExecutableFileBusy, message: "Text file busy" }`.

**AFTER**: `c5412ab9`, same binary, 30 runs: `runs=30 failed=0 text_file_busy=0`. Bin unit tests (551) 10 runs while `answer_bridge` ran 10 times beside them: no "Text file busy" in any run. `cargo test --workspace --no-fail-fast`: 1594 passed, 1 failed (`edge_store_python_values`, not this ticket), 30 ignored.

**DELTA**: "Text file busy" runs 5 of 20 -> 0 of 30 (own runs) -> 0 of 10 + 0 of 10 under load; the new tests turn red without the retry and green with it. Change is 64 lines in 2 test-only files.

**WITNESS**: the commands above (outputs in the Evidence block), `/tmp/claude-1000/s/048387131272/scratchpad/qa/loop.sh`, `/tmp/claude-1000/s/048387131272/scratchpad/qa/load.sh`, workspace output in `/tmp/claude-1000/s/048387131272/scratchpad/qa/ws.txt`.

## Findings

| # | Sev | Confidence | Finding | Action |
|---|-----|-----------|---------|--------|
| F1 | P3 | high | The retry loop is written twice (`Dummy::new`, `dummy`). The guide's pattern line says "one shared way for both", but one is in a bin crate's unit tests and the other in an integration test, so sharing would need app code (out of scope). The two copies are identical in logic and comment. | none; accept |
| F2 | P3 | medium | Not this ticket: `term_routes::tests::keys_arrive_in_order_resize_is_clamped_and_input_over_the_cap_gets_one_notice` failed 1 of 10 runs while `answer_bridge` ran beside it (panic at `term_routes.rs:890:13`, a 300 ms sleep then a count of notices); it passed alone. File untouched by T159. A load-sensitive timing test. | flag to Supervisor; consider a ticket |
| F3 | P3 | low | The same fork race can in principle hit tests that write a shell script with `fs::write` and then run it (fakes in `connectors.rs`, `agent_run_routes.rs`, `claude_cli.rs`). Not seen in any run here; outside the guide's scope (copies of `/bin/sh`). | none now; watch |
| F4 | P3 | low | The new `session_procs` test is `#[cfg(target_os = "linux")]`, the new `answer_bridge` one is not (its siblings are also not gated and use `/proc`). Harmless, small inconsistency. | none |

No P0, P1 or P2. Bounded retry, `ExecutableFileBusy` only, a clear panic text at the end, the process is still a copy of the shell with the test's name, no app code changed, nothing in the change touches the owner's running app or the installed `easy-brain`.

**Verdict: PASS** (P0=0, P1=0, P2=0, P3=4)
