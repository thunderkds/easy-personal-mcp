# TASK_GUIDE — T175: Repos add-ons — turn the easy-ui and easy-memory MCP servers on or off per repo
**Date**: 2026-12-08
**Complexity Level**: C2
**Risk Level**: High
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/backend.md`, `agents/frontend.md`

> Track: extended — Risk High (writes MCP config for other repos). Tag: `[ticket]`.
> **Hard limit: the app never writes any repo's `.claude/settings*.json` or `.claude/hooks/`.**
> Decisions D1–D2 answered by the owner via the brain, 2026-12-08 (see below).

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/backend.md`, `agents/frontend.md`, `memory/codebase-map.md` (C2), `rust/crates/core/src/sync.rs` and `rust/crates/app/src/claude_cli.rs` (the existing `claude mcp add-json|remove|get` argument lists and the per-account `CLAUDE_CONFIG_DIR`), `.claude/skills/companion-setup/SKILL.md` (what easy-ui and easy-memory need), `web/src/WorkspacesView.jsx`. Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-08, via the brain: "from the repos in the personall, allow user to choose the option to use the easy-ui, easy-memory mcp as side part". The brain: for each repo, optional add-ons the user can turn on or off (easy-ui and easy-memory MCP servers), each with a short description, its current state, and a confirm before anything is written. Hard limit: never write any repo `.claude/settings*.json` or `.claude/hooks/`. Turning one on may only write the repo's project MCP config (`.mcp.json`) or the user's own Claude config through the supported `claude mcp add` path; if enabling truly needs a settings change, the UI shows the exact step for the owner to do by hand.

**Restated intent**:
> On the Workspaces (repos) screen each repo has an "Add-ons" part listing easy-ui and easy-memory with a one-line description, their state (on / off / not installed / needs a step by hand) and an On/Off button. A click shows exactly what will be run and asks to confirm; the app then runs the supported `claude mcp add-json` / `remove` for that repo.

**Out of scope**: installing easy-ui or easy-memory (the screen links to their install steps when missing); other servers; any settings or hooks file.

### Decisions (owner, via the brain, 2026-12-08)

- **D1. Scope: project, per repo.** `claude mcp add-json <name> <json> --scope project` and `claude mcp remove <name> --scope project`, run with the repo as working folder: they write that repo's `.mcp.json` only. The UI says that Claude Code will ask the owner to approve the server once, by hand. **No user-scope or local-scope writes**; never `.claude/settings*.json` or `.claude/hooks/` (so never `enabledMcpjsonServers`).
- **D2. Account: not needed** for project scope. State is read from the repo's `.mcp.json` (read-only, or `claude mcp get` with the repo as working folder if that reads the same file without touching config).
- **D3. easy-ui (owner, 2026-12-08, this session): a fixed HTTP entry.** easy-ui is a Docker container, not a program. The entry is named `easy-ui` and is `{"type": "http", "url": "http://localhost:8765/mcp"}`, fixed in the app. "Not running" when nothing answers on `127.0.0.1:8765`, with the start step shown in words; On is still allowed.
- **D4. easy-memory (owner, 2026-12-08, this session): an `easy-memory` program.** The app looks for an executable `easy-memory` on `PATH`, then `~/.cargo/bin`, then `~/.local/bin` (as T144 does) and writes `{"type": "stdio", "command": <that path>, "args": ["serve"]}`. With none it is "not installed", and the step says to link the plugin's `bin/easy-memory` into `~/.local/bin`. Its notes are saved by hooks the app never writes; the screen says project scope adds only its tools.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [x] D1, D2 answered

---

## Dependencies & Reachability

**Depends on**: None

**Entry point**: Workspaces tab → a repo → Add-ons; `GET /api/repos/addons?repo=…`, `POST /api/repos/addons` (names to fix at Stage 3)

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | Only two fixed add-ons, `easy-ui` and `easy-memory`; their server JSON is built by the app from the installed program path (found as T144 finds programs), never from the page | safety |
| 2 | State per repo from that repo's `.mcp.json` (read-only; a missing or unreadable file is "off" or "cannot be read"); "not installed" when the program is missing; "on, waiting for your approval in Claude Code" is said as a note, since the approval lives in settings the app never reads or writes | owner: current state |
| 3 | On/Off runs exactly `claude mcp add-json <name> <json> --scope project` or `claude mcp remove <name> --scope project` with the repo as working folder, no shell, after the page's confirm that shows the command in words and says Claude Code will ask once for approval | owner: confirm, D1 |
| 4 | The server refuses any repo that is not a registered workspace repo, and any add-on name not in the two | safety |
| 5 | **No write of `.claude/settings*.json` or `.claude/hooks/` anywhere, and no user/local-scope write**: a test runs On/Off against a temp repo and a temp `HOME`/`CLAUDE_CONFIG_DIR` and checks that `.mcp.json` is the only file that changed | owner: hard limit, D1 |
| 6 | When an add-on needs a step the app may not do (the one-time approval in Claude Code, a missing program), the screen shows the exact step in words | owner |
| 7 | Guard and body rules on the write route; `leak_rust.py` knows it | safety |

## Evaluation & Acceptance

### Success Criteria

> At least: fake `claude` on `PATH` recording argument lists, working folder and `CLAUDE_CONFIG_DIR`; refused repo and name tests; the hard-limit test of criterion 5; a page test of confirm and state; a real run on a throwaway repo and a throwaway `CLAUDE_CONFIG_DIR` — never the owner's accounts or repos.

### Verification Command

```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py) && (cd web && npm test && npm run build)
```

### Evidence

> Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T175.md`.

---

## Demonstration

> See `tasks/TASK_REVIEW_T175.md`.

- **BEFORE** (from the base commit `b9c54268`, not captured live before the change — the Supervisor missed that step): the Workspaces cards have no Add-ons part, and `/api/repos/addons` is no route (the server's 404 fallback); adding easy-ui or easy-memory to a repo meant typing `claude mcp add` in that repo by hand.
- **AFTER**: see the Supervisor's real run in `tasks/TASK_REVIEW_T175.md`.

---

## UI / Design Acceptance Criteria

| User goal | Flow / state | Pass condition (observable) |
|---|---|---|
| see add-ons | open a repo | easy-ui and easy-memory with a line each and their state |
| turn one on | On → confirm | state "on"; the confirm named the command |
| not installed | program missing | "not installed" with the install step |
| phone | 375px | no sideways scroll; targets ≥ 44px |

## Approach

**Pattern reference**: `sync.rs` (argument lists through the `Claude` trait), `claude_cli.rs`, the runner of `brain_routes.rs`.
**Vital slice**: two add-ons, state, on/off, confirm.
**Cut list**: other servers; bulk on for all repos; installing the programs.

## Edge Case Checklist

- [ ] The entry exists but points elsewhere (user-added by hand): shown as "on (set by hand)"; Off asks a second confirm
- [ ] `claude` missing from the menu-start `PATH`
- [ ] A repo path with spaces or a leading `-`
- [ ] Pin-test pre-flight: `connector_writes.rs`, `WorkspacesView.test.jsx`

## Files to Change (Predicted)

| File | Change |
|---|---|
| `rust/crates/core/src/addons.rs` (new) | add-on table, argument lists |
| `rust/crates/app/src/addon_routes.rs` (new), `api.rs`, tests | routes |
| `rust/parity/leak_rust.py` | the routes |
| `web/src/WorkspacesView.jsx` (+ `RepoAddons.jsx`), tests | the screen |
| `README.md`, `rust/README.md`, `PRD.md` (new FR) | docs |

## Files Must NOT Touch

| File | Reason |
|---|---|
| any repo's `.claude/settings*.json`, `.claude/hooks/` | owner's hard limit |
| the owner's real repos and Claude config in tests/runs | throwaway copies only |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` of this repo | Standing owner rule |

## Test Plan

Tests first, red, with a fake `claude`. Real run on a throwaway repo and `CLAUDE_CONFIG_DIR` in a temp `HOME`. Push nothing.

## Completion Checklist

- [x] D1, D2 answered
- [ ] Implementation done, test first
- [ ] `code-review` and `security-review` run (High)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T175.md`
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
