# TASK_REVIEW — T139: Workflow tab: place agents on the owner's own flows in the live service

## Auto decisions

Mode: auto
1. Direction: Path A of `tasks/BRAINSTORMING_LOG_T139.md`. The live feed stats `flows.json` once a second and hands it to `LiveTail::set_own_flows`; each stream keeps its own-flow call apart from the built-in one. Alternatives B (push after a route write: misses the other serving process and hand edits) and C (one owned flow table: moves plain placement, touches the table the guide forbids) are in the log — DEBATED: refresh path (Advocate 1: A, "another process (the window beside `serve`) may be writing too", rust/crates/app/src/flows.rs:145; Advocate 2: A, the same line, and C touches the built-in table, tasks/TASK_GUIDE_T139.md:69). Both agree; the rule followed is docs/claude-md/tracks.md:248 "Take the recommended direction and list the alternatives in the report." ⚠ decided for you — please review
2. The FR-118 order on an own flow is: own stage, own newest matching call, a type that exactly one step lists, the session's stage, the session's newest matching call. It merges the built-ins' rules (own signals before the session's; a call-derived signal before the type; never "the first step that lists the type") — DEBATED: placement order (Advocate 1: keep it, a newest call is current evidence while a type is a fixed label, rust/crates/core/src/workflow.rs:448; Advocate 2: keep it, it matches the easy-kit rule "never the first step that lists the type", PRD.md:218). Both agree. Known difference from plain: there, a type on step 1 beats a call on step 3 by step order; on an own flow the call wins ⚠ decided for you — please review
3. Kept own-call times restart from the newest kept call after an edit of the repo's flow (reviews F3, R1), so a row can be dated later than a restart would date it, never earlier. A call the old flow did not match is not recovered — DEBATED: time after a flow edit (Advocate 1: A, a full call log comes close to the Out-of-scope "a stored history of placements", tasks/TASK_GUIDE_T139.md:24; Advocate 2: A, O(1) per stream, and C would move placement on every save, same line). Both agree; written in PRD FR-118 ⚠ decided for you — please review
4. Review F1-F4 (first round) and R1 (second round) fixed; R2 and R3 (test gaps) closed with tests — RULE: .claude/skills/code-review/SKILL.md § Severity Scale (P1 must fix; P2 recommended)
5. `workspaces_parity::edge_store_python_values` fails on this branch and on `main`; left as is — FACT: tasks/TASK_REVIEW_T138.md:14 "`edge_store_python_values` fails on this branch and on `main`"
Checks: tests (2026-12-01, branch `T139`) `cd rust && cargo test --workspace --no-fail-fast` — 1492 passed, 1 failed (`edge_store_python_values`, decision 5), 30 ignored (on `6880100`). `session_procs::stop_signals_only_a_matching_claude_process` failed once under load in the first run and passed 3 of 3 alone. `cargo test -p easy-personal-core --test live_placement` — 33 passed on `b3ade9f`; `live_parity` 15 passed. `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo fmt --check` clean. Leak gate (`uv run`, temp `HOME`) — `leak check: 0 hits over 42 canaries, 1492 surfaces`. `npm test` — 1709 passed (51 files); `npm run build` ok. Own `code-review` (2 P2 stale doc lines fixed in `789a29c`); `security-review` no finding. Independent reviewer round 1 on `54c01e4`: FAIL (F1 P1, F2/F3 P2, F4 P3), fixed in `6880100`. Round 2: FAIL (R1 P2, R2/R3 P3), fixed in `b3ade9f`. Round 3 on `b3ade9f`: **PASS** (N1 P3 recorded, decision 3). Final own `code-review` on `main...b3ade9f`: 0 P0-P2, 2 P3. Final `security-review` of the fix commits (`789a29c..b3ade9f`): no finding. Mutations: each fix part off → its test fails. Real run: `serve` on temp folders with invented data, panel `repo-a · main session · 2m` on own flow `Mine` (ux-evaluate below).
Memory: memory/decisions.md — 2026-12-01 T139: agents placed on the owner's own flows; the feed re-reads flows.json (+ index line; the T109 index line updated)
Not done: merge (admin: after the auto verify pass); `html-report` pages and the companion score not made; readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)

### Accepted limits
- After an edit of the repo's flow, a row's time counts from its newest kept call (decision 3).
  After an edit, live and a restart agree in the split-step and one-kept-call cases (tests F3, R1). They can differ, always toward a later live start, when older calls on an unchanged step are cut to the newest one, or when the new flow matches a call the old flow dropped (Advocates on decision 3). A restart or the next change of step clears it.
- `Stream::stage_log` keeps one entry per stage-mapped Skill call for the life of the session (as T113 R5's `Stay::at`).
- Within about 1 s of a save, the page can know about a new assignment before the snapshot does; the session then shows as "step not known yet" briefly.
Paused: auto-mode check failed — Risk Medium: decision 1 (`RULE`) is a choice — its RULE cites no written rule (`path:line`, `path § <heading>` or `docs/claude-md/tracks.md` `### <section>`) — so it must be `DEBATED` with exactly 2 Advocates named; Risk Medium: decision 2 (`FACT`) is a choice — it is flagged ⚠ — so it must be `DEBATED` with exactly 2 Advocates named; Risk Medium: decision 3 (`FACT`) is a choice — it is flagged ⚠ — so it must be `DEBATED` with exactly 2 Advocates named [report a7e13d2e2456]
Paused: done not moved — Gate 5: no test run in memory/event-trace/T139.jsonl; report incomplete: auto verify slot

## Review findings (independent reviewer)

Round 1 (`54c01e4`): **FAIL**

| ID | Sev | File:line | Finding | Conf. | Action |
|---|---|---|---|---|---|
| F1 | P1 | `live.rs` `since` OwnStage/SessionStage | Own-flow stage time read from easy-kit stays: stages 1 and 1.5 share kit step 1, so `b` was dated :05, not :08 | 95 | fixed `6880100` (`stage_log`, `own_stage_stay`); test `two_stages_of_one_kit_step_on_two_own_steps_are_dated_apart` |
| F2 | P2 | same | One own step holding stages 2 and 3 restarted its time at the kit change (:08, not :05) | 95 | fixed `6880100`; test `two_stages_on_one_own_step_keep_the_first_time` |
| F3 | P2 | `live.rs` `reown` | A split edit kept a call time now on another step (:05, not :07); live and a restart disagreed | 90 | fixed `6880100`; test `an_edit_that_splits_a_step_does_not_date_the_row_from_a_call_of_the_other_step` |
| F4 | P3 | `live.rs` `publish` | A record moving a session onto an assigned repo moved no `state_version` | 60 | fixed `6880100`; test `a_record_that_brings_the_session_onto_an_own_flow_moves_the_version` |

Round 2 (`6880100`): **FAIL**

| ID | Sev | File:line | Finding | Conf. | Action |
|---|---|---|---|---|---|
| R1 | P2 | `live.rs` `reown` (one `at`) | `left` stayed empty, so the T138 fallback dated the row from the first record (:03, not :07) after an edit | high | fixed `b3ade9f`; test `an_edit_with_one_kept_call_does_not_date_the_row_from_its_first_record` |
| R2 | P3 | `live.rs` SessionStage on_own | no test failed with the branch off | high | test `the_session_stage_is_dated_on_the_own_flow_s_steps` (fails with it off) |
| R3 | P3 | `live.rs` own `only_here` | no test failed with the branch off | med | test `an_own_stage_on_the_own_step_the_session_put_it_on_keeps_the_start` (fails with it off) |

Round 3 (`b3ade9f`): **PASS**

| ID | Sev | File:line | Finding | Conf. | Action |
|---|---|---|---|---|---|
| N1 | P3 | `live.rs:1860-1864` (`reown`) | An edit that only adds an unrelated step moves a row's start from :03 to :07 (a restart says :03): later, never earlier | high | recorded as an accepted limit (decision 3) |

Mutations: the `left` guard off fails only the R1 test; SessionStage on_own off fails the R2 test; own `only_here` off fails only the R3 test. `cargo test --workspace --no-fail-fast` 1487 passed, only `edge_store_python_values` failed.

Security (all rounds and `security-review`): no finding. Only the own flow id and step ids reach `/api/live`; `flows.json` is read through `read_file` (no symlink, size cap, validated); nothing from a repo.

### UX (`ux-evaluate`, real `serve`, temp folders, invented data)

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | US-033 | own flow, working agent | 375 / 1280 | pass | `own-working-1280.png`, `tap-working-375.png` | `Build` card and its edges in the accent; panel `repo-a · main session · 2m` |
| 2 | US-033 | own flow, no working agent | 375 / 1280 | pass | `own-idle-375.png`, `own-idle-1280.png` | no node highlighted, every step `idle`, no "built-in flows only" text |
| B-a | baseline | default | 375 / 1280 | pass | same | the flow picker and **New flow** are in view at both widths |
| B-b | baseline | default | 375 / 1280 | pass | same | title, hint, picker, actions, flow name, graph |
| B-c | baseline | default | 375 / 1280 | pass | same | cards on one grid, even gaps |
| B-d | baseline | default | 375 | pass | measured | no button under 44 px in `main` (Playwright bounding boxes) |
| B-e | baseline | default | 375 / 1280 | pass | same | body 16px, light text on a dark ground |
| B-f | baseline | working / idle / not known | 375 / 1280 | pass | same | "No agent working now." in the panel; the "step not known yet" list now also shows on own flows (web test) |
| B-g | baseline | pick a flow | 375 / 1280 | pass | same | the picked flow is outlined in the accent |
| B-h | baseline | default | 375 | pass | same | `scrollWidth` 375, no clipped control |
| B-i | baseline | default | 375 / 1280 | pass | same | one accent, one button style |

ux-evaluate: 11 pass, 0 fail, 0 not checked, 0 not checkable. Overall: pass. Screenshots are in the session scratchpad (not committed).

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/core/tests/live_placement.rs`: `an_agent_of_an_assigned_repo_is_placed_on_its_own_flow_and_dated_there` (AC 1, 2), `an_own_flow_places_by_stage_then_call_then_type_then_the_session` (AC 1), `a_change_of_the_own_flows_is_used_live_and_a_deleted_flow_falls_back` (AC 3, 6), `a_warm_replay_places_on_the_own_flow_as_following_live`, plus the seven review tests; `rust/crates/app/src/live_feed.rs` `the_feed_hands_the_own_flows_and_reloads_them_when_the_file_changes` (AC 3); `web/src/WorkflowView.test.jsx` two T139 tests (AC 5). `test result: ok. 33 passed; 0 failed` |
| Verification command run | ☑ pass | `cargo fmt --check` clean; clippy clean; `cargo test --workspace --no-fail-fast` → `passed 1492 failed 1 ignored 30` (decision 5); `leak check: 0 hits over 42 canaries, 1492 surfaces`; `Tests 1709 passed (1709)`; `✓ built in 656ms` |
| Negative cases hold | ☑ pass | flow deleted → `steps` has no `mine` key and the built-in rows come back (AC 3); a refused or missing file hands no flow (feed test); mutations of each fix part fail their test |
| verify | ☑ pass | auto-run by hook, session 11ba17aa-d6fc-4102-a442-58fa745e4eac, commit b13e2a6da448407d7e079d0639c8e112d091a680, log .claude/verify-runs/T139-b13e2a6da448.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T139.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | `live.rs` (`publish`, `agent_rows`, `snapshot`, new helpers), `workflow.rs` (`OwnFlow`), `live_feed.rs` (`system`), `WorkflowView.jsx`; callers of `agent_rows` are `publish`, `set_own_flows`, `snapshot` only |
| Full smoke suite still green (no regression) | ☑ pass | all 22 earlier `live_placement` tests and 15 `live_parity` pass (AC 6) |
| **Companion score (easy-verifier)** | ☑ N/A | not run (optional tool) |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | LLM verdict on real screenshots (ux-evaluate above); no pixel baseline exists |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | no style change; the highlight is the existing `.working` accent |
| **UI: Responsiveness at target viewports** | ☑ pass | 375 and 1280, no horizontal scroll |

## Demonstration

**BEFORE** (`main` `a017fac`): `web/src/WorkflowView.jsx:14` `const BUILT_IN_ONLY = 'Agent positions are shown on the built-in flows only.'`, and on an own flow the page printed `Agent positions are shown on the built-in flows only. A session on this flow counts on the start card.` (`:447`). `rust/crates/core/src/workflow.rs:10` reads "The live service places agents on the built-in flows only ([`place`]), never on an own one". A snapshot row's `steps` held only `easy-kit` and `plain`.

**AFTER** (`b3ade9f`): a real `serve` with own flow `Mine` (`Look`/`Read`, `Build`/`Edit`, `Ship`) and repo `repo-a` assigned. A session with Read 200 s ago and Edit 130 s and 10 s ago shows `Build · 1 working`, and the panel reads `repo-a · main session · 2m` (dated from the first Edit, not the Read) at 375 and 1280. Removing `flows.json` takes the session back to the built-ins within a second (feed test).

**DELTA**: own flows now highlight the working step and list who works there with their time on that flow; the built-in-only note is gone.

**WITNESS**: `cargo test -p easy-personal-core --test live_placement` → `33 passed`; ux-evaluate screenshots `own-working-1280.png`, `tap-working-375.png`.
