# TASK_GUIDE — T167: Workflow 2 — the names the app already knows as options in the flow editor
**Date**: 2026-12-08
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/backend.md`, `agents/frontend.md`

> Track: extended — C2, a new read route and a UI change.
> Risk Medium: a new API answer built from the store and the kit (an API contract; names must pass the secret check).

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/backend.md`, `agents/frontend.md`, `memory/codebase-map.md` (C2), `tasks/TASK_GUIDE_T166.md`, `rust/crates/app/src/flows.rs`, `rust/crates/core/src/workflow.rs` (`stage_of`, `call_steps`, `validate`), `rust/crates/core/src/writer.rs` (what goes into `tool_signals`) and `rust/crates/app/src/api.rs` (route list, guard). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-08, via the brain: "should give user the option and input both". The brain: options "from the kit and the installed agents/skills/tools/commands the app already knows".

**Restated intent**:
> The pick-or-type control of T166 also offers the agents, skills, sub-agent types, tools and commands that the app has already seen in the owner's sessions and the kit's own stage and skill names, not only the values of existing flows.

**Out of scope**: scanning `~/.claude/agents`, `skills/` or plugin folders on disk (cut list); any write; a change of `flows.json`; usage counts on the page.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [x] Every criterion traces to it

---

## Dependencies & Reachability

**Depends on**: T166

**Entry point**: `GET /api/kit/flow-names` (name to confirm at Stage 3; or a `names` field of `GET /api/kit/workflow` if that is smaller), read by `FlowEditor`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | The route answers `{stages, skills, agents, tools, commands}`: arrays of distinct names, sorted, each at most 200, from `tool_signals` (the kinds the writer stores for these; confirm the kind names in `writer.rs`) plus the kit's built-in names from `workflow.rs` | intent |
| 2 | Only names that pass `workflow::validate`'s character rule are sent; a value that looks like a secret (the app's existing secret check) is left out | safety |
| 3 | Read-only: no write, store opened read-only as the other usage routes; behind the guard (token, `Host`, `Origin`) | safety |
| 4 | The editor merges these names into the options of each field (T166), marked as "seen" vs "in a flow" only if it costs nothing; a failed load leaves the flow values and says nothing breaks | intent |
| 5 | `leak_rust.py` knows the route (guard list) | safety |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | a store with signals for 3 skills, 2 agents (one duplicate), 1 tool with a space, 1 secret-looking value | sorted distinct names; the space and secret ones left out | core test |
| 2 | 250 distinct tools | 200 sent | core test |
| 3 | no token; wrong Origin | refused | route test |
| 4 | the editor with the route failing | options from flows only; no error banner | page test |

### Verification Command

```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py) && (cd web && npm test && npm run build)
```

### Evidence

> Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T167.md`.

---

## Demonstration

> See `tasks/TASK_REVIEW_T167.md`.

---

## UI / Design Acceptance Criteria

| User goal | Flow / state | Pass condition (observable) |
|---|---|---|
| pick a skill I use | open Skills in a new flow | skills seen in sessions are listed, sorted |
| nothing seen yet | a new install | the options are the flow values; no empty error |

## Approach

**Pattern reference**: the usage routes of `api.rs` (`serve`, read-only store), `suggestions.rs` (`SELECT value ... FROM tool_signals`), `flows.rs`.

**Vital slice**: one read route, one core query, the merge in the editor.
**Cut list**: names from disk folders (installed but never used); counts; per-repo names.

## Edge Case Checklist

- [ ] Store missing or empty: empty arrays, 200
- [ ] `tool_signals` kinds differ from the field names (map them in one table, with a test)
- [ ] MCP tool names `mcp__x__y` pass the character rule or are left out — decide by `validate`, say which in Evidence
- [ ] Pin-test pre-flight: route-list tests in `api_tests.rs`, `leak_rust.py` lists

## Files to Change (Predicted)

| File | Change |
|---|---|
| `rust/crates/core/src/workflow.rs` or a new small fn in `metrics.rs` | the names query |
| `rust/crates/app/src/flows.rs`, `api.rs`, `api_tests.rs` | the route and tests |
| `rust/parity/leak_rust.py` | the route |
| `web/src/FlowEditor.jsx`, `FlowEditor.test.jsx` | merge the names |
| `README.md`, `rust/README.md` | the route |

## Files Must NOT Touch

| File | Reason |
|---|---|
| store schema | read only |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Standing owner rule |

## Test Plan

Core, route and page tests first, red. Real run per the verify recipe (temp `HOME`, empty `EASY_PERSONAL_AGENT_ROOT`, temp `EASY_PERSONAL_HOME`, made-up transcript). Push nothing.

## Completion Checklist

- [ ] Implementation done, test first
- [ ] `code-review` and `security-review` run (Medium)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T167.md`
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
