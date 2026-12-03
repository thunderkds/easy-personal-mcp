# TASK_REVIEW — T144: Brain page 2 — on/off switch

> Sibling of `tasks/TASK_GUIDE_T144.md`. Everything here is **filled by the reviewer at Stage
> 4/5** — it is deliberately NOT in the guide, because the implementing agent re-reads the guide on
> every turn and never fills these two sections.
>
> Consumers resolve each section **guide first, this file second** (`.claude/hooks/lib/guide_sections.py`):
> a legacy guide that still carries these sections inline keeps working unchanged, and a stray
> review file can never override an inline section.

---

## Review findings (independent reviewer)

**Commit reviewed**: `ad9f2976f934f678c486bdad6bf14c523f99df02` (branch T144, diff `main...ad9f297`, 13 files, 812 insertions, 48 deletions). Reviewer: fresh context, from the repo only; the implementing agent's report was not read.

**Verdict**: **fail (incomplete review, no code defect at P0 or P1)**. The code passes every check that was run. The verdict is not `pass` for two reasons that are not defects of the code:
1. The UX check (screenshots at 375 and 1280 of the six named states) was **not done**. The pre-bash hook refused the command that built the fixture and the fake `easy-brain` (text below), and the rules of this run forbid a retry in another form. By `ux-evaluate` a `not checked` row is never `pass`.
2. Two parts of the Verification Command were **not run** (`cargo fmt --check`, `cargo clippy ... -D warnings`) for the same reason.

The owner or the Supervisor must finish both (they need no change to the code) before the merge. Everything else is evidenced below.

**Hook refusals (exact text, both times the same)**, for the commands (1) `mktemp` plus `cargo fmt --check` plus `cargo clippy` in one line, and (2) a heredoc script that builds a temp home with `config.json` and a fake `easy-brain`:

```
PreToolUse:Bash hook error: [hook:pre_bash] Auto-mode gate — cannot push/merge:
  • cannot tell: the command may run git push, merge or pull in a hidden form (a `$`, brace, glob, quote, backslash, redirect or backtick between or in the git word and its verb, or before it in a wrapper chain such as `env` or `timeout`; a dashed `git-push`; `${IFS}`, `$(…)`, `eval`; an alias set in the environment; or a verb that publishes such as `send-pack`)
With `[auto]`, merge and push stay the user's. `[admin]` allows only a merge or a plain push of its own task branch (or of `main` after that merge), after its auto verify passed (docs/claude-md/tracks.md `### Admin tag`), in the request that holds it or, as a session tag, for the task of the session's loop (`### Session tags`). `[ticket]` allows only a plain push of its task branch to `origin`, after that same pass (`### Session tags`). Both push to one remote only: `EASY_KIT_ADMIN_REMOTE` in `.claude/settings.json` `"env"` names it, default `origin`.
```

Neither command held a git push, merge or pull: it is a false positive of the gate. I did not retry either one in another form.

**Lane check** (`python3 scripts/lane_check.py tasks/TASK_GUIDE_T144.md main...HEAD`; the skill names `.claude/scripts/`, the script is at `scripts/`):

```
lane: C1, 13 files, 860 lines, EXCEEDS (files 13 > 6; lines 860 > 250); unpredicted: README.md, rust/README.md, rust/crates/app/src/api.rs, rust/crates/app/src/api_tests.rs, rust/crates/app/src/claude_cli.rs, rust/crates/app/src/main.rs, rust/parity/leak_rust.py, tasks/TASK_GUIDE_T144.md, web/src/BrainView.test.jsx, web/src/api.js, web/src/brain.css
```

Raised to the Supervisor: the task is labelled C1 and is a C2 by size (a new component, a program run, a page change, a leak-script change). Warn-only; no block.

**Scope (Phase 0)**: changed files above; direct callers and dependents read: `rust/crates/app/src/claude_cli.rs` (`which`, `kill_group`, `is_executable`), `agent_routes.rs` (`object`), `writes.rs` (`fail`), `server.rs` (guard), `rust/crates/core/src/brain.rs` (`read`), `web/src/App.jsx` (tab), the other users of `Api::new` in tests. Skipped: the rest of the repo.

**Reachability (Phase 0.5)**: `Entry point: POST /api/brain/state` is found in `rust/crates/app/src/api.rs:323` (route) and `web/src/api.js` (`turnBrain`) and `web/src/BrainView.jsx`. Reachable.

**Stale-reference sweep**: `git grep -l "api/brain"` lists PRD, KANBAN, `rust/README.md`, `api.rs`, `api_tests.rs`, `brain_routes.rs`, `main.rs`, `leak_rust.py`, the T143 to T145 guides, the T143 review, web files. README.md (line 167), `rust/README.md` (Brain section), `api.rs` header and the `serve` help in `main.rs:85` were updated for the switch; `PROJECT_SPEC.md:132` and PRD FR-142 to FR-144 already say it. No old wording left that says the Brain tab only reads or that no program runs, except `FR-142` "runs no program", which is still true of `GET`. One older sentence, `rust/README.md:319` ("`serve` writes only inside the seven write routes of T048"), was already stale before T144 and is not caused by it (not counted).

**Startup-reads check**: the Supervisor wrote the code (DDR-0011), there is no implementer final report with a `Startup reads:` line in this review; not applicable.

### Findings

| # | Severity | File:line | Confidence | Finding | Action |
|---|----------|-----------|------------|---------|--------|
| 1 | P2 | `rust/crates/app/src/brain_routes.rs:64` (test gap: `:379`) | 100 | Edge case "an empty HOME never finds a program in the current folder" is right in the code (`.filter(\|home\| !home.is_empty())` in `Brain::system`) but **no test fails without it**. Mutant M7 (delete that line) leaves all 10 `brain_routes` tests green. The test at `:379` uses `Brain::new(None, ..)`, which never goes through `system()`. With the line gone, `HOME=` would join `.cargo/bin/easy-brain` to the working folder. | Add a test that sets the filter's input (extract the `HOME` read into a function that takes the value, as `find_claude` does) and checks `Some("")` gives no program in a folder that holds `.cargo/bin/easy-brain`. |
| 2 | P2 | review itself (not a code line) | 100 | By `code-review` a `ux-evaluate` of `not checked` is a P2. The six states of the guide's UI table were not screenshotted at 375 and 1280 (see the hook refusals above). Hard-Stop Gate 6 needs the Visual regression and Responsiveness Evidence rows; they stay blank. | Run the screenshots (the next reviewer or the owner), with a temp HOME and a fake `easy-brain`. |
| 3 | P2 | review itself | 100 | `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` of the Verification Command were not run (hook refusal). | Run both; they touch no file. |
| 4 | P3 | `web/src/BrainView.jsx:150` | 75 | The confirm text for off reads "easy-brain starts and sends no more work until you turn it on again." "starts and sends no more work" can be read as "easy-brain starts" and is not the effect the guide names (its loop stops starting work). | Say: "easy-brain stops sending new work until you turn it on again." (Needs the owner's wording choice; the test checks only the sentence "Sessions that are already running keep running.") |
| 5 | P3 | `rust/crates/app/src/brain_routes.rs:306` | 75 | The guard test of the new route covers no token, wrong token, wrong host and foreign origin, but not the query token (`?token=`), which `app_session_routes.rs:2227` covers for its routes. `server.rs` already tests that only `GET /api/live` takes it, so the risk is low. | Add `"query token"` to the loop. |
| 6 | P3 | `tasks/TASK_GUIDE_T144.md:94-99, 121-127` | 100 | The guide's Edge Case Checklist and Completion Checklist are all `[ ]`, and Files to Change names `writes.rs` pin lists that do not exist (the only lists are in `leak_rust.py`, which was updated). | Tick or edit the guide at close-out. |
| 7 | P3 | `tasks/TASK_GUIDE_T144.md` header | 100 | Lane check: C1 label, 13 files and 860 lines (see above). | Supervisor to re-label C2 or accept. |

No P0 or P1 finding. Findings 1 to 3 are P2 (recommended). The security reviewer found nothing to confirm (next section).

### Security leads (`.claude/skills/code-review/references/security-reviewer.md`)

Boundary: a web page or local process (lower trust) reaches `POST /api/brain/state` on `127.0.0.1`; the resource is "run the owner's `easy-brain on` or `off`".

| # | Lead | Verdict | Why |
|---|------|---------|-----|
| S1 | Another web page or a DNS-rebinding page calls the route (CSRF) | rejected | The guard in `server.rs` needs the token header, a matching `Host` and `Origin`. Tests: `a_request_that_is_not_the_confirmed_one_never_runs_the_program` (403 for no token, wrong token, wrong host, foreign origin, the fake never ran); the leak run's `brain switch no token` and `brain switch foreign origin` both 403. |
| S2 | A caller picks the program or an argument (argument or command injection) | rejected | The body takes only `on` (a JSON boolean) and `confirmed`; any other key is a 400 (`brain_routes.rs:131`). The program word is one of two constants (`"on"`, `"off"`), passed with `.arg()`, no shell. Tests send `program` and `args` fields: 400. Mutant M5 (accept unknown field) is killed. |
| S3 | The call runs without the confirm | rejected | `confirmed` must be the JSON `true` (not `"true"`, not `1`). Mutant M1 (remove the check) is killed by the same test. |
| S4 | A planted `easy-brain` is run (PATH hijack, relative PATH entry, empty entry, empty HOME) | rejected | The actor that controls `PATH` or `HOME` is the owner's own process; the same trust as a shell. An empty `PATH` entry is skipped by `which`; `HOME` empty gives none (code at `brain_routes.rs:64`; **the test for that is missing, finding 1**). A folder or a plain file named `easy-brain` is not an executable regular file (test `a_folder_a_plain_file_no_home_and_an_empty_path_entry_give_no_program`). Not a vulnerability. |
| S5 | A hung program holds the server or leaves processes (DoS) | rejected | 10 s limit, process group killed (`kill_group`), one run at a time (409). Mutants M4 (kill only the child) and M6 (wait instead of 409) are killed. A request that arrives while a run goes gets 409 at once. |
| S6 | The program's output reaches an answer, a log or the store (NFR-002) | rejected | stdin, stdout and stderr are `Stdio::null()`; answers are fixed texts. Test `the_programs_output_is_in_no_answer` (planted `OUTMARK` and `ERRMARK`). The leak run plants `LEAKCANARY-brain-stdout-*` and `-stderr-*` in the fake program: `leak check: 0 hits over 42 canaries, 1508 surfaces`. |
| S7 | The app writes a file of easy-brain | rejected | No write call in `brain_routes.rs`; only the program writes `config.json`. The state is read back, not set. |
| S8 | The program's exit code is trusted (a failed program shown as success) | rejected | Success only when `config.json` holds the wanted state; exit code ignored. Mutant M2 killed. A state that already was the wanted one is a success (test `a_state_that_is_already_the_wanted_one_is_a_success`). |
| S9 | The installed program is run by the tests or by the leak script | rejected | Every route test builds `Brain::new(temp home, explicit search, limit)`; `api_tests.rs` uses `Some("")` as the search. The leak script's children have `PATH=<planted>:/usr/bin:/bin` and `HOME=<nowhere>` (`leak_rust.py:1307`). I ran everything with a temp HOME and `PATH=/usr/bin:/bin`. |

No lead is `confirmed` or `needs_validation`.

### Acceptance criteria and success criteria

| # | Criterion | Verdict | Evidence |
|---|-----------|---------|----------|
| AC1 | Token, `Host`/`Origin`, `confirmed: true`; `on` a boolean; no other field | pass | `brain_routes.rs:306` test: 4 refusals at 403 and 13 bodies at 400 (missing, false, string, number, null, extra `program`, extra `args`, array, bad JSON, empty), 415 for text/plain, 405 for GET; `home.log()` empty. Mutants M1 and M5 killed. Leak run: 4 refused write calls 400, 2 guard calls 403. |
| AC2 | Exactly `easy-brain on` or `off`, no shell | pass | Test `the_switch_runs_the_program_with_one_word_...`: the fake logs `$#` = 1 and `$1` = `off` then `on`. Code `Command::new(program).arg(wanted)`. |
| AC3 | Found on PATH, then `~/.cargo/bin`, then `~/.local/bin`; none = clear error and a disabled switch | pass (switch screenshot not checked) | Test `the_program_is_looked_for_on_path_then_in_cargo_bin_then_in_local_bin`: 503 with the text, `program` false then true; mutant M3 (swap order) killed. Page test `no program: the switch is disabled, with the reason beside it` passes (accessible description holds "easy-brain was not found"). |
| AC4 | 10 s kill and error; second call 409 | pass | `the_limit_is_ten_seconds`; `a_slow_program_is_killed_at_the_limit_with_what_it_started` (504, the grandchild also dead); `a_second_call_during_a_run_is_a_409_and_the_next_one_runs`. Mutants M4 and M6 killed. |
| AC5 | Answer is the state read again; unchanged = error | pass | Test `a_program_that_changes_nothing_or_cannot_start_is_an_error_whatever_it_exits_with` (502 for exit 0, exit 3, deleted `config.json`; 502 for a program that cannot start); mutant M2 killed. |
| AC6 | Program output in no response or log | pass | S6 above. |
| AC7 | Page asks once first, says running sessions keep running | pass (screenshot not checked) | Page test `from on` and `from off`: no POST before the confirm; group "Turn the brain off?" has text "Sessions that are already running keep running."; one POST with `{on, confirmed: true}`; heading gets focus. |
| SC1 | Fake records args and writes state: one argument `off`, answer says off | pass | AC2 test. |
| SC2 | Fake exits 0 and changes nothing: error, page keeps old state | pass | AC5 test; page test `a failure is said in words and the page shows the state that is really there`. |
| SC3 | Fake sleeps: error after the limit, no process left | pass | AC4 test with limits 1 to 8 s. |
| SC4 | No `confirmed` or no token: refused, fake never ran | pass | AC1 test. |
| Edge 1 | Already in the wanted state is a success | pass | `a_state_that_is_already_the_wanted_one_is_a_success` (also no `state` key = on). |
| Edge 2 | Empty PATH entry or empty HOME never finds a program in the current folder | pass in code, **test gap** | PATH: tested for `""`, `":"`, `"::"`. HOME: finding 1. |
| Edge 3 | `config.json` missing or not supported: switch disabled | pass | Page tests for missing, unsupported and unreadable config. |
| Edge 4 | Stale references | pass | Sweep above. |

### UX verdict (`ux-evaluate`) — NOT CHECKED

Reason: the command that builds the fixture (temp home, `config.json`, fake `easy-brain`) was refused by the hook; no retry in another form (rules of this run). No screenshot exists. A `not checked` row is never `pass`.

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|------------|--------------|-------|---------|------------|--------|
| 1 | US-046 | default (on) | 375 / 1280 | not checked | none | hook refusal, fixture not built |
| 2 | US-046 | confirm open | 375 / 1280 | not checked | none | same; the page test proves the text, group and focus, not the fit |
| 3 | US-046 | in progress | 375 / 1280 | not checked | none | same; page test proves "Turning off…" disabled, Cancel disabled |
| 4 | US-046 | after success | 375 / 1280 | not checked | none | same |
| 5 | US-046 | program fails | 375 / 1280 | not checked | none | same; page test proves `role="alert"` text and the real state shown |
| 6 | US-046 | no program | 375 / 1280 | not checked | none | same; page test proves disabled switch with the reason in its description |
| B-a to B-i | baseline | all | 375 / 1280 | not checked | none | same. Reading only (not a verdict): `brain.css` gives buttons `min-height: 44px`, `.muted` is `--fs-note` = 1rem, colours are existing tokens |

ux-evaluate: 0 pass, 0 fail, 15 not checked, 0 not checkable. Overall: not done.

### Mutants (each undone with `git checkout -- <file>`; `git status --short` was empty after each batch)

Run with `HOME=/var/tmp/t144rev.VSCe/home PATH=/usr/bin:/bin`, `CARGO_HOME` and `RUSTUP_HOME` set to the real ones, cargo by its absolute path. Rust: `cargo test -p easy-personal-rs brain_routes`; web: `npx vitest run src/BrainView.test.jsx`. Every mutant was one line (`git diff --stat`: `1 file changed, 1 insertion(+), 1 deletion(-)`, M7: `1 deletion(-)`).

| # | File | Mutation | Result | Killed by |
|---|------|----------|--------|-----------|
| M1 | `brain_routes.rs` | `if body.get("confirmed") != Some(..)` to `if false` | killed (9 passed, 1 failed) | `a_request_that_is_not_the_confirmed_one_never_runs_the_program` (`{"on":false}` gave no 400) |
| M2 | `brain_routes.rs` | `if self.read(now)["config"]["state"] == wanted` to `if true` | killed | `a_program_that_changes_nothing_or_cannot_start_is_an_error_whatever_it_exits_with` |
| M3 | `brain_routes.rs` | `HOME_BINS` order swapped | killed | `the_program_is_looked_for_on_path_then_in_cargo_bin_then_in_local_bin` |
| M4 | `brain_routes.rs` | `kill_group(&mut child)` to `child.kill(); child.wait()` | killed | `a_slow_program_is_killed_at_the_limit_with_what_it_started` |
| M5 | `brain_routes.rs` | unknown-field check to `if false` | killed | `a_request_that_is_not_the_confirmed_one_never_runs_the_program` |
| M6 | `brain_routes.rs` | `try_lock()` to `lock()` | killed (16 s) | `a_second_call_during_a_run_is_a_409_and_the_next_one_runs` |
| M7 | `brain_routes.rs` | delete `.filter(\|home\| !home.is_empty())` in `Brain::system` | **survived** (10 passed) | nothing: finding 1 |
| W1 | `BrainView.jsx` | no `reread()` after a failed call | killed (29 passed, 1 failed) | `a failure is said in words and the page shows the state that is really there` |
| W2 | `BrainView.jsx` | confirm button not `disabled` while busy | killed | `cannot be pressed twice while the call is open, and says that it works` |
| W3 | `BrainView.jsx` | switch `disabled={false}` always | killed (4 failed) | the four `the switch is disabled, with the reason beside it` cases |
| W4 | `BrainView.jsx` | stale-read guard `if (open !== mine) return` to `if (false) return` | killed | `an older read that ends after the switch never puts the old state back` |

My own inputs: all 13 malformed bodies of the route test, and the `program` / `args` smuggling bodies, are in the committed test; I added none (no test file may stay in the tree). Real server runs (tray, real HOME) were not done.

### Commands run, with real output

All Rust and leak commands ran with a temp HOME `/var/tmp/t144rev.VSCe/home` and `PATH=/usr/bin:/bin`. The installed `easy-brain` was never run and `~/.easy-brain/` was never written.

1. `cd rust && env HOME=/var/tmp/t144rev.VSCe/home PATH=/usr/bin:/bin CARGO_HOME=/home/hungnguyenhuu/.cargo RUSTUP_HOME=/home/hungnguyenhuu/.rustup /home/hungnguyenhuu/.cargo/bin/cargo test --workspace --no-fail-fast`
   - exit 101; 101 `test result` lines; sum of passed 1522, failed 1.
   - The one failure: `test edge_store_python_values ... FAILED` (`crates/core/tests/workspaces_parity.rs:795:5`, the paths in the panic are under `~/.easy-brain/worktrees/.../T144/rust/target/tmp/`): the known hidden-folder failure. `error: 1 target failed: ... -p easy-personal-core --test workspaces_parity`. No other failure.
   - New tests, all `ok`: `brain_routes::tests::the_switch_runs_the_program_with_one_word_and_answers_the_state_it_wrote`, `a_request_that_is_not_the_confirmed_one_never_runs_the_program`, `the_program_is_looked_for_on_path_then_in_cargo_bin_then_in_local_bin`, `a_folder_a_plain_file_no_home_and_an_empty_path_entry_give_no_program`, `a_program_that_changes_nothing_or_cannot_start_is_an_error_whatever_it_exits_with`, `a_state_that_is_already_the_wanted_one_is_a_success`, `a_slow_program_is_killed_at_the_limit_with_what_it_started`, `the_limit_is_ten_seconds`, `a_second_call_during_a_run_is_a_409_and_the_next_one_runs`, `the_programs_output_is_in_no_answer`. The M7 run printed `test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 502 filtered out; finished in 1.02s`.
2. `cd web && npm test` → `Test Files  52 passed (52)`, `Tests  1742 passed (1742)`.
3. `cd web && npm run build` → `✓ built in 577ms` (only the known chunk-size warning).
4. `cd rust && env -u CLAUDE_CONFIG_DIR HOME=/var/tmp/t144rev.VSCe/home PATH=/usr/bin:/bin /home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp/rust/parity/.venv/bin/python parity/leak_rust.py` → exit 0; `check T144 brain switch that works  ok (status 200)`; `check T144 brain switch that changes nothing  ok (status 502)`; `check T144 the fake easy-brain ran twice with `off`  ok`; `leak check: 0 hits over 42 canaries, 1508 surfaces, 3290499 bytes`.
5. `python3 scripts/lane_check.py tasks/TASK_GUIDE_T144.md main...HEAD` → output above.
6. NOT RUN (hook refusal): `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`.
7. NOT RUN (hook refusal): the screenshots.

---

### After the review (Supervisor, not the reviewer)

The findings above are for `ad9f297` and are left as written. The commit that adds this file also changes code, and **no reviewer has seen that change**: it needs a fresh review.

- Finding 1 fixed: `Brain::new` now drops an empty home (it was in `Brain::system`), pinned in `a_folder_a_plain_file_no_home_and_an_empty_path_entry_give_no_program`. Red before the fix: `left: Some("")`, `right: None`.
- Finding 4 fixed: the confirm for off says "easy-brain stops starting and sending work until you turn it on again."; the page test pins both confirm texts. Red before the fix: 1 failed, 29 passed.
- Finding 6: the guide's edge cases and "Implementation done, test first" are ticked; the other completion items are still open.
- Findings 2 and 3 open: screenshots, `cargo fmt --check` and `cargo clippy` wait for the owner's answer about the refused commands. They were not run on this change.
- Findings 5 and 7 open, no change made.
- Run on this change: `cargo test -p easy-personal-rs` 0 failed (512 in the app's own tests); `npm test` 52 files, 1742 passed; `npm run build` built. Not run again: the core crate's tests and the leak run.

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/app/src/brain_routes.rs` (10 tests in `mod tests`), `rust/crates/app/src/api_tests.rs` (brain answer with `program`), `web/src/BrainView.test.jsx` (describe "the on/off switch (T144, FR-144)", 30 tests in the file), `rust/parity/leak_rust.py` (T144 checks). cargo: 1522 passed across the workspace, `brain_routes` 10 passed 0 failed; vitest: `Tests  1742 passed (1742)`; leak: `check T144 brain switch that works  ok (status 200)`. |
| Verification command run | ☐ pass / ☐ fail | Incomplete, not ticked. Run: `cargo test --workspace --no-fail-fast` 1522 passed and 1 failed (`edge_store_python_values`, the known hidden-folder failure, `workspaces_parity.rs:795:5`); `leak_rust.py` `leak check: 0 hits over 42 canaries, 1508 surfaces, 3290499 bytes`; `npm test` `Tests  1742 passed (1742)`; `npm run build` `✓ built in 577ms`. NOT run: `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` (pre-bash hook refusal, text in the review above, no retry). |
| Negative cases hold | ☑ pass | Eleven one-line mutants, each with `git diff --stat` = `1 file changed, 1 insertion(+), 1 deletion(-)` before the verdict (M7: `1 deletion(-)`): M1 to M6 and W1 to W4 killed by named tests (table above). M7 (empty HOME filter) survived: finding 1, P2. Every mutant undone with `git checkout -- <file>`; `git status --short` empty. |
| verify | ☐ pass / ☐ fail / ☐ N/A | [leave it: the auto verify hook writes this row, with its run record. If you ran /verify yourself, tick pass and make the whole Notes cell "/verify by the user, session <id>, commit <sha>" (the full 40-character commit). The merge gate counts no other row, even with the word "pass" in it] |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Read: the 13 changed files, `claude_cli.rs` helpers, `agent_routes.rs::object`, `writes.rs::fail`, `server.rs` guard tests, core `brain.rs` read, `web/src/App.jsx`, the CSS tokens. `git grep -l "api/brain"` for stale references. Skipped: unrelated routes, store, MCP, Python package (no change there). |
| Full smoke suite still green (no regression) | ☑ pass | cargo workspace: only the known hidden-folder failure (`edge_store_python_values`, which passes in the main checkout per the run notes; not re-run on main by me); vitest 52 files, 1742 passed; leak 0 hits. |
| **Companion score (easy-verifier)** | ☑ N/A | No easy-verifier tool was run by me. |
| **UI: Visual regression (diff or verdict pasted)** | ☐ pass / ☐ fail / ☐ N/A | Not checked: no screenshot was taken (hook refused the fixture command; no retry). Page behaviour is covered by vitest only. |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | Method: read `git diff main...HEAD -- web/src/brain.css` and `tokens.css`. The added rules use `var(--space-3)` only, no `#`, `rgb(` or `hsl(` (the file's own test `styles the view with tokens only` passes inside `npm test`); the JSX reuses `.card`, `.actions`, `.muted`, `.field-error`, `.primary`, all defined in `app.css`; `--fs-note` is `1rem`. No new colour. Not a visual check. |
| **UI: Responsiveness at target viewports** | ☐ pass / ☐ fail / ☐ N/A | Not checked: no screenshot at 375 or 1280 (see Visual regression). |

---

## Demonstration

**BEFORE** (on `main`, captured 2026-12-03T05:07:04Z from the repo; the route does not exist):

```
$ git show main:rust/crates/app/src/api.rs | grep -n '"/api/brain'
324:        .route("/api/brain", get(brain_page))
$ git show main:rust/crates/app/src/main.rs | grep -c brain_routes
0
$ git grep -n "brain/state" main -- rust
(no output)
```

On main only `GET /api/brain` is routed, so `POST /api/brain/state` has no route (the router answers 404 or 405 as for any unknown path).

**AFTER** (commit `ad9f297`, from the leak run, which starts the real `easy-personal-rs serve` with a fake `easy-brain` in a temp home, and from the route tests):

```
check T144 brain switch that works  ok (status 200)
check T144 brain switch that changes nothing  ok (status 502)
check T144 the fake easy-brain ran twice with `off`  ok
surface api brain switch no token POST /api/brain/state -> 403: 246 bytes
surface api brain switch foreign origin POST /api/brain/state -> 403: 246 bytes
leak check: 0 hits over 42 canaries, 1508 surfaces, 3290499 bytes
test brain_routes::tests::the_switch_runs_the_program_with_one_word_and_answers_the_state_it_wrote ... ok
```

**DELTA**: the owner can turn easy-brain on or off from the Brain page with one confirmed click; the page then shows the state that easy-brain wrote to `config.json`, and shows an error in words when the program is missing, slow or changes nothing.

**WITNESS**: independent reviewer (fresh context, qa-expert), 2026-12-03 05:07 UTC to about 05:50 UTC, on commit `ad9f2976f934f678c486bdad6bf14c523f99df02`, in the worktree `/home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T144`. The implementing agent did not run any of the above. The real-machine check (turning the real brain off and on, then on again) is **pending for the owner**: the guide says to ask first, and I did not do it. No screenshot witness exists yet.
