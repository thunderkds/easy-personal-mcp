# TASK_REVIEW — T192: Send alerts and limit labels to herdr (FR-164)

Reviewer: T192 (fresh context). Reviewed `git diff 501a7158..bb43b317` in `/home/hungnguyenhuu/workspace/pets/hungnguyen111/wt-T192`: two commits, `19db2166` (the feature) and the final commit `bb43b317` (target id first, after the Supervisor's live check on herdr 0.9.5). `agents/reviewer.md` is missing; this file follows `templates/TASK_REVIEW_template.md`. The real `herdr` was never run (only `herdr <cmd> --help` and `strings` on the binary).

**Verdict: PASS. P0 0, P1 0, P2 1, P3 5.**

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/app/src/herdr.rs` tests (`only_the_act_kinds_are_notified`, `limit_tokens_go_to_every_workspace`, `tokens_are_sent_on_change_or_every_two_minutes`, `no_reading_sends_no_limit_token`, `burn_marks_the_matching_pane_and_clears_it`, `a_failing_or_junk_herdr_is_soft`, `system_herdr_runs_the_fake_and_honours_off`, `no_real_sink_in_tests`); `rust/crates/app/src/alerts.rs` `the_engine_sends_act_alerts_to_herdr_unless_paused` |
| Verification command run | ☑ pass | `CARGO_TARGET_DIR=…/wt-T192/rust/target-review cargo test -p easy-personal-rs --bin easy-personal-rs -- alerts herdr` on `bb43b317` -> `test result: ok. 61 passed; 0 failed`. Whole bin: `627 passed; 0 failed` (54 s). `cargo clippy --workspace --all-targets -- -D warnings` -> `Finished`, rc 0 |
| Negative cases hold | ☑ pass | An earlier run of mine compiled a stale mix and showed the two report-metadata tests red against the old argv order (`left: "... wA:p3M"` vs `right: "pane report-metadata wA:p3M --source …"`); after a clean rebuild at `bb43b317` all 61 pass. Not a mutation I made. Negative rows exist in the tests: `--evil` workspace id skipped, `/` and empty project never match, 999 calls no mark, junk JSON and a down herdr send nothing more, `EASY_PERSONAL_HERDR=off` and a missing `herdr` give no runner, non-zero exit is `None`. No assertion weakened by `bb43b317` (7+/6-, argv order only in the code and the 3 expected strings) |
| verify | ☐ pass / ☐ fail / ☐ N/A | left for the auto verify hook |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Read the whole diff (7 files: `herdr.rs`, `alerts.rs`, `claude_cli.rs` (`finish` made `pub(crate)`), `main.rs`, PRD, PROJECT_SPEC, README) plus `claude_cli::finish`, `alerts::tick`/`sessions`, the only caller of `alerts::start` (`server.rs:368`), the `--alerts` flag and `window.rs:597` (tray), and the integration tests that launch the binary. Skipped: unrelated modules |
| Full smoke suite still green (no regression) | ☑ pass | bin tests 627 passed; clippy clean. Integration tests in `crates/app/tests/` not re-run (see P3-1: none starts the alert engine) |
| **Companion score (easy-verifier)** | ☑ N/A | not run |
| **UI: Visual regression** | ☑ N/A | no UI |
| **UI: Design-system compliance** | ☑ N/A | no UI |
| **UI: Responsiveness** | ☑ N/A | no UI |

## Acceptance Criteria

| # | Result | Evidence |
|---|--------|----------|
| 1 | pass | `Sink::alert` (`herdr.rs`) runs `notification show "Easy Personal" --body <text> --sound request` only for `KINDS` (`plan_limit`, `limit_pace`, `session_runaway`); body cut to 240 chars (test with a 500-char text). Engine test: a waiting session sends nothing, plan limit sends one, paused sends none while the list keeps all three. The call is inside `if !paused` in `Engine::tick`. |
| 2 | pass | `refresh` sets `ep_5h` / `ep_7d` (max over accounts, `{:.0}%`) on every workspace id from `api snapshot`, `--source easy-personal --ttl-ms 300000`; looks at most every 60 s, re-sends unchanged after 120 s, changed at once (test at 1000/1030/1060/1120/1180). Tick without a round: limit tokens left alone. Tokens are also sent while alerts are paused (AC only says pause stops notifications). |
| 3 | pass | Sessions with `tool_calls >= 1000` map project -> max calls; an agent pane whose `cwd` last folder equals it gets `ep_burn=2.0k calls` (`{:.1}k`), TTL 5 min; `/` and empty never match; `--clear-token ep_burn` once when none matches (test: cleared once, then only `api snapshot`). |
| 4 | pass | No `herdr` on `PATH` -> `from_env` is `None`, `Engine` has `herdr: None`, popups and `GET /api/alerts` untouched (the old alert tests still pass). A spawn error, non-zero exit or 2 s timeout is `None`; one `eprintln!` per kind (`warned` set: snapshot, notification, token report) so no log spam, whatever the exit code of `no_foreground_client` is. |
| 5 | pass | `Command::new(exe).args(..)`, no shell; fixed argv; free values are the alert text (after `--body`; texts start with a fixed word or digit, never `-`), numbers, and ids that pass `id()` (alphanumeric first byte, `[A-Za-z0-9:._-]`, <= 64), so an id cannot read as an option (`--evil` is skipped in a test). `finish` kills the process group on timeout (`process_group(0)` + `kill_group`). `EASY_PERSONAL_HERDR=off` -> no sink (tested). |
| 6 | pass | README "herdr" part has the two `[ui.sidebar.spaces]` / `[ui.sidebar.agents]` lines and the off switch; PROJECT_SPEC has the constraint line; PRD has FR-164. |
| 7 | pass | See Evidence: 61 / 627 passed, clippy clean. Tests use a fake `Herdr` and a fake `herdr` script on a temp `PATH`. |

## Questions asked of the review

- **argv injection / shell**: no shell; the only text free value is the alert text, one argv word after `--body`. Ids pass `id()`. Token values are built from numbers and a fixed project-free string (`ep_burn=<n>k calls`; the project name is never put in a token).
- **Timeout and group kill**: reuses `claude_cli::finish` (2 s deadline, kill of the process group). One nuance: after a normal exit `finish` waits up to 2 s more for stdout, so a call is bounded at about 4 s (P3-2).
- **Test build never reaches the real herdr**: `Sink::from_env` returns `None` under `cfg!(test)` and `Engine::new` has no sink, so all unit tests (including the `start_every` ones) are safe (`no_real_sink_in_tests` passes). `cfg!(test)` is false in the binary that integration tests (`crates/app/tests/`) launch, so that guard does not cover them. Checked: the engine starts only with `serve --alerts`, `app --alerts`, or `tray` with the lock free. No test passes `--alerts`; `tests/window.rs` runs `app --no-tray` without it; `tests/tray_show.rs` holds the tray lock first, so no engine starts. Safe today (P3-1).
- **Blocking time per tick**: tick is every 5 s on the alert thread. Normal herdr: milliseconds. A hung herdr: snapshot 2 s (then no token calls that round, retry after 60 s), plus 2 s per raised alert notification, so about N x 2 s only on a tick that raises N alerts. Acceptable.
- **Resend / TTL**: look every 60 s, unchanged re-sent at 120 s (TTL 300 s), a failed send is not recorded so it is retried at the next look. Clock going back is handled (`now >= last`).
- **Clearing `ep_burn`**: cleared per pane that no longer matches, once; the pane is dropped from `burning` even when the clear fails, and the 5 min TTL covers it.
- **`no_foreground_client`**: the binary has `Shown`, `RateLimited`, `NoForegroundClient` as a result enum, so it is a result payload, not an error; I could not check the CLI exit code without running herdr. Either way the log line is once per kind, never per call.
- **README / PRD / PROJECT_SPEC lines**: present and match the code (title, 240, 2 s, 5 min, 60 s / 120 s, source name). FR-097's own text still says "through the local D-Bus notification service only" (P3-3).

## Findings

- **P2-1** On the first look after the tray starts, every live session already past 1,000 tool calls raises its own `session_runaway` alert (`alerts.rs` `sessions`: `told` starts at 0 for an unseen session), and each is sent as its own herdr notification with `--sound request`. The desktop popup is merged into one ("N runaway sessions", `popup()`), herdr gets N toasts (herdr's `rate_limited` result may swallow some). Every tray restart repeats it. Not an AC violation (AC 1 says each raised alert once), but it breaks "notify only when you need to act". Fix: in the first look, or per tick, send one herdr notification with the same merged text the popup uses, or seed the runaway map silently on the first look (a T191 change).
- **P3-1** `Sink::from_env`'s `cfg!(test)` guard protects unit tests only. Integration tests that launch the real binary with the owner's `PATH` (`tests/server.rs` and most others do not set `PATH`) would reach the real herdr if one ever passes `--alerts` or runs a tray with a free lock. None does today. Cheap guard: a test in `tests/` that greps for `--alerts` / `"tray"` use without `env("PATH", ..)`, or read `EASY_PERSONAL_HERDR=off` in the shared test launchers.
- **P3-2** `claude_cli::finish` waits up to 2 s for stdout after the process exited, so the per-call bound is about 4 s, not 2 s (only if a grandchild holds the pipe; herdr does not). Doc says "2 s each".
- **P3-3** `PRD.md:199` (FR-097) still says alerts go "through the local D-Bus notification service only"; FR-164 says it amends it, but FR-097 carries no pointer. A reader of FR-097 alone is misled.
- **P3-4** `refresh` runs `api snapshot` every minute even when both `rows` and `live` are `None` (nothing to send). It also sends a clear for a pane that left herdr (the call fails and logs "token report failed" once, which reads as a real fault). Match on folder name only: two repos with the same folder name both get the mark.
- **P3-5** Test gap behind `bb43b317`: the tests pin an argv written from the docs, so they could not catch that herdr 0.9.5 wants the target id before the options (`report-metadata <ID> --source …`, a refusal "unknown option: easy-personal", exit 2). They still cannot without a real herdr. Cheap guards: (a) the fake `herdr` script in `system_herdr_runs_the_fake_and_honours_off` could exit 2 when `$3` starts with `-` for `report-metadata`, which mirrors herdr's grammar for the next change; (b) an `#[ignore]` live test, run only by the owner, that calls `herdr api snapshot` and one `workspace report-metadata` with a throwaway source (it would touch the owner's session, so opt-in only). The now-fixed exact-argv tests do pin the order against a regression.

## Final commit check (`bb43b317`)

`git diff 19db2166 bb43b317`: `herdr.rs` only; `send` puts `target` right after `report-metadata`, the clear call puts `pane` right after `report-metadata`, 3 expected strings updated; the comment says why. `--help` of herdr 0.9.5 shows `Usage: herdr pane report-metadata [OPTIONS] --source <ID> <PANE_ID>`, which does not state the order; I did not run the real binary. The Supervisor's live check (exit 0, tokens in `api snapshot`) is the evidence for the order and is not repeated by me. `notification show` takes `<TITLE>` first (`Usage: herdr notification show [OPTIONS] <TITLE>`), which `alert` already does.

## Demonstration

**BEFORE** (from the guide, not re-run): no herdr sink; alerts only as D-Bus popups and in `GET /api/alerts`.

**AFTER**: with a fake `herdr` on `PATH` the engine records `notification show Easy Personal --body <text> --sound request` for the act alerts, `workspace report-metadata <ws> --source easy-personal --ttl-ms 300000 --token ep_5h=62% --token ep_7d=40%` per workspace, and `pane report-metadata <pane> --source easy-personal … --token ep_burn=2.0k calls`; 61 targeted and 627 bin tests pass on `bb43b317`.

**DELTA**: a user working in herdr sees plan-limit, pace and runaway alerts there, and the plan-limit use on each workspace once the two `config.toml` lines are added.

**WITNESS**: Reviewer: T192 (this file), 2026-12-20.
