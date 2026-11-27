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
6. Reviewer P2-1 (the route test does not pin that `last.started` is the value seen while running; the shipped code is right) is left open: pinning it needs a delay or clock seam in the runner, outside this task's files — SAFER OPTION: no code change after review ⚠ decided for you — please review
7. `PRD.md` FR-103 still lists the old answer shape (reviewer P2-2, own review P2): fixed as a docs commit on `main` after the merge — SAFER OPTION: the reviewed code stays unchanged ⚠ decided for you — please review
8. `ux-evaluate` not run (reviewer P2-3): only the text of one line changes, no markup or CSS — SAFER OPTION: the UI rows stay N/A with that reason ⚠ decided for you — please review
9. The five P3 findings stay open, listed under Review findings — SAFER OPTION: optional by severity ⚠ decided for you — please review
Checks: tests (2026-11-27, branch `T100-r2` on `main` 75a739a) `cd rust && cargo test --workspace --no-fail-fast` — 1439 passed, 0 failed, 30 ignored; `cargo clippy --workspace --all-targets -- -D warnings` and with `--features easy-personal-rs/window` — clean; `cargo fmt --check` — clean; leak gate `parity/leak_rust.py` — `leak check: 0 hits over 42 canaries, 1466 surfaces`; `cd web && npm ci && npm test` — 1689 passed; `npm run build` — built; `python3 scripts/check_static.py` — `check_static: ok`; reviews: fresh reviewer `Reviewer: T100` (below); security-review not required (Risk Low, a timestamp only); own `code-review` pass 0 P0/P1, 1 P2, 1 P3; reviewer PASS on `e26da34`: P0 0, P1 0, P2 3, P3 5 (their leak-gate run was incomplete in a scratch copy, 3 checks failed on main's file too; the 1466-surface run above is from the task worktree); real run `none by the Supervisor` — left to the auto verify; 2026-11-17 run on the old branch: 1096 Rust / 1046 web passed
Memory: memory/learnings.md — 2026-11-27 the gate blocks a rebase while a task is In Progress; memory/MEMORY.md index line
Not done: merge (admin: after the auto verify pass); auto verify: ☑ pass (session 256f5670-4b80-443e-9f9b-a5788d2a568f, commit 50b37575a243d67b5b55b78d8aeefdde4a58f0aa, log .claude/verify-runs/T100-50b37575a243.log); `html-report` pages and the companion score not made
Closed: row moved to Done 2026-11-27 — auto verify pass (session 256f5670-4b80-443e-9f9b-a5788d2a568f, commit 50b37575a243d67b5b55b78d8aeefdde4a58f0aa); Gates 5 and 6 checked

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/app/src/agent_routes.rs` `mod tests`: `started_is_the_going_runs_start_time_the_same_one_last_shows_and_null_otherwise` (AC 1, 2); `SHAPE` and the idle answer in `the_setting_is_off_by_default_…` now carry `started` (AC 2). `web/src/AgentRun.test.jsx`: three tests named `T100: …` (AC 3, 4, 5); `web/src/test/fixtures.js` fixtures carry `started: null` |
| Verification command run | ☑ pass | 2026-11-27, worktree `T100-r2` at `b01a629`, `cd rust && cargo test --workspace --no-fail-fast` → `exit=0`, `passed 1439 failed 0 ignored 30`; `cd web && npm ci && npm test` → `Test Files  50 passed (50)`, `Tests  1689 passed (1689)`; `npm run build` → `✓ built in 246ms`; `python3 scripts/check_static.py` → `check_static: ok`; clippy (both feature sets) and `cargo fmt --check` clean; leak gate `leak check: 0 hits over 42 canaries, 1466 surfaces` |
| Negative cases hold | ☑ pass | RED rust run (before the code): `left: ["account", "claude_found", "enabled", "last", "running"]`, `right: [..., "running", "started"]` and `assertion failed: idle.as_object().unwrap().contains_key("started")` (3 failed). RED vitest against the old `AgentRun.jsx` (`git show HEAD:web/src/AgentRun.jsx`): `× T100: a start time from the server counts exactly, on a page that did not start the run`, `× T100: a start time later than the page clock shows 0:00, never a negative time` (2 failed, 37 passed). The null-start test passes on old and new code (it pins today's behaviour). `git diff --stat`: 4 files changed, 111 insertions(+), 11 deletions(-) |
| verify | ☑ pass | auto-run by hook, session 256f5670-4b80-443e-9f9b-a5788d2a568f, commit 50b37575a243d67b5b55b78d8aeefdde4a58f0aa, log .claude/verify-runs/T100-50b37575a243.log — pass |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | 2026-11-27: the 4 changed files and the consumers of `GET /api/agent-run` (`NewSessionSheet.jsx`, fixtures, leak gate list); lane `C1, 4 files, 122 lines, FITS` |
| Full smoke suite still green (no regression) | ☑ pass | 2026-11-27: workspace 1439 passed / 0 failed; web 1689 passed |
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

**DELTA**: a page that did not start the run (a reload, another tab on the same server) now shows the exact elapsed time of this server's going run, instead of "at least" a time counted from when it first saw it.

**WITNESS**: the backend agent, session 2026-11-17 (Stage 3); not yet witnessed by the Supervisor.

## Review findings (independent reviewer)

Reviewer: T100, commit `e26da341a9ba4932e7a183e2b90e50eb5584dfb6`, diff `main...` (main = `75a739a`), 2026-11-27, `code-review` checks read from `.claude/skills/code-review/SKILL.md`.

**Verdict: PASS** — P0 0, P1 0, P2 3, P3 5. No fix applied (the review was limited to this section).

Scope: the 5 files of the diff; consumers `api.rs:309`, `web/src/{api.js,BoardView.jsx,SettingsView.jsx,NewSessionSheet.jsx,WarningsPlanView.jsx}`, `rust/parity/leak_rust.py`. `lane: C1, 4 files, 122 lines, FITS`. Entry points reachable (`GET /api/agent-run`; `<AgentRun>` in `WarningsPlanView.jsx:179`). Against today's `main`: the new key is additive, no newer consumer breaks on it. security-reviewer not activated (a UTC timestamp behind the existing guard); adversarial pass done (two mutations, two page probes).

### Checks run
On a `git archive` copy of the commit in the session scratch folder, fake `HOME`, no real `claude` on `PATH`, no `#[ignore]` test.

| Check | Result |
|---|---|
| `cargo test --locked -p easy-personal-rs agent` | exit 0; unit tests `38 passed; 0 failed` plus the filtered integration tests |
| `cargo test --locked --workspace --no-fail-fast` | `passed 1438 failed 1 ignored 30`; the one failure is `workspaces_parity::edge_store_python_values`, which refuses a target folder under `/tmp` ("run with the target folder outside the temp folder"), caused by the reviewer's copy; crate not in the diff; not rerun elsewhere |
| `cargo fmt --check`; clippy `-D warnings` without and with `--features easy-personal-rs/window` | all exit 0 |
| `vitest run`; `vite build`; `check_static.py` | `Tests 1689 passed (1689)`; built; `check_static: ok` |
| `parity/leak_rust.py` | **incomplete**: `0 hits over 42 canaries, 414 surfaces; 3 failed checks`, exit 1. The same 3 failed checks occur with `main`'s `agent_routes.rs` (414 surfaces), so the diff does not cause them; likely the reviewer's long scratch path (`answer.sock` over the socket path limit; inferred). The agent-run routes were scanned. The full 1466-surface run in `Checks:` above was not reproduced |

### P2
| # | File:line | Finding and failure scenario | Confidence | Action |
|---|---|---|---|---|
| 1 | `rust/crates/app/src/agent_routes.rs:1015` | The test does not pin AC 1 "`last.started` equals the value seen while running". `start()` (line 147) and `Runner::run` read the clock microseconds apart, at 1 s precision, and the 1100 ms sleep comes after both. Mutant `last()` returning `outcome.start_utc` passed 5 of 5 runs (`17 passed`). A later revert would ship, and `last.started` would differ from the running value whenever the two reads cross a second. The code under review is correct | 100 | Make the two clock reads differ in a test (an injected time, or a direct test of `last()` with a different `Outcome.start_utc`) |
| 2 | `PRD.md:203` | FR-103 still gives the answer as `{enabled, account, claude_found, running, last}`; the guide names FR-103 as its requirement ref. A reader or a new client built from the PRD misses `started` and its null cases | 100 | Add `started` and "null when this server has no run going" to FR-103 |
| 3 | `web/src/AgentRun.jsx:151` | UI file changed; `ux-evaluate` not run (the guide has no UX criteria; Evidence says N/A, tests only). Skill rule: P2 "no UX criteria / not checked". Only the text of one line changes, so a layout break is unlikely | 100 | Waive, or take the 375/1280 shot at verify |

### P3
| # | File:line | Finding and failure scenario | Confidence | Action |
|---|---|---|---|---|
| 4 | `web/src/AgentRun.test.jsx:342` | No test where the page started the run and the answer carries `started`. Mutant "own click wins over `started`" passed 39 of 39, against intent 2 "on every load and poll" | 100 | Add: click Run, answer with an earlier `started`, expect the server's time |
| 5 | `web/src/AgentRun.jsx:61` | Older behaviour, now visible: `since` is kept while `running` stays true. Probe: this server's run shows `Running for 10:00`; it ends and another process's run is seen at the next poll (`started: null`): `Running for at least 1:05`, although that run was first seen just now. If this page had clicked Run, the line would claim an exact time | 100 | Follow-up: reset `since` when `started` goes from a time to null or changes |
| 6 | `rust/crates/app/src/agent_routes.rs:157` | A GET or the 202 between the spawn and a `Refused::Going` shows `running: true` with this server's `started` although the run is another process's. The window is short and the next poll corrects `started`; a page that clicked keeps its own "exact" count (older behaviour) | 75 | Accept |
| 7 | `web/src/BoardView.test.jsx:51` | Hand-written fixture of the answer still has the old five keys. Harmless today: `BoardView.jsx:103` reads only `enabled` | 100 | Add `started: null`, or use `agentRunOn()` |
| 8 | `tasks/TASK_REVIEW_T100.md:24` | Evidence rows and Demonstration still carry the old branch's numbers (13 route tests, 1096 Rust, 1046 web); only `Checks:` has the replayed commit's. DELTA (line 57) names "a second dashboard": a second server process gets `started: null` and still shows "at least" | 100 | Refresh the rows at verify; say "a second tab" |

Not checked: the implementer's `Startup reads:` line (T129) — it is not stored in the repo and this review used the repo only, so no process finding is raised either way. Real `serve` in a browser was not run (the auto verify's job).
