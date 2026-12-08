# TASK_GUIDE — T164: Add a note button: the page adds a note through the owner's own easy-note
**Date**: 2026-12-08
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/backend.md`, `agents/frontend.md`

> Track: extended, because a guide exists. One new route that runs a program the owner installed, and one button with a small box.
> Risk Medium: a new write route that starts an outside program with the owner's text (guard, body rules, no shell, time limit).

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/backend.md`, `agents/frontend.md`, `memory/codebase-map.md` (C2), the module comment and the runner of `rust/crates/app/src/brain_routes.rs` (T144/T148), and `src/surfaces/cli.rs` (`Add`) of the sibling repo `easy-note-mcp`. Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-08: "from the personal, let add the way to add the note through the easy note are running", and "just a button, cause I am running the easy note already".

**Restated intent**:
> A button on the dashboard opens a small text box. On submit the server adds the text as one note by running the owner's installed `easy-note add`, and the page says that it was saved, or why not.

**Out of scope**:
- A note store, a copy of notes, or a list of notes in this app
- Reading, editing, tagging or removing notes; `easy-note quick`, its window, or its MCP server
- Installing or starting easy-note
- An MCP tool or CLI command for notes
- The Python dashboard (`src/easy_personal/surfaces/api`): the page is served by the Rust app

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words (2026-12-08)
- [x] Every criterion traces to it

---

## Dependencies & Reachability

**Depends on**: None

**Notes**: reuses the program search and the group kill of T144 (merged), not a dependency

**Entry point**: a "Note" button in the top bar of `web/src/App.jsx` (every page) → `POST /api/note`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|----------------------|-----------|
| 1 | `POST /api/note {"text": "...", "confirmed": true}` runs exactly `easy-note add -- <text>`: the text is **one argument** of an argument list, never a shell, never standard input, never `-e`. The program is found as T144 finds `easy-brain` (first executable regular file `easy-note` on `PATH`, else `~/.cargo/bin`, else `~/.local/bin`; `/usr/bin` is on `PATH`) | intent |
| 2 | It runs in its own process group, standard input from `/dev/null`, for at most 10 s, then the group is killed. One run at a time (409). Its output goes nowhere and is never logged | intent |
| 3 | Success only on exit code 0 in time: `{"saved": true}`. No program found: a clear error that names `easy-note` and where it was looked for. Exit code not 0, a kill by the limit, or a start failure: a clear error that says the note was **not** saved (or, after the limit, that it is not known) | owner: "a clear error" |
| 4 | An empty text (white space only), one over 8,000 characters, a missing `confirmed: true`, an unknown field, a wrong content type or size is refused (400/413/415). No token, a wrong `Host` or `Origin` is refused. In each case the program never ran | intent |
| 5 | The page: a "Note" button opens a small box with a text area and Save / Cancel. Save sends; on success the box empties and closes with a short "Saved" line; on error the typed text stays and the error shows. Enter saves, Shift+Enter makes a new line, Escape closes. A double click or Enter twice sends one call | owner: "just a button" |
| 6 | The note text is in no log, store, MCP answer, alert or popup of this app | intent |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|-------|--------|------------------|
| 1 | a fake `easy-note` in a temp `HOME` that records its argument list and standard input | arguments `add`, `--`, and the text as one argument, byte for byte, for a text with spaces, line breaks, quotes, `$(id)`, `; rm -rf x`, a leading `-e` and a leading `--help`; standard input empty | route test |
| 2 | no `easy-note` anywhere | the "not found" error; nothing ran | route test |
| 3 | a fake that exits 1; one that sleeps past a short limit; one that exits 0 | "not saved"; "not known" and the group is gone; `{"saved": true}` | route test |
| 4 | each refused case of criterion 4; 8,000 and 8,001 characters of four bytes each | the fake never ran; 8,000 works | route test |
| 5 | two calls at once with a slow fake | one 409 | route test |
| 6 | the page with a mocked `api.js`: open, type, Enter; an error answer; Shift+Enter; Escape; Enter twice; Enter in an IME composition | one call and "Saved"; text kept and error shown; a new line; closed; one call; nothing | page test |
| 7 | the route and a canary text | in the guard and write-call lists; the canary in no log or answer | `leak_rust.py` |

### Verification Command

```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py) && (cd web && npm test && npm run build)
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T164.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T164.md`.

---

## UI / Design Acceptance Criteria

Existing tokens and top-bar styles only; no new colour. Checked with `ux-evaluate` screenshots at 375px and 1280px: no sideways scroll, every control reached by keyboard, targets at least 44px high, focus goes to the text area on open and back to the button on close.

| User goal | Flow / state | Pass condition (observable) |
|-----------|--------------|-----------------------------|
| add a note | Note, type, Save | "Saved", the box empty and closed |
| a failed save | the program fails | the typed text still in the box and the error under it |
| no easy-note | the program is missing | the error names `easy-note` and where it was looked for |
| change of mind | Escape or Cancel | the box closes, nothing is sent |

## Approach

**Pattern reference**: the runner, the program search and their tests in `rust/crates/app/src/brain_routes.rs` (T144/T148); `which` and `is_executable` in `rust/crates/app/src/claude_cli.rs`; the body rules of `writes.rs`; `isSend` in `web/src/Composer.jsx`; `addBrainRequest` in `web/src/api.js`.

**Options weighed** (Medium risk, brainstorm in short):

| Option | Invasiveness | Regression risk | Pick |
|---|---|---|---|
| A. New `note_routes.rs` with its own lock, reusing `which`/`is_executable`/the group kill | Low | none for the brain routes | **yes** |
| B. Widen `Brain::turn` to any program | Medium | the brain switch, request and answer share its lock and tests | no |
| C. Text on standard input (`easy-note add` reads a pipe) | Low | none | no: the owner asked for an argument list |

**Vital slice**: one route, one button with its box.
**Cut list**: showing the new note's id (output is not read); tags input (`#word` in the text already makes a tag); a recent-notes list.

Facts by code read on 2026-12-08 (`main` at `50369a99`; easy-note-mcp `main` at `30e94a8`), not by a run:
- `easy-note add` takes `text: Vec<String>` with `trailing_var_arg` and `allow_hyphen_values`; words are joined by spaces, so one argument keeps the text as typed. A first word like `-e` would be read as the flag: hence `--` before the text. Confirm with the installed `/usr/bin/easy-note` against a **temp notes dir only** (see Test Plan) that `--` is not saved into the note.
- With no text it reads standard input, so standard input must be `/dev/null`, never the app's own.
- The notes dir comes from easy-note's own config under the caller's `HOME`. The route passes the app's environment as it is; it sets no notes dir.
- Check in `write::add` whether the working folder changes the note (repo, task). Run it with the working folder set to `HOME` so a note does not take the app's own folder as its repo; record what was found in the Evidence.
- The Rust app serves the page; the Python dashboard has no brain routes either.

## Edge Case Checklist

- [ ] A text that starts with `-`, `--` or `-e`: saved as text, never as a flag
- [ ] A text with a line break: one argument; say in the Evidence what easy-note keeps
- [ ] A text that looks like a secret: sent as typed (easy-note masks on its side); not in this app's logs
- [ ] The app started from the menu: `PATH` without `~/.cargo/bin`; `/usr/bin` still found
- [ ] `easy-note` is a symlink or not executable: the T144 rules decide
- [ ] easy-note's own window is open at the same time: the two writers are easy-note's concern; the route only reports the exit code
- [ ] The top bar at 375px still fits with one more button
- [ ] Pin-test pre-flight: `api_tests.rs` route-list pins and `leak_rust.py` `GUARD_CALLS`/`WRITE_CALLS` get the new route
- [ ] Stale references: route lists in `api.rs` module comment, `README.md`, `rust/README.md`, the `serve` help text in `main.rs` ("Not read-only for ...")

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/app/src/note_routes.rs` | new: the route and its runner |
| `rust/crates/app/src/api.rs`, `main.rs` | the route; the module comment; the `serve` help line |
| `rust/crates/app/src/api_tests.rs` (or tests in the new file) | route, guard and answer tests |
| `rust/parity/leak_rust.py` | the route in the guard and write lists; a canary |
| `web/src/NoteButton.jsx`, `NoteButton.test.jsx`, `api.js`, `App.jsx`, `app.css` | the button and the box |
| `README.md`, `rust/README.md` | the route and the button |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| the owner's notes dir, easy-note's config, the `easy-note-mcp` repos | Owned by easy-note; tests use a fake program and a temp `HOME` |
| `rust/crates/app/src/brain_routes.rs` behaviour | Option A: only shared helpers may move, with its tests unchanged |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Standing owner rule |
| the store schema, the MCP tool list | Nothing is stored; no new tool |

## Test Plan

Route and page tests first, red before the code, with a fake `easy-note` in a temp `HOME`. Then the app from the branch on a server with a temp `HOME`, the fake in it and `PATH=/usr/bin:/bin`… note that this `PATH` finds the real `/usr/bin/easy-note`: for the run with the fake, put the fake first on `PATH` and check the fake's record shows it was the one that ran. The one run of the real `/usr/bin/easy-note` (the `--` check) uses a temp `HOME` whose easy-note config points at a temp notes dir; confirm with `easy-note path` under that `HOME` before adding anything. **Never add a note to the owner's real notes dir**: that check is the owner's, after merge. Push nothing.

## Completion Checklist

- [x] Implementation done, test first (tests red before the code in the session; code `7b4174c0`, review fixes `df0d876a`)
- [x] `code-review` and `security-review` run (Medium risk): fresh review PASS on `7b4174c0` (`74641a92`) and on `df0d876a` (`467cdc30`); security-review no findings
- [x] Verification Command passes, output in `tasks/TASK_REVIEW_T164.md` (one known hidden-folder worktree failure, `edge_store_python_values`)
- [x] The UI Evidence rows are filled
- [x] Auto verify run passed (`2f035fa3`, row `7ef5c241`)
- [x] New learnings flagged to the Supervisor (`memory/learnings.md`, `31ab634b`)
