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
