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

Reviewer: fresh context, 2026-12-05, commit `68df2b205ab3c2de5aff84c27c451aa4e076d440`. The `Skill` tool was not available to
me, so the code review below was done by hand on `skills/verify/SKILL.md` and `tests/test_verify_recipe.py` with the P0-P3
scale of `skills/code-review/SKILL.md`. Risk Low: no `security-review`.

**Real run: refused, so it is the Supervisor's run only.** My first real-run command, the one that makes the made-up caller
home, was refused by the permission check. Exact text:

> `Permission to use Bash with command mkdir -p /tmp/claude-1000/s/168013340156/scratchpad/caller/.claude/projects/-canary-proj has been denied.`

By the owner's word I stopped the real run there and did not run that command in another form. (The `mkdir` of
`<S>/T/home`, `<S>/T/fake-home` and `<S>/T/agents` went through in the same turn; I removed `<S>/T` again with `rm -r`.
Nothing was built, started or ingested; no app, no store, no canary file, so there are no `c0dec0de` counts to report.)

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| Verification Command `uv run pytest tests/test_verify_recipe.py -q` | pass | `.......  [100%]` / `7 passed in 0.34s` |
| AC1: every start of `$B` runs through the wrapper with `HOME` and `EASY_PERSONAL_AGENT_ROOT` in `$T` | pass (read + test) | `grep -c '\$B' skills/verify/SKILL.md` = 19; `grep -c '\$R \$B'` = 14. The 5 other lines are `pkill -f "$B mcp ..."` (a pattern, not a start), two `$BASE` curl lines, and two prose lines of the gotchas. Test `test_every_start_of_the_app_goes_through_the_wrapper` asserts it and counts at least 10 starts. Wrapper line: `HOME=%s/fake-home EASY_PERSONAL_AGENT_ROOT=%s/agents` with `$T`, `$T`. |
| AC2: Python section (`$B`, `mcp`, `mcp --transport http`) the same | pass (read + test) | diff: `$R $B --version`, `$R $B ping`, `... timeout 10 $R $B mcp`, `($R $B mcp --transport http ...)`; `test_each_temp_dir_makes_its_wrapper_before_using_it` checks each of the two `$T` parts makes `R=$T/run` before its first `$R $B`. |
| AC3: agent root is an existing empty folder, never an empty text | pass (read + test) | `mkdir $T/fake-home $T/agents` before the wrapper; `test_the_wrapper_gives_the_app_a_temp_home_and_an_empty_agent_folder[sh,bash,zsh]` asserts `EASY_PERSONAL_AGENT_ROOT` is a dir under `$T` with no entries, for both wrappers. |
| AC4: caller's `EASY_PERSONAL_CLAUDE_PROJECTS`, `_UI_REPORTS`, `_VERIFIER_REPORTS` do not reach the app | pass (test) | wrapper has `env -u ... -u ... -u ... -u ...`; the same test sets all three (and `CLAUDE_CONFIG_DIR`) in the caller env and asserts none is in `env` output of `$R env`. |
| AC5: `uv` / `cargo` keep the real `HOME` | pass (read + test) | `uv tool install -q .` and both `cargo build` lines are not behind `$R`; `test_no_block_exports_home_for_the_shell` rejects any `export ... HOME=` line. |
| AC6: store holds the same event and account numbers after `serve` and after the self-test | Supervisor's run only (reviewer's real run refused: `Permission to use Bash with command mkdir -p .../scratchpad/caller/.claude/projects/-canary-proj has been denied.`) | Supervisor's table above: `agent_accounts` 0 → 0, `events` 39 → 39 with the new recipe; 0 → 1 and 39 → 41 with the old. Not seen by me. |
| AC7: the gotchas say why | pass (read + test) | last-but-one gotcha: "`serve` and `app` (also `app --self-test`) ingest before they start: from `EASY_PERSONAL_AGENT_ROOT`, else `HOME`, plus the easy-ui and easy-verifier reports ..."; `test_the_gotcha_says_why` matches it. |
| SC1: no start of `$B` without the two variables | pass | test 1 + wrapper-content test above; the Supervisor reports the test red on the old recipe (5 failed, 2 passed). I did not re-run the old recipe. |
| SC2: canary session in no store and no output | Supervisor's run only (reviewer's real run refused: text above) | Supervisor's table: 0 hits in the store and every output with the new recipe, 5 in the store with the old. `c0dec0de` count by me: not run. |
| SC3: `store-info` the same before and after `serve` and the self-test | Supervisor's run only (reviewer's real run refused: text above) | Supervisor's table: 39 → 39, 0 → 0. |
| SC4: window step `self-test: ok`, exit 0 | Supervisor's run only (reviewer's real run refused: text above) | `DISPLAY=:0` and `WAYLAND_DISPLAY=wayland-0` are set in my environment, so the step was due; not run. Supervisor: `self-test: ok`, `exit=0`. |

### Code review findings (by hand, P0-P3)

No P0, P1 or P2.

- **P3** `skills/verify/SKILL.md` gotcha line 135 ("Wrap probe loops in `bash -c '...'`", `$B $args`) and the "Probes worth repeating"
  section tell the reader to run `$B` with other arguments but do not say to put `$R` in front. The probes named there (bad
  `--host`, `--port`, `--transport`) exit at argument parsing, before the start-up ingest, so no harm today; a later probe
  that reaches `serve` would read the real folders. A short "with `$R`" in that line would close it. The test cannot see it:
  it reads only the bash blocks.
- **P3** `tests/test_verify_recipe.py::test_the_gotcha_says_why` matches `` `serve` and `app`[^\n]*ingest `` anywhere in the
  file, so it passes on any line with those words. It is a pin on the wording, not on the reason; acceptable for a note.
- **P3** The wrapper test cuts the block from the text `mkdir $T/fake-home` to `R=$T/run`; a reworded recipe fails with a
  `ValueError` from `index`, not a message. Loud, so fine.
- **P3 (note, not a defect of this change)** The `pkill -f "$B mcp --transport http --port 18765"` line matches the shell of
  its own Bash call (the Supervisor saw exit 144); the Supervisor listed it in Open points. The leak gate
  (`parity/leak_rust.py`) starts the Rust binary by itself, not through `$R`; its own isolation was not in scope and I did not
  check it.
- Checked and fine: the `printf` has three `%s` and three arguments (`$HOME`, `$T`, `$T`), the `${XAUTHORITY:-...}` is inside single
  quotes so it expands at run time, not at write time; `exec` keeps `$!` as the app's PID (Supervisor saw `/proc/$P/comm`);
  `XDG_*` is only read for the tray autostart path (`window.rs`, `tray.rs`) and `schedule`, not by the start-up ingest
  (`ingest_cmd.rs` reads only `HOME`), so keeping `XDG_RUNTIME_DIR` in the wrapper is right. Only the two files named in the
  guide changed (`git diff --stat`: 112 insertions, 15 deletions); nothing under `rust/`, `src/`, `web/`, `.claude/`.

**Review verdict:** PASS — P0: 0, P1: 0, P2: 0, P3: 4. Code review and the Verification Command pass; AC6 and Success
Criteria 2-4 rest on the Supervisor's run only, because my real run was refused (text above).
