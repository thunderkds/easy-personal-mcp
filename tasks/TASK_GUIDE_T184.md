# TASK_GUIDE — T184: Brain tab parity 1 — windows and tickets (ready tickets, Start, Send, Close, Recover, View)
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
6. Read `memory/codebase-map.md`, `docs/design/brain-parity/user-steps.md` (sections 0 and 1), `docs/ddr/0012-brain-page-files-only.md`, `rust/crates/app/src/brain_routes.rs` (module doc, `Brain::run_for`, `Brain::window`), `rust/crates/core/src/brain.rs` (`read`, `heartbeat`, `checkpoint`, `takes_aim`, `is_ticket`), `web/src/BrainView.jsx` (`Ask`, `Windows`, `Status`, `Page`), `web/src/api.js` (brain helpers)
7. Reference app (read only, never run): `~/workspace/pets/hungnguyen111/easy-brain/brain-assistant/src/control.rs` (`Control::commands`) and `worker.rs`; the `next` output format is `easy-brain/src/surfaces/cli.rs` `show_next`

---

## Requirement (Pillar 1 — Adapt the requirement)

Owner, 2026-12-19, `[admin]`: "Brain tab parity with Brain Assistant (~/workspace/pets/hungnguyen111/easy-brain/brain-assistant). The Brain tab already has chat, questions, Needs me, pause/resume, start/stop chat, windows. […] 1. Windows & tickets: ready tickets (easy-brain next) + Start, send text, Close, Recover, view window/chat/shell in a terminal." Rules: "every action runs the installed easy-brain CLI. The tab must work with NO brain chat running: the loop now runs as code (easy-brain tick, by its timer); show the last report from ~/.easy-brain/loop.json and checkpoint.json. Never auto-start the brain chat." UX: "before code, write the user steps (first run, brain off, no chat, empty lists). Before Ready for Review, run the real app on a copy of ~/.easy-brain and keep a screenshot of each step."

**Restated intent**:
> The Brain tab lists the ready tickets that `easy-brain next` prints, and lets the owner start one, send a text to a window, close it, recover lost windows, and open a window, the brain chat or a shell in a terminal. Each action runs the installed `easy-brain` with a fixed argument list. The tab shows the loop's last turn from `loop.json` and works with no brain chat running.

**Out of scope** (later tickets of this set):
- Brain records (memory, decisions, learned): T185.
- Settings, init, timer: T186 (this ticket only reads `loop.json`; it does not run `easy-brain timer`).
- Chat follow-ups, thinking line, one timeline: T187.
- Claude Desktop sessions (`send --desktop`): not asked.
- `start --replace`: not asked; a start that easy-brain refuses shows its words.

**Requirement Refs**:
- FR-142, FR-143, FR-150 (Brain route, page, start/stop) — amended by this task: new FR-161 (Brain actions run by the CLI). DDR-0012 decision 1 ("files only") is amended by DDR-0014 (owner's request names `easy-brain next`).
- NFR-002 (eighth exception widened to the printed lines of `easy-brain` on the Brain page, secret-checked, never stored), NFR-008 (guard).

### Requirement Fidelity Gate (sign off BEFORE implementation)

- [x] Restated intent confirmed to match the user's request — auto (Supervisor), 2026-12-19
- [x] Domain terms align with `PROJECT_SPEC.md` glossary (window, ticket, brain chat, loop, report)
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] All Requirement Refs exist in `PRD.md` (FR-161 and DDR-0014 are written by this task, Files to Change)

---

## Questions Log

- 2026-12-19 Q1 How does the page get the ready tickets and show what an action did, given DDR-0012 decision 1 ("runs no easy-brain command to read") and the dropped output of FR-144? → DEBATE: (A) run `easy-brain next` and the actions, parse `next` into typed rows server-side, return each action's printed lines capped, cleaned and hidden whole on a secret match, never stored; DDR-0014. DEBATED: A (Advocate 1: A plus typed `next` rows; Advocate 2: B, port `next` to files, drop all output; Advocate 3: C-minus, typed `next` rows, actions answer `{ok, reason}` from a closed phrase table). Settled by Citation: the owner's words "ready tickets (easy-brain next)" and "every action runs the installed easy-brain CLI" rule out B (Advocate 2's own RISK: "B misreads the owner"); "parity with Brain Assistant" — `easy-brain/brain-assistant/src/worker.rs:385-387` `Controlled { … result: Result<Vec<String>, String> }` shows each control's printed lines — favours A over C. Kept from C: `held` rows keep their `why` only after the secret check, and a `next` row whose repo is not in a fresh `config.json` or whose id fails `is_ticket` is dropped and counted ("N rows could not be read"). Reversible: `lines: null` turns A into C with no page change. ⚠ decided for you — please review (NFR-002 eighth exception widened).
- 2026-12-19 Q5 `send` takes the text only as an argument (easy-brain `send [REPO] [TEXT]`, no stdin form), against DDR-0012 amendment rule 2 ("Free text goes on standard input, never as an argument, and never into a terminal"). → DDR-0014 amends rule 2 for `send` only: the text is one argument after `--`, typed into the named ticket/repo window, never into the brain chat; the confirm step shows the window and the whole text. FACT: all three Advocates cite `docs/ddr/0012-brain-page-files-only.md:69`; the owner asked for "send text".
- 2026-12-19 Q2 One route per action, or one route with a fixed table of acts? → one route `POST /api/brain/run` with a closed table of acts; each argument made from a value the server checked (as Brain Assistant's `Control::commands`). RULE: `rust/crates/app/src/brain_routes.rs` module doc "It runs with fixed arguments, never a shell"; one table keeps one guard for T185/T186 too.
- 2026-12-19 Q3 Does a click ever start the brain chat? → never by itself; only the existing *Start chat* (FR-150). `view --chat` with no chat running shows easy-brain's refusal. RULE: owner's words "Never auto-start the brain chat."
- 2026-12-19 Q4 Real run before Ready for Review: the real `easy-brain` or a fake? → the real app, `HOME` = a temp folder holding a copy of `~/.easy-brain`, a fake `easy-brain` first on `PATH=<fake>:/usr/bin:/bin` that logs its arguments and prints canned lines. RULE: memory `never-run-real-easy-brain` (owner 2026-12-03).

---

## Dependencies & Reachability

**Depends on**: None

**Entry point**: `POST /api/brain/run`, `GET /api/brain/next`, the `Ready tickets` section of `BrainView`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | `GET /api/brain/next` runs `easy-brain next` (fixed args, 10 s limit, own process group, one run at a time as `Brain::one`) and answers `{status, ready:[{priority, repo, id, title}], held:[{repo, id, title, why}], lost:[{repo, id, title}], errors:[…]}` parsed from its printed sections; every name and title goes through the secret check (FR-147 rule: a match is a mark, never the text). No program: `{status: "no_program"}`. | "ready tickets (easy-brain next)" |
| 2 | `POST /api/brain/run {act, …, confirmed: true}` (NFR-008 guard, `writes.rs` body rules, unknown field 400, `confirmed` not true 400) runs exactly one fixed argument list per act: `start` → `start [--ticket=<ID>] -- <repo> [<first message>]`; `send` → `send [--ticket=<ID>] -- <repo> <text>`; `close` → `close [--ticket=<ID>] -- <repo>`; `recover` → `recover`; `view` → `view [--ticket=<ID>] -- <repo>`; `view_chat` → `view --chat`; `shell` → `view --shell`. Never a shell. | "Start, send text, Close, Recover, view window/chat/shell in a terminal"; "every action runs the installed easy-brain CLI" |
| 3 | Each argument comes from a value the server checked at the call: `repo` is a name in a fresh read of `config.json` repos; `ticket` passes `is_ticket`; for `send`, `close` and `view` the window `<repo>[/<ID>]` is in a fresh read of `checkpoint.json`; a text is non-empty, at most 8,000 characters, and goes after `--` as one argument. A value that fails is refused with 400/409 and nothing runs (test with the fake program's log). | same; NFR-008 |
| 4 | The answer of `run` is `{ok, lines}`: `ok` is the exit status, `lines` are at most 40 lines / 8 KiB of its standard output and error together, cleaned (`clean_block`), and the whole answer is `{ok, lines: null, hidden: true}` when any line matches the secret check. Limit: 10 s; `start`, `recover` and `view*` 30 s (`LONGER`); on the limit the group is killed and the answer is 504 with what it printed so far dropped. | "every action runs the installed easy-brain CLI" (owner sees what easy-brain said) |
| 5 | `GET /api/brain` `loop` adds `last` (≤200 chars, secret-checked as the report) and `every` (seconds or null); `stopped` uses `every × 2` but never less than 600 s (easy-brain `docs/format.md`) when `every` is set, else 600 s as today. | "show the last report from ~/.easy-brain/loop.json and checkpoint.json" |
| 6 | The page: a *Ready tickets* card (ready rows with *Start*; held rows with their why; lost rows and a *Recover* button only when lost rows exist); each window row gets *Send text*, *View*, *Close* beside today's Stop/Resume; an *Open in a terminal* group with *View chat* and *Shell*. *Start*, *Close* and *Recover* go through the `Ask` box (Close careful); *Send text* shows the text and the window in its confirm step. The printed lines show under the control that ran them, in a live region. | same |
| 7 | No brain chat running: the header says "No brain chat runs" and the loop line shows `last` and its time; every T184 control still works; no code path of the page or the server runs `chat --detach` (test: render with `chat_runs: false`, press every T184 control, the fetch log holds no `/api/brain/chat`). | "must work with NO brain chat running"; "Never auto-start the brain chat" |
| 8 | Empty states as `user-steps.md` section 0: no ready ticket, no window, nothing lost, no program, `~/.easy-brain` missing — each with its text and next step at 375 and 1280 px. | "write the user steps (first run, brain off, no chat, empty lists)" |
| 9 | `docs/ddr/0014-brain-actions-run-by-the-cli.md` (amends DDR-0012 decision 1 and the dropped output of FR-144 for these routes), `PRD.md` FR-161, and the NFR-002 eighth-exception text name the new reads. | DDR/PRD trace |

---

## Evaluation & Acceptance (How we know the agent worked correctly)

### Success Criteria (observable, pass/fail)

| # | Given (input/state) | Expect (output/behavior) | How it's checked |
|---|---------------------|--------------------------|------------------|
| 1 | fake `easy-brain` printing a `next` text with ready, held and lost sections | `GET /api/brain/next` returns the three lists, the secret-looking title masked | Rust route test |
| 2 | `run {act:"send", repo:"r", ticket:"T1", text:"go on", confirmed:true}`, window `r/T1` in checkpoint | fake log holds exactly `send --ticket=T1 -- r go on` (3 args after `send`), answer `{ok:true, lines:[…]}` | Rust route test |
| 3 | `run` with an unregistered repo, a ticket `../x`, a window not in checkpoint, `confirmed:false`, an unknown field, an unknown act | 4xx, fake log empty | Rust route tests |
| 4 | fake that sleeps past the limit | 504, process group killed | Rust route test |
| 5 | page with `chat_runs:false` and a timer-run `loop.json` | "No brain chat runs", loop line with `last`; pressing every T184 control fetches no `/api/brain/chat` | vitest |
| 6 | real app, temp `HOME` with a copy of `~/.easy-brain`, fake `easy-brain` on `PATH=<fake>:/usr/bin:/bin` | one screenshot per step of `user-steps.md` sections 0 and 1, at 1280 and 375 | real run, `docs/design/brain-parity/shots/T184-*.png` |

### Verification Command (exact, runnable)

```bash
cd rust && cargo test -p easy-personal-rs brain_routes && cargo test -p easy-personal-core brain && cargo clippy --workspace -- -D warnings
cd web && npx vitest run src/BrainView.test.jsx && npm run build
```

### Evidence (filled by reviewer at Stage 4/5)

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T184.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T184.md`.

---

## UI / Design Acceptance Criteria

### 1. Visual Regression

| Screen / Component | Verification method | Expected result |
|-------------------|---------------------|-----------------|
| Brain tab: Ready tickets, Windows actions, Open in a terminal | LLM vision on real-run screenshots (`ux-evaluate`) | sections read in the order header → Needs me → Ready tickets → Windows; existing cards unchanged |

### 2. Design-System Compliance

| Criterion | Verification method | Expected result |
|-----------|---------------------|-----------------|
| Colors match design tokens | CSS audit of the diff | only existing `app.css` / `brain.css` variables, no new hex |
| Typography matches spec | visual | existing `.card`, `h2`, `.muted`, button classes |
| Spacing / layout matches spec | visual | buttons in one row per window, wrap at 375 |

### 3. Layout / Responsiveness

| Viewport | Verification method | Expected result |
|----------|---------------------|-----------------|
| Mobile (320–480px) | real-run screenshot at 375 | no horizontal scroll; window actions wrap; controls ≥ 44 px high |
| Tablet (768px) | N/A — the 375 and 1280 shots cover the two layouts of `brain.css` | — |
| Desktop (1024px+) | real-run screenshot at 1280 | tables in one line per ticket |

### 4. UX Acceptance Criteria

| User story | User goal | Flow / state | Pass condition (observable) |
|------------|-----------|--------------|-----------------------------|
| "ready tickets (easy-brain next) + Start" | start the next ticket | Ready tickets → Start → Ask → Do it | the Ask box names `easy-brain start --ticket=<ID> -- <repo>`; the printed lines show under it |
| "send text" | type into a window | window → Send text → text → confirm | the confirm step shows the window and the text; the result line shows |
| "Close, Recover" | tidy windows | Close (careful Ask); Recover only with lost rows | Close says the files and session stay; no Recover button with no lost row |
| "view window/chat/shell in a terminal" | look at a session | View / View chat / Shell | each says a terminal opens on this computer; easy-brain's refusal shows when nothing can show it |
| "work with NO brain chat running" | use the tab with no chat | `chat_runs:false` | header "No brain chat runs"; loop line with the last report; all controls on |
| "empty lists" | know what to do next | no ready ticket / no window / no program / no folder | each empty text of `user-steps.md` section 0 shows at 375 and 1280 |

---

## Approach

**Pattern reference**: `rust/crates/app/src/brain_routes.rs` `Brain::run_for` / `Brain::window` (program search, process group, limit, fresh-file checks) and its test `Home` with a fake program; `web/src/BrainView.jsx` `Windows` (Ask flow, `said` line, focus rules).

**Vital slice**: `GET /api/brain/next` + `POST /api/brain/run` with `start`, `send`, `close` and the page's Ready tickets card.
**Cut list**: `start --replace`; `send --key`/`--for` (named keys); Claude Desktop sessions; reading a window's last lines (`easy-brain read`) — not asked.

Decision Q1 (DEBATE below): the server runs `easy-brain next` and the action commands and returns their printed lines, capped, cleaned and secret-checked; the page never stores them. DDR-0014 records it.

`Brain::run_for` gains an output mode that collects stdout+stderr into one capped buffer (read while it runs, as `Errors` does, so a full pipe never blocks). Keep `turn`, `add`, `reply`, `chat_to`, `window` unchanged.

---

## Edge Case Checklist

- [ ] A repo or ticket name that starts with `-`: always after `--` or as `--ticket=<ID>` (one argument).
- [ ] A text with newlines or control characters: sent as one argument; easy-brain decides; the page shows its refusal.
- [ ] `next` prints `lost: unknown (<e>)`: shown as one error line, not a list.
- [ ] `next` output larger than the cap: cut with a "more lines not shown" mark.
- [ ] Two clicks at once: the second gets 409 (one run at a time).
- [ ] Window gone between the read and the click: refused before anything runs.
- [ ] Brain paused: controls stay on; easy-brain's own refusal shows.
- [ ] `loop.json` with no `every` or no `last` (older easy-brain): today's behaviour.
- [ ] Pin-test pre-flight: the `Pre-existing pin tests` row below is filled before work starts
- [ ] Stale references: grep for "files only", "runs no easy-brain command", "output goes to `/dev/null`" in README, `rust/README.md`, `docs/`, comments

---

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/app/src/brain_routes.rs` | `next` and `run` routes, the act table, output capture; tests |
| `rust/crates/app/src/api.rs` | register `GET /api/brain/next`, `POST /api/brain/run` |
| `rust/crates/core/src/brain.rs` | `loop.last`/`every`, `next` text parser, registered-repo and window checks |
| `web/src/api.js` | `brainNext()`, `runBrain(act, fields)` |
| `web/src/BrainView.jsx`, `web/src/brain.css` | Ready tickets card, window actions, Open in a terminal, no-chat header |
| `web/src/BrainView.test.jsx` | tests for AC 6–8 |
| `docs/ddr/0014-brain-actions-run-by-the-cli.md`, `PRD.md`, `README.md` | DDR, FR-161, NFR-002 text |
| `docs/design/brain-parity/shots/` | real-run screenshots |
| Pre-existing pin tests | grep `brain_routes.rs` tests and `BrainView.test.jsx` for the section order and the module doc words ("runs no program", "/dev/null"); repoint those this task changes, never delete one |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| anything under `~/.easy-brain/` or the easy-brain repo | the app writes no file of easy-brain; easy-brain is another repo |
| `.claude/hooks/**`, `.claude/settings.json` | kit files |
| `Brain::turn`, `add`, `reply`, `chat_to`, `window` behaviour | shipped routes (FR-144..FR-150) |

---

## Test Plan

Rust route tests with the existing fake-program `Home` (temp `HOME`, own `PATH`): AC 1–5. Vitest: AC 6–8. Real run per Success Criterion 6 (never the real easy-brain, memory `never-run-real-easy-brain`): start the app with the temp `HOME`, drive the tab with a headless browser, save one screenshot per step.

---

## Completion Checklist

- [ ] Implementation done
- [ ] Self-review: `Skill({ skill: "code-review" })` run
- [ ] Security review: `Skill({ skill: "security-review" })` run (if Medium/High risk)
- [ ] Lint passes
- [ ] Tests written AND pass — output pasted into `tasks/TASK_REVIEW_T184.md`'s Evidence table (Hard-Stop Gate 5)
- [ ] `Skill({ skill: "verify" })` run — feature confirmed working in running app
- [ ] `memory/MEMORY.md` updated (if new patterns or feedback learned)
- [ ] Supervisor notified: task ready for Stage 4 review
