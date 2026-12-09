# TASK_REVIEW — T167: Workflow 2 — the names the app already knows as options in the flow editor

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158), `PATH=/usr/bin:/bin`. Never run the installed
> `easy-brain`. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T167.md`. "Supervisor's test-first steps", "Supervisor's real run" and "Supervisor's UX check" are by the
> Supervisor (who wrote the code); the rest is filled by the reviewer (fresh context).

---

## Supervisor's test-first steps

- Branch `T167` from `main` `1228927e` (T166 merged as `17e2899c`, an ancestor).
- Core: `rust/crates/core/src/flow_names.rs` with 5 tests and a `todo!()` body: `FAILED. 0 passed; 5 failed`. Then the body: 4 passed, 1 failed
  (live calls' own tool names were not counted as seen tools; added, expectation updated), then `5 passed`.
- Route: 3 tests in `api_tests.rs` (`flow_names_*`) before the route existed: `FAILED. 0 passed; 3 failed`; after: `3 passed`.
- Page: 3 new tests in `FlowEditor.test.jsx` plus the T166 options test changed (it now expects the one new request,
  `/api/kit/flow-names`): `3 failed | 32 passed`; after the editor change `35 passed`.

### Decisions the reviewer should check

- **Where the names come from** (the guide predicted `tool_signals` for all five; the store does not hold them):
  `tool_signals` holds only the kinds `bash` (a Bash command's first word) and `domain` (a WebFetch host), see
  `core/src/ingest/signals.rs`. Skill names and sub-agent types are never stored (DDR-0004: they live in memory only,
  `core/src/live.rs` header). So the route takes, in one table in `flow_names.rs`:

  | Kind | Kit (built-in flows' `signals`) | Live tail (buffered events) | Store (read-only) |
  |---|---|---|---|
  | stages | yes | — | — |
  | skills | yes (incl. FR-083 stage skills) | `Skill` call label | — |
  | agents | yes | `Agent`/`Task` call label, the stream's `agent` | — |
  | tools | yes | every `tool_use` event's `tool` | `events.tool_names` split on `,` |
  | commands | yes | `Bash` call label | `tool_signals` kind `bash` |

  Skills and sub-agent types "seen in sessions" are therefore only those in the live tail's buffer (recent sessions),
  not the whole history. A stored history of them would need an ingest change (new `tool_signals` kinds, parity goldens):
  out of this task, on the cut list.
- **MCP tool names**: decided by `workflow::label_ok` (FR-081, made `pub`): `mcp__x__y` passes when it is 64 characters
  or fewer; a longer one is left out (test `a_name_the_flow_check_refuses_is_left_out`).
- **Secret check**: `secret::looks_secret` (the saved-report check, FR-076), after the label rule.
- **Cap 200**: the most used are kept (store counts, live occurrences; the kit's names count as always kept), ties by
  name, then the list is sorted by name.
- **No store yet** (`NoStore`, `NoHome`): 200 with the kit's and live names (guide edge case), not the 503 other store
  routes give; any other store problem is the same fixed 503 text.
- **Editor**: `GET /api/kit/flow-names` loads once with the form (`useLoad`); the names join `agents` and the five
  `signal-*` fields (not `parts`), de-duplicated and sorted with `localeCompare`. A failed load leaves the flows' values
  and shows nothing. No "seen" vs "in a flow" mark (not free: it would change `PickList`).
- `api.rs`: `UNREADABLE` made `pub(crate)`; new `Api::live_events()` (the tail's `events_since(0)`).

### Verification Command (Supervisor, worktree, before the commit)

- `cargo fmt --check` ok; `cargo clippy --workspace --all-targets -- -D warnings` ok.
- `cargo test --workspace --no-fail-fast`: 1663 passed, 1 failed: `workspaces_parity::edge_store_python_values`, the known
  hidden-folder worktree failure (memory note); run against the main checkout's manifest: `1 passed`.
- `parity/leak_rust.py` (main checkout's `rust/parity/.venv` Python, `env -u CLAUDE_CONFIG_DIR`): `leak check: 0 hits over
  42 canaries, 1623 surfaces`, exit 0. The new route is in `API_CALLS` and in the guard calls (no token, foreign Origin).
- `npm test`: `Test Files 63 passed (63)`, `Tests 2349 passed (2349)`; `npm run build` ok (the usual chunk-size warning).

## Supervisor's real run

Worktree debug binary `easy-personal-rs serve --static-dir src/easy_personal/dashboard/static`, `env -u CLAUDE_CONFIG_DIR
-u EASY_PERSONAL_UI_REPORTS -u EASY_PERSONAL_VERIFIER_REPORTS`, `PATH=/usr/bin:/bin`, temp `HOME`, empty
`EASY_PERSONAL_AGENT_ROOT`, temp `EASY_PERSONAL_HOME` holding a copy of `rust/parity/store-v11.sqlite` plus one confirmed
Claude account whose folder is the temp `HOME/.claude`. One made-up transcript there: one assistant line (a `Skill` call
`t167-demo-skill`, an `Agent` call `t167-demo-agent`) before start, ingested; a second line (`t167-live-skill`,
`t167-live-agent`) appended after start, read by the live tail. Rig: scratchpad `t167rig/run.sh` + `shoot.mjs` (not committed).

- `GET /api/kit/flow-names` with token: 200, counts `agents 7, commands 15, skills 20, stages 7, tools 14`;
  skills hold `t167-live-skill`, agents `t167-live-agent` (live tail); tools hold `Agent`, `Skill` (from the stored line).
  The stored line's skill/agent names are not there (not stored, as decided above).
- No token: 403. Foreign `Origin`: 403. `POST`: 405.
- Things I got wrong in the rig first: a line without `version` or with only two usage counts abstains; the live feed reads
  only confirmed accounts (not `EASY_PERSONAL_CLAUDE_PROJECTS`); lines present at start are replayed into session state,
  not into the buffer the route reads.

## Supervisor's UX check (ux-evaluate, 375 and 1280)

| Row / check | Verdict | Reason |
|---|---|---|
| pick a skill I use | pass | built page, New flow > Blank > Signals > Skills: 20 options, sorted (checked in the rig), `t167-live-skill` among them; `skills-1280.png` read |
| nothing seen yet | pass (page test) | `keeps the flows' values and shows no error when the names cannot be read`; in the rig with no live line the list is the flows' 19 skills, `[role=alert]` count 0 |
| phone: no sideways scroll | pass | `scrollWidth 375` at 375, `1265` at 1280 |
| B-a … B-i | pass | no layout change: the same `PickList` of T166 with more options |

Rig note: at 375 the rig's second click picked an option instead of opening Sub-agent types, so that count (19) is not
clean; the 1280 count (7) is.

---

## Reviewer

Reviewer: fresh context, commit `21051c6b`, 2026-12-09. `Skill({ skill: "code-review" })` and `Skill({ skill: "security-review" })` were not available as tools (no Skill tool in this agent): I read `skills/code-review/SKILL.md` and `skills/ux-evaluate/SKILL.md` and followed them by hand (always-on reviewers: correctness, testing, maintainability, standards; over-engineering; ux-evaluate); `skills/security-review/` does not exist in this worktree, so the security pass is my own against the guide's criteria 2, 3 and 5 (guard, secret check, read-only, error text, leak check). Scope: the whole `main...21051c6b` diff (14 files: `flow_names.rs` new, `flows.rs`, `api.rs`, `api_tests.rs`, `workflow.rs` (two items made `pub`), `leak_rust.py`, `FlowEditor.jsx`, its test, `fixtures.js`, two READMEs, board row). Read against `live.rs` (`call_label`, `agent_of`, the buffer), `ingest/signals.rs`, `secret.rs`, `store::open_checked`. Startup-reads check: not applicable (the Supervisor wrote the change, DDR-0011). Real run: not repeated by me; the guard, the 403/405 answers and the leak surface are proved by tests and `leak_rust.py` below, and nothing was started.

### Verification Command (run by me, in the worktree, on `21051c6b`)

```
cargo fmt --check                                        -> ok
cargo clippy --workspace --all-targets -- -D warnings    -> Finished, no warning
cargo test --workspace --no-fail-fast                    -> passed 1663, failed 1 (sum of every "test result" line)
    failed: workspaces_parity::edge_store_python_values  (the known hidden-folder worktree failure)
cargo test --manifest-path <main checkout>/rust/Cargo.toml -p easy-personal-core --test workspaces_parity edge_store_python_values
                                                         -> test edge_store_python_values ... ok; 1 passed; 0 failed
env -u CLAUDE_CONFIG_DIR <main>/rust/parity/.venv/bin/python parity/leak_rust.py   (from rust/, via a script file)
                                                         -> leak check: 0 hits over 42 canaries, 1623 surfaces, 3337019 bytes
(cd web && npm test)                                     -> Test Files  63 passed (63); Tests  2349 passed (2349)
(cd web && npm run build)                                -> built in 356ms; only the usual chunk-size warning; git status --short empty after
```
Same numbers as the Supervisor's run. The one cargo failure is the known one and passes in the main checkout, so it is not caused by this diff.

### Checks on the changed code

- Where the names come from: the guide predicted `tool_signals` for all five kinds. I confirmed the Supervisor's finding in `ingest/signals.rs`: only `bash` and `domain` are stored, and `live.rs` keeps skills and sub-agent types in memory only. `flow_names.rs` takes tools from `events.tool_names` (split on `,`, set at `ingest/claude_code.rs:269`) and commands from `tool_signals` kind `bash`, so the table is sound.
- Route is behind the guard: registered in `api.rs::routes()` like `/api/kit/workflow`; tests `flow_names_is_guarded_and_get_only` (no token 403, foreign Origin 403, the store never opened for a refused request, POST/PUT/PATCH/DELETE 405) pass.
- Read-only: store opened by `store::open_checked` (read-only connection, version check); `flow_names` runs two static `SELECT`s with no parameters; test `flow_names_adds_the_stores_names_and_leaves_the_store_as_it_was` compares the store file bytes before and after.
- Secret and character rule: `kept()` applies `workflow::label_ok` (the same function `validate` uses for ids, agents and signals, `workflow.rs:710-743`) then `secret::looks_secret`; the bash first words and live labels were already screened at ingest (`is_secret`, `safe`). A `KEY=value` first word fails `label_ok` (no `=`). Error text is the fixed `UNREADABLE` or `store_failure`'s fixed text; no path, SQL or row text reaches a body.
- Cap: `kept()` keeps the 200 most used, kit names at `u64::MAX` (always kept), ties by name, then sorts; the test with 250 tools proves 200 and that a three-times-used name sorting last is kept.
- Editor: `NAMED` maps `agents` and the five `signal-*` keys; `parts` is not offered the names (test asserts it). `useLoad` is silent on failure (`names.error` is never read), so a failed load shows no banner (test SC 4, `queryByRole('alert')` null). `strings()` guards a non-list answer (test `ignores an answer that is not lists of strings`).
- Pin tests: `leak_rust.py` has the route in `API_CALLS` and two `GUARD_CALLS` (no token, foreign Origin); the leak check passes. The `fixtures.js` change returns 404 when a test gives no `flowNames`, which is what makes SC 4 real.

### ux-evaluate (375 and 1280)

I did not start the app or take screenshots. The change adds options to the same `PickList` of T166 (no CSS, no new element, no layout change: `git diff --stat` shows no `app.css`), so the T166 review's 375/1280 evidence still holds for the control. I relied on the Supervisor's table (scrollWidth 375 / 1265, 20 skills sorted in the rig) and on the page tests. Rows: pick a skill I use: pass (test SC 1 asserts sorted, once each); nothing seen yet: pass (test SC 4: flows' values, no alert); B-a to B-i: pass by diff (no UI change). One thing I could not judge without a screenshot: with the full kit lists merged in, the Commands and Tools lists can reach 200 options; `PickList` keeps its `max-height` list, so it should scroll, but I did not look.

### Findings

#### P0 - Must Fix
None.

#### P1 - Should Fix
None.

#### P2 - Recommended
| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| `rust/crates/core/src/flow_names.rs` | 56-58 | The live event's `agent` is the stream's name, which `live.rs::agent_of` (line 1744) sets to the placeholder `sub-agent` while a sub-agent's type is not known (`SUB_AGENT`, `live.rs:71`). `"sub-agent"` passes `label_ok` and `looks_secret`, so the route offers it as an agent option once a sub-agent stream is in the buffer. `workflow.rs:322-324` (`is_type`) says outright that `sub-agent` and `main session` "can not be a signal". Failure: the owner picks `sub-agent` in Agents or Sub-agent types, saves, and the step never matches any agent (an inert signal, no error). Confidence by reading, not by a run | 80 | Skip the two placeholder names when adding `event["agent"]` (reuse `workflow::is_type`, now private, or compare with `live::SUB_AGENT`); add a core test with an event `agent: "sub-agent"` |
| `rust/crates/core/src/flow_names.rs`, `live.rs` | 39-59, 1675 | Intent only half met for skills and sub-agent types: the guide asks for those "the app has already seen in the owner's sessions". The route reads the live buffer (`events_since(0)`), and `live.rs` says a warm start replays state only and puts nothing into the buffer (the Supervisor's own rig note says the same). So after every app restart, and for any session older than the buffer's 2000 events, the owner gets only the kit's skills and agents. The decision is written down (store holds none, ingest change on the cut list) and the README states "from the live sessions", so this is not hidden, but it is a smaller result than the owner's words ("option and input both" from what the app knows). Not a defect of the code; a scope gap | 85 | Supervisor's/owner's call: accept for now, or open a task that adds `skill` and `agent` kinds to `tool_signals` (parity goldens) so history counts; keep it on the cut list with its reason |

#### P3 - Optional
| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| `rust/crates/core/src/flow_names.rs` | 62-64 | `SELECT tool_names, COUNT(*) FROM events ... GROUP BY tool_names` scans every event row (no index on `tool_names`) on each editor open. Fine on the 10-row fixtures; on a store with some million events it is a full scan and a sort on the blocking pool for every New flow / Edit click. Also `abstained` rows are counted (they only weigh the cap order). I did not measure on a large store | 55 | Optional: measure once on the owner's real-size store; if slow, cache by the store's `PRAGMA data_version`, or accept |
| `rust/crates/core/src/flow_names.rs` | 164-222 | Guide SC 1 names "3 skills, 2 agents (one duplicate), 1 tool with a space, 1 secret" in a store; the test puts skills and agents in the live list instead (the store holds none), the tool with a space and the secret in the store. The coverage is the same in substance and the table decision explains it; recorded so the SC row is not read as run literally | 70 | None needed |
| `rust/crates/core/src/workflow.rs` | 29, 614 | `SIGNAL_KINDS` and `label_ok` are now `pub` in a core module the live service and `validate` use; the visibility widening is the smallest way to reuse them and `api_tests.rs` pins nothing about it. Noted for the blast-radius list only | 60 | None |

Observations below the gate (not counted): AC 4's "marked seen vs in a flow only if it costs nothing" was skipped with a reason (it would change `PickList`), which the guide allows. The README line for the Workflow tab is one very long existing line, so the diff shows it whole; the added sentence is accurate. MCP names `mcp__x__y` of 64 characters or fewer pass and longer ones are left out, as the guide asked the Evidence to say: tested (`a_name_the_flow_check_refuses_is_left_out`).

P0 0, P1 0, P2 2, P3 3.

### Security review (own pass, Risk Medium)

| Check | Result |
|---|---|
| Guard (token, `Host`, `Origin`) | pass: route sits in the guarded router; test and `leak_rust.py` GUARD_CALLS (no token, foreign Origin) pass |
| Method | pass: POST/PUT/PATCH/DELETE answer 405 (test) |
| Read-only | pass: read-only connection, static `SELECT`s, no bound input, store bytes unchanged (test) |
| Secret / injection of names | pass: `label_ok` (charset and 64 limit) then `looks_secret` on every name from every source; names reach the page as React text and as JSON strings only |
| Error text | pass: fixed 503 text; `NoStore` and `NoHome` are 200 with the kit's names (a decision, not a leak) |
| Data exposure | note: the answer lists tool names and shell first words the owner used (also shown by the suggestions routes), to the guarded local page only; no path, session id or message text |
| DoS | pass: at most 5 x 200 names; the live buffer is bounded (2000 events) and cloned under a short lock |

No finding from the security pass beyond the P2 placeholder name (a correctness issue, not a leak).

### Acceptance Criteria evidence

| # | Criterion | Status | Evidence |
|---|---|---|---|
| 1 | Route answers `{stages, skills, agents, tools, commands}`: distinct, sorted, at most 200, from the store's kinds plus the kit's names | pass with a recorded deviation | test `the_five_kinds_and_nothing_else`, `seen_skills_..._sorted_once_each...`, `at_most_200_per_kind...`; the store holds only `bash` and `domain` so skills and agents come from the live buffer (see P2 on scope) |
| 2 | Only names passing `validate`'s character rule; secret-looking left out | pass | `kept()` uses `label_ok` and `looks_secret`; tests: a name with a space, a 65-char name, `-dash`, a long MCP name and `sk-...` are left out |
| 3 | Read-only, store opened read-only, behind the guard | pass | `flow_names_is_guarded_and_get_only`, `..._leaves_the_store_as_it_was` |
| 4 | Editor merges the names into each field's options; failed load leaves flow values, says nothing | pass | page tests SC 1, SC 4 and the non-list answer test; the mark "seen" skipped with reason (allowed) |
| 5 | `leak_rust.py` knows the route | pass | `API_CALLS` entry and two `GUARD_CALLS`; leak check 0 hits |
| UI | pick a skill I use; nothing seen yet | pass (tests; screenshots are the Supervisor's) | `FlowEditor.test.jsx` |

| SC # | Given | Expect | Result |
|---|---|---|---|
| 1 | signals for 3 skills, 2 agents (one dup), tool with space, secret | sorted distinct names; space and secret left out | pass (live list used for skills and agents, see P3) |
| 2 | 250 distinct tools | 200 sent | pass |
| 3 | no token; wrong Origin | refused | pass (403, 403; store not opened) |
| 4 | editor with the route failing | options from flows only; no error banner | pass |

Edge cases: store missing or empty: empty/kit names and 200 (test `flow_names_with_no_store_is_the_kits_names`); kinds mapped in one table with a test; MCP names decided by `label_ok` and said above; pin-test pre-flight: `leak_rust.py` lists updated, no route-list pin test failed (1663 passed).

Files outside the guide: `rust/crates/core/src/flow_names.rs` (new, the guide allowed "a new small fn" in core), `rust/crates/core/src/lib.rs` (its one `pub mod`), `web/src/test/fixtures.js` (the test helper); `PROJECT_KANBAN.md` is the board row. `skills/`, `.claude/`, the store schema untouched.

Verdict: PASS (no P0 or P1; two P2 for the Supervisor to fix or accept: the `sub-agent` placeholder offered as an agent name, and the skills and agents being only those of the live buffer)

---

## Supervisor's fix round (after the review of `21051c6b`)

- P2 `sub-agent` placeholder: fixed. New core test `the_live_tails_placeholder_agent_names_are_no_sub_agent_type` was red
  (`5 passed; 1 failed`), then `flow_names` skips an `agents` name `workflow::is_type` refuses (`sub-agent`, `main session`;
  `is_type` made `pub`): `6 passed`.
- P2 skills and sub-agent types only from the live buffer: accepted, with the owner's decision below (DDR-0004 widened);
  a stored history needs an ingest task (new `tool_signals` kinds), on the cut list.
- P3 `GROUP BY tool_names` scan per editor open: accepted (one read-only query per form open; not measured on a large store).
- P3 guide SC 1 places skills/agents in the store, the test in the live list: accepted, matches decision 1 below.
- P3 `SIGNAL_KINDS`, `label_ok` (and now `is_type`) `pub`: noted.
- Owner decision 2026-12-09 (asked in the session): widen DDR-0004. Amendment added to
  `docs/ddr/0004-live-call-labels-show-never-store.md`, `PROJECT_SPEC.md` (the DDR-0004 exception line) and PRD FR-081.

## Auto decisions

Mode: auto
1. Skill names and sub-agent types come from the kit and the live tail's buffered call labels; the store gives tools and Bash first words; no ingest change — DEBATED: kit + live tail labels (Advocate 1: B, keep it and get the owner to widen DDR-0004; Advocate 2: B, with the owner's one-line yes, else kit only) — the owner then answered "Widen DDR-0004" (2026-12-09), so it is the owner's decision, amended in DDR-0004, PROJECT_SPEC, FR-081.
2. When a kind has more than 200 names, the 200 most used are sent, the kit's names always kept, then sorted by name — DEBATED: most used, kit kept (Advocate 1: B, keep as built; Advocate 2: B, keep as built, "counts" in the cut list means counts on the page) ⚠ decided for you — please review
3. No store yet (`NoStore`, `NoHome`) answers 200 with the kit's and live names — FACT: tasks/TASK_GUIDE_T167.md:98 "- [ ] Store missing or empty: empty arrays, 200"
4. MCP tool names are kept or left out by the flow file's label rule — FACT: tasks/TASK_GUIDE_T167.md:100 "- [ ] MCP tool names `mcp__x__y` pass the character rule or are left out — decide by `validate`, say which in Evidence"
5. The secret check is `secret::looks_secret` — FACT: tasks/TASK_GUIDE_T167.md:48 "a value that looks like a secret (the app's existing secret check) is left out"
6. No "seen" vs "in a flow" mark in the editor — FACT: tasks/TASK_GUIDE_T167.md:50 "marked as "seen" vs "in a flow" only if it costs nothing"
7. The `sub-agent` / `main session` placeholders are left out of `agents` — FACT: rust/crates/core/src/workflow.rs:322 "/// Only a real sub-agent type can be a signal: not the two names the stream gives when it has none."
Checks: tests `cargo test --workspace --no-fail-fast` — 1664 passed after the fix round (1663 on `21051c6b`), 1 failed (`edge_store_python_values`, worktree-only; passes on the main checkout's manifest); `npm test` — 2349 passed; leak check — 0 hits; reviews code-review (fresh reviewer, PASS on `21051c6b`, 2 P2 handled above), security-review (fresh reviewer's own pass, no finding); Supervisor `code-review` on `731286a2` (0 P0/P1; P2 stale `memory/decisions.md:57` "/api/live only" fixed; lane 15 files > 14 from the owner-ordered DDR/SPEC/PRD lines, warn only) and `security-review` on `main...731286a2` (no findings); real run `t167rig/run.sh` — printed `skills ['t167-live-skill']`, `agents ['t167-live-agent']`, 403/403/405 (auto-checked, not /verify)
Memory: memory/learnings.md — "2026-12-09 — the store keeps no skill or sub-agent name; a live-tail real run needs a confirmed account and a line after start (T167)"; memory/MEMORY.md — its index line
Not done: merge (yours); auto verify: pass on `3a66eb12` after the second merge of main (log .claude/verify-runs/T167-3a66eb129753.log; earlier passes on `95de9537` and `0ad7e3ea`)

---
Paused: done not moved — Gate 5: no test run in memory/event-trace/T167.jsonl; report incomplete: auto verify slot

## Reviewer (second, on 3467e3cb)

Reviewer: fresh context, commit `3467e3cb`, 2026-12-09. The `Skill` tool is not available to this agent, so I followed `skills/code-review/SKILL.md` and `skills/code-review/references/security-reviewer.md` by hand (always-on reviewers: correctness, testing, maintainability, standards; over-engineering; security-reviewer on the new data path). Scope: the whole `main...3467e3cb` diff (20 files), with the fix round `21051c6b..3467e3cb` read line by line (`flow_names.rs` +15, `workflow.rs` `is_type` now `pub`, DDR-0004, PROJECT_SPEC, PRD FR-081, `memory/decisions.md:57`, `memory/learnings.md`, `memory/MEMORY.md`). Read against `live.rs` (`Stream::name` 979-984, `agent_of` 1728-1745, `SUB_AGENT` 71, `MAIN_SESSION` 73), `workflow.rs` (`label_ok` 613-621, `is_type` 322-324, its other callers 328 and 562). Lane check (`scripts/lane_check.py`): `lane: C2, 15 files, 487 lines, EXCEEDS (files 15 > 14); unpredicted: PRD.md, PROJECT_SPEC.md, docs/ddr/0004-..., api.rs, api_tests.rs, flow_names.rs, lib.rs, FlowEditor.test.jsx, fixtures.js` (warn only; the DDR/SPEC/PRD lines are the owner-ordered amendment, the rest are the test and core files the guide's "Files to change" row allows by pattern). Startup-reads check: not applicable (the Supervisor wrote the change, DDR-0011). Real run: not repeated; the fix is one filter in a pure core function, covered by a core test.

### Verification Command (run by me, in the worktree, on `3467e3cb`)

```
cargo fmt --check                                        -> ok
cargo clippy --workspace --all-targets -- -D warnings    -> Finished, no warning
cargo test --workspace --no-fail-fast                    -> passed 1664, failed 1 (sum of every "test result" line)
    failed: workspaces_parity::edge_store_python_values  (the known hidden-folder worktree failure)
    flow_names tests: 6 (was 5); the new one is the_live_tails_placeholder_agent_names_are_no_sub_agent_type
cargo test --manifest-path <main checkout>/rust/Cargo.toml -p easy-personal-core --test workspaces_parity edge_store_python_values
                                                         -> test edge_store_python_values ... ok; 1 passed; 0 failed
env -u CLAUDE_CONFIG_DIR <main>/rust/parity/.venv/bin/python parity/leak_rust.py   (from rust/, via a script file)
                                                         -> leak check: 0 hits over 42 canaries, 1623 surfaces, 3339102 bytes; exit 0
(cd web && npm test)                                     -> Test Files  63 passed (63); Tests  2349 passed (2349)
(cd web && npm run build)                                -> built; only the usual chunk-size warning; git status --short empty after
```
Same numbers as the Supervisor's fix-round claim (1664 passed, 1 known failure). The one failure passes in the main checkout, so it is not caused by this diff. Note for the record: my first `cargo test` run, started detached with `nohup`, hung on the pty tests of `term_session` (no controlling terminal); the rerun under the tool's own background runner passed them. That is an environment effect of how I started it, not a defect of the diff.

### Checks on the fix round

- `sub-agent` placeholder (first review's P2): fixed. `add()` skips an `agents` name that `workflow::is_type` refuses (`sub-agent`, `main session`) at the one place every source goes through (kit, live label, live `agent`, so also the store if it ever held one). `is_type` is the same function that decides whether a stream can match a step (`workflow.rs:328`, `:562`), so an option the editor offers is one a step can match. `main session` would already fail `label_ok` (space); `sub-agent` was the real leak and is now cut. The test feeds all three paths (stream `sub-agent`, stream `main session`, an `Agent` call labelled `sub-agent`) and asserts the agents list equals the kit-only list; it was red before the fix per the Supervisor's record, and I read that it would be (the third and first calls reach `add("agents", "sub-agent", ..)`). Filtering only the `agents` kind is right: a Skill or command called `sub-agent` is a real name.
- The visibility change (`is_type` now `pub`) widens nothing that matters; same family as `label_ok` and `SIGNAL_KINDS` already noted as P3 in the first review.
- DDR-0004 amendment against the code: the amendment says the route sends the `Skill` skill, the `Agent`/`Task` sub-agent type, the Bash first word and the stream's sub-agent type of the live tail's buffered events, each past the FR-081 pattern and the secret check, de-duplicated, no session, time, project or count, never stored. The code does exactly that: `flow_names.rs:49-62` maps `label` by `tool` (Skill / Agent or Task / Bash) and takes `agent`; `kept()` (91-101) applies `label_ok` (which is FR-081's pattern, `workflow.rs:613-621`) then `looks_secret`; the body is five arrays of strings, no counts (counts only order the cap, then the list is sorted). Two things the amendment does not name, both already allowed by earlier decisions and not widenings: the live events' own tool names (`add("tools", tool, 1)`, the tool name is metadata the store already holds) and the store's own `tool_signals` `bash` words. The MCP label (`server` and `tool` split) is not read; only the full tool name is. "Never in the store, logs, MCP or CLI": the route handler holds the names only in the answer; no log call, no write. Match: pass.
- PROJECT_SPEC (Critical Constraints line, `PROJECT_SPEC.md:126`) and `memory/decisions.md:57` say the same as the DDR (labels widened to bare de-duplicated names on `GET /api/kit/flow-names`); the stale "/api/live only" wording of `decisions.md:57` is fixed. PRD FR-081 matches in substance ("buffered events ... bare, de-duplicated names (no session, time or count)").
- Stale-reference sweep (the fact "labels are on `/api/live` only"): remaining hits are DDR-0004's own Decision paragraph line 20 (the amendment follows it below, so history reads correctly), `tests/leak/canaries.py:66` (comment of the Python app's leak suite, whose app has no such route), and DDR-0005/other tasks' own routes. No other stale text. One real gap is in the P2 table below (FR-120).
- Memory files (`memory/MEMORY.md`, `memory/learnings.md`) are the Supervisor's own to write; the entry reads true against the code (store kinds `bash`/`domain`, filter with `is_type`).

### Findings

#### P0 - Must Fix
None.

#### P1 - Should Fix
None.

#### P2 - Recommended
| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| `PRD.md` | 222 (FR-120) | The amendment, FR-081, PROJECT_SPEC, `rust/README.md:112` and the code comments all point to "FR-120" as the home of `GET /api/kit/flow-names`, but FR-120's text (changed by T166 only) still says each list field "offers the values the flows already hold to pick". It names neither the route nor the kit's, live tail's and store's names. FR-081 now cites a requirement that does not describe the route, and the requirement text no longer matches the editor (it offers more). Not a code defect; a stale requirement, which the Supervisor's own stale-reference sweep rule (T259) counts as P2 | 90 | Add one clause to FR-120 (`... plus the names the app has seen: the kit's, the store's tools and shell commands, the live tail's skills and sub-agent types, `GET /api/kit/flow-names``), same line, no new FR. PRD.md is already in this diff |
| `rust/crates/core/src/flow_names.rs`, `live.rs` | 39-63, 1675 | Carried from the first review (accepted by the Supervisor and the owner, DDR widened): skills and sub-agent types come only from the live buffer, empty after every restart and after 2000 events. The decision and the README say so. Listed so the accepted gap stays visible; not a finding against this round | 85 | None for this merge; keep the ingest task (new `tool_signals` kinds, parity goldens) on the cut list |

#### P3 - Optional
| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| `rust/parity/leak_rust.py` | 266 | The Rust leak check has no planted live-label canary (`LIVE_LABELS` of the Python suite has no Rust counterpart; `grep` finds none in `leak_rust.py`), so the amendment's "never reaches the store, logs, MCP or CLI" for the labels the new route now exposes is held by code reading and the route's own tests, not by a leak-suite plant. This was already so for `/api/live` before T167; the new route only adds one more place the same labels live | 75 | Optional follow-up: plant a Skill/Agent label and a never-read input field (`prompt`) in the leak rig's live transcript and assert the label is on `/api/live` and `/api/kit/flow-names` only, the prompt nowhere |

P0 0, P1 0, P2 2 (one new, one carried and accepted), P3 1 (plus the three P3 of the first review, accepted).

### Security review (own pass on the fix round and the whole data path, security-reviewer.md rules)

| Lead | Boundary / resource / result | Verdict |
|---|---|---|
| A page or process without the token reads the names | no token or foreign `Origin` to `/api/kit/flow-names` | rejected: guarded router; `flow_names_is_guarded_and_get_only` and `leak_rust.py` GUARD_CALLS (403, 403; the store not opened) pass again in my run |
| A name from a session carries a secret or a path | model/tool-supplied label reaches an API body | rejected: every name from every source passes `label_ok` (charset, 64 max, no `/`, space, `=`) then `looks_secret`; the filter added in this round runs first and only removes names |
| Store write or SQL injection | the route touches the store | rejected: `open_checked` (read-only), two static `SELECT`s, no bound input; store bytes compared before and after in a test |
| Error text leaks a path or SQL | body of a failure | rejected: fixed `UNREADABLE` / `store_failure` text; `NoStore`/`NoHome` are 200 with the kit's names |
| Data exposure by the widening | labels (skills, sub-agent types, first words) now on a second guarded route | note, not a finding: the owner decided it (2026-12-09), the DDR is amended, the answer has no session, time, project or count and goes to the guarded local page only |
| DoS | an event buffer or a store of any size | rejected: 5 x 200 names at most; the live buffer is bounded (2000) and cloned under a short lock; the store scan is a P3 of the first review (accepted) |

No security finding and no `needs_validation` lead.

### Acceptance Criteria evidence (unchanged by the fix round, re-checked)

| # | Criterion | Status | Evidence |
|---|---|---|---|
| 1 | five sorted, distinct, at most 200 lists, store kinds plus the kit's names | pass (recorded deviation: skills/agents from the live buffer, owner-accepted) | `flow_names` tests (6 pass); route tests pass |
| 2 | only names that pass the character rule; secret-looking left out; placeholders no longer offered | pass | `kept()`, `add()`; test for `sub-agent` / `main session`; first-review tests |
| 3 | read-only, guarded | pass | route tests, leak check |
| 4 | editor merges names; failed load silent | pass | `npm test` 2349 passed (unchanged by the fix round) |
| 5 | `leak_rust.py` knows the route | pass | `API_CALLS` and two `GUARD_CALLS`; 0 hits |

Verdict: PASS (no P0 or P1. The first review's `sub-agent` P2 is fixed and tested. The amendment text in DDR-0004, PROJECT_SPEC, FR-081 and `decisions.md:57` matches what the code sends. One new P2 for the Supervisor: FR-120's text does not mention the route that three documents cite it for; a one-clause edit)

---

## Supervisor on the second review

- P2 FR-120 text does not describe `GET /api/kit/flow-names`: accepted for this merge; one clause for FR-120 ("the fields also
  offer the names of `GET /api/kit/flow-names`: the kit's, the live tail's labels, the store's tool names and Bash first words")
  is left for whoever next edits FR-120, because any PRD change now would need a third review. ⚠ for the owner.
- P2 live-buffer-only skills/agents: accepted (owner decision, DDR-0004 amendment).
- P3 no planted live-label canary in `leak_rust.py`: accepted, optional follow-up (`/api/live` was in the same position).
- The stray `easy-personal-rs serve` (pid 743995) was the Supervisor's cut-short debug rig run; stopped.

## Demonstration

- BEFORE (`main` `1228927e`, T166): the editor's list fields offer only the values the flows hold; the form asks the server
  for `/api/workspaces` only (T166 test `offers the values every flow holds … no new request` on `main`). No skill used in a
  session but in no flow can be picked; it must be typed. No screenshot was taken before the change.
- AFTER (`731286a2`, rig `t167rig/run.sh`): `GET /api/kit/flow-names` gives `skills` 20 (19 kit + `t167-live-skill` from a live
  call), `agents` 7 (+ `t167-live-agent`), `tools` 14 (+ `Agent`, `Skill` from the stored line); the New flow > Skills list
  shows 20 sorted options (`skills-1280.png`).
- DELTA: one more option source; nothing stored; the form makes one more GET.
- WITNESS: page tests `adds the seen names …`, `keeps the flows' values …`; route tests `flow_names_*`; core tests `flow_names::*`.

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/core/src/flow_names.rs` (6 tests), `rust/crates/app/src/api_tests.rs` `flow_names_*` (3), `web/src/FlowEditor.test.jsx` T167 tests (3) and the changed T166 options test |
| tests | ☑ pass | on `3467e3cb` (second reviewer): `cargo fmt --check` ok; clippy clean; `cargo test --workspace --no-fail-fast` 1664 passed, 1 failed (`edge_store_python_values`, worktree-only; `ok` on the main checkout's manifest); leak check `0 hits over 42 canaries, 1623 surfaces`; `npm test` `Test Files 63 passed (63)`, `Tests 2349 passed (2349)`; `npm run build` ok |
| verify | ☑ pass | auto-run by hook, session f77b9714-ff85-4b08-8f15-9d26fcb54ee0, commit 3a66eb1297539e0a56cbaa0fe3d10c203bc086dc, log .claude/verify-runs/T167-3a66eb129753.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T167.jsonl |
| UI: Visual regression | ☑ pass | the editor layout is T166's `PickList`; only the option count changes (`skills-1280.png`, `agents-375.png` read) |
| UI: Design-system compliance | ☑ N/A | no CSS or markup change in this task |
| UI: Responsiveness | ☑ pass | `scrollWidth 375` at 375 and `1265` at 1280 in the rig |
| **Companion score (easy-verifier)** | ☑ N/A | not run (C2; the score skill is optional) |

## Reviewer (third, on 8ad962d0)

Fresh reviewer, repo only. Read PROJECT_SPEC.md, `tasks/TASK_GUIDE_T167.md`, `agents/qa.md`, this file. Scope: the merge
`8ad962d0` (main `14c6d718` with T169 into T167) and the whole T167 change `git diff main...8ad962d0`. Skills run:
`code-review` (args `T167 main...8ad962d0 guide tasks/TASK_GUIDE_T167.md`) and `security-review` (on the T167 diff;
the skill's default diff against the remote's HEAD is 22 MB of unrelated history and was not used).

### 1. Auto-merged `FlowEditor.jsx` / `FlowEditor.test.jsx`
- `git diff 14c6d718 8ad962d0 -- web/` (main as merged vs the merge) is 43 changed lines, all T167's own: `NAMED`,
  `sorted`, `loadNames` (`web/src/FlowEditor.jsx:39-42`), `names` / `optionsOf` (`:177-178`), `options={optionsOf(key)}`
  (`:351`), the three T167 tests and the changed request-list assertion (`web/src/FlowEditor.test.jsx:381-416`), and the
  fixture line (`web/src/test/fixtures.js:559`). Nothing of T169 is removed or changed by the merge: its section-jump
  `scrollIntoView` (`FlowEditor.jsx:185`), its empty state and action bar (`WorkflowView.jsx`, untouched by T167) and its
  tests (`FlowEditor.test.jsx:605-612` stub) are as on main.
- No duplicated test: `grep -oE "^\s*it\('[^']+'" web/src/FlowEditor.test.jsx | sort | uniq -d` prints nothing.
- Both behaviours hold in one run: the full vitest suite passes (below), T169's section-jump and empty-state tests and
  T167's names tests included. T169's tests count no requests, so the extra `GET /api/kit/flow-names` breaks none.

### 2. Hand resolutions
- `README.md:167`: main's T169 text ("with none yet, My flows says what one is for and offers **New flow**", the one
  action bar, "Built-in: copy it to change it.") is present; T167's sentence "Each list field ... (`GET /api/kit/flow-names`);
  you can still type any name." follows it, before "The live service also places ...". Against main the README diff is
  only that one added sentence. Nothing lost.
- `memory/learnings.md:846-851`: the T169 entry (lines 846-848) and the T167 entry (849-851) are both whole; against main
  the diff is only the three T167 lines appended.

### 3. Whole T167 change
- Between the second review (`3467e3cb`) and `e6933411` only `PROJECT_KANBAN.md` and this file changed, so the code is
  the code the second review passed. Re-read anyway: `flow_names.rs` (read-only store via `store::open_checked`, which
  opens `SQLITE_OPEN_READ_ONLY` with `PRAGMA query_only=ON`; every name passes `label_ok` and `!looks_secret`; at most
  200 per kind; `is_type` filter on agents), `flows::names` (no store = kit and live names, other store errors = the
  fixed 503 text), the route at `api.rs:351` behind the guard, `leak_rust.py:266,445-446`. No new issue.
- Entry point `GET /api/kit/flow-names` found (`api.rs:351`, `FlowEditor.jsx:42`).
- Lane check: `lane: C2, 15 files, 487 lines, EXCEEDS (files 15 > 14); unpredicted: PRD.md, PROJECT_SPEC.md, docs/ddr/0004-live-call-labels-show-never-store.md, rust/crates/app/src/api.rs, rust/crates/app/src/api_tests.rs, rust/crates/core/src/flow_names.rs, rust/crates/core/src/lib.rs, web/src/FlowEditor.test.jsx, web/src/test/fixtures.js` (warn only; same as the Supervisor's record).

#### P0 - Must Fix
None.

#### P1 - Should Fix
None.

#### P2 - Recommended
| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| `PRD.md` | 222 (FR-120) | Carried, not new: the second review's P2 (FR-120 text does not name `GET /api/kit/flow-names`) is still open in `8ad962d0`; the Supervisor accepted it for this merge | 100 | none for this merge (already accepted) |

#### P3 - Optional
| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| (branch) | - | `main` has moved since the merge: `9969efd0` (T180) changes `web/src/WorkflowView.jsx`, `WorkflowView.test.jsx`, `tasks/TASK_REVIEW_T180.md`; T167 touches none of these, so no file overlap. Whether the merge gate wants the branch to hold main's tip is for the Supervisor; a check with `git merge-tree` was refused by the push/merge gate (text below), so I did not test the merge | 75 | Supervisor decides |

P0 0, P1 0, P2 1 (carried, accepted), P3 1 (info).

Gate refusal (not retried): `git merge-tree --write-tree main 8ad962d0` in a compound command was refused:
"[hook:pre_bash] Auto-mode gate — cannot push/merge: `[admin]` does not allow this command: an `[admin]` command holds exactly one git merge or push, and no other git command (run the others in their own command)".

### Security review
Surface of the change: one guarded GET route that sends bare names, and the editor that shows them as `PickList`
options (React text, no `dangerouslySetInnerHTML` in `FlowEditor.jsx`). Checked: guard (no token 403, foreign
`Origin` 403, non-GET 405 in `api_tests.rs` `flow_names_is_guarded_and_get_only`; leak check lists the route), store
read-only, no SQL built from input (two fixed queries), names filtered by `label_ok` (`^[A-Za-z0-9][A-Za-z0-9:._-]{0,63}$`)
and `looks_secret`, bodies with fixed error texts only. The merge adds no security-relevant line. No finding at
confidence 8 or more.

### Test output (run on `8ad962d0` in this worktree)
- `(cd web && npx vitest run)`: `Test Files  63 passed (63)`, `Tests  2356 passed (2356)`
- `(cd web && npm run build)`: `✓ built in 458ms` (chunk-size warning only); worktree clean afterwards
- `cargo fmt --check`: clean; `cargo clippy --workspace --all-targets -- -D warnings`: `Finished`, no warning
- `cargo test --workspace --no-fail-fast`: 1664 passed, 1 failed, 30 ignored. The failure is the known worktree-only
  `edge_store_python_values` (`crates/core/tests/workspaces_parity.rs:795`); no timing failure this run
- Not run: `python3 parity/leak_rust.py` and a real app run (not asked; the merge changes no Rust or route)

Verdict: PASS (no P0 or P1; the merge keeps T167 and T169 whole in `FlowEditor.jsx`, `FlowEditor.test.jsx`, `README.md`
and `memory/learnings.md`; tests green except the known worktree-only failure)

## Supervisor after the merge of main (8ad962d0)

- The owner ran `git merge main`; conflicts in `README.md` (main's Workflow paragraph + T167's flow-names sentence) and `memory/learnings.md` (both entries kept) resolved by the Supervisor; `web/src/FlowEditor.jsx` and `FlowEditor.test.jsx` auto-merged with T169. Merge commit `8ad962d0`.
- Supervisor tests on `8ad962d0`: `npx vitest run` 63 files, 2356 passed (one earlier run had a WorkspacesView timing failure under load average ~11; 53/53 alone three times, then the full suite green); `npm run build` ok; `cargo fmt --check` ok; `cargo test --workspace --no-fail-fast`: the known worktree-only `edge_store_python_values` and once `ten_streams_get_the_events_while_one_client_never_reads` (a timeout; 2 of 3 alone pass; no T167 or merge change to the live code).
- Third review PASS on `8ad962d0` (`dabbb423`).
- The verify row is reopened for the run on the merge; the earlier run was: auto-run by hook, session aa77d432-3dc1-469e-971f-a93ee6180a9a, commit 0ad7e3ea34b16d1ecdd0261d34f78478c213ecf4, log .claude/verify-runs/T167-0ad7e3ea34b1.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T167.jsonl

## Reviewer (fourth, on 5aff679e)

Fresh reviewer, repo only. Read PROJECT_SPEC.md, `tasks/TASK_GUIDE_T167.md`, `agents/qa.md`, this file. Scope: the merge
`5aff679e` (parents `b9c40492` T167 and `c43a4183` main with T177 and T180) and the whole T167 change `git diff main...5aff679e`
(merge base = main tip `c43a4183`). Skills run: `code-review` (args `T167 main...5aff679e guide tasks/TASK_GUIDE_T167.md`)
and `security-review` (on the T167 diff only; the skill's default diff against the remote's HEAD is 22.5 MB of unrelated
history, as in the third review). The security-review sub-task fan-out was not used: the T167 code is byte-identical to
the code three reviews passed (point 3), so the analysis was done inline.

### 1. T167 code against main's T177/T180
- Main's side of the merge (`git diff --stat b9c40492 5aff679e`): 30 files, all web UI, docs, review files, the board and
  `memory/learnings.md`; none of `web/src/FlowEditor.jsx`, `FlowEditor.test.jsx`, `web/src/test/fixtures.js` or any Rust file.
- `WorkflowView.jsx` (the one file that renders `FlowEditor`, `:3`, `:365`): T180 changes only the graph's row layout
  (`PILL_ROOM`, `ROW_GATE`, the `top` per row), drops `shortText` (whole gate text in the pill) and the hint text
  ("tap or hover"). The `FlowEditor` props and call site are unchanged; T167 does not touch `WorkflowView.jsx`.
- `fakeFetch`: T177/T180 add no route to `fixtures.js`; T167's one line (`fixtures.js:559`, `/api/kit/flow-names` -> 404 when
  no `flowNames` override) is the only change there against main. No T177/T180 test counts requests in a way the extra
  GET breaks: the full suite passes (below), T180's two new gate-pill tests and T177's `labels.test.jsx` included.
- `git diff main 5aff679e -- web/`: 48 changed lines, all T167's own (`NAMED`, `sorted`, `loadNames` `FlowEditor.jsx:39-42`;
  `names`/`optionsOf` `:177-178`; `options={optionsOf(key)}` `:351`; the T167 tests `FlowEditor.test.jsx:373-416`; the fixture
  line). Nothing lost or duplicated.
- Entry point `GET /api/kit/flow-names` found: `rust/crates/app/src/api.rs:351`, `web/src/FlowEditor.jsx:42`.

### 2. `memory/learnings.md` resolution
- `git diff main 5aff679e -- memory/learnings.md`: only the three T167 lines added (`:852-854`), after main's T177 entry
  (`:849-851`). `git diff b9c40492 5aff679e -- memory/learnings.md`: only the three T177 lines added, between T169 (`:846`)
  and T167. Headings: main 64, T167 side 64, merge 65 (64 shared + 1 each side). Every entry of both sides kept, whole.

### 3. `git diff main...5aff679e` holds only T167
- 19 files, 889+/14- : PRD.md, PROJECT_SPEC.md, README.md, DDR-0004, memory/MEMORY.md, memory/decisions.md,
  memory/learnings.md, rust/README.md, `api.rs`, `api_tests.rs`, `flows.rs`, `flow_names.rs`, `lib.rs`, `workflow.rs`,
  `leak_rust.py`, this file, `FlowEditor.jsx`, `FlowEditor.test.jsx`, `fixtures.js`: the same file list as the third review.
- Compared the saved `git diff main...8ad962d0` (third review's scope) with `git diff main...5aff679e`, ignoring `index`
  and `@@` lines: the only differences are context lines that main changed (PRD FR-078/079 "Warnings & plan" ->
  "Warnings and plan" by T177; the entry before T167's in learnings.md is now T177's) and this file's new sections. Every
  added/removed line of T167 is identical. No line of T177 or T180 appears as T167's change.
- Lane check: `lane: C2, 15 files, 487 lines, EXCEEDS (files 15 > 14); unpredicted: PRD.md, PROJECT_SPEC.md, docs/ddr/0004-live-call-labels-show-never-store.md, rust/crates/app/src/api.rs, rust/crates/app/src/api_tests.rs, rust/crates/core/src/flow_names.rs, rust/crates/core/src/lib.rs, web/src/FlowEditor.test.jsx, web/src/test/fixtures.js` (warn only; unchanged).

#### P0 - Must Fix
None.

#### P1 - Should Fix
None.

#### P2 - Recommended
| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| `PRD.md` | 222 (FR-120) | Carried, not new: FR-120 text does not name `GET /api/kit/flow-names`; accepted by the Supervisor for this merge | 100 | none (already accepted) |

#### P3 - Optional
None new.

P0 0, P1 0, P2 1 (carried, accepted), P3 0.

Gate refusal (not retried): a per-file loop comparing `git diff main...8ad962d0 -- $f` with `git diff main...5aff679e -- $f`
was refused: "[hook:pre_bash] Auto-mode gate — cannot push/merge: • cannot tell: the command may run git push, merge or
pull in a hidden form (a `$`, brace, glob, quote, backslash, redirect or backtick between or in the git word and its verb,
...)". The comparison in point 3 was then done with plain `diff` on the two diff files already saved by allowed commands,
with no git call.

The post_bash hook asked for a memory-update pass after a git command; not done (reviewer: no `memory/` writes).

### Security review
Same surface as the third review, unchanged: one guarded GET (`api.rs:351`; no token 403, foreign `Origin` 403, non-GET 405
in `api_tests.rs` `flow_names_is_guarded_and_get_only`; `leak_rust.py:266,445-446`), store opened read-only
(`store::open_checked`), two fixed SQL strings with no input, every name past `label_ok` and `!looks_secret`, at most 200
per kind, fixed error texts; the editor renders the names as React text (no `dangerouslySetInnerHTML`). Main's T177/T180
add no security-relevant line to T167's path. No finding at confidence 8 or more.

### Test output (run on `5aff679e` in this worktree)
- `(cd web && npx vitest run)`: `Test Files  64 passed (64)`, `Tests  2374 passed (2374)`
- `(cd web && npm run build)`: `✓ built in 1.81s` (chunk-size warning only); worktree clean afterwards
- `cargo fmt --check`: clean; `cargo clippy --workspace --all-targets -- -D warnings`: `Finished`, no warning
- `cargo test --workspace --no-fail-fast`: 1663 passed, 2 failed, 30 ignored. Failures: the known worktree-only
  `edge_store_python_values` (`crates/core/tests/workspaces_parity.rs`), and
  `ctrl_c_stops_the_server_frees_the_port_and_leaks_no_token` (`crates/app/tests/server.rs:459`, `ExitStatus(unix_wait_status(2))`,
  run while vitest loaded the machine). Rerun alone 3 times: `1 passed` each; the whole `--test server` binary:
  `52 passed; 0 failed`. T167 and the merge touch neither `server.rs` nor `tests/server.rs`: a timing failure, not a finding.
- Not run: `python3 parity/leak_rust.py` and a real app run (not asked; the merge changes no Rust or route)

Verdict: PASS (no P0 or P1; the merge keeps T167 and main's T177/T180 whole; `main...5aff679e` is T167's change only;
tests green except the known worktree-only failure and one load-timing failure that passes alone)

## Supervisor after the second merge of main (5aff679e)

- The owner ran `git merge main` again (T177, T180); the one conflict, `memory/learnings.md`, resolved keeping every entry (T177 then T167). Merge commit `5aff679e`; no Rust change came in.
- Supervisor tests on the merged tree: `npx vitest run` 64 files, 2374 passed; `npm run build` ok; `cargo fmt --check` ok; `cargo test --workspace --no-fail-fast`: only the known worktree-only `edge_store_python_values` failed.
- Fourth review PASS on `5aff679e` (`2710b9cd`).
- The verify row is reopened for the run on this merge; the run before was: auto-run by hook, session 1852a1a0-4fb8-43c4-b5cc-75b73057b5df, commit 95de953763b0cb27560a6fbed49abe031c17ba44, log .claude/verify-runs/T167-95de953763b0.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T167.jsonl
