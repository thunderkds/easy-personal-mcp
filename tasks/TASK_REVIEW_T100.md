# TASK_REVIEW — T100: `GET /api/agent-run` gives the going run's start time; the Run block counts from it

> Sibling of `tasks/TASK_GUIDE_T100.md`. Stage 3 evidence by the backend agent. Stage 4 (code-review) and the auto verify are the Supervisor's and are not filled here.

---

## Auto decisions

Mode: auto
1. `start()` takes the start time once, before the thread spawns, shows it as `started` while `busy`, and passes the same string to `last` (the runner's own `start_utc` is not used for `last.started`), so `last.started` equals the value the page saw — RULE: tasks/TASK_GUIDE_T100.md:54 "`last.started` equals the value seen while running"
2. A run of another process gives `"started": null`: the runner's `running()` only tries the lock and reads no time, and the lock-file format is out of scope — FACT: rust/crates/app/src/agent_run.rs:347 "pub fn running(&self) -> bool {"
3. In the page, a `started` that does not parse as a time counts as absent (the old `since` line is used) — SAFER OPTION: a wrong string must not show `NaN:NaN`; the server always sends a valid UTC string or null
4. `web/node_modules` in this worktree is a symlink to the main checkout's (no `npm ci`, no new package); it is untracked and left out of the commit — SAFER OPTION: the worktree had no `node_modules` and installs belong to Common-Infrastructure
5. Brought the task up to date by cherry-picking `be9c95d` and `4d73126` onto a new branch `T100-r2` from `main`, because the merge gate blocks a rebase while a task is In Progress; the one conflict (two tests added at the end of `agent_routes.rs` `mod tests`) kept both — RULE: tasks/TASK_REVIEW_T100.md § Auto decisions (owner answer 2026-11-27, "Cherry-pick, new branch")
Checks: tests (2026-11-27, branch `T100-r2` on `main` 75a739a) `cd rust && cargo test --workspace --no-fail-fast` — 1439 passed, 0 failed, 30 ignored; `cargo clippy --workspace --all-targets -- -D warnings` and with `--features easy-personal-rs/window` — clean; `cargo fmt --check` — clean; leak gate `parity/leak_rust.py` — `leak check: 0 hits over 42 canaries, 1466 surfaces`; `cd web && npm ci && npm test` — 1689 passed; `npm run build` — built; `python3 scripts/check_static.py` — `check_static: ok`; reviews: fresh reviewer `Reviewer: T100` (below); security-review not required (Risk Low, a timestamp only); 2026-11-17 run on the old branch: 1096 Rust / 1046 web passed
Memory: nothing new
Not done: merge (admin: after the auto verify pass); <auto verify: result>; `html-report` pages and the companion score not made

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/app/src/agent_routes.rs` `mod tests`: `started_is_the_going_runs_start_time_the_same_one_last_shows_and_null_otherwise` (AC 1, 2); `SHAPE` and the idle answer in `the_setting_is_off_by_default_…` now carry `started` (AC 2). `web/src/AgentRun.test.jsx`: three tests named `T100: …` (AC 3, 4, 5); `web/src/test/fixtures.js` fixtures carry `started: null` |
| Verification command run | ☑ pass | `cargo test -p easy-personal-rs agent_routes` → `test result: ok. 13 passed; 0 failed`; `cd web && npm test` → `Tests  1046 passed (1046)`; `npm run build` → `index-CuQNOxpX.js 370.23 kB`, `✓ built in 357ms`; `python3 scripts/check_static.py` → `check_static: ok`; workspace: 1096 passed, 0 failed, 28 ignored; leak gate `0 hits`; clippy (both feature sets) and fmt clean |
| Negative cases hold | ☑ pass | RED rust run (before the code): `left: ["account", "claude_found", "enabled", "last", "running"]`, `right: [..., "running", "started"]` and `assertion failed: idle.as_object().unwrap().contains_key("started")` (3 failed). RED vitest against the old `AgentRun.jsx` (`git show HEAD:web/src/AgentRun.jsx`): `× T100: a start time from the server counts exactly, on a page that did not start the run`, `× T100: a start time later than the page clock shows 0:00, never a negative time` (2 failed, 37 passed). The null-start test passes on old and new code (it pins today's behaviour). `git diff --stat`: 4 files changed, 111 insertions(+), 11 deletions(-) |
| verify | ☐ pass / ☐ fail / ☐ N/A | [leave it: the auto verify hook writes this row, with its run record. If you ran /verify yourself, tick pass and make the whole Notes cell "/verify by the user, session <id>, commit <sha>" (the full 40-character commit). The merge gate counts no other row, even with the word "pass" in it] |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☐ N/A | Stage 4 is the Supervisor's. Blast radius: `Agent::json` (every answer of the four agent-run routes: GET, PUT setting, POST, stop gain one key), `AgentRun.jsx`, and the two fixtures every agent-run vitest shares |
| Full smoke suite still green (no regression) | ☑ pass | workspace 1096 passed / 0 failed; web 1046 passed |
| **Companion score (easy-verifier)** | ☑ N/A | not run in Stage 3 |
| **UI: Visual regression (diff or verdict pasted)** | ☑ N/A | no screenshot: the only visible change is the elapsed-time number and the words `at least` leaving when the server gives a start time; tests read the exact lines |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ N/A | no markup, class or CSS change |
| **UI: Responsiveness at target viewports** | ☑ N/A | no markup, class or CSS change |

---

## Demonstration

**BEFORE** (2026-11-17, this session, taken after the route test was written and before any edit of `agent_routes.rs` outside its tests; `cd rust && cargo test -p easy-personal-rs agent_routes`):
```
---- agent_routes::tests::started_is_the_going_runs_start_time_the_same_one_last_shows_and_null_otherwise stdout ----
thread '…' panicked at crates/app/src/agent_routes.rs:944:13:
assertion failed: idle.as_object().unwrap().contains_key("started")
---- agent_routes::tests::a_run_is_202_then_running_a_second_post_is_409_and_the_end_shows_the_outcome_and_the_report stdout ----
  left: ["account", "claude_found", "enabled", "last", "running"]
 right: ["account", "claude_found", "enabled", "last", "running", "started"]
test result: FAILED. 10 passed; 3 failed; 0 ignored; 0 measured; 235 filtered out
```

**AFTER** (2026-11-17T06:05:55Z, same command):
```
test agent_routes::tests::started_is_the_going_runs_start_time_the_same_one_last_shows_and_null_otherwise ... ok
test agent_routes::tests::a_run_is_202_then_running_a_second_post_is_409_and_the_end_shows_the_outcome_and_the_report ... ok
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 235 filtered out
```
and vitest: `T100: a start time from the server counts exactly…` shows `Running for 2:00` with no `at least`.

**DELTA**: a page that did not start the run (a reload, a second dashboard) now shows the exact elapsed time of this server's going run, instead of "at least" a time counted from when it first saw it.

**WITNESS**: the backend agent, session 2026-11-17 (Stage 3); not yet witnessed by the Supervisor.
