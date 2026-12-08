# TASK_REVIEW — T164: Add a note button: the page adds a note through the owner's own easy-note

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT`, a temp `EASY_PERSONAL_HOME`, and a fake `easy-note` **first** on `PATH` (`/usr/bin/easy-note`
> is the owner's real one and `/usr/bin` is on `PATH`). Never add a note to the owner's notes. Never run the installed
> `easy-brain`. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T164.md`. "Supervisor's checks" and "Supervisor's real run" are by the Supervisor (who wrote
> the change); the rest is filled by the reviewer (fresh context).

---

## Supervisor's checks

Code commit: `7b4174c02357d8561479b4c86ba7feab075248ae` (branch `T164`, from `main` at `89f3d2a3`).

- Test first, routes: `cargo test -p easy-personal-rs note_routes` with the module and the `Api` field but no route — 7 failed
  (404), 2 passed (the limit and the program search); with the route — 9 passed.
- Test first, page: `npx vitest run src/NoteButton.test.jsx` with an empty `NoteButton.jsx` — 10 failed; after — 10 passed.
  `App.test.jsx` "the top bar holds the Note button on every view (T164)" fails with the `<NoteButton />` line removed, passes with it.
- Verification Command, piece by piece on the code commit's tree:
  - `cargo fmt --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` exit 0.
  - `cargo test --workspace --no-fail-fast` exit 101: 1614 passed, **1 failed**, 30 ignored. The one failure is
    `workspaces_parity::edge_store_python_values`, the known hidden-folder worktree failure (memory: "edge_store test fails only
    in hidden-folder worktrees"); this diff touches no workspace code. Not run on `main` here.
  - `leak_rust.py` (with `parity/.venv` of the main checkout, `CLAUDE_CONFIG_DIR` unset because the script refuses a real one)
    exit 0: `leak check: 0 hits over 42 canaries, 1569 surfaces, 3302030 bytes`; the four T164 checks `ok`.
  - `npm test` 59 files, 2236 passed; `npm run build` exit 0.
- Program search and runner reuse `which`, `is_executable`, `kill_group` of `claude_cli.rs`; `brain_routes.rs` is unchanged.
- Working folder: easy-note's `context.rs` takes `std::env::current_dir()` as the note's folder when no root is given, so the
  route runs it with `current_dir(HOME)`. The environment is passed as it is (no `HOME` or notes dir set).
- Mistake found and fixed while writing the tests: the first fake script wrote to `$HOME`, and the route does not set `HOME`,
  so one test run wrote `args`, `stdin`, `cwd`, `pid`, `grandchild` into the real home folder (all with the one time stamp of
  that run; checked and deleted). The fakes now write only to their own temp folder by its full path.

## Supervisor's real run (2026-12-08)

The branch's app (`target/debug/easy-personal-rs serve --no-ingest --static-dir <built page>`) on a copy of
`parity/store-v11.sqlite`, `HOME` a temp folder, an empty agent folder, started twice: server A with
`PATH=<temp bin>:/usr/bin:/bin` (a fake `easy-note` that logs its arguments and exits with a set code, and a fake
`easy-brain`), server B with a `PATH` of one empty folder. Driven with playwright-core and Google Chrome at 375 and 1280.
Screenshots outside the repo (`/tmp/claude-1000/s/952623141320/scratchpad/ux/tmp.oc86JRXZDv/shots/`).

| Step (both widths) | Seen |
|---|---|
| Open | the box opens under the top bar, focus in the text area; no sideways scroll; box inside the screen |
| Type, Enter, Enter | one call `add|--|<text>|`; "Saved" beside the button; box gone; focus on Note |
| Fake exits 1 | text kept; "easy-note did not take it. The note was not saved; run easy-note add in a terminal to see why" |
| Escape | box gone, focus on Note, no call |
| Enter on the focused Note button | box opens |
| Server B (no easy-note) | "easy-note was not found on the PATH, in ~/.cargo/bin or in ~/.local/bin; install it first. The note was not saved" |
| Logs | the typed texts are in neither server's stdout or stderr (0 matches); the fake `easy-brain` never ran |
| Targets | no button of the Note button or box under 44 px (first run had Save/Cancel at 32 px and the box off screen at 375: fixed in the CSS before the commit) |

**Not done: the check with the real `/usr/bin/easy-note`** (that `--` is not saved into the note, and what it keeps of a line
break). `easy-note path` under a temp `HOME` printed a temp folder, but the next command, four `easy-note add -- <text>` into that
temp folder, was refused by the `pre_bash` hook: "Auto-mode gate — cannot push/merge: • cannot tell: the command may run git
push, merge or pull in a hidden form (... a wrapper chain such as `env` ...)". It ran no git; per the rules it was not run in
another form. Left for the owner after merge, against a temp notes folder only. Code read (easy-note-mcp `30e94a8`): `add` has
`trailing_var_arg` and `allow_hyphen_values`, so `--` ends the flags and the text is the one positional.

---

## Reviewer

(filled by the reviewer)
