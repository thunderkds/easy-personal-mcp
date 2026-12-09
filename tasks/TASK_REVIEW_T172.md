# TASK_REVIEW — T172: Scheduled jobs the app makes (systemd user timers, preset allow-list)

> Sibling of `tasks/TASK_GUIDE_T172.md`. Filled by the Supervisor and the fresh reviewer at Stage 4/5.

---

## Auto decisions

Mode: auto
1. Jobs live as systemd user timers (`easy-personal-job-<id>.service` + `.timer` in `~/.config/systemd/user/`, `Persistent=true`) — FACT: tasks/TASK_GUIDE_T172.md:11 "D1 and D2 answered by the owner on 2026-12-09 (D1 = A, D2 = A)"
2. Commands come only from the preset allow-list (claude, ingest, brain-next); free text only as the claude preset's prompt — FACT: tasks/TASK_GUIDE_T172.md:30 "### Decisions (owner, answered 2026-12-09: D1 = A, D2 = A)"
3. The `save-report` preset is left out of T172 (no such CLI exists); PRD question 56 asks the owner, with the options the Advocates gave — DEBATED: (a) leave it out and ask (Advocate 1: (a) leave it out; Advocate 2: (a), and offer an `investigate` preset via `easy-personal-rs agent-run now` in question 56; Advocate 3: (a), the smallest safe slice) ⚠ decided for you — please review
4. Inner shape A: a marker and one JSON settings line in the two unit files; "own" = both files render back byte for byte (not B, a side settings file, nor C, the prompt in a third file on standard input) — DEBATED: A, settled by the owner's D2 answer "free text only as a preset's prompt or argument" (tasks/TASK_GUIDE_T172.md:30) (Advocate 1: A, a hand edit is always seen and makes the job read-only; Advocate 2: C, the prompt never in `ExecStart`, but unchecked whether `claude -p` reads a prompt on standard input; Advocate 3: A, fewest files and least code) ⚠ decided for you — please review
5. `companion-setup` asked nothing and installed nothing — RULE: `docs/claude-md/tracks.md` `### Every user stop and its auto rule` row 5
6. `dirs_jobs.rs` pin changed: `POST /api/jobs` with no body is now 415 (the create route refuses a missing JSON body), every other write method on `/api/dirs` and `/api/jobs` stays 405 — FACT: tasks/TASK_GUIDE_T172.md:59 "Every write route sits behind the guard and the body rules; refused bodies start nothing"
7. Fixed after the fresh review (PASS on `3e725fe6`): `UNSET` widened from 9 to 23 names (the agent run's `DROPPED` plus the known `ANTHROPIC_*`), with a test; a `claude` prompt that starts with `-` is refused, with a test; the two `*_here` helpers with no caller removed; PROJECT_SPEC gets the Scheduled jobs constraint and the two glossary lines; the DDR and README say the `UNSET` limit and the `Persistent=true` catch-up; the guide's Success Criterion 5 says 404 for a bad id — RULE: CLAUDE.md:145 "Verify changed files match acceptance criteria. Run lint and tests. Address all findings before Stage 5."
8. Left as P3 for the owner or T173 (not fixed): a hand-made `easy-personal-job-<not hex>` timer is in neither the rows nor `hidden`; Success Criterion 1 asserts exact text only for claude/daily (others by `contains`); a paused job likely shows `next_run`/`last_run` as null on a real machine (`list-timers` lists loaded timers only); `read_own` accepts any program path for `ingest`; the short-`PATH` fallbacks for `claude`/`easy-brain` are untested; the job name is not secret-checked — RULE: .claude/skills/code-review/SKILL.md:148 "Present P2/P3 fixes as suggestions only."
9. Left after the second review (PASS on `5f5de3f5`), not fixed, to keep the reviewed code unchanged: no test drives `Jobs::call`'s time limit (504 and the group kill) or the `NOT_REMOVED`/`NOT_RELOADED` delete failures; a hand-made `easy-personal-job-<hex>.timer` with no marker is listed as `own: true, editable: false`; a `.service` left after a failed delete is not listed; `current_exe()` with a ` (deleted)` suffix — RULE: .claude/skills/code-review/SKILL.md:148 "Present P2/P3 fixes as suggestions only."
Checks: tests `cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast` — fmt 0, clippy 0, 1639 passed, 1 failed (`edge_store_python_values`, the known hidden-folder worktree failure, passes on main); leak `parity/leak_rust.py` — 0 hits over 42 canaries, 1600 surfaces; reviews code-review — 0 P0/P1/P2, 4 P3; security-review — no finding at confidence 8 or above (one lead fixed); Reviewer: T172 — PASS on `3e725fe6` (2 P2 fixed in `5f5de3f5`), second Reviewer: T172 — PASS on `5f5de3f5` (no P0/P1; P2: DDR/FR numbers clash with T174/T175, no time-limit test; DDR wording P2/P3 fixed in docs); real run `sh ../tasks/T172_real_run.sh` (from `rust/`) — printed create 201, no token 403, pause/run/output/delete as shown in AFTER, foreign 409, `systemd-analyze verify` exit 0 (auto-checked, not /verify)
Memory: memory/learnings.md — 2026-12-09 systemd unit text from the app; `--no-fail-fast`; the leak check's Python; route fakes need `/usr/bin` (T172); memory/MEMORY.md — its index line
Not done: merge (yours); auto verify: ☑ pass (session 583fc52e-c7fd-4811-8446-2ed30c3adbf2, commit 25201d24e8e11ade5af6fceef9088b7bd6bb7b03, log .claude/verify-runs/T172-25201d24e8e1.log); push (after the auto verify pass, plain push of the T172 branch only); companion-setup: nothing installed, offer not asked — yours to choose (/companion-setup); DDR-0013 and FR-159 clash: branch T174 has `docs/ddr/0013-board-moves-through-the-kit.md`, branch T175 has its own FR-159 at `PRD.md:261` — whichever merges second renumbers (yours to order)
Paused: done not moved — Gate 5: no test run in memory/event-trace/T172.jsonl

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/core/src/jobs_write.rs` tests (7: exact text, hostile prompt round-trip, bad fields incl. `-` prompt, own check); `rust/crates/app/src/jobs_routes.rs` tests (16: calls, refusals, foreign/hand-edited 409, files 0600, rollback, output, preview, UNSET ⊇ DROPPED); `rust/crates/core/tests/jobs_parity.rs` (own timers apart); `rust/crates/app/tests/dirs_jobs.rs` (415 pin) |
| Verification command run | ☑ pass | fmt exit 0; clippy exit 0; `cargo test --workspace --no-fail-fast` 1639 passed, 1 failed = `edge_store_python_values` (known worktree-only failure, memory/learnings.md:583); `leak_rust.py` "leak check: 0 hits over 42 canaries, 1600 surfaces, 3313519 bytes" |
| Negative cases hold | ☑ pass | red runs before the fixes: `every_bad_field_is_refused_with_a_text ... FAILED` (the `-` prompt) and `a_claude_job_unsets_every_variable_the_agent_run_drops` panicked at jobs_routes.rs:866; route tests were committed failing in `2eda2a93` before the routes in `3e725fe6` |
| verify | ☑ pass | auto-run by hook, session 583fc52e-c7fd-4811-8446-2ed30c3adbf2, commit 25201d24e8e11ade5af6fceef9088b7bd6bb7b03, log .claude/verify-runs/T172-25201d24e8e1.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T172.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | `e23a80f6...HEAD`: jobs_write.rs, jobs.rs, jobs_routes.rs, api.rs, main.rs, schedule_cmd.rs, their tests, leak_rust.py, the docs; callers of `list_jobs` and `unit_dir` checked |
| Full smoke suite still green (no regression) | ☑ pass | the Python jobs goldens (`dirs_jobs.rs`, `jobs_parity.rs`) pass; the one red test is the known worktree-only one |
| **Companion score (easy-verifier)** | ☑ N/A | not run: optional companion, auto mode |
| **UI: Visual regression (diff or verdict pasted)** | ☑ N/A | no UI file in the diff (the page is a later ticket) |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ N/A | no UI file in the diff |
| **UI: Responsiveness at target viewports** | ☑ N/A | no UI file in the diff |

---

## Demonstration

**BEFORE**: captured 2026-12-09 ~10:05 +07 from a build of the base commit `e23a80f6` (scratch worktree, own target folder), throwaway `HOME`/`XDG_CONFIG_HOME`, fake `systemctl`. Honest note: taken after the first implementation commit existed on the branch, but from the base commit's own binary.
```
== BEFORE (base e23a80f6) POST /api/jobs
 [405]
== BEFORE POST /api/jobs/preview
 [404]
== BEFORE files
ls: cannot access '.../xdg/systemd/user': No such file or directory
```

**AFTER**: `sh ../tasks/T172_real_run.sh` from `rust/` on `3e725fe6`, 2026-12-09 10:01 +07 (throwaway `HOME`/`XDG_CONFIG_HOME`, fake `systemctl`/`journalctl`/`claude`/`easy-brain`, the real `systemd-analyze` for `calendar` only):
```
== preview   {"calendar":"Mon..Fri *-*-* 08:00:00","next":["2026-12-10T01:00:00Z",...]} [200]
== preview bad   {"error":"schedule is not a calendar systemd can read"} [400]
== create claude {"id":"4d03e18b"} [201]
== create ingest {"id":"4ee3d3ea"} [201]
== no token 403
== files  -rw------- easy-personal-job-4d03e18b.service / .timer, -rw------- easy-personal-job-4ee3d3ea.service / .timer
== service
ExecStart="/tmp/.../bin/claude" "-p" "say \"hi\" $$HOME %%h\x0aExecStartPost=/bin/sh"
verify exit=0   (systemd-analyze verify parses the file; a hostile prompt stays one quoted word)
== list   own rows with "own":true,"editable":true,"settings":{...}; "hidden":0
== pause {"paused":true} [200]   == run {"started":true} [202]
== output {"lines":["... claude[1]: done","(hidden: looks like a secret)"]} [200]
== foreign {"error":"this job is read-only: not made by this app"} [409]
== delete {"deleted":true} [200]
== calls  systemctl --user show-environment | daemon-reload | enable --now easy-personal-job-4d03e18b.timer | ... | disable --now ... | start --no-block easy-personal-job-4d03e18b.service | journalctl --user -u easy-personal-job-4d03e18b.service -n 50 --no-pager -o short-iso | disable --now ... | daemon-reload
```

Rerun on the fixed code (`5f5de3f5`'s tree, 2026-12-09): same answers (preview 200 / 400, create 201 201, no token 403, pause 200, run 202, output with the secret line hidden, foreign 409, delete 200), `UnsetEnvironment=` now lists 24 names, `verify exit=0`.

**DELTA**: the owner can now create, edit, pause, resume, run now, read the output of and delete scheduled jobs from the app's API, made only from fixed presets as the app's own systemd user timers; before, `POST /api/jobs` was 405 and nothing could be scheduled.

**WITNESS**: the Supervisor session ran both captures (trace `memory/event-trace/T172.jsonl`); the fresh reviewer `Reviewer: T172` checks the diff independently; the auto verify run checks it again.
