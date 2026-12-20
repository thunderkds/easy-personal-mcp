# TASK_REVIEW — T194: `adoption` command — weekly sessions that used easy-personal

Reviewer: T194 (fresh context), commit 103575a5, diff `git diff 19db2166 103575a5`. Verdict: **PASS** (no P0-P2; two P3 notes).

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/app/src/cli_cmds.rs` tests `adoption_counts_sessions_per_week` (AC 1, 2, guide rows 1-2: `3 sessions  1 used easy-personal (33.3 %)`, tools `{warnings: 2}`, prefix `mcp__easy-personal-app__` and `x_mcp__easy-personal__ping` not counted, empty week = 0) and `adoption_skips_rows_without_time_or_session`. AC 3 (empty store) and AC 4 (parser) have no unit test; checked by hand below. |
| Verification command run | ☑ pass | `cargo test -p easy-personal-rs --bin easy-personal-rs adoption` (CARGO_TARGET_DIR=`rust/target-review`): `running 2 tests ... adoption_skips_rows_without_time_or_session ... ok / adoption_counts_sessions_per_week ... ok / test result: ok. 2 passed; 0 failed; 627 filtered out`. `cargo clippy -p easy-personal-rs --all-targets -- -D warnings` rc=0; `cargo fmt --check` rc=0. |
| Negative cases hold | ☑ pass | Real binary on a temp store (real schema v11, `EASY_PERSONAL_HOME` temp dir) with boundary rows: Mon 2026-12-14T00:00:00Z `mon0` (used), Sun 2026-12-13T23:59:59.999Z `sunprev`, Sun 2026-12-20T23:59:59Z `sun2359` (used), Mon 12-07T00:00:00Z `mon7`, Mon 12-21T00:00:00Z `next`, `mcp__easy-personal-app__x` session `app`. Output: `2026-12-14  3 sessions  2 used easy-personal (66.7 %)` / `2026-12-07  2 sessions  0 used easy-personal (0.0 %)` / `2026-11-30  0 sessions  0 used easy-personal (0.0 %)`. So Mon 00:00 starts the week, Sun 23:59 stays in it, Sun 23:59:59.999 of the previous week stays in the previous week, `next` (past the upper bound) is dropped, `-app-` is not counted. `--json` gives `tools {plan:1, warnings:1}`. `--weeks 0`, `x`, `521`, `-1`: clap refuses, rc=2 (`0 is not in 1..=520`). `--weeks 520` prints 520 lines. Empty data folder: `no store yet: nothing has been ingested into the data folder`, rc=1. SQLite check: `date(...,'weekday 0','-6 days')` gives 2026-12-14 for Mon 12-14T00:00:00, Sun 12-20T23:59:59 and Mon 12-21 00:00 `now` gives 2026-12-21's own week as expected (Monday `now` -> itself). Mutation diff not needed: the verdict rests on the real-binary run above, not on a mutated test. |
| verify | ☑ fail | auto-run by hook, session a1bdb584-07da-4b56-be81-28fb68590731, commit 72f8bf886a0c6ae459675691e7fadf740326e09a, log .claude/verify-runs/T194-72f8bf886a0c.log — fail |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Read: full diff (4 files), `store::open_checked`/`open_read_only` (read-only flag + `query_only`), `schema_v11.sql` indexes, ingest `tool_names` (`tools.join(",")`, `ingest/claude_code.rs:269`), `crates/app/tests/cli_cmds.rs` `help_lists_every_new_command_and_dashboard_is_serve` (checks a fixed list with `contains`, so a new subcommand cannot break it) and `cli_parity.rs` (compares named commands only). Skipped: whole-suite run (only `adoption` filter + clippy/fmt run; the diff adds one enum variant and one function, no shared code touched). |
| Full smoke suite still green (no regression) | ☐ pass / ☐ fail | Not run in full by the reviewer: filtered test + clippy + fmt green; `--help` pin tests read, none lists every subcommand. Supervisor runs the full suite at the end. |
| **Companion score (easy-verifier)** | ☑ N/A | not run |
| **UI rows** | ☑ N/A | no UI |

## Findings

- **P3-1 (test gap)**: the unit test has no row on Sunday 23:59 or on Monday 00:00:00 exactly (it has Mon 00:00:01 and Sun 12:59). The boundaries are right (checked on the real binary above), but a future edit to `'weekday 0', '-6 days'` is not pinned at the exact edge. Suggest adding the two rows.
- **P3-2 (note, no change needed)**: the upper bound `ts_utc < datetime(now,'unixepoch','+1 day')` compares text: stored `...T...` sorts after `... ` (space), so in effect it keeps everything up to the end of today (UTC) and drops tomorrow. Future-dated rows of the same day count; harmless. `adoption_weeks(conn, now, 0)` would underflow `weeks - 1`, but the only caller is guarded by clap `1..=520`.
- Read-only: `open_checked` opens with the read-only flag and `query_only`; the store file md5 was identical before and after the runs. Index: `EXPLAIN QUERY PLAN` shows `SEARCH events USING INDEX events_ts_message (ts_utc>? AND ts_utc<?)`, so the query is a range scan bounded to the requested weeks, not a full scan (it still reads `session_id` and `tool_names` from the table for each row in range; at 520 weeks that is the whole table, once).
- Docs: PRD FR-165 and README line match the behaviour (N 1-520, default 4, newest first, Monday UTC, prefix rule, 0 for empty week, read-only). No `Outside the list:` lines in the commit.
- Counting: `used` counts a session once per week; a session that spans two weeks counts in both. `tools` counts one per tool name per event row. `sessions` counts every `session_id` in `events` (all sources, including sidechain rows), which may differ slightly from other session counts. Neither changes an Acceptance Criterion.

## Demonstration

**BEFORE**: `easy-personal-rs adoption` did not exist (`error: unrecognized subcommand 'adoption'`).

**AFTER**: see the real-binary run in the Negative cases row.

**DELTA**: the owner can run one command to see, per week, how many sessions used an easy-personal MCP tool.

**WITNESS**: reviewer T194, 2026-12-20, temp store in the session scratchpad; Supervisor to confirm from `memory/event-trace/T194.jsonl`.

---

## Review 2 (delta)

Reviewer: T194 (fresh context), commit 84a237a5 (re-stack of 103575a5 + 72f8bf88 + 20a7a336 onto e208fb29). Verdict: **PASS** (no P0-P3 findings).

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| Re-stack carried nothing extra, nothing missing | ☑ pass | `diff <(git diff 19db2166 T194-pre-restack -- rust/crates/app/src/cli_cmds.rs rust/crates/app/src/main.rs rust/parity/leak_rust.py README.md) <(git diff e208fb29 84a237a5 -- <same paths>)` (the `index` lines removed): empty, printed `SAME`. Whole-commit view: `git diff --stat e208fb29 84a237a5` and `git diff --stat 19db2166 T194-pre-restack` give the same six files and the same counts (PRD.md +1, README.md +2, cli_cmds.rs +205, main.rs +10, leak_rust.py +2, tasks/TASK_REVIEW_T194.md +34; 254 insertions). |
| The four new `adoption` calls in `CLI_CALLS` (`rust/parity/leak_rust.py:2806`) | ☑ pass | `(0, ["adoption"])`, `(0, ["adoption", "--json"])`, `(0, ["adoption", "--weeks", "520"])`, `(2, ["adoption", "--weeks", "0"])`. Exit codes match review 1's real-binary run: valid runs on a store exit 0; `--weeks 0` is refused by clap's `1..=520` range with exit 2 (`0 is not in 1..=520`). The empty-folder exit 1 case is not listed, and the gate's store exists, so 0 is right for the other three. |
| `--weeks 0` uses `0`, not `{key}`: reasoning | ☑ sound | clap puts the refused value into its error text on stderr (`invalid value '0' for '--weeks <WEEKS>'`, seen in review 1). The gate scans stderr of every call for the canary key, so `{key}` would echo the canary and register a leak hit; and `{key}` is not a number, so clap would refuse it for the type, not the range. `0` is a real out-of-range value that tests the range check and holds no canary. The in-file comment says the same. The existing line above it (`agent-run nope`, "clap echoes an unknown subcommand's name") uses the same pattern. |
| Leak gate passes | ☑ pass | `cd rust && env -u CLAUDE_CONFIG_DIR PATH=/usr/bin:/bin <repo .venv>/bin/python parity/leak_rust.py`: `check cli commands all registered   ok (26 commands)`, `check cli exit codes as expected    ok (107 calls, one process each)`, `check cli account was found ok`, final line `leak check: 0 hits over 42 canaries, 1642 surfaces, 3364306 bytes`, rc=0. |
| verify | ☐ pending | The earlier auto run on 72f8bf88 failed on the unregistered `adoption` (that is the defect this delta fixes). The hook runs again on the re-stacked commit; I leave its row alone. |

Caveats: no cargo build (memory limit), so the gate ran against the existing `rust/target/debug/easy-personal-rs` built before the re-stack. The adoption code is byte-identical (the diff above), and the gate's registered-commands check reads that binary's `--help`, which lists `adoption`. The binary may not carry T191/T192 changes made in the re-stack base; those are not in T194's diff and were reviewed under their own tasks. The full cargo test suite was not re-run.

No `Outside the list:` lines in 84a237a5. No acceptance criterion changed.
