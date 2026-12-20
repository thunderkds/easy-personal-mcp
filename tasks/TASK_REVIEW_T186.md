# TASK_REVIEW — T186: Brain tab parity 3 — settings

> Sibling of `tasks/TASK_GUIDE_T186.md`. Everything here is **filled by the reviewer at Stage
> 4/5** — it is deliberately NOT in the guide, because the implementing agent re-reads the guide on
> every turn and never fills these two sections.
>
> Consumers resolve each section **guide first, this file second** (`.claude/hooks/lib/guide_sections.py`):
> a legacy guide that still carries these sections inline keeps working unchanged, and a stray
> review file can never override an inline section.

---

<!-- Optional: the final report, only for a task run in auto mode (the user's `[auto]` or `[admin]` tag; with `[admin]`, the `Not done:` line names `merge (admin: after the auto verify pass)`,
`docs/claude-md/tracks.md` `## Auto mode`). To use it, copy the block below out of this comment, to this
place, and replace every <...>. Keep `Mode: auto` as its first line, exactly as written: T182's hook reads
it. Write it to this file before the run ends; the chat message is a copy, not the report. The same
block is the Supervisor's final chat message. It is not the `delivery-report` page and not
Evidence. A taste decision (what the user wants) also ends with the flag. Write `DEBATED` only when ≥2
Advocate `Agent` calls ran for that question, naming each Advocate's option. A decision with no Advocates is
labelled `RULE`, `FACT` or `SAFER OPTION`, never `DEBATED`. A decision flagged `⚠ decided for you` is a choice, and is never labelled `FACT`. A
safety action a rule requires (for example the backup before a delete) is `RULE` without the flag.
At Risk Medium or High, a `RULE:` counts only when it names a written rule (`path:line`,
`path § <heading>`, or `docs/claude-md/tracks.md` `### <section>`), and a `FACT:` needs a Citation
(`path:line "quoted text"`); without one it is a choice and must be `DEBATED`. Good: `2. backed up the CSV
— RULE: `docs/claude-md/tracks.md` `### Stops that stay``. Bad: `1. kept recurring.csv — RULE: Surgical Changes`.
`Memory:` records the diff-driven memory pass you run before you stop: each entry written, or `nothing new`.
After an auto verify pass the hook, never you, adds `Closed: row moved to Done <date> — …` and moves the row,
or adds `Paused: done not moved — <reason>`. It moves the row only when this block holds `Mode: auto`, a
numbered decision, `Checks:`, `Memory:`, the `Not done:` auto verify slot with its result, and `Not done:`
naming the merge — no `<...>` left (`docs/claude-md/tracks.md` `### Auto close-out`).
With `/verify (yours)`, your pass goes in the `verify` row below: Result `☑ pass`, Notes `/verify by the user, session <id>, commit <sha>`.

## Auto decisions

Mode: auto
1. <what was decided> — RULE: <the rule>
2. <what was decided> — FACT: <path>:<line> "<quoted text>"
3. <what was decided> — DEBATED: <option> (Advocate 1: <its proposal>; Advocate 2: <its proposal>) ⚠ decided for you — please review
4. <what was decided> — SAFER OPTION: <why> ⚠ decided for you — please review
Paused: <only when a stop that stays paused the task: which one, and why>
Checks: tests `<command>` — <result>; reviews <skill — result>; real run `<command>` — printed `<what it printed>` (auto-checked, not /verify)
Memory: <each entry the memory pass wrote, as `file — entry` | nothing new>
Not done: merge (yours); <auto verify: running (T182) | auto verify: <result> | /verify (yours), with [admin] only after the one retry also ended blocked>

-->

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/app/src/brain_routes.rs` (4 new tests: `settings_run_each_command_and_answer_its_fields`, `a_failed_command_is_unknown_for_its_field_only_and_no_timer_is_unavailable`, `each_settings_act_runs_exactly_its_fixed_argument_list_and_none_runs_the_chat`, `a_settings_value_that_fails_its_check_is_refused_and_nothing_runs`); `rust/crates/core/src/brain.rs` (3: `each_setting_is_read_from_what_easy_brain_prints`, `a_failed_or_unknown_print_is_unknown_and_no_timer_command_is_unavailable`, `profile_names_are_folder_names`); `web/src/BrainView.test.jsx` (`describe('settings (T186, FR-161)')`, 11 tests). AC1 -> settings route tests; AC2 -> act-table + refusal tests; AC3 -> vitest rows/Ask/switch text; AC4 -> vitest first-run test + 3 real-run shots; AC5 -> `none_runs_the_chat` (no `chat` argument in any run) + vitest `no settings control starts or stops the brain chat`. |
| Verification command run | ☑ pass | Ran in `wt-T186` via `scripts/agent_ws.py run --` (the guide's command, package `easy-personal-rs`): `cargo test -p easy-personal-rs brain_routes` -> `test result: ok. 59 passed; 0 failed` (55 before T186, +4); `cargo test -p easy-personal-core brain` -> `ok. 52 passed; 0 failed`; `cargo clippy --workspace -- -D warnings` -> `Finished`, no warning; `cargo fmt --check` exit 0; `npx vitest run src/BrainView.test.jsx` -> `Tests 207 passed (207)`; `npm run build` -> `built in 180ms` (only the usual chunk-size notice). |
| Negative cases hold | ☑ pass | Mutation on `brain_routes.rs` (`git diff --stat`: `1 file changed, 3 insertions(+), 3 deletions(-)`): removed the `..` check of `repo_add`, the `uid` check, and the listed-profile check. `cargo test a_settings_value` went red: `assertion left == right failed: {"act":"repo_add",... "path":".../my -repo/../my -repo"} ... "ok":true  left: 200 right: 400`. Restored with `git checkout`; tree clean. Real run (below) re-proves each refusal on the rebuilt binary: `loop 7` -> `minutes must be one of 1, 2, 5, 10, 15, 30`; `repo_add /etc/../etc` and `-x` -> 400 path words; `repo_add /etc` -> `there is no folder of yours at this path. Nothing was done`; `profile claude-zzz` -> `easy-brain profile --list does not list this profile. Nothing was done`; no `confirmed` -> `confirmed must be true`; `act: chat` -> unknown act; none of these refusals reached the fake `easy-brain` (argv log). |
| verify | ☐ pass / ☐ fail / ☐ N/A | [leave it: the auto verify hook writes this row, with its run record. If you ran /verify yourself, tick pass and make the whole Notes cell "/verify by the user, session <id>, commit <sha>" (the full 40-character commit). The merge gate counts no other row, even with the word "pass" in it] |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Reviewed: the whole `main...5d3ec3cf` diff of `brain_routes.rs` (act table, `Brain::act` checks, `settings`), core `brain.rs` parsers, `BrainView.jsx` Settings / NotSetUp / Tickets, `api.js`, `brain.css`, `leak_rust.py`, PRD/DDR/README text; easy-brain's real output shapes in the sibling `easy-brain` repo (`src/core/tick.rs:175-207`, `src/core/accounts.rs:92-115`, `src/surfaces/cli.rs:944-2045`, `src/core/contract.rs:93` `LOOP_CHOICES`). Skipped: the 52 PNGs beyond 2 sampled (`T186-3-1b-settings-open-375.png`, `T186-3-9e-timer-unavailable-1280.png`), unrelated tabs. `Outside the list:` lines: `docs/ddr/0014-...md` (the decision covers the new read, as T185 did: holds) and `rust/parity/leak_rust.py` (the leak scanner must ask the new route: holds; no acceptance criterion changed). |
| Full smoke suite still green (no regression) | ☑ pass | `cargo test --workspace` -> 1695 passed, 0 failed over every `test result` line (exit 0); `npx vitest run` (whole web) -> `Test Files 66 passed (66)`, `Tests 2443 passed (2443)`; `rust/parity/leak_rust.py` (main's venv python, `env -i`, built binary linked as `rust/target`, link removed after) -> `check T184 brain settings  ok (status 200, [])`, `check T184 the fake easy-brain ran next and recover only  ok`, `leak check: 0 hits over 42 canaries, 1634 surfaces, 3318196 bytes`. |
| **Companion score (easy-verifier)** | ☑ N/A | Not run: no easy-verifier score was asked of this review. |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | Real-run shots `docs/design/brain-parity/shots/T186-*.png` (52 files, one per step of `user-steps.md` sections 0 and 3, each at 375 and 1280). Sampled and read: `T186-3-1b-settings-open-375.png` (one stacked block per setting, Profile / Repos / Brain folder / Desktop notices / Claude Desktop / Loop interval / Remote Control / Timer, "Loop runs as code: off", the "The chat uses it from its next start." note under Loop and Remote Control) and `T186-3-9e-timer-unavailable-1280.png` ("Loop runs as code: not available — update easy-brain", *Turn on* disabled, label left and state right). Earlier cards unchanged in the diff (only `Tickets` empty text changes, pinned by the repointed vitest). Not independently re-shot: I did not drive a browser; the shots are the implementer's real-run captures. |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | CSS audit of `git diff main...5d3ec3cf -- web/src/brain.css`: 17 added lines use only `var(--space-*)`, `var(--color-border)`, existing classes (`field`, `muted`, `actions`, `card`); no new colour or font literal. |
| **UI: Responsiveness at target viewports** | ☑ pass | 375 and 1280 (guide's two layouts): `@media (max-width: 767px)` collapses the row grid to one column; 375 shot shows no horizontal scroll and 44px controls. Tablet N/A per guide. |

---

## Demonstration

> Anchors what this task delivered to an observable before/after pair. BEFORE has no `N/A` path:
> if the task changes executable code, BEFORE is a pasted, timestamped terminal capture taken
> **before any implementation commit exists**; if it does not (docs, templates, skill-instruction
> text), BEFORE is the **verbatim prior content** of what changed — a quoted excerpt, not a command.

**BEFORE**: captured on the T185 base (`05bd484e`, branch `T186`) before the first T186 commit, by the implementer:

```
2026-12-20T03:11:55Z
$ git rev-parse --short HEAD
05bd484e
$ grep -n "brain/settings\|repo_add\|mcp_install\|\"timer\"\|Loop runs as code\|Set up the brain folder" rust/crates/app/src/api.rs rust/crates/app/src/brain_routes.rs rust/crates/core/src/brain.rs web/src/BrainView.jsx web/src/api.js
exit 1   (no match: no settings route, no settings acts, no timer switch, no set-up button)

2026-12-20T03:12:00Z
$ cd rust && cargo test -p easy-personal-app brain_routes          (the guide's Verification Command, as written)
error: package ID specification `easy-personal-app` did not match any packages
help: a package with a similar name exists: `easy-personal-rs`

2026-12-20T03:12:01Z
$ cd rust && cargo test -p easy-personal-rs brain_routes           (the app package's real name)
test result: ok. 55 passed; 0 failed; 0 ignored; 0 measured; 549 filtered out; finished in 6.04s
```

**AFTER**: captured by the reviewer on commit `5d3ec3cf` (branch `T186`), 2026-12-20, in `wt-T186`:

```
$ cd rust && cargo test -p easy-personal-rs brain_routes        (the guide's command, package easy-personal-rs)
test brain_routes::tests::settings_run_each_command_and_answer_its_fields ... ok
test brain_routes::tests::a_failed_command_is_unknown_for_its_field_only_and_no_timer_is_unavailable ... ok
test brain_routes::tests::each_settings_act_runs_exactly_its_fixed_argument_list_and_none_runs_the_chat ... ok
test brain_routes::tests::a_settings_value_that_fails_its_check_is_refused_and_nothing_runs ... ok
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 549 filtered out; finished in 6.06s

$ cd web && npx vitest run src/BrainView.test.jsx
 Tests  207 passed (207)

Real run: `easy-personal-rs serve --no-ingest` with `env -i HOME=<temp> PATH=/usr/bin:/bin:<temp>/bin` (checked in /proc/<pid>/environ:
HOME=/tmp/claude-1000/s/547683934479/scratchpad/T186-reviewer/home, PATH=/usr/bin:/bin:<that>/home/bin), a fake `easy-brain` in <temp>/bin
that prints no `timer` command, over HTTP with the per-run token:
GET /api/brain/settings -> {"loop_minutes":10,"notices":"off","profile":"/h/.claude-b (config.json)","profiles":[{"brain":false,"name":"claude","path":"/h/.claude"},{"brain":true,"name":"claude-b","path":"/h/.claude-b"}],"remote_control":"on","status":"ok","timer":{"every":null,"state":"unavailable"}}
GET without token -> 403
POST /api/brain/run {"act":"loop","minutes":7,"confirmed":true} -> {"error":"minutes must be one of 1, 2, 5, 10, 15, 30"}
POST ... {"act":"repo_add","path":"/etc/../etc"} -> {"error":"path must be an absolute folder path with no .. in it"}
POST ... {"act":"repo_add","path":"/etc"} -> {"error":"there is no folder of yours at this path. Nothing was done"}
POST ... {"act":"profile","name":"claude-zzz"} -> {"error":"easy-brain profile --list does not list this profile. Nothing was done"}
POST ... {"act":"profile","name":"claude"} -> {"cut":false,"hidden":false,"lines":["did profile -- claude"],"ok":true}
POST ... {"act":"timer","on":true} (no confirmed) -> {"error":"confirmed must be true: this runs easy-brain on your computer"}
fake easy-brain argv log: repo add -- <folder> / profile --list / profile --list / profile -- claude / timer install / init --update   (no `chat`, no refused call)
```

**DELTA**: From the Brain tab a user can now read and change the brain's settings (profile, repos, init and init --update, desktop notices, Claude Desktop MCP install, loop interval, Remote Control, and the loop-as-code timer shown as "Loop runs as code: on / off / not available") and set the brain folder up on first run, each through the installed `easy-brain` after a confirm step, where before the page could only tell them to run those commands in a terminal.

**WITNESS**: the fresh-context reviewer (`Reviewer: T186`), 2026-12-20 on commit `5d3ec3cf`; its Bash calls (build, tests, the temp-HOME real run, the mutation run, the leak check) are in `memory/event-trace/T186.jsonl` of the main checkout. The implementer's BEFORE capture above is separate.

---

## Verdict (reviewer, fresh context, 2026-12-20, commit `5d3ec3cf`)

**PASS** — 0 P0, 0 P1, 0 P2, 3 P3.

Skills: the `code-review` and `security-review` skills were not invocable from this reviewer's tool set; both reviews were done by hand against their P0-P3 scale and the checklists below. The Supervisor may rerun the skills if the merge gate wants the HTML reports.

### Acceptance criteria (trace)

| # | Criterion | Result | Evidence |
|---|-----------|--------|----------|
| 1 | `GET /api/brain/settings` runs `profile`, `profile --list`, `notify`, `loop`, `remote-control`, `timer`; typed answer; failure = `unknown` for its field only; repos from `config.json` | pass | `settings_run_each_command_and_answer_its_fields` (exact argv order, exact JSON, no `sk-ant` canary, 403 without token); `a_failed_command_is_unknown_...` (timeout 1 s on `notify` leaves others read; `no_program`); real run printed the JSON above. Repos come from `data.config.repos` in `SettingRows` |
| 2 | Act table: `profile`, `repo_add`, `init`, `init_update`, `notify`, `mcp_install`, `loop` (1,2,5,10,15,30), `remote_control`, `timer` | pass | `each_settings_act_runs_exactly_its_fixed_argument_list_...` (11 bodies, exact argv, none contains `chat`); `a_settings_value_that_fails_its_check_...` (24 refusals with the count of runs); `LOOP_MINUTES` equals easy-brain's `LOOP_CHOICES` (`easy-brain/src/core/contract.rs:93`) |
| 3 | Settings card; careful Ask for Use profile, init --update, MCP install, timer remove; switch words; "next start" note | pass | `BrainView.jsx` `careful: true` on exactly those four; `TIMER_WORDS`; `NEXT_START` note on Loop and Remote Control; vitest 207 pass; shots read |
| 4 | First run: *Set up the brain folder* runs `init`, tab reads again | pass | `NotSetUp` + vitest (with and without program); shots `T186-0-1a..1c` |
| 5 | No path runs `chat --detach` or `--stop` | pass | no `Act` of T186 builds a `chat` argument (diff read); route test asserts no logged arg contains `chat`; vitest `no settings control starts or stops the brain chat`; real-run argv log has no `chat` |

### Security review (Risk High; NFR-002, NFR-008, DDR-0012/0014)

- Argument injection: every free value goes after `--` (profile name, repo path) or is a closed set (loop minutes, on/off words); `profile` also needs a name of a fresh `profile --list`; `repo_add` needs an absolute path, no NUL, no `..` part, an existing directory owned by this user (checked at the call). Mutation run shows each check is pinned by a test. Pass.
- Guard and confirmation: the GET answers 403 without the token (test + real run); every act needs `confirmed: true` (real run: refused without it); an unknown act or unknown field is 400. Pass.
- Secret / content leak: every printed text goes through the core's `checked`; the planted `sk-ant-api03-...` in a profile path is `{"hidden": true}`; `leak_rust.py` over the new route: 0 hits over 42 canaries and 1634 surfaces. Pass.
- Never run the real easy-brain: all runs here used a temp HOME, a fake `easy-brain`, `PATH=/usr/bin:/bin:<temp>/bin`, verified in `/proc/<pid>/environ`; the real binary was never started. The first real-run server was started from a binary I had mutated (my own mutation test); I noticed it from the argv log (refusals did not hold), killed it, rebuilt from the restored source and reran, so every real-run line above is from the clean build.
- Dangerous acts by design (owner parity, DDR-0014): `init --update` (replaces the chat's `CLAUDE.md`), `mcp --install` (writes Claude Desktop's config), `timer install|remove` (systemd user unit), `remote-control on` (claude.ai access). Each is one fixed command of the owner's own easy-brain on a confirmed click; the four risky ones use the careful Ask and say what changes. The app itself writes none of those files. Acceptable.

### Findings

| # | Sev | Finding | Where | Suggested fix |
|---|-----|---------|-------|---------------|
| 1 | P3 | `PROJECT_SPEC.md` Critical Constraints "Brain page" still lists only `on`/`off`, `request add`, `answer`, `chat --detach|--stop`, `stop`/`resume`. T184's `next` and acts (DDR-0014) and now T186's `profile`, `repo add`, `init`, `init --update`, `notify`, `mcp --install`, `loop`, `remote-control`, `timer` (one writes Claude Desktop's config, one a systemd user unit) are not named there. The DDR carries them, the spec's constraint does not (pre-existing drift from T184, widened here). | `PROJECT_SPEC.md:134` | Supervisor: add one clause naming DDR-0014's closed act table so agents reading the spec see the limit |
| 2 | P3 | `Brain::settings` runs six commands in series under a blocking `run.lock()`, each up to the 10 s limit, so a hung `easy-brain` holds the lock up to about 60 s and every acting call gets 409 "busy" meanwhile; a spawned blocking thread waits per extra read. Same shape as `records()` (T185), and the page reads only on open, after an act and on *Read again*. Not a regression. | `rust/crates/app/src/brain_routes.rs` `Brain::settings` | Optional: `try_lock` and answer busy as `act` does, if a hang is ever seen |
| 3 | P3 | The timer's real output shapes (`timer: installed, every N min`, `timer: not installed`, `timer: not enabled; ...`, `timer: removed`) could not be run (the installed easy-brain has no `timer`; branch `T084-tick` is not a local ref). I checked the parser against easy-brain's merged-in-tree source `src/core/tick.rs:175-207`, which matches; the first install of the newer easy-brain is the real test. | `rust/crates/core/src/brain.rs` `setting` | None now; recheck once easy-brain with `timer` is installed |

Not run / not judged: easy-verifier companion score; a browser-driven pass (the shots are the implementer's, two read by me); `verify` row (left to the auto hook).
