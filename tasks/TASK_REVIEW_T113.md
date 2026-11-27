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
3. A sub-agent type on one easy-kit step is placed there; a type on several (`qa-expert` 4/5, `common-infrastructure` 1/3) goes to the session's stage step, never "the first listed" — DEBATED: session stage step, null without one, code unchanged (Advocate 1: session stage step, never the first listed, tasks/TASK_GUIDE_T113.md:33; Advocate 2: same, BRAINSTORMING_LOG_WORKFLOWPLACE.md:46 says "else the first" and is marked superseded). Re-run 2026-11-27 on the replayed code (the 2026-11-18 Advocates proposed session stage for every type). This differs from the Option A text the owner picked ⚠ decided for you — please review
4. Step A is a background `backend-developer` (sonnet) in worktree `easy-personal-mcp-wt/T113`; T114's live worktree and its uncommitted KANBAN row are left untouched — RULE: tasks/TASK_GUIDE_T113.md § Files must NOT touch
5. AC 6 amended again: the page raises an agent's `last_ts` from the newest live event of that (session, agent), kept per session apart from the 50-row feed (working filter and panel time only, never the step) — DEBATED: per-agent map from every live event (Advocate 1: that map, web/src/LiveView.jsx:153 shows the shared 50-row cap; Advocate 2: the same map). Re-run 2026-11-27; the 2026-11-18 choice (read the feed rows) could show a busy agent as idle ⚠ decided for you — please review
6. Step A added `agents` to `live_feed.rs` `SESSION_KEYS` and masks the Rust-only `agents` (and a forward-running `state_version`) in the Python-oracle tests — FACT: rust/crates/app/src/live_feed.rs:54 "/// Python's `_SESSION_KEYS` (no cache counts), and `agents` (Rust only, T113: the step of each agent on each flow)."
7. `LiveView.jsx` kept to minimal lines (T118/T119 in another session rewrite that file; T115 also edits `live.rs`/`live_feed.rs`, so the second to merge resolves conflicts) — RULE: CLAUDE.md:187 "Touch only required code. Match existing style exactly."
8. Brought up to date for merge as one squashed cherry-pick (`2a5bc16` of `40737ad..84bdeb7`) onto `T113-r2` from `main`; two conflicts (README tab paragraph, `LiveView.jsx` `fromSnapshot`) kept both sides; the 2026-11-18 verify row was reset to the template row because it names old code (it stays in the history of branch `T113`) — RULE: tasks/TASK_REVIEW_T113.md § Auto decisions (owner answers 2026-11-27: "Finish T113", "Cherry-pick, new branch")
9. Reviewer F1 (parallel agents of one type placed from the stream with the newest call) fixed: newest own stage and newest matching call over all streams of the name, 2 tests — FACT: tasks/TASK_GUIDE_T113.md:33 "easy-kit step of an agent, in order: its own stage"
10. Reviewer F2 (time at a node restarted while the step did not change) fixed: a stream keeps `stage_since`, and a row's start is that of the earliest stream now at the step, 1 test — FACT: PRD.md:218 "from the first call of that agent at that node seen by the live service"
11. Reviewer F4 and F8 fixed; F5 closed by the FR-118 wording that came with decision 5; F6 and F7 stay open; F3 (`ux-evaluate`) goes to the second reviewer — RULE: .claude/skills/code-review/SKILL.md § Severity Scale
12. These two debates were re-run because this session's trace held no Advocate call for them; they count as the same two questions, not a third and fourth Debate — RULE: docs/claude-md/tracks.md § Debate size by Risk
13. Second review S3 (a finished stream gave a later one of its type its step and time): only a name's current streams decide its row — DEBATED: current = open call, or newest record not older than the name's newest stream and within 5 minutes of the name's newest record (Advocate 1: exactly that, rust/crates/core/src/live.rs:1740; Advocate 2: the same overlap rule without the 5-minute limit, which it names as optional). The limit is taken from FR-118: PRD.md:218 "Working = activity (a call or another record) of the agent in the last 5 minutes." Accepted limits: a stream quiet between calls drops out until its next record; a sibling that finished after the newest start counts up to 5 minutes; a killed stream with an open call counts up to 24 h ⚠ decided for you — please review
14. Second review S1 (time at a node did not restart when a row came back) fixed: only evidence newer than the newest for another node dates the node; 2 tests with S3 — FACT: tasks/TASK_GUIDE_T113.md:35 "Any change to an agent's step, `first_ts` at that step"
15. S4 (verification command ran 1 of 14 placement tests) and S5 (old wording) fixed; S2 (dialog over the screenshots) goes to the third reviewer; F6 and F7 stay open (F7 is now slower: rows are rebuilt on every record of a session with two or more streams) — RULE: .claude/skills/code-review/SKILL.md § Severity Scale
16. Third review T1 and T2 (time at a node restarted on later calls, and went back when another stream stopped counting) fixed: each stream keeps the times of its trailing stay at a node, and a row's time at a node starts at its first call there that is not older than any call of its streams at another node; the T3 test for the 5-minute limit added (it fails with the limit removed); T4 is older UI debt (`ux-evaluate` B-c, B-f, B-h), left open. This replaces the time part of decision 14 — FACT: PRD.md:218 "from the first call of that agent at that node seen by the live service"
17. Fourth review on `666f594` FAIL (P1 R1: the time at a node restarts when what places the row changes but the node does not; also at `0d757b1`; R2, R3 P2; R4, R5 P3; security no finding). The owner waived R1 for this merge and it becomes follow-up task T138 with R2-R5 — RULE: tasks/TASK_REVIEW_T113.md § Auto decisions (owner answer 2026-11-27, "Merge, fix timing later")
Checks: tests (2026-11-27, branch `T113-r2` at `e06f72c`) `cd rust && cargo test --workspace --no-fail-fast` — 1457 passed, 0 failed, 30 ignored; `cargo clippy --workspace --all-targets -- -D warnings` and with `--features easy-personal-rs/window` — clean; `cargo fmt --check` — clean; leak gate `parity/leak_rust.py` — `0 hits over 42 canaries, 1467 surfaces`; `cd web && npm ci && npm test` — 1683 passed (50 files); `npm run build` — built; `python3 scripts/check_static.py` — ok; reviews: first reviewer on `35a94f4` FAIL (P1 F1, 2 P2, 5 P3; security review no finding), fixed; after the fix (2026-11-27) Rust 1460 passed / 0 failed / 30 ignored, web 1685 passed, clippy (both) and fmt clean, leak gate 0 hits over 1466 surfaces, build and check_static ok; own `code-review` and `security-review` calls made; second reviewer on `06ebd27` FAIL (P1 S1, 3 P2, 3 P3; security no finding), fixed; after that fix Rust 1462 passed / 0 failed, web 1685 passed, clippy (both) and fmt clean, leak gate 0 hits; third reviewer on `0d757b1` FAIL (P1 T1, P2 T2, 2 P3; security no finding; ux-evaluate no fail from this diff), fixed; after that fix Rust 1464 passed / 0 failed, web 1685 passed, clippy (both) and fmt clean, leak gate 0 hits; fourth reviewer on `666f594` FAIL on R1 only, waived by the owner (decision 17); real run left to the auto verify. 2026-11-18 run on the old branch: Rust 1280 passed / 1 flake, web 1288
Memory: memory/learnings.md — 2026-11-18 T113: stop hook sees every session's tasks (+ index line); memory/decisions.md — 2026-11-27 board cleanup (T113 to be finished)
Not done: merge (admin: after the auto verify pass); auto verify: ☑ pass (session 64e11442-cdee-483d-8cc8-4ba361367e3a, commit 3ada72b97ddeaf97a041d8fadc4f70f44fbc5cd9, log .claude/verify-runs/T113-3ada72b97dde.log); open for T138: R1 (P1, waived), R2-R5; 3 code-review P3 of 2026-11-18, F6, F7 and ux-evaluate B-c, B-f, B-h (older) left open; `html-report` pages and the companion score not made; readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)
Closed: row moved to Done 2026-11-27 — auto verify pass (session 64e11442-cdee-483d-8cc8-4ba361367e3a, commit 3ada72b97ddeaf97a041d8fadc4f70f44fbc5cd9); Gates 5 and 6 checked

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/core/tests/live_placement.rs` (11 tests: AC 1-5, 8, H1/H2 repros, eviction, meta timeout); `rust/crates/core/src/workflow.rs` unit tests (`place`, `place_why`, tie rule); `web/src/WorkflowView.test.jsx` (server-driven placement, AC 8 page test, no `agents`, last_ts raise) |
| Verification command run | ☑ pass | 2026-11-27, `T113-r2` after the review fixes: `cd rust && cargo test --workspace --no-fail-fast` → `exit=0`, `passed 1464 failed 0 ignored 30` after the third review's fixes (1462 before); `cd web && npm test` → `Test Files  50 passed (50)`, `Tests  1685 passed (1685)`; `npm run build` → `✓ built in 341ms`; `check_static: ok`; clippy (both feature sets) and `cargo fmt --check` clean; leak gate `leak check: 0 hits over 42 canaries, 1466 surfaces` |
| Negative cases hold | ☑ pass | Red runs before each fix: AC 8 test failed at `f06ff5a` ("no agents in {...}"), page AC 8 test failed at `8d7ec09` ("Received: Stage 3 · Execute"), tie-rule test failed before `c87e45f` (`common-infrastructure` → `Some("1")`), H2 and H1 repro tests failed before `8813601` |
| verify | ☑ pass | auto-run by hook, session 64e11442-cdee-483d-8cc8-4ba361367e3a, commit 3ada72b97ddeaf97a041d8fadc4f70f44fbc5cd9, log .claude/verify-runs/T113-3ada72b97dde.log — pass |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | `git diff main...T113` (11 files) + callers: `live_feed.rs` stream, `LiveView.jsx` snapshot path, parity/oracle tests; security-review scoped to the same diff (the built-in diff vs `github/main` was out of scope) |
| Full smoke suite still green (no regression) | ☑ pass | 2026-11-27: Rust 1464 / 0 failed, web 1685 passed |
| **Companion score (easy-verifier)** | ☑ N/A | not run: the `score` skill was not invoked for T113 (optional tool) |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | `ux-evaluate` at `0d757b1` by the third reviewer, 20 screenshots in `tasks/evidence-T113/` all opened: U1 "no visual change, compared with main" pass (`main-default-1280.png` vs `branch-default-1280.png`, also panel and plain at 375/1280). Overall skill verdict `fail` from older debt only (B-c, B-f, B-h), none caused by this diff |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ N/A | no CSS or markup change (`app.css` untouched; `git diff main...T113 -- web/src/app.css` empty) |
| **UI: Responsiveness at target viewports** | ☑ pass | 375 and 1280 (`tasks/evidence-T113/branch-*-375.png`, `-1280.png`): scrollWidth 375 at 375 as on main, no workflow button under 44x44; older and unchanged: a gate's text is cut at 375 (B-h, also in `main-default-375.png`) |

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

---

## Review findings (independent reviewer, 2026-11-27)

Commit `35a94f4bef7c8dc20c345d5af9bb83db7d790e67`, diff `main...35a94f4` (main = `6010923`). Verdict: **FAIL** (P0 0, P1 1, P2 2, P3 5). No fix applied.

`lane: C2, 12 files, 1654 lines, EXCEEDS (lines 1654 > 500); unpredicted: README.md, rust/README.md, rust/crates/core/tests/live_parity.rs, rust/crates/core/tests/live_placement.rs, tasks/TASK_GUIDE_T113.md` (warn only).

### Replay and agreement with today's main

- `live.rs`, `live_feed.rs`, `workflow.rs`, `WorkflowView.jsx`: the added and removed lines are identical to those of the original `d1ca7fd..84bdeb7`. `LiveView.jsx` differs only by main's `proc` and `queued` comparisons, kept next to the new `agents` one. The README paragraph keeps both sides.
- main's newer snapshot extras (`name`, `proc`, `queued`, pending cards, reply flags) are added after `SESSION_KEYS` picks the fields; `agents` does not collide with them. The equality check in `fromSnapshot` covers `agents`.
- No code on main still imports the removed placement functions; only `WorkflowView.test.jsx` imports the kept names, with the new signatures. The other `snapshot()` readers (tray, alerts, answer bridge) do not read `agents`.

### P1

**F1. Parallel agents of one type: the row drops the agent's own stage and newest matching call.** Confidence 100 (reproduced). `rust/crates/core/src/live.rs:1704-1712` picks one lead stream by newest tool call (matching or not), and `:1720-1731` places the whole row from that stream alone. AC 2, AC 3 and AC 4 describe the agent (one row per type), and main's `workingAgents` took the newest matching call over all of that agent's calls.
- easy-kit: `general-purpose` stream A ran Skill `tdd` and Edit: step `3`. The main session runs `code-review`; a second `general-purpose` stream B makes one MCP call: the row moves to step `4`, although A's own stage is `3`.
- plain: stream A (`general-purpose`) made an Edit: `change`. Main runs `git status`; stream B makes one MCP call: the row moves to `ship`, the main session's call, although the agent's own newest matching call is still the Edit.
- Action: for each name, take the newest own stage and the newest kept call over all its streams (stream path breaks a tie), then call `place_why` once. Add both cases to `live_placement.rs` (live and warm replay).

### P2

**F2. "Time taken" restarts while the agent stays on the same node.** Confidence 100 (reproduced). `rust/crates/core/src/live.rs:1624-1629` moves `stage_ts` on every mapped Skill call, also when the step does not change; `:1613-1618` moves the session's `stage_ts` for another skill of the same stage; `:1730-1731` (and `SessionCall` below it) take the `since` of whichever stream now leads. `tdd` at 00:01, Edit at 00:03, `tdd` again at 00:08: `first_ts` goes 00:01 to 00:08. Same for `code-review` then `security-review` (both Stage 4), and by reading for `1` then `1.5` (both node 1). FR-118 and AC 5 say the time runs from the first call at that node. Each reset also sends one more snapshot. Action: keep a separate "since" that moves only when the step changes (leave the FR-083 `stage_ts` rule as it is); test it.

**F3. ux-evaluate: not checked on the replayed branch.** Confidence 100. The diff changes no CSS or markup, but the two screenshots cited in the Evidence table are in an old session folder that no longer exists, and main has changed the Workflow node and pill sizes since. Action: take the 375 and 1280 shots in the auto verify, or record the waiver.

### P3

| ID | File:line | Finding and failure scenario | Conf. | Action |
|----|-----------|------------------------------|-------|--------|
| F4 | `rust/crates/app/src/live_feed.rs:1096` | The Python oracle test now drops a snapshot also when `moved == placed == 0`, so a spurious snapshot passes it. Shown by mutation: with a snapshot forced on every step, `the_stream_equals_python_live_stream_for_every_oracle_case` still passes (other `live_feed` tests do fail). | 100 | require `placed > 0` as well |
| F5 | `rust/crates/core/src/live.rs:1449-1450`, `web/src/WorkflowView.jsx:61` | "Working" now follows the agent's newest record of any kind, not its newest call (FR-118 still says "a call in the last 5 minutes"). A session with only a text answer gets a row and counts as working. A fresh tab and a long-open tab can differ, because the page raises `last_ts` from calls only. | 100 | move `last_ts` on calls only, or reword FR-118 |
| F6 | `rust/crates/core/src/live.rs:903-907`, `:1471-1474` | A sidechain record inside the main transcript file is named `main session`, and its Skill call sets the main session's own stage (main ran `code-review`, inline sidechain ran `tdd`: main shows `3`; no `sub-agent` row, AC 1/2). The naming half was recorded open on 2026-11-18. Repo fixtures put sidechains in `subagents/` files only. | 100 for the behaviour | record, or key the stream by `(path, is_sidechain)` |
| F7 | `rust/crates/core/src/live.rs:1501-1506` | All rows are rebuilt for every tool record while the tail lock is held. Release build, 30,000 records in 300 streams, one poll: 126 ms with the block off, 355 ms with one agent type, 6.7 s with 300 distinct types (not a realistic count). | 100 (measured) | none needed now |
| F8 | `rust/crates/core/src/live.rs:1623`, `:1062`; `rust/crates/core/src/workflow.rs:39`; `PRD.md:217` | Stale wording: `place_agents` does not exist; the `state_version` doc omits agent placement; two places still say signals put "a session" on a step. | 100 | edit the four lines |

Note for T109 (already on the cut list, not counted): a repo assigned to an owner flow gets no `steps`, so all its agents will read "step not known yet" until the server places owner flows.

Entry points (`GET /api/live`, the Workflow tab) are reachable. Startup-reads check of the implementing agents: not checked (their final reports are not in the repo).

### Security review (Risk Medium)

No confirmed finding and no `needs_validation` lead. Boundary checked: local transcript and meta files to the token-guarded `/api/live` page. Rejected leads: agent type text leaking private data (`meta_agent_type` passes it through `safe`, and live events already send it, DDR-0004); script injection through an agent name (React text only); `agents` reaching tray or alerts output (they pick their own fields; leak gate 0 hits). Many streams slowing the tail needs a writer who already owns the transcript folder: no boundary crossed (see F7).

### Checks run by this reviewer

On a copy of `35a94f4` in the session scratchpad, with a temporary `HOME` and a refusing `claude` stub; no ignored test run.
- `cargo test --workspace --no-fail-fast`: first run 1399 passed, 58 failed, 30 ignored. The failures came from this sandbox (socket paths too long; one test refuses a target folder under `/tmp`). The three failing targets rerun with short temp paths: 484, 18 and 9 passed, 0 failed.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean. `cargo fmt --check`: clean. The `window` feature build was not run.
- `parity/leak_rust.py`: `0 hits over 42 canaries, 1466 surfaces`.
- `npx vitest run`: 50 files, 1683 passed. `npm run build`: built. `scripts/check_static.py`: ok.
- F1, F2, F5, F6, F7 come from throwaway probe tests in the copy; F4 from a temporary mutation there.

---

## Second review (independent reviewer, 2026-11-27)

Commit `06ebd27965dd868f5ace54c722c84e94d3009033`, diff `main...06ebd27` (main = `6010923`). Verdict: **FAIL** (P0 0, P1 1, P2 3, P3 3 new or still open). No fix applied (the spawn prompt allows only this section and the screenshots).

### Earlier findings after the fix

| ID | State |
|----|-------|
| F1 | Fixed for parallel streams (both new tests pass). The merge also takes finished streams: see S3. |
| F2 | The two reported cases are fixed. The fix caused S1. |
| F3 | `ux-evaluate` run below; incomplete: see S2. |
| F4 | Fixed (`placed > 0 && moved == placed`), by reading. |
| F5 | FR-118 now says "activity". Two comments and one FR-118 sentence still say "newest call": see S5. |
| F6 | Open, unchanged. |
| F7 | Open, and slower: debug build, 30,000 records in 300 streams, one poll: one type 2.0 s to 2.4 s, 8 types 5.0 s to 7.7-8.0 s (`35a94f4` to `06ebd27`). P3. |
| F8 | Fixed. |

The page fix (`LiveView.jsx` `seen`, `WorkflowView.jsx` `newestSeen`) showed no defect.

### P1

**S1. The time at a node no longer restarts when an agent moves to a step another stream was on before.** Confidence 100 (reproduced on both commits; a regression of the fix). `rust/crates/core/src/live.rs:1700-1720` (`stage_since`, `call_since`), used at `:1759-1766`. Both take the earliest start over every stream now at that step, including finished streams and streams from before the session left the step. AC 5 and FR-118 ask for the first time at the node.
- easy-kit (`SessionStage`): sub-agent `reviewer` runs `code-review` at :01; main runs `tdd` at :03; `Explore` reads at :04 (step 3); main runs `code-review` at :40; `Explore` reads at :50. `Explore` is now on step 4 with `first_ts` **:04**. At `35a94f4`: **:40**.
- plain, no Skill call (`SessionCall`): sub-agent `worker` edits at :01; main runs `git status` at :03; `helper` makes an MCP call at :04 (ship); main edits at :40; `helper` calls at :50. `helper` is on change with `first_ts` **:04**. At `35a94f4`: **:40**.
- Action: count a stream only if its stage (or matching call) is newer than the newest one at another step among the same streams. This uses stream state only, so replay order does not matter. Add both cases to `live_placement.rs`, live and warm replay.

### P2

**S2. `ux-evaluate` is incomplete.** Confidence 100. The "Choose an account for agent runs" dialog (not part of this diff) opened over every screenshot and hides the middle of the page. The reviewer did not retake them after the 90-call step-limit hook said to stop and report. Action: retake with *Not now* clicked first.

**S3. A new agent takes the stage and start time of a finished agent of the same type.** Confidence 100 (reproduced). `live.rs:1682-1697`, `:1700-1706`, `:1735-1747`.
- `general-purpose` #1 runs `code-review` at 23:05 and ends; main runs `tdd` at 23:30; `general-purpose` #2 makes an Edit at 00:00:05. The row shows **Stage 4**, since 23:05, while the session is on Stage 3. At `35a94f4`: Stage 3, since 00:00:05.
- `backend-developer` #1 edits at 21:00; #2 edits at 00:00:05. The 5-second-old agent shows about **3 h**. At `35a94f4`: 00:00:05.
- One row for each type follows AC 1, so what a finished stream may still decide is a choice. Action: decide it with S1 (for example, merge only streams whose `last_ts` is within the 5-minute window of the row's newest record), and test it.

**S4. The guide's verification command skips almost all placement tests.** Confidence 100. `tasks/TASK_GUIDE_T113.md:46`: `cargo test -p easy-personal-core live` filters by test name, and ran 1 of the 14 tests in `live_placement.rs`. The AC 1-5 tests run only with `--test live_placement` or a full run. Action: add `--test live_placement --test live_parity`.

### P3

| ID | File:line | Finding and failure scenario | Conf. | Action |
|----|-----------|------------------------------|-------|--------|
| S5 | `web/src/WorkflowView.jsx:8`, `:55`; `web/src/WorkflowView.test.jsx:132`, `:163`; `PRD.md:218` | Old wording: working and the time end follow the newest record or live event, but the text says "newest call" and two test names say "feed row". | 100 | reword |
| F6 | `rust/crates/core/src/live.rs` | still open | 100 | as before |
| F7 | `rust/crates/core/src/live.rs:1750-1768` | still open, slower (table above) | 100 | with S1, compute the per-session values once, not once for each row |

`tasks/TASK_REVIEW_T113.md` § Evidence also names 11 placement tests (now 14) and screenshots of the old branch in a deleted folder: refresh at close-out.

### Security review (Risk Medium)

No confirmed finding and no `needs_validation` lead. The fix adds no server output; the new page map holds agent type names and times in memory. The first review's rejected leads still apply. The leak gate was not rerun on `06ebd27` (AC 7 rests on the run recorded above).

### ux-evaluate (Workflow tab)

No `### 4. UX Acceptance Criteria` section in the guide: `no UX criteria — baseline checks only`, plus the guide's "No visual change" line as row U1. Real binaries of `06ebd27` and main served from temp folders with invented transcripts. Files are under `tasks/evidence-T113/`.

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|------------|--------------|-------|---------|------------|--------|
| U1 | guide, No visual change | default, panel, plain | 375 / 1280 | not checked: dialog covers part of the page | main-default-375.png, branch-default-375.png, main-panel4-1280.png, branch-panel4-1280.png, main-plain-1280.png, branch-plain-1280.png | Visible parts match (nodes, highlight, `project · agent · time` rows). Placement differs as intended: main shows "Stage 4 · 4 working", the branch Stage 3 "2 working" and Stage 4 "2 working". `app.css` has no diff. |
| B-a | baseline | default | 375 / 1280 | not checked: dialog is the prominent element | branch-default-375.png, branch-default-1280.png | covered |
| B-b | baseline | default, error | 375 / 1280 | pass | branch-default-375.png, branch-error-1280.png | title, intro, then picker or error line read in order |
| B-c | baseline | default | 375 / 1280 | not checked: graph partly covered | branch-default-375.png, branch-default-1280.png | covered |
| B-d | baseline | default | 375 | pass | branch-default-375.png | measured in the page: no `main.workflow` button under 44x44 |
| B-e | baseline | default | 375 / 1280 | not checked: contrast dimmed by the dialog | branch-default-375.png | measured 16 px content, 14 px node sub-lines and gate text |
| B-f | baseline | empty, error, dropped | 375 / 1280 | fail (older) | branch-error-1280.png, branch-dropped-1280.png, branch-empty-375.png | error and dropped lines have no action button or next step; this markup is not changed. The 375 error line is hidden by the dialog. |
| B-g | baseline | picker, node tap | 375 / 1280 | pass | branch-panel3-375.png, branch-panel3-1280.png, branch-plain-375.png | tap opens the panel; the picker changes the flow |
| B-h | baseline | default, plain | 375 | pass | branch-default-375.png, branch-plain-375.png | one column, measured scrollWidth 375; the top chip strip fades at the edge as on main |
| B-i | baseline | default | 375 / 1280 | pass | branch-default-1280.png, branch-panel4-375.png | one green accent, same button style and corners |

Also saved and opened: `branch-error-375.png`, `branch-dropped-375.png`, `branch-empty-1280.png`, `branch-panel4-375.png`, `branch-panel3-1280.png`, `main-panel4-375.png`, `main-plain-375.png`.

ux-evaluate: 5 pass, 1 fail (older), 4 not checked, 0 not checkable. Overall: fail

Live panel text on the branch (read from the page): Stage 3 = `backend-developer · 8m`, `frontend-developer · 1m`; Stage 4 = `main session · 0s`, `qa-expert · 0s` (AC 8 holds in the running app).

### Checks run by this reviewer

On copies of `06ebd27` in the session scratchpad, temp `HOME`, refusing `claude` stub, no ignored test run. The guide's command was not run as one line.
- `cargo test -p easy-personal-core --no-fail-fast`: 585 passed, 1 failed, 15 ignored. The failure (`workspaces_parity::edge_store_python_values`) refuses a target folder under the temp folder: sandbox, not this diff.
- `cargo test -p easy-personal-rs`, filtered to `live_feed`, `alerts`, `server`, `api`, `api_tests`: 114 passed, 0 failed. The full app suite was **not** completed: `agent_run` tests hung with the sandbox temp path and the reviewer stopped its own run.
- `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings`: clean (`window` feature not run).
- `web`: `npm test` 50 files, 1685 passed; `npm run build` built; `check_static.py` ok.
- Entry points `GET /api/live` and the Workflow tab: reached in the running binary.
- Not run: leak gate, `lane_check.py`, startup-reads check of the implementers.
- The step-limit hook (90 calls for T113) refused one `Read` (`main-default-1280.png`); that file was removed and is not cited. All servers and browsers the reviewer started have exited.

---

## Third review (independent reviewer, 2026-11-27)

Commit `0d757b1bbb0d9346ffdc723f9c710409a7a13cb3`, diff `main...0d757b1`; newest fix `06ebd27..0d757b1`. Verdict: **FAIL** (P0 0, P1 1, P2 1, P3 2). **T1 must be fixed before merge**; T2 has the same root and should be fixed with it. No code changed.

### P1

**T1. The time at a node restarts on each new call while another stream stands on another node (F2 is back; new in this fix).** Confidence 100 (reproduced). `rust/crates/core/src/live.rs:1817-1824` (`at_node_since`: when `entered < left` it returns the stream's *newest* evidence, which moves with every call), used at `:1770-1779`. AC 5 and FR-118: "from the first call of that agent at that node". This is not one of the accepted limits of decision 13; only the code comment at `:1815-1816` names it.

| Case (probe) | The row stays on one node since | `first_ts` at `06ebd27` | `first_ts` at `0d757b1` |
|---|---|---|---|
| plain, two `helper`s: `a` Edit :01, `b` Read :20, `a` Edit :30, :40, :50 | :30 (Change) | :01, :01, :01 | **:30, :40, :50** |
| easy-kit, two `general-purpose`: `a` `tdd` :01, `b` `code-review` :10, `a` `tdd` :20, :30, :40 | :20 (Stage 3) | :01, :01, :01 | **:20, :30, :40** |
| easy-kit, `Explore` on the session stage; `worker` ran `code-review` :10; main runs `tdd` :20, :30, :40 (`Explore` stays active) | :20 (Stage 3) | too old | **:20, :30, :40** |
| plain, agent with no matching call; `worker` Read :10; main Edit :20, :30, :40 (the agent stays active) | :20 (Change) | too old | **:20, :30, :40** |

- In the last two rows the other stream needs no parallel twin: a finished agent of another name is always the current stream of its name, so the restart goes on for as long as the session is listed. This is the ordinary kit session (a main session and a few sub-agents).
- The page shows "0s" or a few seconds for an agent that has been at the node for minutes. Each restart also moves `state_version` and sends one more snapshot (probe 1: one for each Edit).
- `a_row_that_comes_back_to_a_node_starts_its_time_again` (`rust/crates/core/tests/live_placement.rs:651`) passes because it stops at the first call after the return.
- Action: keep the row's start while its step on the home flow does not change (for example carried in `Session.placed`), or keep enough per stream to take the first evidence after `left`. A warm replay reads file by file, so test live against restart. Add a second and third same-node call to the return test, and one case for each of the session fallbacks.

### P2

**T2. The time goes back to before the row left, once the stream on the other node stops counting (S1, later).** Confidence 100 (reproduced). `live.rs:1796-1823`: `left` is built from the current streams only, so it is forgotten when that stream drops out, and the older stream's `entered` counts again.
- `helper` `a` Edit :01; `helper` `b` Read :20 (row on Understand), result :21; `a` Edit :30 (row on Change, since **:30**); `helper` `c` starts :40, so `b` no longer counts: the row stays on Change and says since **:01**. The 5-minute limit drops `b` the same way.
- Action: the same state as T1 closes it. Test: this sequence.

### P3

| ID | File:line | Finding and failure scenario | Conf. | Action |
|----|-----------|------------------------------|-------|--------|
| T3 | `live.rs:1807-1808` | The 5-minute limit of decision 13 has no test: with `&& s.last_ts >= horizon` removed, `live_placement` passes 16 of 16. (Removing the open-call rule fails 3 tests.) | 100 | one test with a sibling quiet for more than 5 minutes |
| T4 | `web/src/app.css` (unchanged) | `ux-evaluate` B-c, B-f, B-h fail on screen parts this diff did not change (table below). | 100 | follow-up task; not a merge blocker |

Accepted limits of decision 13 were not counted. F6 and F7 stay open (decision 15). Earlier findings: S2 closed by the run below; S3 fixed for the reported cases (test passes); S4 fixed; S5 fixed (by reading); S1 fixed for the reported cases, see T1 and T2.

### Security review (new diff only, Risk Medium)

No confirmed finding and no `needs_validation` lead. The diff adds no output field, input source or route; it compares times already held in memory, and an unparsable time gives an empty horizon, not a panic. The extra recompute on each record is F7.

### ux-evaluate (Workflow tab)

No `### 4. UX Acceptance Criteria` section in the guide: `no UX criteria — baseline checks only`, plus the guide's "No visual change" line as row U1. Real binaries and page builds of `0d757b1` and `main`, invented transcripts, the account dialog closed with *Not now*. Files in `tasks/evidence-T113/` (the old images are overwritten); all 20 were opened.

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|------------|--------------|-------|---------|------------|--------|
| U1 | guide, No visual change | default, panel, plain | 375 / 1280 | pass | main-default-375.png, branch-default-375.png, main-default-1280.png, branch-default-1280.png, main-panel4-375.png, branch-panel4-375.png, main-panel4-1280.png, branch-panel4-1280.png, main-plain-375.png, branch-plain-375.png, main-plain-1280.png, branch-plain-1280.png | Same nodes, gates, highlight style and `project · agent · time` rows. Placement differs as intended: main "Stage 4 · 4 working", branch Stage 3 "2 working" and Stage 4 "2 working". Plain looks the same. |
| B-a | baseline | default | 375 / 1280 | pass | branch-default-375.png, branch-default-1280.png | flow picker and highlighted steps in view and most prominent |
| B-b | baseline | default | 375 / 1280 | pass | branch-default-375.png, branch-default-1280.png | title, intro, picker, graph in one order |
| B-c | baseline | default | 375 / 1280 | fail (older) | branch-default-375.png, branch-default-1280.png, main-default-375.png, main-default-1280.png | gate pills overlap the step cards at 375; at 1280 three pills are stacked in the middle column with almost no gap |
| B-d | baseline | default | 375 | pass | branch-default-375.png | measured in the page: no `main.workflow` button under 44x44 at 375 |
| B-e | baseline | default | 375 / 1280 | pass | branch-default-375.png, branch-default-1280.png | measured 16 px content; secondary node lines and gate text 14 px; readable on the dark ground |
| B-f | baseline | empty, error, dropped | 375 / 1280 | fail (older) | branch-empty-375.png, branch-empty-1280.png, branch-error-375.png, branch-error-1280.png, branch-dropped-375.png, branch-dropped-1280.png | the error and dropped lines give no next step or action button; empty shows "0 live" and idle steps only |
| B-g | baseline | node tap, picker | 375 / 1280 | pass | branch-panel3-375.png, branch-panel3-1280.png, branch-panel4-375.png, branch-panel4-1280.png, branch-plain-375.png | a tap opens the panel; the picker changes the flow |
| B-h | baseline | default | 375 | fail (older) | branch-default-375.png, main-default-375.png | one column, scrollWidth 375, but a gate's last line is cut by the next card and another ends in "the…" |
| B-i | baseline | default | 375 / 1280 | pass | branch-default-1280.png, branch-plain-375.png | one green accent, one button style and corner radius |

ux-evaluate: 7 pass, 3 fail (older), 0 not checked, 0 not checkable. Overall: fail (older debt only; nothing caused by this diff)

Panel text read from the running branch page (AC 8 holds): Stage 3 = `backend-developer · 8m`, `frontend-developer · 1m`; Stage 4 = `main session · 0s`, `qa-expert · 0s`. No page exception.

### Checks run by this reviewer

Copies of `0d757b1` in the session scratchpad, temp `HOME`, refusing `claude` stub, no ignored test run; the guide's command was run in parts.
- `cargo test -p easy-personal-core workflow`: 12 passed. `... live` (name filter): 11 passed. `--test live_placement`: 16 passed; `--test live_parity`: 15 passed.
- `cargo test -p easy-personal-rs --bin easy-personal-rs`, filtered to `live_feed`, `alerts`, `server`, `api`, `api_tests`: 114 passed, 0 failed. The rest of the app suite was not run.
- `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings`: clean (`window` feature not run).
- `web`: `npm test` 50 files, 1685 passed; `npm run build` built; `scripts/check_static.py`: ok.
- Not run: the full workspace suite, the leak gate, `lane_check.py`.
- T1 to T3 come from throwaway probe tests and two temporary mutations in the scratch copy, since removed. All servers and browsers started here have exited.

---

## Fourth review (independent reviewer, 2026-11-27)

Commit `666f5941ef61320b6ef17349f1cb6361c8517ac5`, diff `main...666f594`; this pass: `git diff 0d757b1..666f594 -- rust`. Verdict: **FAIL** (P0 0, P1 1, P2 2, P3 2). No code changed.

Earlier findings: T1 fixed (the four cases of the third review's table keep their start; plain and easy-kit probes). T2 fixed for the reported sequence (variant in R4). T3 has a test (by reading, it needs the 5-minute limit). F6 and F7 stay open.

### P1

**R1. The time at a node restarts when the thing that places the row changes but the node does not.** Confidence 100 (reproduced; the same output at `0d757b1`, so this diff did not add it and did not close it). `rust/crates/core/src/live.rs:1794-1804`: `first_ts` is dated by the current cause only. `Why::Type` dates from the first record, `Why::SessionStage` from the session's stays; once the agent makes its own Skill call, `Why::OwnStage` counts only that stream's Skill calls (`stage_stay`), so all earlier time at the same step is dropped. FR-118: "from the first call of that agent at that node". Not one of the limits of decision 13.

| Exact input (one session; times are mm:ss) | Row stays on | `first_ts` |
|---|---|---|
| main Skill `tdd` 00:00; `backend-developer` Read 00:01, Edit 05:00, Skill `tdd` 10:00 | Stage 3 | 00:01, 00:01, then **10:00** |
| main Skill `code-review` 00:01; `general-purpose` Read 00:05, Read 03:20, Skill `code-review` 08:00 | Stage 4 | 00:05, 00:05, then **08:00** |
| main Read 00:01; `general-purpose` Skill `code-review` 00:05; main Read 03:20, Skill `security-review` 08:00 | main session, Stage 4 | 00:05, 00:05, then **08:00** |

- These are ordinary kit sessions: an implementer or reviewer reads first and then calls its skill. The panel time drops from minutes to "0s", and one more `state_version` move and snapshot are sent.
- Action: when the new own stage is the same node the row already stood on through its type or the session's stage, keep the earlier start (from stream state, so that a warm replay agrees). Add the three cases to `live_placement.rs`, live and restart.

### P2

**R2. Live tail and warm replay differ when a sub-agent's type arrives after its first call (new in this diff).** Confidence 100 (reproduced; AC 5, and the guide's edge case "Sub-agent before its `agentType` arrives"). `live.rs:1703-1704` stores each call's node as computed under the name the stream has at that moment (`sub-agent` before the meta file is found). `0d757b1` compared old and new call under the same name. Input: no session stage; `Bash git log` at 00:01 with no `agent-z.meta.json`; the meta file (`Explore`) appears; `Read` at 03:20. Live: Understand since **03:20**. Restart: Understand since **00:01**. At `0d757b1` both say 00:01. It needs a late meta file, an `Explore` or `Plan` type (the types that change a call's node) and no session stage, so it is not rated P1. Action: do not let a node computed under `sub-agent` split a stay after the type is known (test live and restart), or record it as an accepted limit.

**R3. No test covers the time of the two session fallbacks.** Confidence 100 (mutation). With `Why::SessionStage` made to ignore `stage_since` and `Why::SessionCall` made to look at the row's own current streams only, `live_placement` passes 18 of 18. The third review asked for one case for each fallback; the new test covers plain `OwnCall` only (it has no easy-kit case either). Action: add them with R1's tests.

### P3

| ID | File:line | Finding and failure scenario | Conf. | Action |
|----|-----------|------------------------------|-------|--------|
| R4 | `live.rs:931-947`, `:1804` | A row can come back to a node with no new call, and then `at_node_since` finds nothing and the time falls back to the first record. Three parallel `helper`s: `a` Edit 00:01 (call still open); `b` Read 00:20 and its result (row on Understand since 00:20); `c` writes text 00:40, so `b` stops counting: row on Change since **00:01**. Needs three overlapping streams of one name. | 100 | none needed now, or record it |
| R5 | `live.rs:924` | `Stay::at` keeps one time string for every matching call while the stream stays on one node and is never trimmed; before this diff a stream kept two strings. It is dropped only with the session. Small at normal counts (roughly under 1 MB for 10,000 calls, estimated, not measured). | 75 | none needed now |

### Security review (new diff only, Risk Medium)

No confirmed finding and no `needs_validation` lead. The diff adds no route, output field or input source; the new list holds record times already held per stream, in memory only. Its growth (R5) needs a writer who already owns the transcript folder: no boundary crossed. No new indexing or unwrap that input can make panic (`at.get(partition_point(..))`).

### Checks run by this reviewer

A `git archive` copy of `666f594` in the session scratchpad, temp `HOME`, refusing `claude` stub, no ignored test run.
- `cargo test -p easy-personal-core workflow`: 12 passed. `... live` (name filter): 11 passed. `--test live_placement`: 18 passed; `--test live_parity`: 15 passed.
- `cargo fmt --check`: clean. `cargo clippy -p easy-personal-core --all-targets -- -D warnings`: finished with no warning shown.
- Random probe, 1500 sessions of one record per poll: 0 cases of a row or stage change without exactly one `state_version` move, or of a move without a change. Live and restart gave the same rows in every run whose session `stage` agreed; the 21 runs where the FR-083 session stage itself depended on file order (a rule this diff does not change) were not compared.
- R1, R2 and R4 come from throwaway probe tests (R1 and R2 also run with `0d757b1`'s `live.rs`), R3 from a temporary mutation; all in the scratch copy.
- Not run: the app crate's tests, the web tests and build, `check_static.py`, the leak gate, `lane_check.py` (no app or web file in this pass's Rust diff).
