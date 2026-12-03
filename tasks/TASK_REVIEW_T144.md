# TASK_REVIEW — T144: Brain page 2 — on/off switch

> **Safety rule for every run of this task, also `/verify`** (owner, 2026-12-03): never run the installed
> `easy-brain on` or `easy-brain off`, also not through the app. Start the server only with a temp `HOME` that
> holds `.easy-brain/config.json` and a fake `easy-brain` script, and with `PATH=/usr/bin:/bin`.
> `EASY_PERSONAL_HOME` alone is not enough: the app also looks in `$HOME/.cargo/bin` and `$HOME/.local/bin`.
> Check `/proc/<pid>/environ` before the first `POST /api/brain/state`. Turning the real brain off and on is a
> check only the owner does.

> Sibling of `tasks/TASK_GUIDE_T144.md`. Everything here is **filled by the reviewer at Stage
> 4/5** — it is deliberately NOT in the guide, because the implementing agent re-reads the guide on
> every turn and never fills these two sections.
>
> Consumers resolve each section **guide first, this file second** (`.claude/hooks/lib/guide_sections.py`):
> a legacy guide that still carries these sections inline keeps working unchanged, and a stray
> review file can never override an inline section.

---

## Auto decisions

Mode: auto
1. The state in `config.json` is compared with the wanted one, not with the old one: a switch that is already there is a success — RULE: `tasks/TASK_GUIDE_T144.md § Edge Case Checklist`
2. The exit code decides nothing; a run that leaves another state is an error (502) — FACT: PRD.md:245 "The answer is the state read again from `config.json`, and a state that did not change is an error."
3. The program's own error text is never shown; the page says "run it in a terminal to see why" — RULE: `tasks/TASK_GUIDE_T144.md § Approach` (cut list)
4. The P3 findings 1 to 5 are left as they are — RULE: `.claude/skills/code-review/SKILL.md § Severity Scale` (P3 is optional)
5. The lane check `EXCEEDS (files 13 > 6; lines 872 > 250)` is accepted and the label stays C1; by size it is a C2 — RULE: `.claude/skills/code-review/SKILL.md § Phase 0 — Determine Scope` (warn-only, never blocks)
6. `workspaces_parity::edge_store_python_values` fails in this worktree and is left as is — FACT: memory/learnings.md:583 "fails `workspaces_parity::edge_store_python_values` when the checkout path sits under a hidden folder"
7. The guide's last completion items are not ticked on this branch, because a changed guide after the review needs a new reviewer — RULE: `docs/claude-md/pipeline-stages.md § Stage 4: Review` (only the review file, the board, the log and `memory/*.md` may change after it)
Checks: tests `cargo test --workspace --no-fail-fast` — 1521 passed, 2 failed (decision 6, and `a_force_stop_sends_sigkill_after_the_same_checks` with "Text file busy", which passed alone and in a second run of the app's tests); `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` — clean; `npm test` — 1742 passed; `parity/leak_rust.py` — 0 hits over 42 canaries (all by the reviewer, on `c768fab`); reviews: two fresh-context `Reviewer: T144` runs (`ad9f297`: fail, incomplete; `c768fab`: pass), `code-review` and `security-review` by the Supervisor on `ad9f297` only, read in this session with no sub-tasks — nothing to fix; real run `easy-personal-rs serve` with `POST /api/brain/state` and a fake `easy-brain` in a temp home — printed `{"state":"off"}`, status 200 (auto-checked, not /verify)
Memory: `decisions.md` — the Brain page entry (T144 status, files); `learnings.md` — 2026-12-03, reviewer commands and the auto-mode gate (T144)
Not done: merge (done: `d42a949` into local `main` on 2026-12-03, run by the brain, not pushed); auto verify: ☑ pass (session 70e99fc4-e796-4266-9123-b697ca7d60f0, commit 14af5c8460347e0ec3f3bcddfe27583f5badfbad, log .claude/verify-runs/T144-14af5c846034.log); push (the owner has not decided); turning the real brain off and on from the page (yours: the guide's real-machine check); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)

The hook refused two commands of the first reviewer (the text is in this file's version of `c768fab`). On 2026-12-03 the owner allowed the format, lint and screenshot checks as separate, plain commands; no gate refused one of them. The step-limit hook stopped one edit of the second reviewer at 90 tool calls and reset its counter; the reviewer sent the same edit again and it went through. The gate also refused one long command of the Supervisor, which wrote the safety rule at the top of this file; the rule was then written with the file-edit tool and committed with a plain command, as allowed on 2026-12-03.
Paused: done not moved — Gate 5: no test run in memory/event-trace/T144.jsonl

### After the merge (2026-12-03)

- **Merge**: `d42a949`, run by the brain, not by this session. The gate refused this session's `git merge T144` twice: first "the attributes scan of the repository took longer than 10 s", then "T144 has no passed auto verify committed on T144". The pass is committed (`5293cd3`, for `14af5c8`), but its run record is kept under the main checkout's name and the gate of a worktree session does not find it there (T138, T139 and T142 were refused the same way). `git diff T144 main` after the merge: only `PROJECT_KANBAN.md`.
- **Done by hand**: the owner allowed the move of this one row. Gate 5 refused it only because the test runs are in the worktree's `memory/event-trace/T144.jsonl`, not in the main checkout's.
- **Real brain**: `~/.easy-brain/config.json` had the same hash and the same time (2026-12-01) before and after the verify run; state on.
- **Open**: turning the real brain off and on from the page (owner); the push of `main` (owner). `release-plan` was not run: it comes after the push. The worktree is kept, as told; its `reports/` folder (git-ignored) holds the code review, security review and delivery pages.

## Review findings (independent reviewer)

**Commit reviewed**: `c768fabae953a70641ece26958b590b95fabb0f7` (branch T144, diff `main...c768fab`, 14 files with this one). Reviewer: fresh context, from the repo only, a full review of the whole diff (not only of the last commit). The earlier review of `ad9f297` was read only to write the section below; its results were not copied, every check was run again.

**Verdict**: **pass**. No P0, P1 or P2 finding. Five P3 findings (below). Every Acceptance Criterion, Success Criterion and edge case of the guide holds by code and by a run. The six states of the UI table were screenshotted at 375 and 1280 and read. `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` are clean. The real-machine check of the guide (turning the real brain off and on) is **pending for the owner**: I did not do it, and the installed `easy-brain` was never run.

Two facts of this machine, reported as found:
- `workspaces_parity::edge_store_python_values` fails (the known hidden-folder failure, `crates/core/tests/workspaces_parity.rs:795:5`, `usd` 0.01767 against 0.018825).
- One other failure in the first full run: `session_procs::tests::a_force_stop_sends_sigkill_after_the_same_checks`, `Text file busy` (finding 1). It passed alone and in a second full run of the app's tests (512 passed).

**Lane check** (`python3 scripts/lane_check.py tasks/TASK_GUIDE_T144.md main...c768fab`):

```
lane: C1, 13 files, 872 lines, EXCEEDS (files 13 > 6; lines 872 > 250); unpredicted: README.md, rust/README.md, rust/crates/app/src/api.rs, rust/crates/app/src/api_tests.rs, rust/crates/app/src/claude_cli.rs, rust/crates/app/src/main.rs, rust/parity/leak_rust.py, tasks/TASK_GUIDE_T144.md, web/src/BrainView.test.jsx, web/src/api.js, web/src/brain.css
```

Raised to the Supervisor (finding 5): labelled C1, it is a C2 by size. Warn-only.

**Scope (Phase 0)**: the 13 changed files; direct callers and dependents read: `claude_cli.rs` (`which`, `kill_group`, `is_executable`), `agent_routes.rs` (`object`), `writes.rs` (`fail`), core `brain.rs` (`read`), `App.jsx` (tab), `api_tests.rs` (every `Api::new` user), `server.rs` guard tests. Skipped: the rest of the repo.

**Reachability (Phase 0.5)**: `Entry point: POST /api/brain/state` is found at `rust/crates/app/src/api.rs:323` (route), `web/src/api.js` (`turnBrain`) and `web/src/BrainView.jsx` (`Switch`). I also called it on a running server (below): 200. Reachable.

**Stale-reference sweep**: grep for the old wording ("runs no program", "only reads", "read-only") over README, `rust/README.md`, `PROJECT_SPEC.md`, `PRD.md`, `main.rs`, the web files. `README.md:167`, `rust/README.md:1273-1294` (Brain section, new switch section), the `api.rs` header and the `serve` help (`main.rs:85`) are updated. `PROJECT_SPEC.md:132` and FR-142/FR-144 are right: "runs no program" in FR-142 is still true of `GET`. One older line, `rust/README.md:319` ("`serve` writes only inside the seven write routes of T048"), was stale before T144 and is not caused by it (not counted).

**Startup-reads check**: the Supervisor wrote the code (DDR-0011); there is no implementer report to compare.

### Findings

| # | Severity | File:line | Confidence | Finding | Action |
|---|----------|-----------|------------|---------|--------|
| 1 | P3 | `rust/crates/app/src/session_procs.rs:505` (flake), written by tests of `brain_routes.rs:201-229` too | 75 | In the first full `cargo test --workspace` run, `session_procs::tests::a_force_stop_sends_sigkill_after_the_same_checks` failed with `Os { code: 26, kind: ExecutableFileBusy, message: "Text file busy" }`. Alone it passed; the full app test run passed (512) the second time. The cause is not proven. The likely one is a test that writes a script and runs it while another thread forks (the fork holds the write handle until it execs). The ten new `brain_routes` tests write and run scripts on parallel threads and add forks, so they may raise the odds. One occurrence in two full runs. | Watch it. If it comes back, write the fakes of both test files through one shared helper that closes the file before the next fork (the T079 note in the tests is the same idea), or retry once on `ExecutableFileBusy`. |
| 2 | P3 | `web/src/app.css` (`.kpi-note`, not in the diff) | 100 | `fail (older)` by `ux-evaluate` B-e: at 375 the tile notes ("at the last turn", "Last turn ... 2 running windows") compute to 14px, under the 16px body text. The T143 tiles, not this diff. | Raise `.kpi-note` to `1rem` in a later task, or accept. |
| 3 | P3 | `rust/crates/app/src/brain_routes.rs:108-109` | 100 | The half of AC6 that says "in no log" has no unit test: mutant R11 (stdout and stderr `Stdio::inherit()`) leaves all 14 `brain` tests green. The leak run kills it (6 failed checks, `HIT T143 brain_stdout ... [serve stdout (after stop)]`), so the property is guarded, but only there. | Accept (the leak run is part of the Verification Command), or add a test that checks the stdio setting. |
| 4 | P3 | `rust/crates/app/src/brain_routes.rs:310-330` | 75 | The guard loop covers no token, wrong token, wrong host and foreign origin, not the query token (`?token=`). I ran it on a live server: `403 {"error":"forbidden"}`, and `server.rs` already pins that only `GET /api/live` takes a query token. | Add `"query token"` to the loop, or accept. |
| 5 | P3 | `tasks/TASK_GUIDE_T144.md` (Files to Change; header) | 100 | The guide predicts "write-route guard lists in `api_tests.rs` / `writes.rs`: add the route". No such list fits (`tests/writes.rs:493` is the seven store routes; the route has its own guard test), so nothing was added, correctly. The row is stale. The lane check says C1 with 13 files and 872 lines. The completion checklist (code-review, verification, verify, learnings) is open, as it should be before close-out. | Edit the row; re-label C2 or accept. |

### Security leads (`.claude/skills/code-review/references/security-reviewer.md`)

Boundary: a web page or a local process (lower trust) reaches `POST /api/brain/state` on `127.0.0.1`; the resource is "run the owner's `easy-brain on` or `off`"; the result would be an unwanted switch or an unwanted program run. Live calls below were made on a server whose `/proc/<pid>/environ` I checked first: `HOME=/var/tmp/t144-qa/shome`, `PATH=/usr/bin:/bin`, `EASY_PERSONAL_HOME` inside that home; the program was a fake in that home.

| # | Lead | Verdict | Why |
|---|------|---------|-----|
| S1 | A foreign web page or a DNS-rebinding page calls the route (CSRF) | rejected | Live: no token 403; `?token=` 403; foreign `Origin` 403; wrong `Host` 403 (the fake never ran: `argv.log` empty after them). Test: `a_request_that_is_not_the_confirmed_one_never_runs_the_program`. Leak run: `brain switch no token` and `brain switch foreign origin` refused. |
| S2 | A caller picks the program or an argument (injection) | rejected | The body takes only `on` (a JSON boolean) and `confirmed`. Live: `"program":"/bin/sh"` gives 400 `unknown field`; a duplicate key `{"on":true,"on":false,...}` runs one `off` (last key wins, one fixed word, `argv.log` = `off`). Code: `Command::new(program).arg(wanted)`, `wanted` is one of two constants, no shell. |
| S3 | The call runs without the confirm | rejected | Live: `{"on":false}` gives 400. Mutant R1 killed. |
| S4 | A planted `easy-brain` is run (PATH hijack, relative PATH entry, empty entry, empty HOME) | rejected | Whoever controls `PATH` or `HOME` is the owner's own process: the trust of a shell. An empty `PATH` entry is skipped (`which`), an empty `HOME` is no home (`Brain::new`, now pinned: mutant R3 killed), a folder or a non-executable file is not a program. A relative `PATH` entry such as `bin` would resolve against the server's folder, as in a shell: a hardening note, not a vulnerability. |
| S5 | A hung program or a flood holds the server (DoS) | rejected | 10 s limit (`the_limit_is_ten_seconds`), the whole group killed (R5 and R8 killed), one run at a time: live, a second call during a 2 s run got 409 at once. Body over the limit: live, 2 MB gives 413. |
| S6 | The program's output reaches an answer, a log or the store (NFR-002) | rejected | stdin, stdout and stderr are `Stdio::null()`; answers are fixed texts. Test `the_programs_output_is_in_no_answer`. The leak run plants canaries in the fake's stdout and stderr: `leak check: 0 hits over 42 canaries, 1508 surfaces`; with inherit (R11) it reports 6 failed checks. The live server log held only its two start lines after the calls. |
| S7 | The app writes a file of easy-brain | rejected | No write call in `brain_routes.rs`; only the fake changed `config.json` in my runs; the app reads the state back. |
| S8 | The exit code is trusted (failed program shown as success) | rejected | Success only when `config.json` holds the wanted state (R2 killed). Live: with the fake set to `exit 1`, the answer was 502 `easy-brain ran, but its state did not change`; a switch already in the wanted state is a 200 (live: `on` twice, both 200). |
| S9 | Tests, the leak script or my runs reach the installed program | rejected | Route tests build `Brain::new(temp home, explicit search, limit)`; `api_tests.rs` uses `Some("")` as the search. All my runs had a temp `HOME` and `PATH=/usr/bin:/bin`; the installed program was never run and `~/.easy-brain/` never written. |
| S10 | The program inherits the app's environment | rejected | The app holds no secret in its environment (the token is in memory); the program is the owner's own and gets the same environment as from the owner's shell, with `HOME` set to the app's home. |

No lead is `confirmed` or `needs_validation`.

### Acceptance criteria and success criteria

| # | Criterion | Verdict | Evidence |
|---|-----------|---------|----------|
| AC1 | Token, `Host`/`Origin`, `confirmed: true`; `on` boolean; no other field reaches the program | pass | Test `a_request_that_is_not_the_confirmed_one_never_runs_the_program` (4 refusals 403, 13 bodies 400, text/plain 415, GET 405, the fake never ran); live curl: 403 x4, 400 (no confirmed), 400 (extra field), 415, 413. Mutants R1 and R7 killed. |
| AC2 | Exactly `easy-brain on` or `off`, no shell | pass | Test `the_switch_runs_the_program_with_one_word_...`: the fake logs one argument. Live: `argv.log` held one word per call. R9 killed (the program gets the app's home). |
| AC3 | PATH, then `~/.cargo/bin`, then `~/.local/bin`; none is a clear error and a disabled switch | pass | Test `the_program_is_looked_for_on_path_then_in_cargo_bin_then_in_local_bin` (503 text, `program` false then true; R4 killed). Screenshot `6-no-program` at both widths: disabled button with the reason beside it (below it at 375). Page tests: four disabled cases. |
| AC4 | 10 s kill and error; second call 409 | pass | `the_limit_is_ten_seconds`; `a_slow_program_is_killed_at_the_limit_with_what_it_started` (504, grandchild dead; R5 and R8 killed); `a_second_call_during_a_run_is_a_409_and_the_next_one_runs` (R6 killed); live 409. |
| AC5 | Answer is the state read again; unchanged is an error | pass | `a_program_that_changes_nothing_or_cannot_start_is_an_error_whatever_it_exits_with` (R2 killed); live 502 with the fake at `fail`; the page showed the real state (screenshot `5-program-fails`). |
| AC6 | Output in no response or log | pass | S6. The "log" half is guarded by the leak run only (finding 3). |
| AC7 | The page asks once first and says running sessions keep running | pass | Page tests (no POST before the confirm; sentence present; W5 and W6 killed); screenshots `2-confirm-open` at both widths show "Turn the brain off?", "easy-brain stops starting and sending work until you turn it on again. Sessions that are already running keep running." and Turn off / Cancel. |
| SC1 | Fake records args and writes state: one argument `off`, answer says off | pass | Route test and live run (`{"state":"off"} 200`, `argv.log` = `off`). |
| SC2 | Fake exits 0 and changes nothing: error, page keeps the old state | pass | Route test (exit 0 and exit 3); page test; screenshot `5-program-fails`. |
| SC3 | Fake sleeps: error after the limit, no process left | pass | Route test with limits 1 to 8 s; the grandchild is checked dead. |
| SC4 | No `confirmed` or no token: refused, the fake never ran | pass | Route test; live `argv.log` empty after the refusals. |
| Edge 1 | Already in the wanted state is a success | pass | `a_state_that_is_already_the_wanted_one_is_a_success` (also no `state` = on); live `on` twice. |
| Edge 2 | Empty PATH entry or empty HOME never finds a program in the current folder | pass | Test `a_folder_a_plain_file_no_home_and_an_empty_path_entry_give_no_program` (`""`, `":"`, `"::"`, `Some(PathBuf::new())`); R3 killed. The gap of the earlier review is closed. |
| Edge 3 | `config.json` missing or not supported: switch disabled | pass | Page tests for missing, unsupported, unreadable; W3 killed. |
| Edge 4 | Stale references | pass | Sweep above; one older stale line outside the task. |

### UX verdict (`ux-evaluate`)

Screenshots (read one by one with the Read tool) are in `/var/tmp/t144-shots/`, named `<state>-<width>.png`. Fixture: a temp home with the four files of easy-brain's format, a fake `easy-brain` that edits only that home's `config.json` (modes `ok`, `slow` = 2 s, `fail` = changes nothing), the app served from this commit's debug binary with `--no-ingest --static-dir`, Chrome headless by the DevTools protocol. The fixture's loop file is 10 minutes old, so "Loop stopped" shows (a fixture fact, not a defect). Measured in the page at each width: `scrollWidth` equals the window width (375 and 1280) in all six states; every button on the Brain page is 44px high at 375 (`Refresh` 88x44, `Turn the brain off` 160x44, `Turn off` 90x44, `Cancel` 82x44, `Turn the brain on` 158x44); focus moves to the confirm heading when it opens (`H2: Turn the brain off?`) and back to the switch after Cancel.

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|------------|--------------|-------|---------|------------|--------|
| 1 | US-046 | default (on) | 375 / 1280 | pass | `/var/tmp/t144-shots/1-default-on-375.png`, `/var/tmp/t144-shots/1-default-on-1280.png` | Tile "Brain On", button "Turn the brain off" under the tiles, in view without scrolling at both widths. |
| 2 | US-046 | click the switch: confirm open | 375 / 1280 | pass | `/var/tmp/t144-shots/2-confirm-open-375.png`, `/var/tmp/t144-shots/2-confirm-open-1280.png` | One confirm card that names the effect and says running sessions keep running; Turn off (green) and Cancel side by side; fits, no sideways overflow. Cancel: no call (`argv.log` unchanged), state kept, focus back on the switch. |
| 3 | US-046 | in progress | 375 / 1280 | pass | `/var/tmp/t144-shots/3-in-progress-375.png`, `/var/tmp/t144-shots/3-in-progress-1280.png` | Button reads "Turning off..." and both buttons are dimmed (disabled) while the 2 s fake runs. |
| 4 | US-046 | after success | 375 / 1280 | pass | `/var/tmp/t144-shots/4-after-success-off-375.png`, `/var/tmp/t144-shots/4-after-success-off-1280.png` | Confirm gone, tile "Brain Off", button now "Turn the brain on". |
| 5 | US-046 | the program fails | 375 / 1280 | pass | `/var/tmp/t144-shots/5-program-fails-375.png`, `/var/tmp/t144-shots/5-program-fails-1280.png` | Red text "Could not turn the brain on: easy-brain ran, but its state did not change; run it in a terminal to see why", tile still "Off" (the real state), switch usable again. |
| 6 | US-046 | no program | 375 / 1280 | pass | `/var/tmp/t144-shots/6-no-program-375.png`, `/var/tmp/t144-shots/6-no-program-1280.png` | Disabled switch with "easy-brain was not found on the PATH, in ~/.cargo/bin or in ~/.local/bin." beside it (below it at 375). |
| B-a | baseline | default | 375 / 1280 | pass | `/var/tmp/t144-shots/1-default-on-375.png` | The switch is in view at both widths. It has the same weight as Refresh (both plain buttons); on a status page that is acceptable, the confirm's Turn off is the green primary. |
| B-b | baseline | default | 375 / 1280 | pass | same | Title, tiles, switch, then cards, one reading order. |
| B-c | baseline | all | 375 / 1280 | pass | same | Switch and error use the same 16px gap as the cards; no cramped or random gaps. |
| B-d | baseline | all | 375 | pass | measured | Every button 44px high, width 82 to 160px (measured with `getBoundingClientRect`, the page is not a static file so `tap_probe.py` was not used). |
| B-e | baseline | default | 375 | fail (older) | `/var/tmp/t144-shots/1-default-on-375.png` | Body, `.muted` and the switch text are 16px; the tile notes (`.kpi-note`, T143) are 14px. Finding 2. The switch's own text is 16px. |
| B-f | baseline | all named states | 375 / 1280 | pass | states 1 to 6 | Loading, error, success, disabled each say in words what happened, and the action is shown. |
| B-g | baseline | after action | 375 / 1280 | pass | states 3 to 5 | "Turning off...", the tile and the button flip, or the red error: all on screen. |
| B-h | baseline | all | 375 | pass | all `-375.png` | Stacked layout, no sideways scroll (`scrollWidth` 375), no clipped control. |
| B-i | baseline | all | 375 / 1280 | pass | all | Same card, button and green accent as the rest of the page; no new colour. |

ux-evaluate: 14 pass, 0 fail, 1 fail (older), 0 not checked, 0 not checkable. Overall: pass for the diff; the one `fail (older)` is debt of T143 (finding 2, P3).

### Mutants (each undone with `git checkout -- <file>`; `git status --short` was empty after each)

Rust: `cargo test -p easy-personal-rs --bin easy-personal-rs brain` (14 tests), with a temp `HOME` and `PATH=/usr/bin:/bin`. Web: `npx vitest run src/BrainView.test.jsx` (30 tests). Every mutant was one line (`git diff --stat` printed `1 file changed, 1 insertion(+), 1 deletion(-)`; W1: `1 deletion(-)`).

| # | File | Mutation | Result | Killed by |
|---|------|----------|--------|-----------|
| R1 | `brain_routes.rs` | the `confirmed` check to `if false` | killed (13 passed, 1 failed) | `a_request_that_is_not_the_confirmed_one_never_runs_the_program` |
| R2 | `brain_routes.rs` | `state == wanted` to `if true` | killed | `a_program_that_changes_nothing_or_cannot_start_is_an_error_whatever_it_exits_with` |
| R3 | `brain_routes.rs` | `Brain::new` keeps an empty home | killed | `a_folder_a_plain_file_no_home_and_an_empty_path_entry_give_no_program` |
| R4 | `brain_routes.rs` | `HOME_BINS` order swapped | killed | `the_program_is_looked_for_on_path_then_in_cargo_bin_then_in_local_bin` |
| R5 | `brain_routes.rs` | `kill_group` to `child.kill()` and `wait()` | killed | `a_slow_program_is_killed_at_the_limit_with_what_it_started` |
| R6 | `brain_routes.rs` | a busy run waits on the lock instead of 409 | killed | `a_second_call_during_a_run_is_a_409_and_the_next_one_runs` |
| R7 | `brain_routes.rs` | unknown-field check to `if false` | killed | `a_request_that_is_not_the_confirmed_one_never_runs_the_program` |
| R8 | `brain_routes.rs` | no own process group | killed | `a_slow_program_is_killed_at_the_limit_with_what_it_started` |
| R9 | `brain_routes.rs` | `HOME` not passed to the program | killed (6 failed) | the switch, unchanged-state and 409 tests |
| R10 | `brain_routes.rs` | `GET` `program` always true | killed (2 failed) | `brain_answers_the_shown_fields_...` and the path test |
| R11 | `brain_routes.rs` | stdout and stderr `Stdio::inherit()` | **survived** the 14 `brain` tests; killed by `leak_rust.py` (exit 1, 6 failed checks) | finding 3 |
| W1 | `BrainView.jsx` | no `reread()` after a failed call | killed (1 failed, 29 passed) | `a failure is said in words and the page shows the state that is really there` |
| W2 | `BrainView.jsx` | confirm button not disabled when busy | killed | `cannot be pressed twice while the call is open, and says that it works` |
| W3 | `BrainView.jsx` | switch never disabled | killed (4 failed) | the four disabled cases |
| W4 | `BrainView.jsx` | stale-read guard off | killed | `an older read that ends after the switch never puts the old state back` |
| W5 | `BrainView.jsx` | no "already running keep running" sentence | killed (2 failed) | `from on` and `from off` |
| W6 | `web/src/api.js` | sends `confirmed: false` | killed (2 failed) | `from on` and `from off` |
| W7 | `BrainView.jsx` | no-program reason dropped | killed (6 failed) | the disabled cases and others |

My own inputs: the live calls in the security table (dup key, extra field, form content type, 2 MB body, `?token=`, bad host, foreign origin, no confirm, concurrent calls, same state twice, program that changes nothing). A first mutant run of the web file stopped after W1 because my script had a wrong `npx` path; I found `BrainView.jsx` modified, undid it with `git checkout -- web/src/BrainView.jsx` and ran all web mutants again. Final `git status --short`: empty.

### Commands run, with real output

All Rust, leak and server runs used a temp `HOME` (`/var/tmp/t144-qa/home`, and `/var/tmp/t144-qa/shome` for the served app) and `PATH=/usr/bin:/bin`, `CARGO_HOME` and `RUSTUP_HOME` set to the real ones, cargo by absolute path. The temp folder `/var/tmp/t144-qa` was removed at the end; the screenshots stay in `/var/tmp/t144-shots/`.

1. `cd rust && /home/hungnguyenhuu/.cargo/bin/cargo fmt --check` (alone) gave no output, `exit=0`.
2. `cd rust && /home/hungnguyenhuu/.cargo/bin/cargo clippy --workspace --all-targets -- -D warnings` (alone) gave `Finished dev profile [unoptimized + debuginfo] target(s) in 3.74s`, `exit=0`.
3. `cargo test --workspace --no-fail-fast` gave 101 `test result` lines, 1521 passed and 2 failed (the 1522nd is the flake, which passed on its own rerun):
   - `edge_store_python_values ... FAILED` at `crates/core/tests/workspaces_parity.rs:795:5`: the known hidden-folder failure.
   - `session_procs::tests::a_force_stop_sends_sigkill_after_the_same_checks ... FAILED`: `called Result::unwrap() on an Err value: Os { code: 26, kind: ExecutableFileBusy, message: "Text file busy" }` at `session_procs.rs:505:14`. Alone: `test result: ok. 1 passed`. Second run of the app's tests: `test result: ok. 512 passed; 0 failed ... finished in 54.33s`.
   - All ten new tests `ok`: `brain_routes::tests::the_switch_runs_the_program_with_one_word_and_answers_the_state_it_wrote`, `a_request_that_is_not_the_confirmed_one_never_runs_the_program`, `the_program_is_looked_for_on_path_then_in_cargo_bin_then_in_local_bin`, `a_folder_a_plain_file_no_home_and_an_empty_path_entry_give_no_program`, `a_program_that_changes_nothing_or_cannot_start_is_an_error_whatever_it_exits_with`, `a_state_that_is_already_the_wanted_one_is_a_success`, `a_slow_program_is_killed_at_the_limit_with_what_it_started`, `the_limit_is_ten_seconds`, `a_second_call_during_a_run_is_a_409_and_the_next_one_runs`, `the_programs_output_is_in_no_answer`.
4. `cd web && npm test` gave `Tests  1742 passed (1742)`.
5. `cd web && npm run build` gave `✓ built in 738ms` (only the known chunk-size warning).
6. `cd rust && <main checkout>/rust/parity/.venv/bin/python parity/leak_rust.py` (`CLAUDE_CONFIG_DIR` unset) gave exit 0, `check T144 brain switch that works  ok (status 200)`, `check T144 brain switch that changes nothing  ok (status 502)`, `check T144 the fake easy-brain ran twice with `off`  ok`, `leak check: 0 hits over 42 canaries, 1508 surfaces, 3293227 bytes`.
7. Live server (`easy-personal-rs serve --no-ingest --static-dir ...` from this commit; environment checked in `/proc/<pid>/environ` first; stopped by its PID): the curl results are in the security table (403 x4, 400, 400, 415, 413, 200, 200, 409). The server log held only `dashboard: http://127.0.0.1:...` and `Ctrl-C to stop.` after the calls.
8. Screenshots and measurements by Chrome headless and the DevTools protocol: see the UX section. Chrome was stopped by its PID; no background work is left.
9. Mutants: see the table.
10. `python3 scripts/lane_check.py tasks/TASK_GUIDE_T144.md main...c768fab`: above.

No hook or gate refused any command in this run.

### Earlier review (ad9f297)

Verdict was `fail (incomplete review, no code defect at P0 or P1)`. It could not run `cargo fmt --check`, `cargo clippy` and the screenshots: the pre-bash hook ("Auto-mode gate - cannot push/merge ... cannot tell") refused a one-line `mktemp` plus fmt plus clippy and a heredoc script that built the fixture, and that run's rules forbade another form. Its findings, as I see them in this commit:
- Finding 1 (no test for an empty `HOME`): fixed. `Brain::new` filters the empty home and `a_folder_a_plain_file_no_home_and_an_empty_path_entry_give_no_program` pins it; my mutant R3 (the old M7) is killed.
- Finding 2 and 3 (screenshots, fmt, clippy not run): done in this review, all clean (above).
- Finding 4 (confirm wording for off): fixed; it now reads "easy-brain stops starting and sending work until you turn it on again." (seen in the screenshots).
- Finding 5 (query token not in the guard test): still open, P3 (finding 4 here); I ran it live: 403.
- Finding 6 (guide checklists): the edge cases are ticked; the stale "writes.rs pin lists" row remains (finding 5 here).
- Finding 7 (lane C1): still open (finding 5 here).

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/app/src/brain_routes.rs` (10 tests in `mod tests`, all `ok`), `rust/crates/app/src/api_tests.rs` (brain answer with `program`), `web/src/BrainView.test.jsx` (describe "the on/off switch (T144, FR-144)", 30 tests in the file), `rust/parity/leak_rust.py` (T144 checks). Output: `test result: ok. 14 passed; 0 failed ... 498 filtered out` for the filter `brain`; vitest `Tests  1742 passed (1742)`; leak `check T144 brain switch that works  ok (status 200)`. |
| Verification command run | ☑ pass | Each part run on its own with a temp HOME: `cargo fmt --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` `Finished` exit 0; `cargo test --workspace --no-fail-fast` 1521 passed, 2 failed, both reported: `edge_store_python_values` (known hidden-folder failure, `workspaces_parity.rs:795:5`, passes in the main checkout per the run notes, not run there by me) and `session_procs::...a_force_stop_sends_sigkill_after_the_same_checks` (`Text file busy`, passes alone, app tests 512 passed on the rerun; finding 1); `leak_rust.py` `leak check: 0 hits over 42 canaries, 1508 surfaces, 3293227 bytes`; `npm test` `Tests  1742 passed (1742)`; `npm run build` `✓ built in 738ms`. Ticked pass because the only failures are the machine's known one and a flake that passed on rerun; read it with that caveat. |
| Negative cases hold | ☑ pass | Eighteen one-line mutants, each with `git diff --stat` = `1 file changed, 1 insertion(+), 1 deletion(-)` (W1: `1 deletion(-)`) before its verdict: R1 to R10 and W1 to W7 killed by named tests; R11 (stdout and stderr inherit) survived the unit tests and was killed by `leak_rust.py` (exit 1, `6 failed checks`). Every mutant undone with `git checkout -- <file>`; final `git status --short` empty. Live refusals: 403, 400, 415, 413, 409, 502. |
| verify | ☑ pass | auto-run by hook, session 70e99fc4-e796-4266-9123-b697ca7d60f0, commit 14af5c8460347e0ec3f3bcddfe27583f5badfbad, log .claude/verify-runs/T144-14af5c846034.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T144.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Read: the 13 changed files, `claude_cli.rs` helpers, `agent_routes.rs::object`, `writes.rs::fail`, core `brain.rs`, `App.jsx`, every `Api::new` user in tests, `server.rs` guard tests; grep for old wording across the docs. Skipped: unrelated routes, store, MCP, Python package (no change there). |
| Full smoke suite still green (no regression) | ☑ pass | Same as the verification row: workspace tests 1521 passed with the known hidden-folder failure and one flake that passed alone and in a second full app run (512 passed); vitest 52 files 1742 passed; leak 0 hits. |
| **Companion score (easy-verifier)** | ☑ N/A | Filled by the Supervisor: no score. The MCP `score` call (scope changes, ref `main...HEAD`) answered "target repository path does not exist" for this worktree; `easy_verifier` is not importable (`ModuleNotFoundError`); stopped at rung 3 of the `score` skill. |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | Twelve screenshots read one by one, six states at 375 and 1280, in `/var/tmp/t144-shots/` (`1-default-on`, `2-confirm-open`, `3-in-progress`, `4-after-success-off`, `5-program-fails`, `6-no-program`, each `-375.png` and `-1280.png`). Verdict: pass for all six rows of the UI table; no earlier screenshot exists to diff against, so this is a read verdict, not a pixel diff. One `fail (older)` of T143 (tile notes 14px at 375), P3. |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | Method: read `git diff main...c768fab -- web/src/brain.css` (only `var(--space-3)`, `min-height: 44px`, no `#`, `rgb(`, `hsl(`; the file's test `styles the view with tokens only` passes inside `npm test`); the JSX reuses `.card`, `.actions`, `.muted`, `.field-error`, `.primary`; computed font sizes in Chrome at 375: buttons 16px, `.muted` 16px, `td` 16px, `.kpi-note` 14px (older). No new colour. |
| **UI: Responsiveness at target viewports** | ☑ pass | 375 and 1280, all six states: measured `scrollWidth` = window width in each (375/375 and 1280/1280); buttons 44px high at 375; the reason text drops below the disabled switch at 375 and sits beside it at 1280; no clipped control in any screenshot. |

---

## Demonstration

> The task changes executable code, so BEFORE is a pasted capture. It was taken from the repo at review time (not before the implementation commit): on `main` the route has no code, shown from the source of `main`, not by running a server.

**BEFORE** (captured 2026-12-03T07:42:50Z from the repo; the route does not exist on `main`):

```
$ git show main:rust/crates/app/src/api.rs | grep -n '"/api/brain'
324:        .route("/api/brain", get(brain_page))
$ git grep -c "brain/state" main -- rust
(no output, exit=1: no file of rust/ on main holds "brain/state")
```

On `main` only `GET /api/brain` is routed, so `POST /api/brain/state` has no route (the router answers as for any unknown path).

**AFTER** (commit `c768fab`; a live `easy-personal-rs serve` from this commit over a temp home with a fake `easy-brain`, and the leak run):

```
POST /api/brain/state {"on":false,"confirmed":true}            -> {"state":"off"} 200   (argv.log: off)
POST /api/brain/state {"on":true,"confirmed":true}             -> {"state":"on"} 200    (argv.log: on)
POST /api/brain/state {"on":false}                             -> 400 confirmed must be true: this runs easy-brain on your computer
POST /api/brain/state, no token / ?token= / foreign origin     -> 403 {"error":"forbidden"}
two calls at once, fake sleeping 2 s                           -> 200 {"state":"off"} and 409 {"error":"easy-brain is already being turned on or off; ..."}
fake that changes nothing                                      -> 502 easy-brain ran, but its state did not change
leak check: 0 hits over 42 canaries, 1508 surfaces, 3293227 bytes
```

**DELTA**: the owner can turn easy-brain on or off from the Brain page with one confirmed click; the page then shows the state that easy-brain wrote to `config.json`, and shows an error in words when the program is missing, slow or changes nothing. The check on the real machine (turning the real brain off and on again) is pending for the owner.

**WITNESS**: the independent reviewer (fresh context, from the repo only), 2026-12-03, on commit `c768fabae953a70641ece26958b590b95fabb0f7`; the commands and outputs are above. `memory/event-trace/T144.jsonl` exists; I did not read it.
