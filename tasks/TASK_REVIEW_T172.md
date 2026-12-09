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
Checks: pending
Memory: pending
Not done: merge (yours); auto verify: pending; push (after the auto verify pass, plain push of the T172 branch only); companion-setup: nothing installed, offer not asked — yours to choose (/companion-setup); DDR-0013 / FR-159 numbers not checked against other open branches (the pre_bash gate refused the branch scan)

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☐ pass / ☐ fail | pending |
| Verification command run | ☐ pass / ☐ fail | pending |
| Negative cases hold | ☐ pass / ☐ fail | pending |
| verify | ☐ pass / ☐ fail / ☐ N/A | |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☐ pass / ☐ fail | pending |
| Full smoke suite still green (no regression) | ☐ pass / ☐ fail | pending |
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

**DELTA**: the owner can now create, edit, pause, resume, run now, read the output of and delete scheduled jobs from the app's API, made only from fixed presets as the app's own systemd user timers; before, `POST /api/jobs` was 405 and nothing could be scheduled.

**WITNESS**: the Supervisor session ran both captures (trace `memory/event-trace/T172.jsonl`); the fresh reviewer `Reviewer: T172` checks the diff independently; the auto verify run checks it again.
