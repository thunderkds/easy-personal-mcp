# TASK_REVIEW — T113: Workflow placement moves into the live service

> Sibling of `tasks/TASK_GUIDE_T[NNN].md`. Everything here is **filled by the reviewer at Stage
> 4/5** — it is deliberately NOT in the guide, because the implementing agent re-reads the guide on
> every turn and never fills these two sections.
>
> Consumers resolve each section **guide first, this file second** (`.claude/hooks/lib/guide_sections.py`):
> a legacy guide that still carries these sections inline keeps working unchanged, and a stray
> review file can never override an inline section.

---

<!-- Optional: the final report, only for a task run in auto mode (the user's `[auto]` or `[admin]` tag; with `[admin]`, the `Not done:` line names `merge (admin: after the auto verify pass)`,
`docs/claude-md/tracks.md` `## Auto mode`). To use it, copy the block below out of this comment, to this
place, and replace every <...>. Keep `Mode: auto` as its first line, exactly as written: T182's hook reads
it. Write it to this file before the run ends; the chat message is a copy, not the report. The same
block is the Supervisor's final chat message. It is not the `delivery-report` page and not
Evidence. A taste decision (what the user wants) also ends with the flag. Write `DEBATED` only when ≥2
Advocate `Agent` calls ran for that question, naming each Advocate's option. A decision with no Advocates is
labelled `RULE`, `FACT` or `SAFER OPTION`, never `DEBATED`. A decision flagged `⚠ decided for you` is a choice, and is never labelled `FACT`. A
safety action a rule requires (for example the backup before a delete) is `RULE` without the flag.
At Risk Medium or High, a `RULE:` counts only when it names a written rule (`path:line`,
`path § <heading>`, or `docs/claude-md/tracks.md` `### <section>`), and a `FACT:` needs a Citation
(`path:line "quoted text"`); without one it is a choice and must be `DEBATED`. Good: `2. backed up the CSV
— RULE: `docs/claude-md/tracks.md` `### Stops that stay``. Bad: `1. kept recurring.csv — RULE: Surgical Changes`.
`Memory:` records the diff-driven memory pass you run before you stop: each entry written, or `nothing new`.
After an auto verify pass the hook, never you, adds `Closed: row moved to Done <date> — …` and moves the row,
or adds `Paused: done not moved — <reason>`. It moves the row only when this block holds `Mode: auto`, a
numbered decision, `Checks:`, `Memory:`, the `Not done:` auto verify slot with its result, and `Not done:`
naming the merge — no `<...>` left (`docs/claude-md/tracks.md` `### Auto close-out`).
With `/verify (yours)`, your pass goes in the `verify` row below: Result `☑ pass`, Notes `/verify by the user, session <id>, commit <sha>`.

-->

## Auto decisions

Mode: auto
1. Server places every (session, agent); the page only draws — FACT: BRAINSTORMING_LOG_WORKFLOWPLACE.md:67 "Option A — server places every (session, agent). Owner, 2026-11-18."
2. Stage 5 from a hook-written verify left out of T113 (no confirmed transcript signal; on the guide's Cut list, no AC narrowed) — RULE: CLAUDE.md:186 "Build the vital slice of what was requested and record the rest as a cut list; a cut never narrows an Acceptance Criterion"
3. A sub-agent type on one easy-kit step is placed there; a type on several (`qa-expert` 4/5, `common-infrastructure` 1/3) goes to the session's stage step, never "the first listed" — DEBATED: B-split (Advocate 1: C — easy-kit `signals.agents` is display-only, every agent on the session stage step, PRD.md:216; Advocate 2: C — same, and fix the stale comment workflow.rs:540-541). Both read `main`, where step A is not yet, and cite the FR-118 sentence T113 replaces; their shared point (an ambiguous type cannot tell Review from Integrate) is taken for multi-step types, and the owner's choice keeps type placement for one-step types: BRAINSTORMING_LOG_WORKFLOWPLACE.md:22 "sub-agents placed by their own type" ⚠ decided for you — please review
4. Step A is a background `backend-developer` (sonnet) in worktree `easy-personal-mcp-wt/T113`; T114's live worktree and its uncommitted KANBAN row are left untouched — RULE: tasks/TASK_GUIDE_T113.md § Files must NOT touch
5. AC 6 amended: the page raises an agent's `last_ts` to the newest feed row it holds (working filter and panel time only, never the step); no per-call snapshot — DEBATED: A (Advocate 1: A, but in the `applyLive` reducer since feed rows are capped at 50 — web/src/LiveView.jsx:10; Advocate 2: A from feed rows, larger-of, one name map — web/src/LiveView.jsx:124 "last_ts: e.ts,"). Both agree on A; feed rows are tool calls, which is what "working" counts (web/src/WorkflowView.jsx:8); built in step B (`9ceff5d`), name map at web/src/WorkflowView.jsx:24 ⚠ decided for you — please review
6. Step A added `agents` to `live_feed.rs` `SESSION_KEYS` and masks the Rust-only `agents` (and a forward-running `state_version`) in the Python-oracle tests — FACT: rust/crates/app/src/live_feed.rs:54 "/// Python's `_SESSION_KEYS` (no cache counts), and `agents` (Rust only, T113: the step of each agent on each flow)."
7. `LiveView.jsx` kept to minimal lines (T118/T119 in another session rewrite that file; T115 also edits `live.rs`/`live_feed.rs`, so the second to merge resolves conflicts) — RULE: CLAUDE.md:187 "Touch only required code. Match existing style exactly."
8. Brought up to date for merge as one squashed cherry-pick (`2a5bc16` of `40737ad..84bdeb7`) onto `T113-r2` from `main`; two conflicts (README tab paragraph, `LiveView.jsx` `fromSnapshot`) kept both sides; the 2026-11-18 verify row was reset to the template row because it names old code (it stays in the history of branch `T113`) — RULE: tasks/TASK_REVIEW_T113.md § Auto decisions (owner answers 2026-11-27: "Finish T113", "Cherry-pick, new branch")
Checks: tests (2026-11-27, branch `T113-r2` at `e06f72c`) `cd rust && cargo test --workspace --no-fail-fast` — 1457 passed, 0 failed, 30 ignored; `cargo clippy --workspace --all-targets -- -D warnings` and with `--features easy-personal-rs/window` — clean; `cargo fmt --check` — clean; leak gate `parity/leak_rust.py` — `0 hits over 42 canaries, 1467 surfaces`; `cd web && npm ci && npm test` — 1683 passed (50 files); `npm run build` — built; `python3 scripts/check_static.py` — ok; reviews: <pending>; real run left to the auto verify. 2026-11-18 run on the old branch: Rust 1280 passed / 1 flake, web 1288
Memory: memory/learnings.md — 2026-11-18 T113: stop hook sees every session's tasks (+ index line); memory/decisions.md — 2026-11-27 board cleanup (T113 to be finished)
Not done: merge (admin: after the auto verify pass); <auto verify: result>; 3 code-review P3 of 2026-11-18 left open; `html-report` pages and the companion score not made; readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/core/tests/live_placement.rs` (11 tests: AC 1-5, 8, H1/H2 repros, eviction, meta timeout); `rust/crates/core/src/workflow.rs` unit tests (`place`, `place_why`, tie rule); `web/src/WorkflowView.test.jsx` (server-driven placement, AC 8 page test, no `agents`, last_ts raise) |
| Verification command run | ☑ pass | 2026-11-18 at `8813601`: `cargo test --workspace --no-fail-fast` 1280 passed / 1 failed / 28 ignored (the failure: `store_check` signal-timing test, fails on `main` c3fd18b too — 2 of 12 there — and 12/12 alone on T113); `live_placement` 11/11; `live_parity` 15/15; `live_feed` 25/25; `npx vitest run` 1288 passed; `npm run build` ok; `check_static: ok`; fmt + clippy clean |
| Negative cases hold | ☑ pass | Red runs before each fix: AC 8 test failed at `f06ff5a` ("no agents in {...}"), page AC 8 test failed at `8d7ec09` ("Received: Stage 3 · Execute"), tie-rule test failed before `c87e45f` (`common-infrastructure` → `Some("1")`), H2 and H1 repro tests failed before `8813601` |
| verify | ☐ pass / ☐ fail / ☐ N/A | [leave it: the auto verify hook writes this row, with its run record. If you ran /verify yourself, tick pass and make the whole Notes cell "/verify by the user, session <id>, commit <sha>" (the full 40-character commit). The merge gate counts no other row, even with the word "pass" in it] |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | `git diff main...T113` (11 files) + callers: `live_feed.rs` stream, `LiveView.jsx` snapshot path, parity/oracle tests; security-review scoped to the same diff (the built-in diff vs `github/main` was out of scope) |
| Full smoke suite still green (no regression) | ☑ pass | Same runs as the verification row; the one Rust failure is pre-existing on `main` (signal timing under load) |
| **Companion score (easy-verifier)** | ☑ N/A | not run: the `score` skill was not invoked for T113 (optional tool) |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | No drawing change; LLM verdict on `/tmp/claude-1000/-home-hungnguyenhuu-workspace-pets-hungnguyen111-easy-personal-mcp/bbe4b11d-c3e6-4424-b540-25944aa8523c/scratchpad/shots/workflow-1280.png`: same node graph, highlight and panel; Stage 2: 1, Stage 3: 2 (backend-developer 8m, frontend-developer 1m), Stage 4: 1 working |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ N/A | no CSS or markup change (`app.css` untouched; `git diff main...T113 -- web/src/app.css` empty) |
| **UI: Responsiveness at target viewports** | ☑ pass | 375 and 1280 (`/tmp/claude-1000/-home-hungnguyenhuu-workspace-pets-hungnguyen111-easy-personal-mcp/bbe4b11d-c3e6-4424-b540-25944aa8523c/scratchpad/shots/workflow-375.png`, `workflow-1280.png`): scrollWidth equals viewport width, no overflow |

---

## Demonstration

> Anchors what this task delivered to an observable before/after pair. BEFORE has no `N/A` path:
> if the task changes executable code, BEFORE is a pasted, timestamped terminal capture taken
> **before any implementation commit exists**; if it does not (docs, templates, skill-instruction
> text), BEFORE is the **verbatim prior content** of what changed — a quoted excerpt, not a command.

**BEFORE** (captured 2026-11-18T10:10:27Z by `date -u`, on branch `T113` at `d1ca7fd` + the review file, before any implementation commit; the test is the new AC 8 fixture `rust/crates/core/tests/live_placement.rs`: the main thread ran `code-review`, then a `backend-developer` sub-agent made an `Edit` call):

```
$ cd rust && cargo test -p easy-personal-core --test live_placement
running 1 test
test the_main_session_is_on_stage_4_and_its_backend_developer_on_stage_3 ... FAILED
---- the_main_session_is_on_stage_4_and_its_backend_developer_on_stage_3 stdout ----
thread '...' panicked at crates/core/tests/live_placement.rs:94:50:
no agents in {"active_window_s":300,"last_id":2,"open_call_minutes":10,"sessions":[{"account":"Claude default","attention":[],"cache_creation":0,"cache_read":0,"cost_usd":0,"last_ts":"2026-01-20T00:00:07.000000Z","project":"demo","session_id":"s","stage":"4","stage_skill":"code-review","tokens_in":0,"tokens_out":0,"tool_calls":2}],"state_version":1}
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
```

The snapshot has the session `stage` "4" and no `agents` key at all: the only placement a page can make is "the whole session on Stage 4".

**BEFORE, page side** (captured 2026-11-18T10:55:37Z by `date -u`, on branch `T113` at `a5dc28a`, before any page implementation commit; the new AC 8 page test `web/src/WorkflowView.test.jsx` "the server places the agents": a snapshot session with stage "4" whose `agents` say `main session -> "4"`, `backend-developer -> "3"`):

```
$ cd web && npx vitest run src/WorkflowView.test.jsx -t "T113"
 FAIL  src/WorkflowView.test.jsx > the server places the agents (T113, AC 8) > draws the main session on Stage 4 and its backend-developer on Stage 3
Error: expect(element).toHaveAccessibleName()
Expected element to have accessible name:
  Stage 3 · Execute · 1 working
Received:
  Stage 3 · Execute
 Test Files  1 failed (1)
      Tests  1 failed | 55 skipped (56)
```

The page ignores the snapshot's `agents`: nothing sits on Stage 3, the whole session sits on its stage.

**AFTER** (2026-11-18T11:50:28Z, branch `T113` at `1b4fe75`, Supervisor):
- `cargo test -p easy-personal-core --test live_placement`: `test result: ok. 11 passed; 0 failed` (the AC 8 test that failed in BEFORE now passes).
- `npx vitest run src/WorkflowView.test.jsx`: the T113 AC 8 page test passes (full suite 1288 passed).
- Real binary, `/api/live` over a synthetic agent root (main ran Skill `code-review`, then sub-agent `backend-developer` ran `Edit`):
```
session stage: 4 code-review
 agent: {"agent": "main session", "first_ts": "2026-11-18T11:49:29.000000Z", "last_ts": "2026-11-18T11:49:29.000000Z", "steps": {"easy-kit": "4", "plain": "change"}}
 agent: {"agent": "backend-developer", "first_ts": "2026-11-18T11:49:59.000000Z", "last_ts": "2026-11-18T11:49:59.000000Z", "steps": {"easy-kit": "3", "plain": "change"}}
```

**DELTA**: The Workflow page now shows each agent on the step it is actually working on (a backend-developer editing code sits on Stage 3 while its session is in Stage 4 review), decided once by the live service and the same in every tab, instead of piling every agent on the session's last kit stage.

**WITNESS**: [who ran it and when — derived from `memory/event-trace/T113.jsonl`, never the
implementing agent alone]
