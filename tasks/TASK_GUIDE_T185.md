# TASK_GUIDE — T185: Brain tab parity 2 — brain records (Memory, Decisions by repo, Learned)
**Date**: 2026-12-19
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P1 · **Model**: `claude-opus-5-5` (session model: `python3 scripts/ticket_model.py pick`; the owner may override it)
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
6. Read `memory/codebase-map.md`, `docs/design/brain-parity/user-steps.md` (sections 0 and 2), `docs/ddr/0014-brain-actions-run-by-the-cli.md` (written by T184), `tasks/TASK_GUIDE_T184.md`, and T184's `POST /api/brain/run` and `GET /api/brain/next` code in `rust/crates/app/src/brain_routes.rs`
7. Reference app (read only, never run): `easy-brain/brain-assistant/src/control.rs` (`MemoryEdit`, `MemoryForget`, `Learned`, `Learning`), `worker.rs` (`Job::Memory`, `Job::Decisions`), `model.rs` (`memory_rows`, `learned_rows`, `decisions`)

---

## Requirement (Pillar 1 — Adapt the requirement)

Owner, 2026-12-19, `[admin]`: "2. Brain records: Memory (open, forget), Decisions by repo, Learned (accept/reject/forget, learning on/off)." Rules as T184: every action runs the installed easy-brain CLI; the tab works with no brain chat running; never auto-start the brain chat; user steps before code; real-app screenshots before Ready for Review.

**Restated intent**:
> A *Brain records* section of the Brain tab shows the brain's memory notes, its decisions grouped by repo and its learned entries, each read by running the installed `easy-brain` list command, with the actions Open and Forget (memory), Accept, Reject and Forget (learned) and the Learning on/off switch.

**Out of scope**: editing a note in the page (Open hands it to the owner's editor through `easy-brain memory edit`); `decision add`, `learned propose`/`used` (the chat's commands); showing a note's body (`memory show`) — not asked (cut list).

**Requirement Refs**: FR-161 (T184, Brain actions run by the CLI), extended by this task to the record lists; NFR-002 eighth exception (Brain page only, secret-checked, never stored); NFR-008.

### Requirement Fidelity Gate (sign off BEFORE implementation)

- [x] Restated intent confirmed to match the user's request — auto (Supervisor), 2026-12-19
- [x] Domain terms align with `PROJECT_SPEC.md` glossary
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] All Requirement Refs exist in `PRD.md` (FR-161 from T184)

---

## Questions Log

- 2026-12-19 Q1 Read the records from files or from the CLI? → the CLI list commands, by DDR-0014 (T184's Debate). RULE: `docs/ddr/0014-brain-actions-run-by-the-cli.md` § Decision.

---

## Dependencies & Reachability

**Depends on**: T184 — `POST /api/brain/run` act table, output capture and DDR-0014

**Entry point**: `GET /api/brain/records`, the `Brain records` section of `BrainView`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | `GET /api/brain/records?of=memory|decisions|learned` runs `memory list`, `decision list` or `learned list` (fixed args, T184's limits and one-run rule) and answers the parsed rows: memory `{name, type, description}`, decisions `{id, repo, at, asked, chosen}` grouped by repo newest first (2026-12-19: `why` → `chosen`, as `easy-brain decision list` prints the chosen text, not a reason; Auto decision 2, reviewer P2-2), learned `{id, state, kind, text}` plus `learning: on|off|unknown`. Every text goes through the secret check; a match masks that row's text. | "Memory", "Decisions by repo", "Learned" |
| 2 | T184's `run` act table gains `memory_open` → `memory edit -- <name>`, `memory_forget` → `memory forget -- <name>`, `learned_accept|reject|forget` → `learned accept|reject|forget -- <id>`, `learning` → `learned on|off`. A name or id must be in a fresh run of the matching list at the call, else refused and nothing runs. | "open, forget", "accept/reject/forget, learning on/off" |
| 3 | The page: a *Brain records* card with three parts (Memory, Decisions, Learned). Forget (memory and learned) goes through the careful `Ask` box saying what moves where; Accept/Reject through `Ask`; the Learning switch shows its state. easy-brain's printed lines show under the control. | same |
| 4 | Empty and error states per `user-steps.md` section 0: no notes, no decisions, nothing learned, an easy-brain with no such command ("update easy-brain"), no program. | "empty lists" |
| 5 | Works with no brain chat running; no code path runs `chat --detach` (vitest fetch log). | rules |

---

## Evaluation & Acceptance (How we know the agent worked correctly)

### Success Criteria (observable, pass/fail)

| # | Given (input/state) | Expect (output/behavior) | How it's checked |
|---|---------------------|--------------------------|------------------|
| 1 | fake `easy-brain` printing canned `memory list`, `decision list`, `learned list` texts | parsed rows; a secret-looking text masked | Rust route test |
| 2 | `run {act:"memory_forget", name:"x"}` with `x` listed / not listed | runs `memory forget -- x` / 409 and nothing runs | Rust route test |
| 3 | page with records and with empty lists | rows, actions, empty texts | vitest |
| 4 | real app on a temp `HOME` with a copy of `~/.easy-brain`, fake `easy-brain` | one screenshot per step of `user-steps.md` section 2 at 375 and 1280 | real run, `docs/design/brain-parity/shots/T185-*.png` |

### Verification Command (exact, runnable)

```bash
cd rust && cargo test -p easy-personal-app brain_routes && cargo clippy --workspace -- -D warnings
cd web && npx vitest run src/BrainView.test.jsx && npm run build
```

### Evidence (filled by reviewer at Stage 4/5)

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T185.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T185.md`.

---

## UI / Design Acceptance Criteria

### 1. Visual Regression

| Screen / Component | Verification method | Expected result |
|-------------------|---------------------|-----------------|
| Brain records card | LLM vision on real-run screenshots (`ux-evaluate`) | three labelled parts; T184 cards unchanged |

### 2. Design-System Compliance

| Criterion | Verification method | Expected result |
|-----------|---------------------|-----------------|
| Colors match design tokens | CSS audit of the diff | existing variables only |
| Typography matches spec | visual | existing card, heading and button classes |
| Spacing / layout matches spec | visual | one row per record; actions at the row end |

### 3. Layout / Responsiveness

| Viewport | Verification method | Expected result |
|----------|---------------------|-----------------|
| Mobile (320–480px) | real-run screenshot at 375 | no horizontal scroll; actions wrap under the text |
| Tablet (768px) | N/A — 375 and 1280 cover the two layouts | — |
| Desktop (1024px+) | real-run screenshot at 1280 | rows in one line where they fit |

### 4. UX Acceptance Criteria

| User story | User goal | Flow / state | Pass condition (observable) |
|------------|-----------|--------------|-----------------------------|
| "Memory (open, forget)" | see and prune what the brain remembers | Memory → Open / Forget → Ask | Forget's Ask says the note moves to `~/.easy-brain/forgotten-memory/`; the list reloads |
| "Decisions by repo" | see what the brain decided | Decisions | one group per repo, newest first |
| "Learned (accept/reject/forget, learning on/off)" | control what the brain learns | Learned → Accept / Reject / Forget; switch | proposed rows have Accept/Reject; the switch shows on or off |
| "empty lists" | know what to do next | no records | each empty text shows at 375 and 1280 |

---

## Approach

**Pattern reference**: T184's `run` act table and `next` parser in `rust/crates/app/src/brain_routes.rs`; `web/src/BrainView.jsx` `Ask`.

**Vital slice**: Memory list with Forget, Learned list with Accept/Reject.
**Cut list**: note bodies (`memory show`); search/filter of records.

Parse the list outputs line by line from easy-brain's own print functions (read `easy-brain/src/surfaces/cli.rs` for `memory list`, `decision list`, `learned list`); an unknown line becomes an error line, never a guess.

---

## Edge Case Checklist

- [ ] A note name or learned id that starts with `-`: after `--`.
- [ ] A record that changed between the list and the click: refused (fresh list at the call).
- [ ] An older easy-brain without `decision` or `learned`: "update easy-brain" line, the other parts still work.
- [ ] Pin-test pre-flight: the `Pre-existing pin tests` row below is filled before work starts
- [ ] Stale references: grep README and docs for the Brain page's section list

---

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/app/src/brain_routes.rs`, `rust/crates/app/src/api.rs` | `records` route, new acts; tests |
| `rust/crates/core/src/brain.rs` | list parsers |
| `web/src/api.js`, `web/src/BrainView.jsx`, `web/src/brain.css`, `web/src/BrainView.test.jsx` | Brain records card |
| `PRD.md`, `README.md` | FR-161 extended |
| Pre-existing pin tests | grep `BrainView.test.jsx` for the card order; repoint, never delete |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `~/.easy-brain/**`, the easy-brain repo | the app writes no file of easy-brain |
| `.claude/hooks/**`, `.claude/settings.json` | kit files |

---

## Test Plan

Rust route tests with the fake program; vitest for the card; real run as T184 (temp `HOME`, fake `easy-brain`, memory `never-run-real-easy-brain`).

---

## Completion Checklist

- [ ] Implementation done
- [ ] Self-review: `Skill({ skill: "code-review" })` run
- [ ] Security review: `Skill({ skill: "security-review" })` run (if Medium/High risk)
- [ ] Lint passes
- [ ] Tests written AND pass — output pasted into `tasks/TASK_REVIEW_T185.md`'s Evidence table (Hard-Stop Gate 5)
- [ ] `Skill({ skill: "verify" })` run — feature confirmed working in running app
- [ ] `memory/MEMORY.md` updated (if new patterns or feedback learned)
- [ ] Supervisor notified: task ready for Stage 4 review
