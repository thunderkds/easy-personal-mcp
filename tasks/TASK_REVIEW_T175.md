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

Reviewer: T175 — fresh context, 2026-12-08, on branch T175 at b682d822, reviewing dfe22b6a
(the diff `b9c54268..dfe22b6a`; `b682d822` adds only this review file). `code-review` and `security-review` were loaded with the
Skill tool. Both ask for sub-agents; I am barred from spawning, so I ran their personas and the false-positive filter myself, scoped
to the T175 files (the `security-review` default diff is `main`-relative and holds 21 MB of unrelated kit files). Phase 4 of
`code-review` (apply fixes) was skipped: this reviewer changes no code. Safety rule kept: no real `claude mcp`, no run of
`easy-brain` / `easy-note`, no `.claude/settings*.json` or `.claude/hooks/` write, no push, merge, board, memory or `/verify`.
Runs: the 11 `addon_routes` tests and 5 `addons` tests pass; `RepoAddons.test.jsx` + `WorkspacesView.test.jsx` 61 pass;
`cargo fmt --check` ok; `cargo clippy -p easy-personal-rs -p easy-personal-core --all-targets -- -D warnings` ok.
Not re-run: the full workspace test, `leak_rust.py`, `npm run build` (Supervisor's claims, unchecked by me).

### Lane check (code-review Phase 0)

`python3 scripts/lane_check.py tasks/TASK_GUIDE_T175.md b9c54268...dfe22b6a` ->
`lane: C2, 16 files, 1550 lines, EXCEEDS (files 16 > 14; lines 1550 > 500); unpredicted: PROJECT_SPEC.md, rust/crates/app/src/api.rs, rust/crates/app/src/main.rs, rust/crates/core/src/lib.rs, tasks/TASK_GUIDE_T175.md, web/src/RepoAddons.jsx, web/src/RepoAddons.test.jsx, web/src/WorkspacesView.test.jsx, web/src/addons.css`.
Warn-only. About 560 of the 890 lines of `addon_routes.rs` are tests, 158 the page test; the unpredicted files are what the
guide's table says in other words (`api.rs`, `RepoAddons.jsx`, tests) or one-line wiring. Not an under-labelled task in my
reading; raised for the Supervisor. Entry point (Phase 0.5): `/api/repos/addons` is routed at `api.rs:365` and called from
`RepoAddons.jsx:25,66`, mounted in `WorkspacesView.jsx` (`<RepoAddons>`): reachable. Stale-reference sweep: README tab line,
`rust/README.md`, `api.rs` module comment, `main.rs` serve help, PRD FR-159, PROJECT_SPEC constraint are all in the diff; none found outside.

### Findings (code-review, gate applied)

**P0 — None.   P1 — None.**

| Sev | File | Finding | Conf. | Action |
|---|---|---|---|---|
| P2 | Success Criteria / `RepoAddons.jsx:133`, `README.md:167`, `rust/README.md` "Hard limit" | The guide's required real run (real `claude`, throwaway repo and `CLAUDE_CONFIG_DIR`) was not done (hook refusal, quoted above). So "only `.mcp.json` changes" is proven for the app (it writes nothing itself and passes only project-scope argv) but not for the real `claude`, which may also touch `$CLAUDE_CONFIG_DIR/.claude.json` (for example a `projects` entry for the repo) when run in it. That would not break the hard limit as written (no settings or hooks file, no user/local-scope MCP server), but the page's "It writes only this repo's .mcp.json" would then be inexact. | 75 | Owner runs `/tmp/claude-1000/s/441998103902/scratchpad/t175-real-claude.sh` (throwaway folders) before merge; if more than `.mcp.json` changes, reword the confirm text and the two READMEs. Not blocking the code. |
| P2 | `web/src/RepoAddons.jsx`, `web/src/addons.css` | `ux-evaluate` not run (no screenshots at 375px / 1280px; this reviewer did not launch the app in a browser). UI row "phone" is judged from CSS only: `min-width: 0`, `overflow-wrap: anywhere`, `pre-wrap` on the command, 44px on summary and buttons. Per the skill, "not checked" is P2. | 100 | `/verify` or `ux-evaluate` takes the 375px and 1280px screenshots of an opened Add-ons part with a long command. |
| P3 | `rust/crates/app/src/addon_routes.rs:677-683`, `:621` | The criterion-5 test seeds a temp `.claude.json` and `.claude/settings.json`, but the fake `claude` runs with the test process's real `HOME` / `CLAUDE_CONFIG_DIR` (by design, D2: the app passes its environment unchanged), so the stand-ins are not the files a real `claude` would touch. The test is still sound for what the app controls (argv, cwd, no own write). | 75 | None needed; the real run (row above) covers the rest. |
| P3 | `web/src/RepoAddons.jsx:19-20`, `addon_routes.rs:240-251` | The POST names the repo by `repo_no` (its place in `repo_path` order, same as `repo_at` and the Changes tab). If the workspace's repo list changes in another tab after the page loaded, a confirm that showed repo A acts on whatever repo now has that index. Single owner, reversible, add-on entry only. | 75 | Optional: re-read the list on open of the confirm, or accept. |
| P3 | `RepoAddons.jsx:131`, `addon_routes.rs:168-171` | The command shown in the confirm comes from the GET; the server rebuilds the entry at POST time. If the `easy-memory` program moves between the two, a different `command` path than the one shown is written. | 75 | Optional; accept. |

Not findings (checked): the add-on name is mapped to a `&'static` table entry before use (`addon_routes.rs:307-312`); the entry is
built server-side (`addons.rs:51-57`); unknown fields are a 400 (`:303-306`), so no `repo`, `entry` or path is ever taken; `found()`
treats a missing `type` as `stdio` and ignores `env`, matching what `claude mcp` writes; a non-UTF-8 `easy-memory` path makes it
"not installed" (`program?.to_str()?`), safe. Reuse: `which`, `is_executable`, `kill_group`, `find_claude`, `object`, `fail`,
`repo_at`, no new dependency, no unused flag (over-engineering reviewer: none). `repo_at` excludes the orphan workspace and the
route also requires an absolute existing folder (`:247`).

### Security review (boundary, resource, result, then verdict)

Lower-trust actor: a web page in the owner's browser or a local process that reaches `127.0.0.1`. Boundary: the dashboard guard
(`server.rs:108-133`: one `Host`, matching `Origin`, constant-time token on every `/api/`). Resource: starting the owner's `claude`
in a stored repo. Result sought: run another program or arguments, write a file other than `.mcp.json`, write elsewhere than a
registered repo, or leak data.

| Lead | Verdict | Why (code and run) |
|---|---|---|
| Shell or argument injection through `name`, `workspace` or the entry | rejected | `Command::new(claude).args(args)` (`addon_routes.rs:186-193`), no shell; `name` becomes the table's own `&'static str`; the entry JSON is one argv item built by `serde_json` (`addons.rs:60-71`; test `the_argument_lists_are_project_scope_and_the_entry_is_one_argument` with a `/a b/-x/` path). |
| Path traversal / arbitrary folder | rejected | No folder is taken from the request; only `workspace` + `repo_no` -> `workspaces::repo_at` (SQL bound params); `repo`/`entry` fields are 400 (test `only_a_stored_workspace_repo_and_the_two_names_are_taken`). |
| CSRF / DNS rebinding toggles add-ons | rejected | No token, foreign `Origin`: 403; `text/plain`: 415; non-object: 400; 2 MiB: 413; the fake never ran (test `the_guard_and_body_rules_cover_the_post`; `leak_rust.py` GUARD/WRITE lists extended). |
| Write through a planted `.mcp.json` link | rejected | `symlink_metadata` + `is_file()` + 1 MiB cap; a link or non-file is `unreadable` and the POST is 409 before any run (test `an_unreadable_or_linked_mcp_json_is_shown_and_never_written`, target file unchanged). A swap between check and run needs local write in the repo already: theoretical. |
| User / local scope or settings/hooks write | rejected for the app; real CLI open | argv always ends `--scope project` (`addons.rs:60-79`, route test checks argv and that only `.mcp.json` changed under the temp tree). The real `claude`'s side writes are the open P2 above. |
| `claude` run inside a repo loads that repo's project settings | needs_validation (low) | `claude mcp add-json/remove` in a repo may read its `.claude/settings.json` (e.g. `env`); repos are the owner's own registered workspaces, so this is the owner's trust. Missing fact: whether `claude mcp` subcommands run any project-configured helper. Safe check: the owner's real run with a throwaway repo whose settings set a marker `env`/helper. |
| Hold the machine | out of scope (DoS) | One run at a time (409), 60 s then group kill (test `a_failed_slow_or_missing_claude_is_a_clear_error`). |
| Data exposure in GET | rejected | The answer holds the easy-memory path (under the owner's home) and fixed texts; token-gated, local; no `.mcp.json` content is echoed; claude output goes to `/dev/null`. |

`security-review` result after the filter (confidence >= 8): **no vulnerabilities reported.**

### Acceptance Criteria

| # | Criterion | Verdict | Evidence |
|---|---|---|---|
| 1 | only two fixed add-ons; entry built by the app from the found program | PASS | `addons.rs:30-57`; tests `only_the_two_add_ons_are_known`, `easy_ui_is_the_fixed_http_entry_with_or_without_a_program`, `easy_memory_runs_the_found_program_with_serve_and_has_no_entry_without_one`, `easy_memory_is_looked_for_on_path_then_in_cargo_bin_then_in_local_bin` |
| 2 | state from `.mcp.json` only; missing = off, bad = unreadable; not installed; approval as a note | PASS | `addons.rs:107-126`, `addon_routes.rs:215-237`; tests `the_state_is_read_from_the_text_of_mcp_json`, `not_installed_and_not_running_say_the_step_by_hand`; page `stateWords` (`RepoAddons.jsx:72-78`) says "Claude Code asks you once to approve it" |
| 3 | exact project-scope argv, repo as cwd, no shell, after a confirm that shows the command and the approval | PASS | `addon_routes.rs:182-210`; test `on_and_off_run_the_project_scope_commands_in_the_repo_and_only_mcp_json_changes` (argv, cwd, empty stdin); page test "On shows the exact command and the approval note, and only Confirm sends" |
| 4 | only a registered repo and the two names | PASS | test `only_a_stored_workspace_repo_and_the_two_names_are_taken` (7 GETs 400/404, unknown/`../easy-ui` 400, other repo 404, `repo`/`entry` fields 400, nothing ran) |
| 5 | no settings/hooks, no user/local scope: only `.mcp.json` changed, temp repo and home | PASS (for the app; see P2) | same route test: the full temp tree diff is exactly `[<repo>/.mcp.json]` for On and Off of both add-ons, with `.claude/settings*.json` and `.claude/hooks/` present in the repo. The real `claude` is not covered (P2). |
| 6 | a step the app may not do is shown in words | PASS | `missing_step` texts (`addons.rs:30-41`), `step` only when not ready (`addon_routes.rs:141,148`); page shows `Not running.` + step, `Not installed` + step, no button (page test "not installed and not running show the step in words") |
| 7 | guard and body rules; `leak_rust.py` knows it | PASS | test `the_guard_and_body_rules_cover_the_post`; `leak_rust.py` adds the route to `API_CALLS`, 3 `GUARD_CALLS`, 6 `WRITE_CALLS` (diff read; script not re-run by me) |

### Success Criteria

| # | Given -> Expect | Verdict | How I checked |
|---|---|---|---|
| 1 | fake `claude` on `PATH` records argv, cwd and `CLAUDE_CONFIG_DIR` | PASS | `FAKE` (`addon_routes.rs:356-359`) records all three; tests above pass |
| 2 | refused repo and name tests | PASS | `only_a_stored_workspace_repo_and_the_two_names_are_taken` |
| 3 | the hard-limit test of criterion 5 | PASS | `on_and_off_run_..._only_mcp_json_changes` |
| 4 | a page test of confirm and state | PASS | `RepoAddons.test.jsx` 8 tests (confirm, cancel, second confirm `by_hand`, unreadable, refused, quoting) and the `WorkspacesView.test.jsx` mount test pass |
| 5 | a real run on a throwaway repo and throwaway `CLAUDE_CONFIG_DIR` | OPEN | Supervisor's real `claude` run refused by the `pre_bash` hook; I did not retry it in another form. Owner step (P2 above). The Supervisor's fake-`claude` run of the built app is a claim I did not repeat. |

### UI rows

| User goal | Verdict | Evidence |
|---|---|---|
| see add-ons | PASS (tests) | page test "reads nothing until opened, then lists easy-ui and easy-memory with a line each and their state, per repo" |
| turn one on | PASS (tests) | page test "On shows the exact command ... then the state is On" |
| not installed | PASS (tests) | page test "not installed and not running show the step in words" |
| phone 375px | NOT CHECKED | CSS read only (P2: `ux-evaluate` not run) |

### Edge Case Checklist

| Edge | Verdict | Evidence |
|---|---|---|
| entry set by hand: "on (set by hand)", Off asks a second confirm | PASS | server 409 without `by_hand` (`addon_routes.rs:166-167`), test `the_state_follows_mcp_json_and_an_entry_set_by_hand_needs_a_second_confirm`; page test "an entry set by hand needs a second confirm" |
| `claude` missing from the menu-start `PATH` | PASS | `find_claude` also looks in `~/.local/bin`, `~/.claude/local`; none -> 503 and `claude: false`, page shows the step and no button (tests) |
| repo path with spaces or a leading `-` | PASS | test repo `my repo/-r`; it is the cwd, never an argument |
| pin-test pre-flight | PASS | `WorkspacesView.test.jsx` extended and passing; no route list in `connector_writes.rs` pins `/api/repos/addons` (grep) |

Verify row (Stage 5): left for `/verify`, not ticked here.

Verdict: PASS

## Auto decisions

Mode: auto
1. easy-ui is the fixed HTTP entry `{"type": "http", "url": "http://localhost:8765/mcp"}`, "not running" by a connect to `127.0.0.1:8765`, On still allowed — RULE: tasks/TASK_GUIDE_T175.md § Decisions (D3, the owner's answer in this session, 2026-12-08)
2. easy-memory is the first executable `easy-memory` on `PATH`, `~/.cargo/bin`, `~/.local/bin`, run with `serve`; none = "not installed" — RULE: tasks/TASK_GUIDE_T175.md § Decisions (D4, the owner's answer in this session, 2026-12-08)
3. `claude` keeps this app's environment as it is (`CLAUDE_CONFIG_DIR` not removed), so the reviewed code stays unchanged — DEBATED: (a) keep the environment, by resolve-question Decide rule 2 (both options undoable and keep all data; (a) is the smaller change and matches D2 "Account: not needed"); no opened Citation shows (b) is necessary: `claude_cli.rs:119` removes the variable because that path picks an account (Advocate 1: (b) remove `CLAUDE_CONFIG_DIR`, the default account, deterministic across tray and terminal starts; Advocate 2: (b) remove it, the one route that breaks the app's "default = removed" rule, and it seals the test; Advocate 3: (a) keep it, no change, a removal is a hidden account choice and could create `~/.claude.json` for an owner who only uses config folders) ⚠ decided for you — please review
4. The Demonstration BEFORE is written from the base commit `b9c54268`, not captured live before the change (missed) — RULE: tasks/TASK_GUIDE_T175.md § Demonstration (the BEFORE must describe the state before the change)
5. FR-159 renumbered to FR-160 (`693342fb`) — FACT: PRD.md:261 on main "| FR-159 | (Scheduled jobs, T172, DDR-0013" (T172 merged first; branch T174 adds no FR)
6. `companion-setup` asked nothing and installed nothing — RULE: `docs/claude-md/tracks.md` `### Every user stop and its auto rule` row 5
7. The reviewer's P3 findings (repo by index, command rebuilt at POST, test stand-in config files) are left as suggestions — RULE: .claude/skills/code-review/SKILL.md "Present P2/P3 fixes as suggestions only."
Checks: tests `cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast` — fmt 0, clippy 0, 1631 passed, 1 failed (`edge_store_python_values`, the known hidden-folder worktree failure, passes on main `7c757e60`); leak `parity/leak_rust.py` — 0 hits over 42 canaries, 1588 surfaces; web `npm test && npm run build` — 2266 passed, build 0; reviews code-review — 0 P0/P1, 2 P2 (open checks, not code), 3 P3; security-review — no finding at confidence 8 or above; Reviewer: T175 — PASS on `dfe22b6a` (`f343a58d`); real run of the built app with a fake `claude`, temp `HOME`/store, throwaway repo — printed GET 200 with both add-ons, On/Off 200, refusals 400/404/403, only `.mcp.json` written (auto-checked, not /verify)
Memory: memory/learnings.md — "2026-12-09 — repo add-ons: project-scope `claude mcp`, a real-`claude` check the gate refused, and two tickets on one FR number (T175)"; auto memory pre-bash-gate-false-match.md — the T175 refusals added
Not done: merge (yours; `PRD.md` and the board will conflict with T172's FR-159 row at the same place, keep both rows); auto verify: ☑ pass (session 5ef09945-3cbc-4469-bcad-6a91ba9851f8, commit e7b459faf06c, log .claude/verify-runs/T175-e7b459faf06c.log); the real `claude` run on throwaway folders (SC 5, the review's P2; the `pre_bash` hook refused it in this session) — yours: `sh /tmp/claude-1000/s/441998103902/scratchpad/t175-real-claude.sh`; ux-evaluate screenshots at 375px and 1280px (review P2); companion-setup: nothing installed, offer not asked — yours to choose (/companion-setup)

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/core/src/addons.rs` (5 `addons::tests::*`), `rust/crates/app/src/addon_routes.rs` (11 `addon_routes::tests::*`), `web/src/RepoAddons.test.jsx` (8), `web/src/WorkspacesView.test.jsx` (Add-ons part, T175), `rust/parity/leak_rust.py` (19 add-on surfaces); the reviewer re-ran the unit and page tests on `dfe22b6a` |
| Verification command run | ☑ pass (with one known unrelated failure) | Supervisor, on `dfe22b6a`: fmt 0, clippy 0, `cargo test --workspace --no-fail-fast` 1631 passed, 1 failed (`workspaces_parity::edge_store_python_values`, hidden-folder worktree; passes on main `7c757e60`), 30 ignored; `leak check: 0 hits over 42 canaries, 1588 surfaces, 3312465 bytes`; `Tests  2266 passed (2266)`; build exit 0 |
| verify | ☑ pass | auto-run by hook, session 5ef09945-3cbc-4469-bcad-6a91ba9851f8, commit e7b459faf06cf50315825bd6054e5b229d6c8f09, log .claude/verify-runs/T175-e7b459faf06c.log — pass |
| Real `claude` run on a throwaway repo and config (SC 5) | ☐ open | refused by the `pre_bash` hook in the Supervisor's session; the owner's script: `/tmp/claude-1000/s/441998103902/scratchpad/t175-real-claude.sh` |
| **Companion score (easy-verifier)** | ☑ N/A | not run |
