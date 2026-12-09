# TASK_GUIDE — T172: Scheduled jobs 1 — server: create, edit, pause/resume, delete and run now for jobs made by the app
**Date**: 2026-12-08
**Complexity Level**: C3
**Risk Level**: High
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/backend.md`

> Track: extended — C3, Risk High (writes the owner's scheduler and runs commands on a schedule). Tag: `[ticket]`.
> Changes PRD FR-040 ("It never creates, edits, starts or stops a job"): needs a PRD amendment and a DDR.
> D1 and D2 answered by the owner on 2026-12-09 (D1 = A, D2 = A); PRD FR-040 amended, FR-159 and NFR-002's ninth exception added, DDR-0013 written.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/backend.md`, `memory/codebase-map.md`, PRD FR-040 and NFR-002/NFR-003, `rust/crates/core/src/jobs.rs` (`READ_ONLY`, `TIMEOUT`, the first-word rule), `src/easy_personal/core/jobs.py`, `rust/crates/app/src/brain_routes.rs` (the program runner: argument lists, process group, time limit), `rust/crates/app/src/writes.rs` (body rules). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-08, via the brain: "the scheduled jobs in the personal, I dont know the way to use it, no setting up, nothing to do". The brain: a clear way to create a job from the UI; edit, pause/resume, delete (confirmed) and run now; if the server has no API for that yet, add it.

**Restated intent**:
> The app can create, edit, pause, resume, delete and run now the scheduled jobs that it made itself, on the owner's machine scheduler, and reports each job's last run, next run, result and output. Jobs it did not make stay read-only as today.

**Out of scope**: the screen (T173); editing timers or crontab lines the app did not make; jobs on other machines.

### Decisions (owner, answered 2026-12-09: D1 = A, D2 = A)

- **D1. Where jobs live.** (A, recommended) systemd user timers: one `easy-personal-job-<id>.service` + `.timer` pair in `~/.config/systemd/user/`, `systemctl --user daemon-reload|enable --now|disable|start`; `Persistent=true`; the journal has the output. (B) crontab lines with a marker comment, output to a log file under `~/.easy-personal/jobs/`. (C) the app's own scheduler — runs only while the app runs; not recommended.
  **Answer 2026-12-09: A** — systemd user timers (`easy-personal-job-<id>.service` + `.timer` in `~/.config/systemd/user/`, `Persistent=true`).
- **D2. What a job may run.** (A, recommended) an allow-list of presets: `claude -p "<prompt>"` in a chosen repo with a chosen account (the agent-run rules), `easy-personal ingest`, `easy-personal save-report …`, `easy-brain next`; plus free text **only** as the prompt or argument of a preset, never a free command line. (B) any command line, as the owner types it — far wider risk.
  **Answer 2026-12-09: A** — the preset allow-list only; free text only as a preset's prompt or argument, never a command line.
  **Found at Stage 2**: `easy-personal save-report …` is no command of either CLI (`rust/crates/app/src/main.rs`, `src/easy_personal/surfaces/cli.py`). T172 ships `claude`, `ingest` and `brain-next`, and asks the owner again (PRD question 56). Adding a preset later is one row of the preset table.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [x] D1, D2 answered (2026-12-09); PRD FR-040 amended, FR-159 added, DDR-0013 written

---

## Dependencies & Reachability

**Depends on**: None

**Entry point**: `GET /api/jobs` (extended), `POST /api/jobs`, `PUT /api/jobs/{id}`, `POST /api/jobs/{id}/pause|resume|run`, `DELETE /api/jobs/{id}`, `GET /api/jobs/{id}/output`, `POST /api/jobs/preview` (AC 3's next runs)

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | Create/edit write only the app's own unit files (D1-A) with a fixed name prefix, mode 0600, by write-then-rename; a job is the app's only when its file carries the app's marker | intent, safety |
| 2 | The command comes only from the D2 allow-list, built as an argument list with each value checked (repo is a registered workspace repo; prompt ≤ 8,000 chars, no NUL); `ExecStart` never goes through a shell | safety |
| 3 | Schedules: hourly, daily at HH:MM, weekdays at HH:MM, weekly on a day at HH:MM, and custom `OnCalendar` validated by `systemd-analyze calendar` (argument list, time limit) which also gives the next runs for the preview | owner |
| 4 | Pause = `disable --now` the timer; resume = `enable --now`; run now = `start` the service; delete = disable, remove both files, `daemon-reload`; each with the runner rules of T144 (no shell, group, time limit, one at a time) | owner |
| 5 | `GET /api/jobs` adds per app job: `own: true`, paused, last run, last result, next run, and the last 50 lines of output on request (`journalctl --user -u … -n 50`), passing the secret check; foreign jobs unchanged (first word only) | owner |
| 6 | Every write route sits behind the guard and the body rules; refused bodies start nothing | safety |
| 7 | Python parity: decided in the DDR (Rust only, as the brain routes) | parity |

## Evaluation & Acceptance

### Success Criteria

| # | Check | Pass when | How |
|---|---|---|---|
| 1 | Unit text per preset and schedule | each of `claude` (default and named account), `ingest`, `brain-next` × hourly, daily, weekdays, weekly, custom renders exactly the expected text | core unit tests (expected text in the test) |
| 2 | Hostile prompt | a prompt with `"`, `'`, `\`, `$HOME`, `%h`, `;`, a line break, a tab and `\x7f` stays one `ExecStart` word on one line; parsing the line back with systemd's rules gives the prompt unchanged | core unit test |
| 3 | Refused bodies | every bad field (unknown key, preset, repo not registered, account unknown, prompt empty / too long / NUL / secret-looking, name empty / control char / duplicate, bad time, bad day, custom refused by `systemd-analyze`) is a 400 or 409 and no tool runs, no file is written | route tests with fakes that log every call |
| 4 | Calls | create → `daemon-reload`, `enable --now <timer>`; edit → `daemon-reload` (+ `restart <timer>` when on); pause → `disable --now`; resume → `enable --now`; run → `start --no-block <service>`; delete → `disable --now`, files gone, `daemon-reload`; every call starts with `--user`, and none runs through a shell | fake `systemctl` logs its argument list |
| 5 | Foreign and hand-edited jobs | a timer without the marker and an own file changed by one byte: every write route answers 409 and runs nothing; a bad id answers 404 and runs nothing; `GET` shows the edited one read-only with its reason | route tests |
| 6 | Files | mode 0600, no temporary file left, a failing `enable` removes the new files again | route tests |
| 7 | `GET /api/jobs` | own rows carry `own`, `id`, settings, `paused`, `next_run`, `last_run`, `last_exit`; foreign rows unchanged; Python goldens for `/api/jobs` still pass | route test + `jobs_parity.rs` |
| 8 | Output | 50 lines at most, a secret-looking line hidden, only for own jobs | route test with a fake `journalctl` |
| 9 | Real run | the built binary serves the routes on a throwaway `HOME`/`XDG_CONFIG_HOME` with fake `systemctl`/`systemd-analyze`/`journalctl` first on `PATH` (the real `systemd-analyze` only for `calendar`); never the owner's user systemd | verify recipe |

### Verification Command

```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py)
```

### Evidence

> Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T172.md`.

---

## Demonstration

> See `tasks/TASK_REVIEW_T172.md`.

---

## Approach

**Pattern reference**: `jobs.rs` (read side), the runner of `brain_routes.rs`, `flows.rs` (owner-only write-then-rename under a lock).
**Vital slice**: the three presets, five schedule kinds, the seven routes, the marker check, the fixed call allow-list.
**Cut list**: foreign job editing; email or desktop alerts on failure; job history beyond the journal; the `save-report` preset (no such command, PRD question 56); a `PATH` line in the unit (programs are written as absolute paths); stopping a run that is going (delete stops only the timer); Python parity (DDR-0013 decision 7).

## Edge Case Checklist

- [ ] No user systemd (no session bus): create is refused with a plain reason; the list says so as today
- [ ] Owner edits the unit file by hand: the marker or the parse fails → shown read-only with the reason
- [ ] Two creates with the same name
- [ ] App started from the menu with a short `PATH`: `claude` found as the agent-run does
- [ ] Pin-test pre-flight: `jobs.rs` read tests, parity goldens for `/api/jobs`

## Files to Change (Predicted)

| File | Change |
|---|---|
| `rust/crates/core/src/jobs.rs` (+ a new `jobs_write.rs`) | unit text, validate, own-job read; the list leaves `easy-personal-job-*` timers to the app |
| `rust/crates/app/src/jobs_routes.rs` (new), `api.rs`, `main.rs`, `schedule_cmd.rs` (`unit_dir` shared), tests | routes |
| `rust/parity/leak_rust.py`, goldens | routes, canaries |
| `PRD.md` (FR-040), `docs/ddr/00xx-app-made-jobs.md` | amendment and decision |
| `README.md`, `rust/README.md` | routes |

## Files Must NOT Touch

| File | Reason |
|---|---|
| the owner's real `~/.config/systemd/user/`, crontab | tests and runs use a throwaway home |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Standing owner rule |

## Test Plan

Tests first, red, with fake `systemctl`, `systemd-analyze`, `journalctl` first on `PATH`. Real run only in a throwaway `HOME`/`XDG_CONFIG_HOME`; never `systemctl --user` on the owner's session. Push nothing.

## Completion Checklist

- [x] D1, D2 answered; PRD and DDR updated
- [ ] Implementation done, test first
- [ ] `code-review` and `security-review` run (High)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T172.md`
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
