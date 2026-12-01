# TASK_REVIEW — T138: Workflow tab: "time on this step" starts only when the step shown changes

## Auto decisions

Mode: auto
1. Task taken from the board row (owner deferral 2026-11-27); findings R1-R5 are the scope — FACT: tasks/TASK_REVIEW_T113.md:54 "it becomes follow-up task T138 with R2-R5"
2. R1 fixed statelessly: an own cause on the same step as the fallback placement keeps the fallback's earlier start, only when the row's streams never stood on another own node — DEBATED: stateless fallback (Advocate 1: A, `agent_rows` reads only end-of-stream state, rust/crates/core/src/live.rs:1747; Advocate 2: A, a carry in `Session.placed` is written on every replayed record, live.rs:1572-1579, so it follows file order). Re-run 2026-12-01 as its own pair under the T138 trace (the first pair answered both questions before the task was registered; T113 decision 12 precedent). Advocate 2's backdating worry (the session's stage reaching the step later) does not hold: the fallback's start is `at_node_since` over every stream, which includes the row's own stay, so it is never before the row's own first call there. Accepted limit: once the session's stage or newest call moves off the step, the start falls to the own cause's start ⚠ decided for you — please review
3. R2 fixed by re-mapping the stream's call stay when the meta file gives its type — DEBATED: re-map (Advocate 1: A, `retype_call` runs only when the meta file gives a type, live.rs:1653-1655; Advocate 2: A, B needs the owner's yes, tasks/TASK_GUIDE_T138.md:44, which is not on record). Re-run 2026-12-01 as its own pair. Accepted limit: earlier calls in the stay are not re-split, and a call that did not count under `sub-agent` is not recovered ⚠ decided for you — please review
4. R4 and R5 recorded, no code — RULE: tasks/TASK_REVIEW_T113.md § Fourth review (P3 table, action "none needed now")
Paused: auto-mode check failed — no `Memory:` line in the report — run the memory pass before you stop and record it there (each entry written, or `Memory: nothing new`); no test run in memory/event-trace/T138.jsonl — write /home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID with the task ID (minimal-track step 1): `mkdir -p /home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp/.claude/hooks/.state/active_task.d && printf '%s\n%s\n' "T138" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > /home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID`, then rerun the task's tests so the trace records them under the task, then stop; 2 `DEBATED` line(s) need ≥4 Advocate `Agent` calls (description `Advocate <n>:` and a prompt starting `Using the repo, answer alone:`); the trace has 0; extended track, but the trace has no `code-review` Skill call (Stage 4 runs in auto mode); Risk Medium, but the trace has no `security-review` Skill call [report ae145d478039]
5. Reviewer G1 (P2, no test of the `fresh` guard; with it always true the start comes before the row reached the step) fixed: test `an_own_cause_after_another_own_node_does_not_take_the_fallback_s_start` (easy-kit and plain); it fails with `fresh` forced true — RULE: .claude/skills/code-review/SKILL.md § Severity Scale
6. Reviewer G2 (P3: calls that sat on two nodes under `sub-agent` and share one node under the real type are not re-merged; live 00:10, replay 00:01) recorded as accepted limit with decision 3, no code — RULE: .claude/skills/code-review/SKILL.md § Severity Scale ("P3 Optional")
7. The stop hook `stop_auto_mode_check` flagged T082 (newest `Mode: auto` record of `tasks/MINIMAL_LOG.md`, merged 2026-11-15); the hook's own `Paused:` line on that record is kept and committed, so the check skips it; T082 itself is not worked — RULE: .claude/hooks/stop_auto_mode_check.py:26 "the newest `tasks/MINIMAL_LOG.md` record carrying `Mode: auto`"
8. `edge_store_python_values` fails on this branch and on `main` (not in the diff's crate area: `workspaces_parity.rs:795`); left as is — FACT: tasks/TASK_REVIEW_T141.md:88 "The failure is `edge_store_python_values`, whose own assert refuses a target folder under the temp folder"
9. The guide of record is the one `main` gained in parallel (`2f037e2`, another session); this branch's first guide is replaced by it byte for byte, and the board row is moved on `main` only, so the merge is clean. Its AC 1-4 are the tests in Evidence (AC 4: the R3 mutants fail them, reviewer M6, M7); AC 5 is held by the unchanged `a_change_of_placement_moves_the_version_once`; its Approach (start kept across a change of cause, from stream state) is decision 2 — FACT: tasks/TASK_GUIDE_T138.md:51 "Keep the start per (stream, node) in stream state, not per cause"
Checks: tests (2026-12-01, branch `T138`) `cd rust && cargo test --workspace --no-fail-fast` — 1481 passed, 2 failed, 30 ignored: `memgraph_parity::two_hundred_thousand_links_are_counted_in_time` (load flake, passes alone: `1 passed`), `workspaces_parity::edge_store_python_values` (fails on `main` too, decision 8); `cargo test -p easy-personal-core --test live_placement` — 22 passed after the G1 test; `cargo clippy --workspace --all-targets -- -D warnings` — clean; `cargo fmt --check` — clean; leak gate `parity/leak_rust.py` (temp `HOME`) — `0 hits over 42 canaries, 1493 surfaces`; own `code-review` (no P0-P2) and `security-review` (no finding); independent reviewer on `53e069c`: PASS, G1 P2 fixed, G2 P3 recorded, security no finding; mutations: R1 block off, `retype_call` removed, `SessionStage` from `stage_ts`, `SessionCall` own streams, `fresh` always true — each fails a test; real run left to the auto verify (auto-checked, not /verify)
Memory: memory/learnings.md — 2026-12-01 T138: stop_auto_mode_check picks the newest `Mode: auto` MINIMAL_LOG record (+ index line); memory/decisions.md — 2026-12-01 T138: start kept by the fallback placement, accepted limits (+ index line)
Not done: merge (admin: after the auto verify pass); auto verify: ☑ pass (session b2e64325-3893-4388-88ff-956ac5f1afdc, commit df4fb40bfc04ce3f6d28935b75baacd91a6d3a22, log .claude/verify-runs/T138-df4fb40bfc04.log); F6, F7 and ux-evaluate B-c, B-f, B-h (older, out of scope); `html-report` pages and the companion score not made; readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)

### Accepted limits (with decision 13 of T113)
- R1: once the session's stage (easy-kit) or newest matching call (other flows) moves off the step, the fallback no longer matches and the start falls to the agent's own-cause start.
- R2 / G2: on a late type, the stay's older calls are not re-split, a call that did not count under `sub-agent` is not recovered, and calls that sat on two nodes under `sub-agent` are not re-merged.
- R4 (P3): three overlapping streams of one name can bring a row back to a node with no new call; the time then falls back to the first record. Not changed.
- R5 (P3): `Stay::at` keeps one time per call while a stream stays on one node; dropped with the session. Not changed.
Paused: done not moved — Gate 5: no test run in memory/event-trace/T138.jsonl

## Review findings (independent reviewer, 2026-12-01)

Commit `53e069c`, diff `main...53e069c`. Verdict: **PASS** (P0 0, P1 0, P2 1, P3 1). R1's three cases and a plain case keep their start, live and after a warm replay; the earlier restart tests (S1, T1, T2) still pass; no case found where the new start is earlier than the row reached the step on the branch. R2 adds no live/replay difference; the `META_WAIT_S` fallback never re-maps.

| ID | Sev | File:line | Finding | Conf. | Action |
|---|---|---|---|---|---|
| G1 | P2 | `live.rs:950`, `:1834-1847` | No test covers the `only_here` guard (with `fresh` always true, 21 of 21 pass; the start then comes out as 00:01 instead of 00:40 for `backend-developer` Read :01, `code-review` :05, `tdd` :40, and for a `Plan` Read :01, Edit :40) | 100 | fixed: test added (decision 5) |
| G2 | P3 | `live.rs:1666` | Late type after calls on two `sub-agent` nodes that share one node under `Explore`: live 00:10, replay 00:01 (main: 00:20) | 100 | recorded (decision 6) |

Security: no finding (no new input, route, output field or panic; `retype_call` only rewrites or clears a stay). Ran: fmt, clippy (core), `cargo test -p easy-personal-core` 595 passed / 1 failed (`edge_store_python_values`, also on a `git archive main` copy), 10 mutations in separate archive copies.

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/core/tests/live_placement.rs`: `the_time_at_a_step_stays_when_the_agent_s_own_call_confirms_it` (AC 1), `a_late_type_does_not_split_the_time_at_a_node` (AC 2), `the_session_fallbacks_date_the_step_from_when_the_session_reached_it` (AC 3), `an_own_cause_after_another_own_node_does_not_take_the_fallback_s_start` (G1); `test result: ok. 22 passed; 0 failed` |
| Verification command run | ☑ pass | 2026-12-01: `cargo fmt --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test --workspace --no-fail-fast` → `passed 1481 failed 2 ignored 30` (memgraph load flake passes alone; `edge_store_python_values` fails on `main` too); `leak check: 0 hits over 42 canaries, 1493 surfaces` |
| Negative cases hold | ☑ pass | before the fix (`0c0dae7`): `left: "…00:00:50…" right: "…00:00:01…"` (R1) and live `00:00:20` vs replay `00:00:01` (R2); `fresh` forced true: `an_own_cause_after_another_own_node_does_not_take_the_fallback_s_start ... FAILED` |
| verify | ☑ pass | auto-run by hook, session b2e64325-3893-4388-88ff-956ac5f1afdc, commit df4fb40bfc04ce3f6d28935b75baacd91a6d3a22, log .claude/verify-runs/T138-df4fb40bfc04.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T138.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | `git diff main...T138`: `live.rs` (`agent_of`, `agent_rows`, two helpers) and `live_placement.rs`; callers `live_feed.rs` snapshot unchanged |
| Full smoke suite still green (no regression) | ☑ pass | the workspace run above; all 18 earlier `live_placement` tests pass |
| **Companion score (easy-verifier)** | ☑ N/A | not run (optional tool) |
| **UI: Visual regression (diff or verdict pasted)** | ☑ N/A | no web file changed (`git diff main...T138 -- web` empty) |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ N/A | no web file changed |
| **UI: Responsiveness at target viewports** | ☑ N/A | no web file changed |

## Demonstration

**BEFORE** (`0c0dae7`, tests written before the fix): `the_time_at_a_step_stays_when_the_agent_s_own_call_confirms_it` → `left: String("2026-01-20T00:00:50.000000Z") right: String("2026-01-20T00:00:01.000000Z")`; `a_late_type_does_not_split_the_time_at_a_node` → replay `first_ts 00:00:01`, live `00:00:20`.

**AFTER** (`53e069c` + G1 test): `test result: ok. 22 passed; 0 failed`.

**DELTA**: a `backend-developer` that reads for minutes and then calls `tdd` keeps its time on Stage 3 from its first record instead of dropping to "0s"; a late `Explore` type gives the same start live and after a restart.

**WITNESS**: Supervisor, 2026-12-01; the independent reviewer re-ran the three R1 cases and the R2 case in archive copies.
