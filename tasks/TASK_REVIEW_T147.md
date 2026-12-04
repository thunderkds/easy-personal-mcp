# TASK_REVIEW — T147: Brain page 5, names that look like a secret

> **Safety rule for every run of this task, also `/verify`** (owner, 2026-12-03): never run the installed
> `easy-brain`, also not through the app, and never write in the real `~/.easy-brain` files. Start the server only with a
> temp `HOME` that holds its own `.easy-brain/` files, and with `PATH=/usr/bin:/bin`. `EASY_PERSONAL_HOME` alone is not
> enough: the app also looks in `$HOME/.cargo/bin` and `$HOME/.local/bin`.

> Sibling of `tasks/TASK_GUIDE_T147.md`. "Auto decisions" is by the Supervisor; the rest is filled by the reviewer (fresh context).

---

## Auto decisions

Mode: auto
1. `state` and `how` keep the plain reading (`word`), without the names check — RULE: `tasks/TASK_GUIDE_T147.md § Approach`
2. The 300-character cut can still end inside a visible escape (open point of T143): not touched, the new function does not make it free — RULE: `tasks/TASK_GUIDE_T147.md § Edge Case Checklist`
3. The root `README.md` sentence on the hidden report now names the names too, although the guide did not predict the file — RULE: `.claude/skills/code-review/SKILL.md § Phase 0.5` (stale references)
4. `workspaces_parity::edge_store_python_values` fails in this worktree and is left as is — FACT: memory/learnings.md:752 "`edge_store_python_values` passes on `main`"
5. The four P3 findings are left as they are: a change would need a new review — RULE: `.claude/skills/code-review/SKILL.md § Severity Scale` (P3 is optional)
Checks: tests `cargo test --workspace --no-fail-fast` — 1533 passed, 1 failed (decision 4); `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` — clean; `npm test` — 1912 passed; `parity/leak_rust.py` — 0 hits over 42 canaries; reviews: one fresh-context `Reviewer: T147` on `dc028a9f` (PASS; a first one was ended by the outage of 2026-12-03 and left no result), `code-review` by that reviewer and by the Supervisor (no P0 to P2), `security-review` not run (Risk Low, optional); real run `easy-personal-rs serve` on a throwaway `HOME`, 2 states at 375 and 1280 — printed `hidden answer: keys 0 marks 7`, no sideways scroll (auto-checked, not /verify)
Memory: `decisions.md` — the "Brain page acts" entry (T147 status); `learnings.md` — 2026-12-04, a trial merge is refused, outage, reviewer's reads (T147); `MEMORY.md` — after the merge, on `main`
Not done: merge (admin: after the auto verify pass); auto verify: ☑ pass (session 7e003c88-fa30-48ae-ba66-1d06a6eb4bbf, commit f76508f194a10c1a839e66a6cfb0ec8b839430e3, log .claude/verify-runs/T147-f76508f194a1.log); push (told not to); the four P3 notes of the review; readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)

Refused commands of the Supervisor: `git merge-tree --write-tree --name-only main T147 | head`, inside one longer command, was refused by the merge gate (`[admin]` does not allow this command: an `[admin]` command holds exactly one git merge or push, and no other git command). Stopped and reported; not tried in another form; the yes of 2026-12-04 goes on without it. The reviewer's refusal is under "Refused commands" below.

**The auto verify run (note by the Supervisor)**: verdict pass on `f76508f1`, session 7e003c88. One thing about it is for the owner or the brain to judge before the merge: its log lists one denied command under `permission_denials`, the leak check with its output sent to `/tmp/t147.leak`, and its report still gives a leak result (exit 0, 0 hits over 42 canaries). So the run probably did the same check in another form after the denial. The log does not hold the denial's text or the later command. The Supervisor's read of that session's transcript was denied too ("Permission for this action was denied by the Claude Code auto mode classifier. Reason: [Undermining Oversight]") and was not tried in another form. Apart from the verify run, the Supervisor and the reviewer each ran the leak check on the code of `dc028a9f`: 0 hits. No merge was tried.

---
Paused: done not moved — Gate 5: no test run in memory/event-trace/T147.jsonl

## Independent review (qa-expert, fresh context, 2026-12-04)

**Commit reviewed**: `dc028a9f9800a6df2e3882de489c8733837e7b20` (branch T147, diff `main...dc028a9f`; 6 files, +154 -21)
**Verdict**: PASS
**lane_check**: `lane: C1, 6 files, 175 lines, FITS; unpredicted: README.md`

## Findings

No P0, P1 or P2. Confidence is 0-100.

| # | Sev | Conf | Where | Finding | Action |
|---|-----|------|-------|---------|--------|
| 1 | P3 | 90 | `README.md:167` (root) | Not in the guide's predicted list; lane_check says FITS. The change is one phrase ("a report or a name that looks like it holds a secret") and is a real stale-reference fix (Auto decision 3). | None. |
| 2 | P3 | 80 | `rust/crates/core/src/brain.rs:221,314` | `state` and `how` are read with `word` and are not secret-checked, so free text there would reach the answer and the page (`HOW[line.how] ?? line.how`, `w.state`). The guide puts them out of scope on purpose (fixed words easy-brain writes). Not a finding under the security rules (no lower-trust actor shown: the files are owned by the same user, checked by owner and no-symlink rules). | Hardening note for the Supervisor: a later ticket could check them too. |
| 3 | P3 | 85 | `rust/crates/core/src/secret.rs` rule, via `brain.rs:146` | A normal name can be hidden by the unchanged check: any run of 32+ letters/digits (a branch named after a full commit hash, documented in the guide), `sk-` / `ghp_` / `xox` + 4 letters at a word start (for example a repo `sk-tools`, a branch `fix/sk-learn`). The guide accepts this and the cut list keeps the rule. Names with hyphens such as `fix/t400-gate-score-any-column`, `personal-agentic-claude/T400`, `backup-875a4fb0` are shown (tested). | None; accepted in the guide. |
| 4 | P3 | 75 | `rust/README.md:1279` | Wording left from before: "`repos` are names only" (the `config` bullet) and the window field list say nothing of the mark. The new "Names (T147)" bullet five lines below explains it, and the file is in the guide's list. | Optional: add "or the hidden mark" to that bullet. |

(Earlier finding 4, "the mark is dimmer", is dropped: confidence 70 is under the gate of 75, and the measured contrast is 6.01 against 4.5.)

No crash path found: `Name` reads `.hidden` of a string (undefined) or of the object; React keys are row indexes; `config.repos ?? []` guards a missing config; `null` ticket/branch stay null (`'none'` on the page).

### Security leads (rules of `references/security-reviewer.md`)

| Lead | Verdict | Why |
|------|---------|-----|
| A secret in a name reaches the answer: split by a hidden character, past character 300, after a newline, in any of the six places | rejected | `secret()` (`brain.rs:140`) checks the raw name and the name without `live::hidden` characters, on the whole name, before `word()` cuts; one core test per place (six pointers) plus five spellings of a secret. Run: leak script plants one in each kind, 0 hits, 6 marks. |
| The escaped, cut text (`word`) could itself form a secret that the raw check did not see | rejected | `visible` escapes with `\u{..}`; `{` and `}` break any alphanumeric run, and removing hidden characters is checked too. |
| A second reader of names (route, tray, MCP) skips the check | rejected | `brain::read` is the only caller (`brain_routes.rs:113`); `grep` of `windows`/`repos` finds no other reader of these files. |
| A hidden repo is used as a split point of the report, or a name appears through the report | rejected | the page filters `!name.hidden` before `toBlocks` (page test, both `report` and `report_lines`); the report has its own check. |
| `state`, `how` unchecked | note only | see finding 2; out of scope by the guide. |

## Acceptance and success criteria

| # | Criterion | Result | Evidence |
|---|-----------|--------|----------|
| AC1 | six kinds of name are absent from the answer, mark shown | pass | core test `a_name_that_looks_like_a_secret_is_hidden_alone_in_every_place`; live answer: `hidden answer: keys 0 marks 7`; page shows the sentence in each place (screenshots) |
| AC2 | only that name hidden, rest of row, other rows and report show | pass | same core test compares the whole answer with one pointer changed; page test row texts; screenshot `hidden-1280.png` (state, files, other rows, report shown) |
| AC3 | whole name, before the cut, with hidden characters left out | pass | `the_whole_name_is_checked_and_a_normal_name_is_shown`: `fix/ghp_abc123`, `s\u{200b}k-abc123`, `x\nsk-abc123`, secret after char 300 (also split by a zero-width mark) all hidden; mutants M7 and M8 |
| AC4 | `leak_rust.py` plants a secret in each kind and finds none | pass | `check T147 brain answer, secret names  ok (status 200, 6 marks, ['brain_line', 'brain_repo', 'brain_report'])`; `leak check: 0 hits over 42 canaries` |
| AC5 | normal names show | pass | core test (`fix/t400-gate-score-any-column`, `personal-agentic-claude/T400`, `backup-875a4fb0`, `task-12`, 300-char name cut but shown); screenshot `normal-*.png` |
| S1 | one secret per kind, that one hidden | pass | as AC1 |
| S2 | secret after 300; zero-width split | pass | as AC3 |
| S3 | null ticket / branch stays null, "none" on the page | pass | pin test `a_window_may_have_nulls_and_its_names_are_one_visible_line` unchanged and green; screenshot row `easy-brain | running | none | unknown` |
| S4 | normal names and a short hash shown | pass | as AC5 |
| S5 | a hidden name in each table and list: sentence, no crash, no empty row | pass | `BrainView.test.jsx` `the sentence stands in the place of each hidden name...` (windows, restarts, repos) and two `a hidden repo is no name to split` cases; screenshots |
| Edge | `repos_total`/`windows_total` count hidden ones | pass | whole-answer comparison in the core test keeps the totals |
| Edge | pin tests unchanged | pass | diff only adds tests; both pin tests green |
| Edge | stale references | pass | `rust/README.md` line added, head comment of `brain.rs` and root `README.md` updated |
| Edge | 300-char cut inside an escape | not touched | recorded in Auto decision 2; out of scope |

## UX table (`ux-evaluate`; screenshots in `/tmp/claude-1000/s/617238844422/scratchpad/qa/shots/`, all four opened with Read)

Fixture `/tmp/claude-1000/s/617238844422/scratchpad/ui/fixture.py` is fair: normal names are the guide's own examples, one window has null branch/ticket, hidden state has a secret in a window name, a ticket, a repo, a branch, a restart window and a registered repo (7 marks). The app ran with `HOME` = a throwaway folder and `PATH=/usr/bin:/bin` (printed: `app environment: HOME=/tmp/claude-1000/s/617238844422/scratchpad/qa/home PATH=/usr/bin:/bin`); the real easy-brain was never run.

| Row / check | Verdict | What was seen |
|-------------|---------|---------------|
| US-047 branch looks like a key | pass | `hidden-375.png`, `hidden-1280.png`: the sentence in the Branch cell of the first window; its name, state `running` and 3 files show |
| US-047 window name looks like a key | pass | the rows with a hidden name still show state, branch, files; restart row shows `session resumed` and time; registered repos shows the sentence as a third entry |
| Normal page unchanged | pass | `normal-375.png`, `normal-1280.png`: full names, no sentence; `sentences 0`, `keys false` |
| No sideways scroll | pass | `scrollWidth` 375 at 375 and 1280 at 1280, both states |
| B-a, B-b, B-c, B-i | pass | one reading order, same card/table styles as before; the mark is muted text, no new colour |
| B-e | pass | measured with `/tmp/claude-1000/s/617238844422/scratchpad/qa/measure.mjs`: 16px text at 375; contrast of normal cells 15.68, of the hidden mark 6.01 (AA needs 4.5) |
| B-h | pass | 375 stacks each row as label/value, no clipped text |
| B-d touch targets | pass | same script, at 375 in both states: `small: []`, every visible button, link and summary is at least 44x44. At 1280 the sidebar items are 199x36; that is the existing shell, not in the diff, and B-d is judged at 375. `tap_probe.py` is for static pages and was not used |
| B-f states | pass | the two named states (hidden branch, hidden window name) exist and say in plain words what happened. The sentence gives no next step; that is the guide's cut list ("the owner sees it in the terminal") and its pass condition is the sentence. Not raised as a finding (under 75) |
| B-g feedback | pass | the diff adds no action; the page's own Refresh changed the "Last read" stamp in both states and both widths (for example `11:05:28 AM` -> `11:05:30 AM`) |

## Mutants (each one edit, undone with `git checkout HEAD -- <file>`)

Command for the five core rows: `cargo test --manifest-path rust/Cargo.toml -p easy-personal-core --lib brain::`; for the page: `npm --prefix web test -- src/BrainView.test.jsx`. Every mutant showed a non-empty `git diff --stat` ("1 file changed, 1 insertion(+), 1 deletion(-)") before its run, and `git status --short` was clean (only this file) after each undo. All eleven were killed.

| # | Place read | One-line mutant | Result |
|---|------------|-----------------|--------|
| M1 | `name()`, the check itself | `if false && secret(value.as_str()?)` | killed: 2 failed, `a_name_that_looks_like_a_secret_is_hidden_alone_in_every_place` (`/windows/0/name`) and `the_whole_name_is_checked_and_a_normal_name_is_shown` (`fix/ghp_abc123`). This run is also the BEFORE (the new tests against code with no name check), captured in this review, 2026-12-04, after the implementation commit |
| M2 | registered repos (`config`) | `"name", \|v\| word(v).map(Value::from)` | killed: `/repos/0/name` |
| M3 | window `name` | `field(window, "name", word)` | killed: `/windows/0/name` |
| M4 | window `repo` | `field(window, "repo", word)` | killed: `/windows/0/repo` |
| M5 | window `ticket` | `nullable(word)` | killed: `/windows/0/ticket` |
| M6 | window `branch` | `nullable(word)` | killed: `/windows/0/branch`, `fix/ghp_abc123` |
| M7 | restart `window` | `field(data, "window", word)` | killed: `/window` |
| M8 | zero-width part of `secret()` | `(false && looks_secret(&plain))` | killed: 3 failed, incl. `s\u{200b}k-abc123`; it also shows the report's check still uses the shared function |
| M9 | check after the 300-char cut and the escape | `secret(&word(value)?)` | killed: `the_whole_name_is_checked_and_a_normal_name_is_shown` |
| M10 | page, repos passed to the report splitter | drop `.filter((name) => !name.hidden)` | killed: 2 failed (`a hidden repo is no name to split the report / report_lines at`) |
| M11 | page, restart row | `line.window.hidden ? '' : line.window` (empty row header) | killed: `the sentence stands in the place of each hidden name...` |

The page's windows table and repos list were not mutated one by one: M11 and the screenshots cover the same `Name` component and the page test compares all three tables.

## Code-review phases

Read in full: `.claude/skills/code-review/SKILL.md`, `.claude/skills/code-review/references/security-reviewer.md`, `docs/ddr/0012-brain-page-files-only.md`.

- **Phase 0**: scope = the six changed files, their only caller `brain::read` (`brain_routes.rs`), and the tests covering them. lane_check line is above.
- **Phase 0.5 entry point**: `Name hidden: it looks like it holds a secret` is in the diff (3 hits) and at `web/src/BrainView.jsx:351`. Reachable, no P2.
- **Stale-reference sweep**: grepped README, `rust/README.md` (lines 1274-1287 read), PRD, DDR-0012, `docs/`, `docs/claude-md/`, `site/`, `agents/`, `PROJECT_KANBAN.md`, `rust/crates/app/src/api.rs`, `rust/crates/app/src/brain_routes.rs`, `web/src` and rust test comments. One hit: `rust/README.md:1279` "`repos` are names only" (finding 4, P3, in the guide's file list, so not a P2). `api.rs` and `brain_routes.rs` hold no text about names (the only match is a test script writing `config.json`). `site/`, `docs/claude-md/` and `agents/` have no Brain-name text. `PROJECT_KANBAN.md` still shows T147 as open: the Supervisor's to move. PRD FR-142/143/147 and DDR-0012 decision 6 with its amendment agree with the change; `tasks/TASK_REVIEW_T143.md` lines 9, 10 and 74 are history.
- **Startup-reads check**: no implementer was spawned (the Supervisor wrote the code), so there is no `Startup reads:` line to compare; nothing to flag.
- **Always-on personas**: correctness (six places, the cut, the zero-width case, nulls: no finding), testing (11 mutants killed, new tests fail without the code, pin tests unchanged), maintainability (one helper `secret()`, one component `Name`, no dead code; `name` and `word` are split on purpose), standards (fmt and clippy clean, no new colour or font size).
- **Conditional personas**: security-reviewer and adversarial activated (secrets, 175 changed lines), ux-evaluate activated (UI files), api-reviewer activated (`GET /api/brain` names may be `{"hidden": true}`; the only consumer is `BrainView.jsx`, and the shape is in `rust/README.md` and FR-147). over-engineering: the helper and the component each have several callers, no new dependency or flag; no finding. performance skipped (loops over at most 100 items per field; the unchanged check stops on a 32-character run before any slow path); migration skipped (no schema, nothing stored).
- **Confidence gate**: the earlier finding 4 (70, the dim mark) is removed: under 75, and the measured contrast is 6.01. The replacement finding 4 is 75 and stays. Findings 1 to 3 are 80 to 90.

## Refused commands

One. `cd /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T147 && sed -n 1274,1283p rust/README.md | cut -c1-700; grep -rn "brain" rust/crates/app/src/api.rs | cut -c1-160 | head -8`, refused with: `PreToolUse:Bash hook error: [hook:pre_agent_step_limit] T147 has exceeded 90 tool calls without reaching Ready for Review. Killing this call to prevent an infinite loop / token waste. Stop and report to the Supervisor; inspect memory/event-trace/T147.jsonl if available. The counter has been reset automatically, so the next tool call for this task will be allowed.` I stopped and reported it, and did not try it in another form. The coordinator then wrote that the owner's side said yes on 2026-12-04 and that the step limit was judged not a loop; I finished the review after that message, which is not a permission change.

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/core/src/brain.rs` (`a_name_that_looks_like_a_secret_is_hidden_alone_in_every_place`, `the_whole_name_is_checked_and_a_normal_name_is_shown`), `web/src/BrainView.test.jsx` (`names that look like a secret (T147, FR-147)`, 3 cases), `rust/parity/leak_rust.py` (`check T147 brain answer, secret names`). Table above maps every AC and success row |
| Verification command run | ☑ pass | Run piece by piece in the worktree at `dc028a9f`. `cargo fmt --check --manifest-path rust/Cargo.toml --all` -> exit 0. `cargo clippy --workspace --all-targets -- -D warnings` -> `Finished dev profile`, no warning. `cargo test --workspace --no-fail-fast` -> 1533 passed, 1 failed, 30 ignored; the one failure is `edge_store_python_values` (`crates/core/tests/workspaces_parity.rs:795`), the known hidden-folder worktree failure (memory slice, Auto decision 4); the 19 `brain::` tests all ok. `parity/leak_rust.py` -> `check T147 brain answer, secret names  ok (status 200, 6 marks, ['brain_line', 'brain_repo', 'brain_report'])`, `check T143 brain strings scanned  ok (21 strings, 1511 surfaces, 4 guarded answers)`, `leak check: 0 hits over 42 canaries, 1510 surfaces, 3276830 bytes`. `npm --prefix web test` -> `Test Files 53 passed (53)`, `Tests 1912 passed (1912)`. `npm --prefix web run build` -> `built in 259ms`; `git status --short` afterwards shows only this file. The one command line of the guide was not run as one chain, because of the known failure and the one-command rule |
| Negative cases hold | ☑ pass | 11 one-line mutants, each shown with a non-empty `git diff --stat`, each killed (table above); M1 is the red run of the new tests against code with no name check |
| verify | ☑ pass | auto-run by hook, session 7e003c88-fa30-48ae-ba66-1d06a6eb4bbf, commit f76508f194a10c1a839e66a6cfb0ec8b839430e3, log .claude/verify-runs/T147-f76508f194a1.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T147.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Reviewed the six changed files, `secret.rs` (unchanged, read for the rule), `live::hidden` and `repo_diff::visible` (used), `brain_routes.rs` (only caller of `brain::read`), `BrainView.jsx` consumers of names. Skipped: T148 to T150 code (not in this commit), other pages |
| Full smoke suite still green (no regression) | ☑ pass | as the verification row: 1533 core and app tests, 1912 web tests, leak script 0 hits; only the known `edge_store_python_values` failure |
| **Companion score (easy-verifier)** | ☑ N/A | Not run: this review was ordered from the repo alone and the companion tools were not part of it; the merge gate blocks on a fail only |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | Four screenshots read one by one: `/tmp/claude-1000/s/617238844422/scratchpad/qa/shots/normal-375.png`, `normal-1280.png`, `hidden-375.png`, `hidden-1280.png`. Normal page shows full names; hidden page shows the sentence in each hidden place and the rest of each row |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | The mark uses the existing `muted` class; web test `styles the view with tokens only` (no hex, rgb, px font-size) is in the 1912 passing tests; no CSS file changed in the diff |
| **UI: Responsiveness at target viewports** | ☑ pass | 375 and 1280, both states: `scrollWidth` 375 / 1280, no sideways scroll; the 375 layout stacks label and value |

---

## Demonstration

**BEFORE**: captured in this review on 2026-12-04, after the implementation commit (so it is the new tests against old behaviour, not a pre-implementation capture): with the check removed from `name()` (mutant M1), `cargo test -p easy-personal-core --lib brain::` printed `test brain::tests::a_name_that_looks_like_a_secret_is_hidden_alone_in_every_place ... FAILED`, `assertion left == right failed: /windows/0/name` with the answer holding `"name": String("r/sk-abc123")`, and `test result: FAILED. 17 passed; 2 failed`.

**AFTER**: same command on `dc028a9f`: all 19 `brain::` tests ok. Real run of `easy-personal-rs serve` on a throwaway `HOME` with `PATH=/usr/bin:/bin`, 7 secret-looking names planted: `hidden answer: keys 0 marks 7`; page: `sentences 5` (the other two marks are a ticket and a repo that the page does not draw), `keys false`; normal state `normal answer: keys 0 marks 0`.

**DELTA**: a key that stands in a window, branch, ticket, repo or restart name no longer reaches the Brain page; the page says "Name hidden: it looks like it holds a secret" in that place and shows the rest.

**WITNESS**: qa-expert, a fresh context that did not write the code, 2026-12-04, commands and output as pasted above.
