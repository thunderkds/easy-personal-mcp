# TASK_GUIDE — T186: Brain tab parity 3 — settings (profile, repos, init, notices, MCP, loop, Remote Control, timer)
**Date**: 2026-12-19
**Complexity Level**: C3
**Risk Level**: High
**Priority**: P1 · **Model**: `claude-fable-5-2` (session model: `python3 scripts/ticket_model.py pick`; the owner may override it)
**Assigned agent**: implementer
**Agent guide**: `agents/implementer.md`

---

## Mandatory Startup (Do Not Skip)

Before writing any code:
1. Read `PROJECT_SPEC.md`
2. Read the memory slice in your spawn prompt (`<!-- memory-slice -->`). Read `memory/MEMORY.md` in full only if your work reaches a file, hook, skill or decision the slice does not cover
3. Read this file completely
4. Read `agents/implementer.md`
5. Note the **Complexity Level** above and apply the matching process from the Complexity matrix in `agents/implementer.md`
6. Read `memory/codebase-map.md`, `docs/design/brain-parity/user-steps.md` (sections 0 and 3), `docs/ddr/0014-brain-actions-run-by-the-cli.md`, `tasks/TASK_GUIDE_T184.md`, T184's `run` act table in `rust/crates/app/src/brain_routes.rs`
7. Reference (read only, never run): `easy-brain/brain-assistant/src/control.rs` (`ProfileSave`, `RepoAdd`, `Init`, `InitUpdate`, `Notify`, `McpInstall`, `Loop`, `RemoteControl`), `worker.rs` (`Job::Setup`); the timer is easy-brain T084, branch `T084-tick` (`src/core/tick.rs`: `timer: installed, every N min` / `timer: not installed` / `timer: removed`), not yet in the installed easy-brain

---

## Requirement (Pillar 1 — Adapt the requirement)

Owner, 2026-12-19, `[admin]`: "3. Settings: profile, register repo, init / init-update, notices, MCP install, loop interval, Remote Control, and the new `easy-brain timer [install|remove]` (show it as \"Loop runs as code: on/off\")." Rules as T184.

**Restated intent**:
> A *Settings* section of the Brain tab shows and changes the brain's settings, each through the installed `easy-brain`: the Claude Code profile, the registered repos (register one), the brain folder (init, init --update), desktop notices, the Claude Desktop MCP install, the loop interval, Remote Control, and the timer that runs the loop as code, shown as "Loop runs as code: on/off".

**Out of scope**: `easy-brain usage` and `capacity` figures (not asked); removing a repo (easy-brain has no command); the T083-style auto start of the chat (never).

**Requirement Refs**: FR-161 (T184) extended to settings; NFR-002, NFR-008.

### Requirement Fidelity Gate (sign off BEFORE implementation)

- [x] Restated intent confirmed to match the user's request — auto (Supervisor), 2026-12-19
- [x] Domain terms align with `PROJECT_SPEC.md` glossary
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] All Requirement Refs exist in `PRD.md` (FR-161 from T184)

---

## Questions Log

- 2026-12-19 Q1 The installed easy-brain has no `timer` command (it is on easy-brain's unmerged branch `T084-tick`). → the switch reads `easy-brain timer`; an "unrecognized subcommand" answer shows "Loop runs as code: not available — update easy-brain" and the switch is off with that reason. FACT: `easy-brain timer --help` on 2026-12-19 printed "error: unrecognized subcommand 'timer'".
- 2026-12-19 Q2 Register a repo takes a free path from the page: what is checked? → an absolute path, no `..` part, an existing folder owned by this user, after `--`; easy-brain checks it is a git main checkout and its refusal shows. RULE: T184 Q2 (each argument from a value the server checked).

---

## Dependencies & Reachability

**Depends on**: T185 — the owner's order ("work them in order"); uses T184's act table

**Entry point**: `GET /api/brain/settings`, the `Settings` section of `BrainView`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | `GET /api/brain/settings` runs `profile`, `profile --list`, `notify`, `loop`, `remote-control`, `timer` (each fixed args, T184 limits) and answers `{profile, profiles[], notices, loop_minutes, remote_control, timer: {state: on|off|unavailable, every}}`; a command that fails gives `unknown` for its field only; repos come from `config.json` (today's read). | "profile … Remote Control … timer" |
| 2 | T184's act table gains `profile` → `profile -- <name>` (name in a fresh `profile --list`), `repo_add` → `repo add -- <path>` (Q2 checks), `init`, `init_update` → `init --update`, `notify` → `notify on|off`, `mcp_install` → `mcp --install`, `loop` → `loop <n>` (n in 1, 2, 5, 10, 15, 30), `remote_control` → `remote-control on|off`, `timer` → `timer install|remove`. | same |
| 3 | The page: a *Settings* card, one row per setting with its state and control; *Use profile*, *init --update*, *MCP install* and *timer remove* go through the careful `Ask` box; the switch reads "Loop runs as code: on" / "off" / "not available — update easy-brain". Loop interval and Remote Control say "the chat uses it from its next start". | "show it as Loop runs as code: on/off" |
| 4 | First run (no `~/.easy-brain`): the tab's not-set-up screen offers *Set up the brain folder* (`init`); after it the tab reads again. | user steps "first run" |
| 5 | No code path runs `chat --detach` or `chat --stop` (a loop or Remote Control change does not restart the chat). | "Never auto-start the brain chat" |

---

## Evaluation & Acceptance (How we know the agent worked correctly)

### Success Criteria (observable, pass/fail)

| # | Given (input/state) | Expect (output/behavior) | How it's checked |
|---|---------------------|--------------------------|------------------|
| 1 | fake `easy-brain` with canned outputs; a fake with no `timer` | settings parsed; `timer.state: "unavailable"` | Rust route test |
| 2 | `run {act:"loop", minutes:7}`, `repo_add` with `../x`, a profile not listed | 400/409, nothing runs | Rust route test |
| 3 | page states | rows, Ask boxes, "Loop runs as code" text | vitest |
| 4 | real app on a temp `HOME` with a copy of `~/.easy-brain` and a fake `easy-brain` | one screenshot per step of `user-steps.md` section 3, at 375 and 1280 | real run, `docs/design/brain-parity/shots/T186-*.png` |

### Verification Command (exact, runnable)

```bash
cd rust && cargo test -p easy-personal-app brain_routes && cargo clippy --workspace -- -D warnings
cd web && npx vitest run src/BrainView.test.jsx && npm run build
```

### Evidence (filled by reviewer at Stage 4/5)

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T186.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T186.md`.

---

## UI / Design Acceptance Criteria

### 1. Visual Regression

| Screen / Component | Verification method | Expected result |
|-------------------|---------------------|-----------------|
| Settings card, not-set-up screen | LLM vision on real-run screenshots (`ux-evaluate`) | one row per setting; earlier cards unchanged |

### 2. Design-System Compliance

| Criterion | Verification method | Expected result |
|-----------|---------------------|-----------------|
| Colors match design tokens | CSS audit of the diff | existing variables only |
| Typography matches spec | visual | existing classes |
| Spacing / layout matches spec | visual | label left, state and control right |

### 3. Layout / Responsiveness

| Viewport | Verification method | Expected result |
|----------|---------------------|-----------------|
| Mobile (320–480px) | real-run screenshot at 375 | rows stack; no horizontal scroll |
| Tablet (768px) | N/A — 375 and 1280 cover the two layouts | — |
| Desktop (1024px+) | real-run screenshot at 1280 | one line per setting |

### 4. UX Acceptance Criteria

| User story | User goal | Flow / state | Pass condition (observable) |
|------------|-----------|--------------|-----------------------------|
| "profile, register repo" | point the brain at an account and a repo | Settings → Profile → Use; Register a repo | Ask names the command; easy-brain's refusal shows |
| "init / init-update, notices, MCP install" | keep the brain set up | Settings rows | each row shows its state; careful Ask for init --update and MCP install |
| "loop interval, Remote Control" | tune the chat | Settings rows | "the chat uses it from its next start" shows |
| "`easy-brain timer` … Loop runs as code: on/off" | run the loop without a chat | switch | on / off / "not available — update easy-brain" |
| "first run" | set the brain up | no `~/.easy-brain` | *Set up the brain folder* shows at 375 and 1280 |

---

## Approach

**Pattern reference**: T184's act table and output capture; `web/src/BrainView.jsx` `Switch` and `Ask`.

**Vital slice**: the timer switch, loop interval, notices, profile.
**Cut list**: usage and capacity figures; repo removal.

---

## Edge Case Checklist

- [ ] `timer` missing in the installed easy-brain (today): "not available".
- [ ] A path with spaces or a leading `-` for `repo add`: one argument after `--`.
- [ ] `mcp --install` touches the Claude Desktop config: careful Ask, easy-brain's lines shown.
- [ ] Pin-test pre-flight: the `Pre-existing pin tests` row below is filled before work starts
- [ ] Stale references: grep README for the Brain page's controls

---

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/app/src/brain_routes.rs`, `rust/crates/app/src/api.rs` | `settings` route, new acts; tests |
| `rust/crates/core/src/brain.rs` | settings parsers |
| `web/src/api.js`, `web/src/BrainView.jsx`, `web/src/brain.css`, `web/src/BrainView.test.jsx` | Settings card, not-set-up action |
| `PRD.md`, `README.md` | FR-161 extended |
| Pre-existing pin tests | grep `BrainView.test.jsx` for `NotSetUp` text; repoint, never delete |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `~/.easy-brain/**`, `~/.config/systemd/**`, the easy-brain repo | easy-brain writes them, never this app |
| `.claude/hooks/**`, `.claude/settings.json` | kit files |

---

## Test Plan

Rust route tests with the fake program; vitest; real run as T184 (temp `HOME`, fake `easy-brain`; the fake answers `timer` both ways).

---

## Completion Checklist

- [ ] Implementation done
- [ ] Self-review: `Skill({ skill: "code-review" })` run
- [ ] Security review: `Skill({ skill: "security-review" })` run (if Medium/High risk)
- [ ] Lint passes
- [ ] Tests written AND pass — output pasted into `tasks/TASK_REVIEW_T186.md`'s Evidence table (Hard-Stop Gate 5)
- [ ] `Skill({ skill: "verify" })` run — feature confirmed working in running app
- [ ] `memory/MEMORY.md` updated (if new patterns or feedback learned)
- [ ] Supervisor notified: task ready for Stage 4 review
