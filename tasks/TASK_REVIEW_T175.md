# TASK_REVIEW — T175: Repos add-ons — turn the easy-ui and easy-memory MCP servers on or off per repo

> **Safety rule for every run of this task, also `/verify`**: never run `claude mcp add-json|remove` against the owner's
> repos or Claude config. Use a fake `claude` first on `PATH` (or, for the real `claude`, a throwaway repo with a throwaway
> `HOME` and `CLAUDE_CONFIG_DIR`), a temp `HOME`, a temp `EASY_PERSONAL_HOME` and an empty `EASY_PERSONAL_AGENT_ROOT`. Never run
> the installed `easy-brain`. Never write any `.claude/settings*.json` or `.claude/hooks/`. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T175.md`. "Supervisor's checks" and "Supervisor's real run" are by the Supervisor (who wrote
> the change); the rest is filled by the reviewer (fresh context).

---

## Supervisor's checks

Code commit: `dfe22b6a7cecc529db3e9c861e08d1bb7af3e356` (branch `T175`, from `main` at `b9c54268`).

- Owner decisions D3 (easy-ui: fixed HTTP entry `http://localhost:8765/mcp`, "not running" by a connect to `127.0.0.1:8765`)
  and D4 (easy-memory: an `easy-memory` program found as T144 finds programs, `args: ["serve"]`) asked in this session, because
  neither add-on is a program on this machine (easy-ui is a Docker container; easy-memory is `python3 easy_memory.py serve` or a
  plugin). Recorded in the guide.
- Test first, core (`addons.rs`): bodies stubbed with `todo!()` — 5 failed; real bodies — 5 passed.
- Test first, routes (`addon_routes.rs`): handlers answering 501 and `memory()` returning None — 11 failed; after — 11 passed.
- Test first, page: `RepoAddons.jsx` returning null — 8 failed; after — 8 passed. `WorkspacesView.test.jsx` "puts a closed
  Add-ons part on a card with repos only" failed before the `<RepoAddons>` line, passes after.
- Verification Command, piece by piece on the code commit's tree:
  - `cargo fmt --check` exit 0 (after `cargo fmt` of the two new files); `cargo clippy --workspace --all-targets -- -D warnings` exit 0.
  - `cargo test --workspace --no-fail-fast` exit 101: 1631 passed, **1 failed**, 30 ignored. The one failure is
    `workspaces_parity::edge_store_python_values`, the known hidden-folder worktree failure; it passes in the main checkout
    (`7c757e60`) with `cargo test -p easy-personal-core --test workspaces_parity edge_store_python_values`.
  - `leak_rust.py` (with `parity/.venv` of the main checkout, `CLAUDE_CONFIG_DIR` unset) exit 0:
    `leak check: 0 hits over 42 canaries, 1588 surfaces, 3312465 bytes`; the 19 add-on surfaces probed (5 GET, 3 guard, 6 refused writes, bridge).
  - `npm test` 60 files, 2266 passed; `npm run build` exit 0.
  - The `serve` help text in `main.rs` was extended after the test run started; no test pins that text (grep).
- Reuse: `which`, `is_executable`, `kill_group`, `find_claude` of `claude_cli.rs`; `object` of `agent_routes.rs`; `fail` of
  `writes.rs`; `workspaces::repo_at` as the diff routes use it. The `Claude` trait and `sync.rs` are unchanged.
- Design notes: `claude` runs with this app's environment as it is (D2: no account choice), the repo as working folder, stdin
  `/dev/null`, output to `/dev/null`, own process group, 60 s. A `.mcp.json` that is a link, not a plain file, or over 1 MiB is
  "unreadable" and never written. An entry set by hand: On 409, Off needs `by_hand: true` (the page's second confirm).

## Supervisor's real run (2026-12-08)

The branch's app (`target/debug/easy-personal-rs serve --no-ingest`) on a copy of `parity/store-v11.sqlite` with workspace
`live` holding a throwaway repo `repo one/-r` (a space and a leading `-`, with a `.claude/settings.json`), `HOME` a temp folder
with a fake `easy-memory` in `.local/bin`, `PATH=<temp bin>:/usr/bin:/bin` with a fake `claude` that logs its argv and cwd and
writes `.mcp.json`; environment checked in `/proc/<pid>/environ` before the first call.

- GET: both add-ons with state, `installed`, `running`, and the exact command; repo_no 3 → 404.
- POST easy-ui on, easy-memory on, easy-memory off → 200 with the new state; the fake got exactly
  `mcp add-json <name> <entry> --scope project` with cwd = the repo. Refused: unknown name 400, no `confirmed` 400, a `repo`
  field 400, no token 403 — nothing ran for any of them.
- Files under the temp home and repo afterwards: only `.mcp.json` new; `.claude/settings.json` unchanged.
- Note: a real easy-ui container answers on this machine's `127.0.0.1:8765`, so `running` was true (a TCP connect only).

**Not done — the real `claude` run.** `env -i HOME=… CLAUDE_CONFIG_DIR=… PATH=… timeout 60 $C mcp add-json …` was refused by
the `pre_bash` hook ("cannot tell: the command may run git push, merge or pull in a hidden form … before it in a wrapper chain
such as `env` or `timeout`"); per the gate rule it was not retried in another form. The owner's script for it, throwaway folders
only: `/tmp/claude-1000/s/441998103902/scratchpad/t175-real-claude.sh` (prints `.mcp.json` after each step and every changed
file). Open question it answers: whether the real `claude mcp add-json --scope project` writes anything beside `.mcp.json`
(for example in `CLAUDE_CONFIG_DIR/.claude.json`).

---

## Reviewer

(fresh context — to be filled)
