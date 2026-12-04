# TASK_REVIEW — T149: Brain page 7, the Approval box

> **Safety rule for every run of this task, also `/verify`** (owner, 2026-12-03): never run the installed
> `easy-brain`, also not through the app, never answer a live question, and never write in the real `~/.easy-brain`
> files. Start the server only with a temp `HOME` that holds its own `.easy-brain/` files and a fake `easy-brain`, and with
> `PATH=/usr/bin:/bin`. `EASY_PERSONAL_HOME` alone is not enough: the app also looks in `$HOME/.cargo/bin` and `$HOME/.local/bin`.

> Sibling of `tasks/TASK_GUIDE_T149.md`. "Auto decisions" and BEFORE are by the Supervisor; the rest is filled by the reviewer (fresh context).

---

## Auto decisions

Mode: auto
1. The field names, the hash and its rule come from easy-brain's `docs/format.md`; a file whose hash is not that of its content is not read — RULE: `tasks/TASK_GUIDE_T149.md § Approach` ("Check these names again at the start") and easy-brain `docs/format.md § questions/<id>.json`
2. A permission question takes no Yes unless the command is shown whole and each character as it is; white space other than space, tab and line break counts as "not as it is" — RULE: `tasks/TASK_GUIDE_T149.md § Acceptance Criteria` (row 7)
3. An answered question whose text is hidden is not listed: it needs nothing more from the owner — RULE: `tasks/TASK_GUIDE_T149.md § Acceptance Criteria` (rows 8 and 9)
4. T146's list of waiting report parts is replaced by the cards; the report keeps its blocks, and the box says so when the report names more than the cards — RULE: `tasks/TASK_GUIDE_T149.md § Files to Change (Predicted)` (the T146 tests are repointed to the question files)
5. `workspaces_parity::edge_store_python_values` fails in this worktree and is left as is — FACT: memory/learnings.md:752 "`edge_store_python_values` passes on `main`"

---
Paused: auto-mode check failed — no `Memory:` line in the report — run the memory pass before you stop and record it there (each entry written, or `Memory: nothing new`) [report 86105550ee85]

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass / ☐ fail | `rust/crates/core/src/brain.rs` (9 new tests, `a_question_gives_the_shown_fields_and_nothing_else` ... `no_questions_folder_is_missing_and_one_that_is_not_real_is_unreadable`), `rust/crates/app/src/brain_routes.rs` (8 new route tests, e.g. `a_question_that_cannot_take_this_answer_is_a_409_and_nothing_runs`, `the_file_decides_about_an_answer_and_not_the_exit_code`), `web/src/BrainView.test.jsx` (`describe('the approval box (T149, FR-149)')`, 4 groups), `rust/parity/leak_rust.py` (`check T149 ...` x4). Every AC row maps to one of them: see the criteria table below. |
| Verification command run | ☑ pass / ☐ fail | Run piece by piece in this worktree (the guide's one-liner uses `cd rust`). fmt: exit 0. clippy `-D warnings`: exit 0. `cargo test --workspace --no-fail-fast`: `passed 1563 failed 1 ignored 30`; the one failure is the known `workspaces_parity::edge_store_python_values` (see Full smoke row). `leak_rust.py`: `leak check: 0 hits over 42 canaries, 1535 surfaces, 3298667 bytes`. `npm --prefix web test`: `Test Files 57 passed (57) / Tests 2112 passed (2112)`. `npm --prefix web run build`: `✓ built in 433ms`, exit 0. Pass, with the one known exception. |
| Negative cases hold | ☑ pass / ☐ fail | Route tests: answered, closed, another hash, `owner_only` (option and text), secret in question/name, Yes with no command, Yes with an unseen character (`ls\u{200b}`), option 0, option past the end: 409 or 400 and the fake never ran. Guard: no token, wrong token, wrong Host, foreign Origin: 403, the fake never ran. `leak_rust.py`: `check T149 brain answer to an answered one  ok (status 409)`. Page (driver run, real server, fake program): an answer for a question changed under the page was refused, and the fake's argv file holds one line only: `answer Q2 --hash cdc5bcae6b4ab645 --option 2` (the later, good send). |
| verify | ☐ pass / ☐ fail | |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass / ☐ fail | `git diff --stat 05435eed..a432b13e`: 13 files. Read in full: `brain.rs`, `brain_routes.rs`, `api.rs` diff, `BrainView.jsx`, `api.js`, `brain.css`, `leak_rust.py` diff. Callers: the route table in `api.rs`, the guard layer in `server.rs` (one layer for every route). Stale-reference grep (`questions/`, `Needs you`, `Waiting for you`, `waiting for the owner`) outside the guide's files: no stale hit; `README.md` and `rust/README.md` already say the new thing. `scripts/lane_check.py`: `lane: C2, 12 files, 2279 lines, EXCEEDS (lines 2279 > 500); unpredicted: rust/crates/app/src/api.rs, rust/crates/app/src/api_tests.rs, web/src/App.test.jsx, web/src/BrainView.test.jsx, web/src/api.js, web/src/brain.css` (the guide lists all but `App.test.jsx` by short name, so only that one is truly unpredicted: a one-word fixture change). |
| Full smoke suite still green (no regression) | ☑ pass / ☐ fail | Full run: 1563 passed, 1 failed. The failure: `test edge_store_python_values ... FAILED`, `crates/core/tests/workspaces_parity.rs:795` (left `usd 0.01767`, right `usd 0.018825`, paths under `/home/hungnguyenhuu/.easy-brain/worktrees/...`). Run alone: `test result: FAILED. 8 passed; 1 failed`. Same result both times. It is the known hidden-folder case (memory/learnings.md:752); I did not run it on `main`, so "passes on main" is the Supervisor's own fact, not mine. No other test failed. |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☑ N/A | N/A: easy-verifier does not see this path. |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass / ☐ fail / ☐ N/A | No old screenshot to diff (the box is new; T146's block was replaced). Verdict from the 16 images in `/tmp/claude-1000/s/409537817652/scratchpad/qa/shots/` (cards, confirm, own-words, changed, sent, empty, named, view; 375 and 1280), all opened: the box stands under Requests and above the report. Other cards on the page read the same as before (not diffed pixel by pixel). |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass / ☐ fail / ☐ N/A | `web/src/brain.css` diff uses `var(--space-*)`, `var(--color-control)`, `var(--color-amber)`, `var(--color-heading)`, `var(--color-border)`, `var(--radius)`; no hex colour added. The test `styles the view with tokens only` passes. Images: one green primary button, the same chip and amber warning styles as the request box. |
| **UI: Responsiveness at target viewports** | ☑ pass / ☐ fail / ☐ N/A | Driver output, both widths, every state: `"side":0` (no sideways scroll), `"small":[]` (no button or box under 44 px high), `"inner":[]` (no inner scroll box). Keyboard: `375 Tab from the confirm line -> Send: Merge it now`, `Escape -> Merge it now`. |

---

## Demonstration

**BEFORE** (the new tests before any implementation):

```
2026-12-04T08:20:46Z cargo test -p easy-personal-core --lib brain
test result: FAILED. 22 passed; 10 failed; 0 ignored; 0 measured; 114 filtered out
2026-12-04T08:20:53Z cargo test -p easy-personal-rs --bin easy-personal-rs brain
an_option_runs_answer_with_the_id_the_hash_and_its_number: left: (404, Null)  right: (200, Object {"id": String("Q7")})
test result: FAILED. 27 passed; 9 failed; 0 ignored; 0 measured; 498 filtered out
2026-12-04T08:24:51Z npm --prefix web test -- src/BrainView.test.jsx
Failed Tests 42
```

**AFTER**:

```
cargo fmt --manifest-path rust/Cargo.toml --all --check                       -> exit=0
cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings -> exit=0
cargo test --manifest-path rust/Cargo.toml --workspace --no-fail-fast          -> passed 1563 failed 1 ignored 30
  test edge_store_python_values ... FAILED   (known, workspaces_parity.rs:795)
env -u CLAUDE_CONFIG_DIR .../.venv/bin/python rust/parity/leak_rust.py         -> exit=0
  check T149 brain answer that is not taken  ok (status 502)
  check T149 brain answer that works  ok (status 200)
  check T149 brain answer to an answered one  ok (status 409)
  check T149 the answer went in on standard input only, two runs  ok
  leak check: 0 hits over 42 canaries, 1535 surfaces, 3298667 bytes
npm --prefix web test      -> Test Files 57 passed (57); Tests 2112 passed (2112)
npm --prefix web run build -> ✓ built in 433ms
```

**DELTA**: Rust brain tests failing before (10 core + 9 app) and 42 page tests failing before: none fail now. The whole suite: 1563 pass, 1 known failure. Page: 2112 pass.

**WITNESS**: the driver `/tmp/claude-1000/s/409537817652/scratchpad/shots/drive.mjs` ran the real server from this branch with a temp `HOME`, a fake `easy-brain` in it and `PATH=/usr/bin:/bin` (`/usr/bin/easy-brain` and `/bin/easy-brain` do not exist). Its last lines:

```
argv: answer Q2 --hash cdc5bcae6b4ab645 --option 2
answer Q2 --hash cdc5bcae6b4ab645 --option 2
```

Only the fake ran, once for the good send; the send for a changed question ran nothing. The real `easy-brain` was never run.

---

## Review round 1, superseded

The review below that names `a432b13e` was a PASS. After it the Supervisor found a P1 that it had missed: at 375 px, 8 of 35 real double clicks on an option sent an answer, because opening a confirm step moves the page and *Send* came under the pointer. Fixed test first in the next commit (`TOO_SOON_MS` in `web/src/BrainView.jsx`, test `a double click on an option sends nothing...`); the same driver then gave 0 of 35 at 375 and at 1280. The P3 about the "recommended" mark is fixed too. That code needs, and gets, a new review (round 2). The Evidence rows and the sections below are round 1's until round 2 writes over them.

## Independent review

**Verdict: PASS** — commit a432b13e5b1386b49700919820617c8279754d49 (range `05435eed..a432b13e`). No P0, P1 or P2 finding. Three P3 notes. The one failing test is the known hidden-folder case.

Startup reads: `PROJECT_SPEC.md`, `tasks/TASK_GUIDE_T149.md`, `agents/qa.md`, `tasks/TASK_REVIEW_T149.md`, `docs/ddr/0012-brain-page-files-only.md`, `.claude/skills/code-review/SKILL.md`, `.claude/skills/code-review/references/security-reviewer.md`, `.claude/skills/ux-evaluate/SKILL.md`, easy-brain `docs/format.md` (the `questions/<id>.json` part) and, for the Yes rule, easy-brain `src/core/text.rs` and `src/core/questions.rs`. Not read: `templates/general-agent-template.md`, `memory/MEMORY.md`, `memory/codebase-map.md`, `memory_search` (not called). The brief set the reading order and the budget.

### Findings

| Sev | Conf | File:line | Finding | Action |
|-----|------|-----------|---------|--------|
| P3 | 75 | `web/src/BrainView.jsx:577-584`, `web/src/brain.css` (`.brain-options > div`) | The "recommended" chip sits after its button. When the button fills the row (long option text), the chip wraps under it and above the next button: in `cards-1280.png` (Q13) it looks like the mark of "Short". `aria-describedby` is right; the sighted reading is not. The click still shows the full "Send: <answer>" before anything is sent. | Put the chip before the text, or inside the button row so it cannot wrap away. |
| P3 | 75 | `web/src/BrainView.jsx:798` | `option={mine.n === null ? null : optionText(id, mine.n)}`: if the lookup gave null for a real `n`, `Confirm` would draw the free-text box while `send` still posts `{option: n}`. Not reachable today (same hash means same options), so it is only hardening. | Close the confirmation when `optionText` is null. |
| P3 | 75 | `web/src/BrainView.jsx:629-631` | Escape in any card cancels the open confirmation of another card. Harmless (nothing is sent). | Cancel only when the Escape comes from the card that holds the confirmation. |
| process | 100 | `scripts/lane_check.py` | `EXCEEDS (lines 2279 > 500)` for a C2 guide. About half is tests. Warn-only; raised to the Supervisor, no action here. | Supervisor decides on the label. |

Not findings (confidence under 75, so gated out): (a) a sentence that appears above the cards on a refresh (the `Unasked` line) can move a Send button by one line under a still pointer. Only one Send exists, so a click can land only on Cancel or on another card's option button, which opens that card's confirmation and sends nothing. (b) `brain.rs:560` does not cap the size of an option; 50 cards of up to 1 MiB each could make a large `GET` answer, but only files of the owner's own user can do it.

### Security leads (security-reviewer.md)

| # | Lead (actor, boundary, resource, result) | Verdict | Why |
|---|------------------------------------------|---------|-----|
| 1 | A web page or local process reaches `POST /api/brain/answer` | rejected | One guard layer in `server.rs` for every route (Host, Origin, token). Tests: no token, wrong token, wrong Host, foreign Origin: 403, the fake never ran. `leak_rust.py` GUARD_CALLS has two new rows. |
| 2 | An answer reaches another question than the one the owner saw | rejected | `item_number` takes only `Q<n>` in easy-brain's own form (`+7`, `Q07`, `Q1 --x`, `../R1` fail). The file is read anew (`takes_reply`), the content hash must match the file, and the hash is recomputed from the content and must match the file's own `hash` (`question()`, FNV-1a, same as easy-brain `text.rs::hash`, `serde_json` compact output). easy-brain checks the hash again under its lock. Success is read back by id, hash and answer (`saved_reply`). |
| 3 | A Yes for a command not shown whole and exactly | rejected | `shown_command` needs: whole (8,000 chars), no hidden char (escaped, so `shown != raw`), no white space except space, tab, line break, no U+2800. This is a superset of easy-brain's `plain`/`hidden`/`joins` (I compared the lists). The Yes option is left out of the card and refused by the route (`no_option`, 409). `says_yes` takes any option whose first word is "yes"; easy-brain presses a key only for the exact text `Yes, run it this once` (`questions.rs:439`), which is caught. Residual: look-alike letters (homoglyphs) are not detected; easy-brain has the same limit (accepted risk). |
| 4 | One click or a double click sends | rejected | First click only opens the confirm step and focuses a non-button line (`Confirm`, `first.current.focus()`), so a held Enter cannot send. The second click calls `send`; `going.current` stops a second call; the route holds a one-run mutex (409 `BUSY`). Tests: `two fast clicks on Send make one call`, `is sent by the second click only`. |
| 5 | A secret gets out | rejected | `hidden()` checks question, every option, command, repo, ticket (also with hidden characters removed, word by word). A hidden card carries id, repo, ticket, since only: no hash, so no answer can be built, and the route refuses it (409). `window` and `prompt` are never sent. Refusal texts are fixed strings. Program output goes to `/dev/null`. `leak_rust.py`: 0 hits over 42 canaries (new canaries for question, option, command, own words, prompt, window, reply). An answered question whose text is hidden is dropped from the list. |
| 6 | Arguments from unchecked input | rejected | The run is `answer Q<n> --hash <16 lowercase hex> --option <digits>` or `... -`; id and hash are rebuilt from checked values, the option is a number, text goes on standard input only (at most 8,000 chars = 32,000 bytes, below a pipe). No shell. No argument can start with `-` except the fixed flags. |
| 7 | A text answer to a permission question presses a key | rejected | A text sets `answer`, not `option`. easy-brain's `send --for` presses only when the chosen option is exactly the Yes or No text. The card says "It never presses a key in the window". |
| 8 | "Saved" said when not saved, or the other way round | rejected | Exit code decides nothing. Fake that exits 0 and writes nothing: error. Fake that times out after it wrote: success. Tests `the_file_decides_about_an_answer_and_not_the_exit_code`, `an_answer_stopped_at_the_limit_is_a_success_only_when_it_is_saved`; the page says "not known" for a missing status or a 500. |
| 9 | Lost typed text or lost focus on the 30 s refresh | rejected | Drafts are kept by id; a gone question shows "Your text was: ..."; focus tests (`keeps a typed text and the focus`, `keeps the focus in the box when the send was refused ...`). Cards keep their order while a confirmation is open. |
| 10 | A file changed between the check and the run (TOCTOU) | rejected as a hole, accepted as a limit | The route check is a hurdle; easy-brain repeats the hash check under its lock. Same-user processes can still write the files (accepted risk in DDR-0012, and the hash is no protection against that). |

### Criteria

| # | Criterion | Result | Evidence |
|---|-----------|--------|----------|
| AC1 | Cards from open question files only, oldest first, count, replace T146 block | pass | `open_questions_come_the_oldest_first_and_closed_ones_never`; page `stand between the requests and the report, in the order of the server, and are counted`; `Unasked` replaces the report parts. |
| AC2 | Repo, ticket, question, since; option's own words; recommended first and marked; Other answer | pass | page test `show repo, ticket, question and since when...`; images `cards-375/1280.png`. Mark is well placed in short cases (P3 above for long ones). |
| AC3 | Click shows "Send: <answer>" and Cancel; second click sends | pass | `is sent by the second click only`; `confirm-375/1280.png`. |
| AC4 | id and hash sent; closed/answered/changed is 409 | pass | route test (409 list above); `changed-375/1280.png` ("Could not send: this question was changed: read it again. Nothing was sent"). |
| AC5 | Refresh never swaps the card under a confirmation | pass | `a refresh under an open confirmation` (6 tests), incl. `stays on its question when an older one came: the same button`. |
| AC6 | `owner_only`: by hand, no button, server refuses | pass | page `one for the owner to do by hand has no button`; route `by hand` and `by hand, text`: 409; image Q8. |
| AC7 | Permission question: whole command; no Yes when unknown, cut or not exact | pass | core `a_yes_is_offered_only_for_a_command_that_is_shown_whole_and_as_it_is` (8,000-char command exact; null, `‮`, `\r`, NBSP, U+2800, 8,001 chars not); image Q7 (14-line command, no inner scroll) and Q10 (no Yes, reason in words). |
| AC8 | After the answer: "sent, the brain acts on it", no button | pass | page tests; `sent-375/1280.png`. |
| AC9 | Secret: hidden card, no button, server refuses | pass | core `a_secret_in_any_text_of_a_question_hides_all_but_its_place_and_time`; route `secret`, `secret, text`, `secret name`; image Q11. |
| AC10 | Exact arguments, stdin, no shell, program search, 10 s, one at a time, dropped output, guard | pass | `an_option_runs_answer_with_the_id_the_hash_and_its_number`, `a_free_text_goes_in_on_standard_input_only`, `no_program_and_a_run_that_is_going_save_no_answer`, `the_output_of_answer_is_in_no_answer`, `an_answer_that_is_not_the_confirmed_one_never_runs_the_program`; leak check "went in on standard input only, two runs". |
| SC1 | Q2, Q10, Q7 oldest first, closed absent, answered no button, count | pass | core + page tests above. |
| SC2 | Fake records arguments and stdin | pass | route tests 1 and 2. |
| SC3 | Refusals: other hash, closed, answered, unknown, owner_only, option 0 and past end, both option and text, `Q1 --x`, `../R1` | pass for what I read; id forms not read line by line | I read the 409/400 table (all but the id forms). The id forms rely on `item_number`, which I traced by hand, and on the `leak_rust.py` rows `brain answer key as id`. |
| SC4 | Exit 0 and nothing changed: error; timeout after write: success | pass | the two route tests named under security lead 8. |
| SC5 | Confirmation closes with a note (gone, changed); stays on Q7 when an older card comes | pass | page tests above. |
| SC6 | 8,000-char command; null command; hidden character | pass | core test (AC7) and page `a permission question whose command %s says why there is no Yes`. |
| SC7 | Secret in question, option, command: only id, repo, ticket, since, hidden mark | pass | core test (AC9) and `leak_rust.py` (`9 marks`, 0 hits). |
| SC8 | Two fast clicks one call; Escape cancels with focus back | pass | `two fast clicks on Send make one call`; `Escape sends nothing and gives the focus back to the button`. |
| Edge: answered in chat at once | pass | 409 "already answered" (route table) and page failure test. |
| Edge: `recommended` null or past the end | pass | `a_recommended_number_that_names_no_option_marks_none`. |
| Edge: no options | pass | page `with no options there is only Other answer`. |
| Edge: Other answer on a permission question | pass | text says "It never presses a key in the window" (`own-words-1280.png`). |
| Edge: same words, two tickets | pass by code | cards keyed by id (`BrainView.jsx:777`); no test with identical words. |
| Edge: report counts a waiting part with no question | pass | `Unasked`; `named-375/1280.png`: "The last report names 2 things that wait for you. Not all of them have a question here: read the last report below." |
| Edge: broken, foreign, symlinked file | pass | `a_bad_question_file_is_counted_and_hides_no_other`; page footnote "N question files cannot be read". |
| Edge: more open than the box reads | pass | `at_most_50_questions_are_sent_...`; page "3 more open questions are not shown." |
| Edge: answer while paused | pass, wording differs | card says "The brain is paused: turn it on and it picks this up." The guide says "after Resume"; Resume is T150, so the words are fine for now. |
| Edge: 40-char hash in a command hides the card | pass | core `ab12 x10` case; `cards-375.png` Q11 says "(a full commit hash looks like one too). Answer it in the brain chat." |
| Edge: stale references | pass | grep sweep, see Evidence. |

### ux-evaluate (images opened: cards, confirm, own-words, changed, sent, empty, named at 375 and 1280; `view` not judged)

The sticky page header is drawn over the top of some whole-card images; that comes from the screenshot method.

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|------------|--------------|-------|---------|------------|--------|
| 1 | US-047 | 2 open questions | 375 / 1280 | pass | `qa/shots/cards-375.png`, `cards-1280.png` | Each card shows id, repo, ticket, "since 42 min ago (date)" and the question; "recommended" chip stands by "Merge it now", which is first. (Long-button case: P3.) |
| 2 | US-047 | click an option | 375 / 1280 | pass | `confirm-375.png`, `confirm-1280.png` | "Send this answer to Q2?", green "Send: Merge it now" and "Cancel" appear on Q2 only; Q7 and the others show their option buttons unchanged. |
| 3 | US-047 | Other answer | 375 / 1280 | pass | `own-words-375.png`, `own-words-1280.png` | "Your answer to Q7" text box with Send and Cancel on Q7 only, and the line "It never presses a key in the window". |
| 4 | US-047 | after Send | 375 / 1280 | pass | `sent-375.png`, `sent-1280.png` | "Sent, the brain acts on it." and "Your answer: Merge it now", no button on Q2. |
| 5 | US-047 | 409 | 375 / 1280 | pass | `changed-375.png`, `changed-1280.png` | Red line "Could not send: this question was changed: read it again. Nothing was sent", the card now shows the new text "T149 instead?" with fresh buttons. |
| 6 | US-047 | owner_only | 375 / 1280 | pass | Q8 in `cards-375.png`, `cards-1280.png` | Text, list "Add it / Leave it out", amber "Do this by hand, outside this page." No button. |
| 7 | US-047 | long command | 375 / 1280 | pass | Q7 in `cards-375.png`, `cards-1280.png` | 14 lines of command, all visible with no inner scroll, above the Yes, No and Other buttons. |
| 8 | US-047 | nothing waits | 375 / 1280 | pass | `empty-375.png`, `empty-1280.png` | One sentence: "Nothing waits for you." |
| B-a | baseline | default / confirm | 375 / 1280 | pass | `confirm-*.png` | The green Send is the one primary action of the open step and is in view. |
| B-b | baseline | default | 375 / 1280 | pass | `cards-*.png` | Heading, question, command, buttons; one reading order. |
| B-c | baseline | default | 375 / 1280 | pass | `cards-*.png` | Even gaps between cards and inside them. |
| B-d | baseline | all states | 375 / 1280 | pass | driver output | `"small":[]` for every button and text box in the box, both widths (measured by `getBoundingClientRect`, under 44 px high would be listed). |
| B-e | baseline | default | 375 / 1280 | pass | `cards-375.png` | Text reads clearly; grey "since" lines are lower contrast but legible. Font size in px not measured. |
| B-f | baseline | empty, error, success | 375 / 1280 | pass | `empty-*`, `changed-*`, `sent-*` | Each says in words what happened. The loading state of the page was not captured; the guide names none for this box. |
| B-g | baseline | after action | 375 / 1280 | pass | `sent-*.png`, `changed-*.png` | The result shows at once on the card. |
| B-h | baseline | all | 375 | pass | driver output | `"side":0` (no sideways scroll), `"inner":[]`; buttons break over several lines in `cards-375.png` Q13. |
| B-i | baseline | all | 375 / 1280 | pass | all | One accent, one button style, one radius. |

ux-evaluate: 8 rows pass, 9 baseline pass, 0 fail, 0 not checked, 0 not checkable. Overall: pass.

### Mutants

Each mutant had a non-empty `git diff --stat` (1 insertion, 1 deletion), was run, and was undone with `git checkout <file>`; `git diff --stat -- rust web` was empty afterwards.

| # | Mutant | Caught by |
|---|--------|-----------|
| 1 | `brain.rs` `no_option`: `!exact` became `exact` (a Yes offered for a command that is not whole) | `brain::tests::a_yes_is_offered_only_for_a_command_that_is_shown_whole_and_as_it_is` FAILED (31 passed, 1 failed) |
| 2 | `brain.rs` `takes_reply`: the hash check made dead (`_ if false && ...`) | `brain_routes::tests::a_question_that_cannot_take_this_answer_is_a_409_and_nothing_runs` FAILED (35 passed, 1 failed) |
| 3 | `brain.rs` `saved_reply`: an open (unwritten) question answers `Saved::This` ("saved" when it is not) | 3 route tests FAILED: `no_program_and_a_run_that_is_going_save_no_answer`, `the_file_decides_about_an_answer_and_not_the_exit_code`, `an_answer_stopped_at_the_limit_is_a_success_only_when_it_is_saved` |
| 4 | `BrainView.jsx` `send`: the `going.current` double-click guard removed | `two fast clicks on Send make one call` FAILED (119 passed, 1 failed) |

All four were caught.

### Not checked

- I did not run `/verify`, the board, the merge, a commit. The `verify` row stays empty.
- I did not run the real `easy-brain` or answer a live question, as ordered. The server ran only with a temp `HOME`, a fake `easy-brain` and `PATH=/usr/bin:/bin`.
- `edge_store_python_values` was not run on `main`.
- Page loading state and the 30 s timer on a real clock were not captured in images (the tests use a fake clock).
- Font size in px at 375 was not measured; contrast was judged by eye.
- The route test list of malformed ids (`Q1 --x`, `../R1`) was traced by code and by `leak_rust.py`, not read row by row in `brain_routes.rs`.
- `templates/general-agent-template.md`, `memory/MEMORY.md`, `memory/codebase-map.md` and `memory_search` were not used.
- The `Paused:` line near the top of this file was put there by a hook, not by me.
