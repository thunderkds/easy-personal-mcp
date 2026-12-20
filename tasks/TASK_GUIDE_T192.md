# TASK_GUIDE — T192: Send alerts and limit labels to herdr
**Date**: 2026-12-20
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P1 · **Model**: `claude-opus-5-5` (session model)
**Assigned agent**: Supervisor
**Agent guide**: `agents/implementer.md`

---

## Mandatory Startup (Do Not Skip)

Before writing any code:
1. Read `PROJECT_SPEC.md`
2. Read the memory slice in your spawn prompt (`<!-- memory-slice -->`). Read `memory/MEMORY.md` in full only if your work reaches a file, hook, skill or decision the slice does not cover
3. Read this file completely
4. Read `agents/implementer.md`
5. Note the **Complexity Level** above and apply the matching process from the Complexity matrix in `agents/implementer.md`
6. C2: `memory/codebase-map.md` for the `rust/crates/app` layout.

Read relevant files from `docs/legacy/` before making any code changes. (This repo has no `docs/legacy/`; `PROJECT_SPEC.md` stands in.)

---

## Requirement (Pillar 1 — Adapt the requirement)

Owner, 2026-12-20, verbatim: "let do all" and "do all and test in final", which approve the plan from the usability investigation that day. Step 3 of that plan: "**Deliver them inside herdr.** The tray, which already runs, would push labels like `7d 62%` or `⚠ burn` onto each workspace, and send a herdr notification only when you need to act."

Facts (herdr 0.9.5, docs at herdr.dev, socket API protocol 22): `herdr notification show <TITLE> [--body] [--sound none|done|request]` shows a toast (title ≤ 80, body ≤ 240 chars). `herdr workspace report-metadata --source <ID> --token NAME=VALUE --ttl-ms N <WORKSPACE_ID>` and `herdr pane report-metadata <PANE_ID> …` set display-only tokens that expire after the TTL. Tokens show in the sidebar only when the owner's `config.toml` lists `"$name"` in `[ui.sidebar.spaces] rows` / `[ui.sidebar.agents] rows`. `herdr api snapshot` lists agents with `cwd`, `pane_id` and `workspace_id`. The CLI works from outside a herdr pane (checked 2026-12-20). herdr already shows when an agent waits or is done, so those alerts are not sent again.

**Restated intent**:
> While the app's alert engine runs and `herdr` is on `PATH`, plan-limit, limit-pace and runaway alerts also appear as herdr notifications. Every workspace carries `ep_5h` and `ep_7d` tokens (the highest use over accounts, e.g. `62%`). The pane of a runaway session's agent carries `ep_burn` (e.g. `2.0k calls`). Tokens expire by themselves when the app stops. The README gives the two `config.toml` lines that show them. Nothing in herdr's config is written by the app.

**Out of scope**:
- Writing herdr's `config.toml` (the owner adds the lines; README shows them).
- Session waiting / failing / your-turn alerts in herdr (herdr already shows agent state).
- Any herdr command other than `api snapshot`, `notification show`, `workspace report-metadata` and `pane report-metadata`.

**Requirement Refs**: FR-097 (alerts go to the desktop through D-Bus only), amended by the new FR-164 (herdr sink, local CLI, fixed commands). NFR-001 (no network): herdr is a local Unix socket through its own CLI.

### Requirement Fidelity Gate (sign off BEFORE implementation)

- [x] Restated intent confirmed to match the user's request (Supervisor, 2026-12-20)
- [x] Domain terms align with `PROJECT_SPEC.md` glossary
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] Requirement Refs exist in `PRD.md` (FR-164 added by this task)

---

## Dependencies & Reachability

**Depends on**: T191 — the `limit_pace` and `session_runaway` alert kinds and the reset times
**Entry point**: `herdr notification show`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | A raised `plan_limit`, `limit_pace` or `session_runaway` alert runs `herdr notification show "Easy Personal" --body <alert text> --sound request` once. Other kinds do not. Pause stops it | "notification only when you need to act" |
| 2 | Each tick with a plan-limit round, the engine sets `ep_5h` and `ep_7d` (highest use over accounts, whole percent, `62%`) on every workspace from `herdr api snapshot`, with source `easy-personal` and TTL 5 min. It re-sends only when a value changes or the last send is older than 2 min | "labels like `7d 62%`" |
| 3 | A live session past 1,000 tool calls: each herdr agent pane whose `cwd` folder name equals the session's project gets `ep_burn` = `<n>k calls` (one decimal), TTL 5 min. It is cleared (`--clear-token ep_burn`) when no runaway session matches | "`⚠ burn`" |
| 4 | Without `herdr` on `PATH`, or when a herdr call fails or takes > 2 s, nothing breaks: the desktop popup and `GET /api/alerts` work as before, and a failure is logged once per kind of failure | fail soft |
| 5 | Every herdr call is a fixed argv (no shell). The only free values are alert texts (already NFR-002 safe) and numbers. `EASY_PERSONAL_HERDR=off` turns the sink off | constraints |
| 6 | README: a "herdr" part with the two `config.toml` lines (`"$ep_5h"`, `"$ep_7d"` in `[ui.sidebar.spaces] rows`, `"$ep_burn"` in `[ui.sidebar.agents] rows`) and the off switch. PROJECT_SPEC gets the constraint line | owner sets it up |
| 7 | Tests use a fake `herdr` script on `PATH` that records its argv. All Rust tests and clippy pass | no regression |

---

## Evaluation & Acceptance (How we know the agent worked correctly)

### Success Criteria (observable, pass/fail)

| # | Given (input/state) | Expect (output/behavior) | How it's checked |
|---|---------------------|--------------------------|------------------|
| 1 | a pace alert, fake herdr | one `notification show` argv recorded | unit test |
| 2 | snapshot with 2 workspaces, limits 62/40 | 2 `workspace report-metadata` calls with `ep_5h=62%`, `ep_7d=40%` | unit test |
| 3 | no herdr on PATH | engine ticks, popups unchanged | unit test |
| 4 | the real herdr, the app running in a temp `HOME` with a fake limits file | toast and tokens visible (owner looks) | final live check |

### Verification Command (exact, runnable)

```bash
python3 scripts/agent_ws.py run -- cargo test --manifest-path rust/Cargo.toml -p easy-personal-app herdr
python3 scripts/agent_ws.py run -- cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings
```

### Evidence (filled by reviewer at Stage 4/5)

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T192.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T192.md`.

---

## Approach

**Pattern reference**: the `Notifier` trait and its D-Bus implementation in `rust/crates/app/src/alerts.rs` (fails soft, a fake in tests). `rust/crates/app/src/claude_cli.rs` for running a local CLI with a fixed argv.
**Vital slice**: `rust/crates/app/src/herdr.rs` with a `Herdr` trait (`snapshot`, `notify`, `workspace_tokens`, `pane_tokens`), a CLI implementation with a 2 s limit, and a call from `Engine::tick` after alerts are raised.
**Cut list**: herdr's socket protocol directly (the CLI is enough at one call per minute); per-account tokens; config writing.

---

## Edge Case Checklist

- [ ] herdr running but no client attached: `notification show` answers `no_foreground_client`, not an error
- [ ] Snapshot JSON missing fields or an unknown shape: no tokens, no panic
- [ ] Agent `cwd` that is `/` or empty: never matches
- [ ] A token value never carries text from a transcript
- [ ] Two app processes (tray + window): same duplicate as the D-Bus popups today. Noted, not solved
- [ ] Pin-test pre-flight: `Engine::new` callers (`notify_tests.rs`, `server.rs`)
- [ ] Stale references: FR-097 "D-Bus only", README Watch part

---

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/app/src/herdr.rs` | new: trait, CLI implementation, token building |
| `rust/crates/app/src/alerts.rs` | the engine calls the herdr sink |
| `rust/crates/app/src/main.rs` | `mod herdr;` |
| `PRD.md`, `PROJECT_SPEC.md`, `README.md` | FR-164, constraint, setup lines |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `~/.config/herdr/*` | the owner's config |
| `web/` | T193 |

---

## Test Plan

Unit tests with a fake `herdr` (test first). At the end (owner: "test in final") a live check against the owner's real herdr with a test server on a temp `HOME` and a fake limits file. It sends one toast and short-TTL tokens. Nothing is written to herdr's config.

---

## Completion Checklist

- [ ] Implementation done
- [ ] Self-review: `Skill({ skill: "code-review" })` run
- [ ] Security review: `Skill({ skill: "security-review" })` run
- [ ] Lint passes
- [ ] Tests written AND pass, output pasted into `tasks/TASK_REVIEW_T192.md`
- [ ] `Skill({ skill: "verify" })` run
- [ ] Supervisor notified: task ready for Stage 4 review
