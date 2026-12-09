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

> Filled by the fresh-context reviewer.
