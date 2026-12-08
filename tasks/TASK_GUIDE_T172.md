# TASK_GUIDE — T172: Scheduled jobs 1 — server: create, edit, pause/resume, delete and run now for jobs made by the app
**Date**: 2026-12-08
**Complexity Level**: C3
**Risk Level**: High
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/backend.md`

> Track: extended — C3, Risk High (writes the owner's scheduler and runs commands on a schedule). Tag: `[ticket]`.
> Changes PRD FR-040 ("It never creates, edits, starts or stops a job"): needs a PRD amendment and a DDR.
> **Open decisions D1–D2 below must be answered by the owner before Stage 3.**

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/backend.md`, `memory/codebase-map.md`, PRD FR-040 and NFR-002/NFR-003, `rust/crates/core/src/jobs.rs` (`READ_ONLY`, `TIMEOUT`, the first-word rule), `src/easy_personal/core/jobs.py`, `rust/crates/app/src/brain_routes.rs` (the program runner: argument lists, process group, time limit), `rust/crates/app/src/writes.rs` (body rules). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-08, via the brain: "the scheduled jobs in the personal, I dont know the way to use it, no setting up, nothing to do". The brain: a clear way to create a job from the UI; edit, pause/resume, delete (confirmed) and run now; if the server has no API for that yet, add it.

**Restated intent**:
> The app can create, edit, pause, resume, delete and run now the scheduled jobs that it made itself, on the owner's machine scheduler, and reports each job's last run, next run, result and output. Jobs it did not make stay read-only as today.

**Out of scope**: the screen (T173); editing timers or crontab lines the app did not make; jobs on other machines.

### Open decisions (owner)

- **D1. Where jobs live.** (A, recommended) systemd user timers: one `easy-personal-job-<id>.service` + `.timer` pair in `~/.config/systemd/user/`, `systemctl --user daemon-reload|enable --now|disable|start`; `Persistent=true`; the journal has the output. (B) crontab lines with a marker comment, output to a log file under `~/.easy-personal/jobs/`. (C) the app's own scheduler — runs only while the app runs; not recommended.
- **D2. What a job may run.** (A, recommended) an allow-list of presets: `claude -p "<prompt>"` in a chosen repo with a chosen account (the agent-run rules), `easy-personal ingest`, `easy-personal save-report …`, `easy-brain next`; plus free text **only** as the prompt or argument of a preset, never a free command line. (B) any command line, as the owner types it — far wider risk.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [ ] D1, D2 answered; PRD FR-040 amendment and DDR written

---

## Dependencies & Reachability

**Depends on**: None

**Entry point**: `GET /api/jobs` (extended), `POST /api/jobs`, `PUT /api/jobs/{id}`, `POST /api/jobs/{id}/pause|resume|run`, `DELETE /api/jobs/{id}`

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

> Completed after D1/D2. At least: unit tests of the unit-file text for each preset and schedule (golden files), a refused-body test per field, fake `systemctl`/`systemd-analyze`/`journalctl` on `PATH` recording their argument lists, a test that a foreign timer can never be edited or deleted, and a real run on a throwaway `HOME` with `XDG_CONFIG_HOME` in it — never the owner's user systemd.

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
**Vital slice**: after D1/D2.
**Cut list**: foreign job editing; email or desktop alerts on failure; job history beyond the journal.

## Edge Case Checklist

- [ ] No user systemd (no session bus): create is refused with a plain reason; the list says so as today
- [ ] Owner edits the unit file by hand: the marker or the parse fails → shown read-only with the reason
- [ ] Two creates with the same name
- [ ] App started from the menu with a short `PATH`: `claude` found as the agent-run does
- [ ] Pin-test pre-flight: `jobs.rs` read tests, parity goldens for `/api/jobs`

## Files to Change (Predicted)

| File | Change |
|---|---|
| `rust/crates/core/src/jobs.rs` (+ a new `jobs_write.rs`) | unit text, validate, own-job read |
| `rust/crates/app/src/jobs_routes.rs` (new), `api.rs`, tests | routes |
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

- [ ] D1, D2 answered; PRD and DDR updated
- [ ] Implementation done, test first
- [ ] `code-review` and `security-review` run (High)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T172.md`
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
