# TASK_REVIEW — T158: The verify recipe never reads the owner's real agent folders

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME`, also to show the old fault. Never run the installed
> `easy-brain`. Leave the owner's running app alone. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T158.md`. "Supervisor's checks" and "Supervisor's real run" are by the Supervisor (who wrote
> the change); the rest is filled by the reviewer (fresh context).

---

## Supervisor's checks

Code commit: `68df2b205ab3c2de5aff84c27c451aa4e076d440` (branch `T158`, from `main` at `e92fd393`).

- Test first: `uv run pytest tests/test_verify_recipe.py -q` on the old recipe — 5 failed, 2 passed; after the change — 7 passed.
- Full suite `uv run pytest -q` on the branch — 6 failed, 1857 passed, 2 skipped, 7 deselected, 1 xfailed. The same 6 fail on
  unchanged `main` (`e92fd393`, a detached temp worktree in a plain path) — 6 failed, 1850 passed: 
  `test_easy_memory_layer_really_ran_and_kept_note_text_out`, `test_stage4_always_runs_the_easy_verifier_score`,
  `test_status_names_v0_4_0_not_planning`, and three in `tests/test_site_content.py` (stat strip, install box, install commands).
  None reads `skills/verify/SKILL.md`. Not fixed here (out of scope).
- No change under `rust/`, `src/`, `web/`: `cargo test` not run.
- Stale copies: `.claude/skills` is a link to `skills/`; `rust/README.md` holds no copy of the recipe.

## Supervisor's real run (2026-12-05)

The caller is made up: a `HOME` with `.claude/projects/-canary-proj/<id>.jsonl`, a copy of
`parity/ingest/fixtures/s3/session.jsonl` with the session id `00000000-0000-4000-8000-0000c0dec0de` (the canary).

| Step | Old recipe (caller env as is) | New recipe (`$R`) |
|---|---|---|
| `store-info` before → after `serve` | `agent_accounts` 0 → 1, `events` 39 → 41 | 0 → 0, 39 → 39 |
| canary in the store | 5 hits in `store.sqlite` | 0 hits in the store and in every output |
| `serve` `/api/version` with / without token | | `{"version":"0.3.0"}` / `403` |
| `$!` after `$R $B serve ... &` | | `/proc/$P/comm` = `easy-personal-r`; the stop by PID worked |
| `mcp` `usage_summary` | | answered; store numbers the same after it |
| window step (`--features window`, WSLg display) | | `self-test: live snapshot ok`, `self-test: ok`, `exit=0`; store numbers the same after it |
| `$T/agents` after the run | | empty; `$T/fake-home` holds only `.cache` and `.local` (made by the window) |

The new-recipe run also set `EASY_PERSONAL_CLAUDE_PROJECTS`, `EASY_PERSONAL_VERIFIER_REPORTS` and `CLAUDE_CONFIG_DIR` in the
caller to the made-up folders: none reached the app.

Python section, typed as plain separate commands (zsh) through the recipe's wrapper with literal paths: `--version` `0.4.0`,
`ping` `easy-personal core ok`, MCP stdio `initialize` / `tools/list` / `ping` answered, MCP HTTP on `127.0.0.1:18765` only and
`initialize` answered. `fake-home` and `agents` stayed empty.

Seen in passing: the recipe's `pkill -f "$B mcp --transport http --port 18765"`, run as its own Bash call, also matches that
call's own shell (exit 144); the server was stopped (no listener, no process). Older than T158, not changed.

Refused commands of the Supervisor, each reported: (1) one long zsh command for the Python section, "Auto-mode gate — cannot
push/merge: • cannot tell"; the owner then said to type each step as a plain command; (2) the write of this session's
active-task state file (`active_task.d/<session>`) for T158, refused by the auto mode classifier; not tried again.

## Open points

- The recipe text keeps the mcp HTTP `pkill -f` line as it was.

---

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| Verification Command `uv run pytest tests/test_verify_recipe.py -q` | pass | `.......  [100%]` / `7 passed in 0.14s` (4 recipe-text tests + the wrapper test under `sh`, `bash` and `zsh`; none skipped) |
| Scope / lane | pass | `lane_check.py`: `lane: C1, 2 files, 127 lines, FITS`; diff touches only `skills/verify/SKILL.md` and `tests/test_verify_recipe.py` (nothing under `rust/`, `src/`, `web/`, `.claude/`) |
| AC1 every start of `$B` in the Rust section has the two variables | pass | Diff read: all of `--version`, `store-info`, `serve`, `mcp`, both `ingest` runs and `app --self-test` now read `$R $B ...`; `test_every_start_of_the_app_goes_through_the_wrapper` (>= 10 starts) passes. The wrapper puts `HOME=<T>/fake-home` and `EASY_PERSONAL_AGENT_ROOT=<T>/agents` on the app: `$R env` test under 3 shells passes; my own wrapper file read back with the same two lines |
| AC2 Python section does the same | pass (by test + diff, not by my run) | Diff read: `--version`, `ping`, MCP stdio `mcp`, MCP HTTP `mcp --transport http` all `$R $B`; `test_each_temp_dir_makes_its_wrapper_before_using_it` passes (Python part and Rust part each make `$R` before the first use). I did not start the Python app (the run instructions named the Rust steps); the Supervisor's section above records that run |
| AC3 agent root is an existing empty folder, never an empty text | pass | Test asserts `agents.is_dir() and not any(agents.iterdir())` and `agents.parent == T`; in my run `ls -A <S>/T/agents` after serve, mcp and window was empty |
| AC4 caller's `EASY_PERSONAL_CLAUDE_PROJECTS`, `..._UI_REPORTS`, `..._VERIFIER_REPORTS` (and `CLAUDE_CONFIG_DIR`) do not reach the app | pass | Test asserts none of the four names is in the wrapped `env` output. Real run: caller had `EASY_PERSONAL_CLAUDE_PROJECTS` and `CLAUDE_CONFIG_DIR` pointing at the made-up folders holding the canary transcript; canary count 0 everywhere (see SC2). `..._UI_REPORTS` / `..._VERIFIER_REPORTS` were not set in my run; covered by the test only |
| AC5 `uv` / `cargo` keep the real `HOME` | pass | No block exports `HOME` (`test_no_block_exports_home_for_the_shell`). `cargo build` and `cargo build --features window` ran with the real HOME and finished (`Finished dev profile ... in 0.99s`, `... in 51.97s`); `$R` is only prefixed to the app |
| AC6 store numbers the same after `serve` and after the self-test | pass | `store-info` run 4 times (before, after `serve`, after `mcp`, after window step + `cargo build`): `diff` of each against the first printed `SAME`; each showed `user_version: 11`, `agent_accounts: 0`, `events: 39`, `source_files: 6`, `exit=0` |
| AC7 gotcha says why | pass | Last-but-one bullet of Gotchas starts: "`serve` and `app` (also `app --self-test`) ingest before they start: from `EASY_PERSONAL_AGENT_ROOT`, else `HOME`, plus the easy-ui and easy-verifier reports ..."; `test_the_gotcha_says_why` passes |
| SC1 recipe blocks: no start of `$B` without the two variables | pass | `test_every_start_of_the_app_goes_through_the_wrapper` and the wrapper test pass on the branch (the Supervisor recorded 5 failed, 2 passed on the old recipe; I did not re-run the old recipe) |
| SC2 made-up caller with canary transcript: canary in no store and no output | pass | Made-up `HOME` `<S>/caller` with `.claude/projects/-canary-proj/00000000-0000-4000-8000-0000c0dec0de.jsonl` (fixture `s3/session.jsonl` with the session id replaced; `grep -a -c c0dec0de` on it = 2, so the canary is findable). After `store-info`, `serve` (3 s, stopped by `$!`), `mcp` `usage_summary`, `app --self-test` and a last `store-info`: `grep -a -c c0dec0de` = 0 over `store.sqlite`, `store.sqlite-wal`, `store.sqlite-shm` and 0 over all 10 captured output/err files (4 `store-info`, serve out/err, mcp out/err, app out/err) |
| SC3 `store-info` before and after `serve` and the self-test: same numbers | pass | Same evidence as AC6; `serve.err` held only `ingesting before start (waits if another ingest runs)...` |
| SC4 window step | pass | `DISPLAY=:0 WAYLAND_DISPLAY=wayland-0`; `timeout 60 ... app --self-test --static-dir crates/app/tests/fixtures/self-test` through `$R` as the made-up caller: `self-test: live snapshot ok`, `self-test: ok`, `exit=0` (3 stderr lines, graphics warnings; token line cut) |
| Serve PID (edge case) | pass | `$!` printed `pid=1516578`; `/proc/1516578/comm` = `easy-personal-r`; after `kill` + `wait`: `stopped 1516578` (wrapper `exec`s) |
| Real-folder safety of my run | pass | Real `HOME` untouched by the app: `<S>/T/agents` empty, `<S>/T/fake-home` held only `.cache` and `.local` (made by the window step). `<S>/caller` and `<S>/T` removed afterwards, and my captured output files |
| verify | ☐ pass / ☐ fail / ☐ N/A | [leave it: the auto verify hook writes this row, with its run record. If you ran /verify yourself, tick pass and make the whole Notes cell "/verify by the user, session <id>, commit <sha>" (the full 40-character commit). The merge gate counts no other row, even with the word "pass" in it] |

### Review method

`Skill({ skill: "code-review" })` is not available in this reviewer's tool set, so I read `skills/verify/SKILL.md` and `tests/test_verify_recipe.py` (and the diff `main...68df2b20`) by hand with the P0-P3 scale and the confidence gate of `skills/code-review/SKILL.md`. Reviewers by hand: correctness, testing, maintainability, standards; over-engineering (one wrapper per section, no new helper in the app: nothing to flag). Security-review not run (Risk Low). Startup-reads check: not applicable (the Supervisor wrote the change). Stale-reference sweep: `.claude/skills` links to `skills/`; `rust/README.md` holds no copy of the recipe (grep of `HOME` / `AGENT_ROOT` hits env-table lines only). Pin tests: no test under `tests/` names `skills/verify/SKILL.md` besides the new one.

### Findings

| Sev | File | Finding | Confidence | Action |
|---|---|---|---|---|
| P3 | `tests/test_verify_recipe.py:58-60` | `test_no_block_exports_home_for_the_shell` only matches `export ... HOME=` on one line, so `HOME=x` then `export HOME`, or `declare -x`, would pass | 75 | Optional: also reject a bare `export HOME` |
| P3 | `tests/test_verify_recipe.py:78-90` | The wrapper test does not assert that `XAUTHORITY` survives (the edge case the guide lists for the window step); only my real window run covers it | 75 | Optional: assert `XAUTHORITY` is in the wrapped env |

Observations below the gate (not counted): `$R` does not unset a caller's `XDG_CONFIG_HOME` / `XDG_DATA_HOME`; `rust/README.md` says the app reads `XDG_CONFIG_HOME` for the timer folder, so a caller value reaches the app, but it is a unit-file existence lookup and not an agent folder (confidence 50). The Supervisor's `pkill -f` self-match note is older than T158 and out of scope. P0 0, P1 0, P2 0, P3 2.

**Review verdict:** PASS (P0 0, P1 0, P2 0, P3 2)
