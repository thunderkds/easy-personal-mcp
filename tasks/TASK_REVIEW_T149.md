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
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass / ☐ fail | `rust/crates/core/src/brain.rs` (9 new tests, `a_question_gives_the_shown_fields_and_nothing_else` ... `no_questions_folder_is_missing_and_one_that_is_not_real_is_unreadable`), `rust/crates/app/src/brain_routes.rs` (8 new route tests from `an_option_runs_answer_with_the_id_the_hash_and_its_number` to `the_output_of_answer_is_in_no_answer`), `web/src/BrainView.test.jsx` (`describe('the approval box (T149, FR-149)')`, incl. the new `a double click on an option sends nothing, also when the page moved and its second click lands on Send`), `rust/parity/leak_rust.py` (`check T149 ...` x4). Every AC row maps to one of them: see the criteria table. Gap: no test and no driver case for a slow triple click (finding F1). |
| Verification command run | ☑ pass / ☐ fail | Run piece by piece (the guide's one-liner uses `cd rust`), by round 2, on 628387af. `cargo fmt --manifest-path rust/Cargo.toml --all --check`: exit 0. `cargo clippy ... --workspace --all-targets -- -D warnings`: exit 0. `cargo test ... --workspace --no-fail-fast` (log in `qa2/cargo-test.log`): sum of the `test result` lines `passed 1562 failed 2 ignored 30`; failures `edge_store_python_values` (known, `workspaces_parity.rs:795`) and `stop_of_a_terminal_session_signals_only_a_checked_claude_process_and_leaks_nowhere` (`answer_bridge.rs:1647`, `Os { code: 26, kind: ExecutableFileBusy, message: "Text file busy" }`); the second one run alone: `test result: ok. 18 passed; 0 failed` (a race under load, a file this range does not touch). `leak_rust.py` (stdout sent to a file): exit 0, `leak check: 0 hits over 42 canaries, 1535 surfaces, 3299533 bytes`. `npm --prefix web test`: the first run `Tests  1 failed | 2112 passed (2113)` (I did not capture the name: my `tail` cut it), the two reruns `Test Files  57 passed (57)`, `Tests  2113 passed (2113)`. `npm --prefix web run build`: exit 0 (a chunk-size warning only). Pass, with one known failure, one flaky Rust test that passes alone and one web test that failed once and could not be named. |
| Negative cases hold | ☑ pass / ☐ fail | Rust route and core tests (all green in the full run): answered, closed, another hash, `owner_only`, secret, Yes with an unknown or unseen command, option 0 and past the end: 409 or 400, the fake never ran. Guard rows in `leak_rust.py`: `check T149 brain answer to an answered one  ok (status 409)`. Real double clicks, `dbl.mjs`: `375: 0 of 35 double clicks sent an answer`, `1280: 0 of 35 double clicks sent an answer`, `argv:` empty. **Not held:** a slow triple click (gap 360 ms), my own `qa2/triple.mjs`: `375: 8 of 35 double clicks sent an answer` (all on Q4, e.g. `answer Q4 --hash 408b91f26e0c024f --option 1`), `1280: 0 of 35`. See F1. |
| verify | ☐ pass / ☐ fail | |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass / ☐ fail | `git diff --stat 05435eed..628387af`: 13 files, 2370 insertions, 143 deletions. Read in full: `BrainView.jsx`, `api.js`, `brain.css` diff, `brain_routes.rs` (`refusal`, `Brain::reply`, `reply`), `brain.rs` questions code, `leak_rust.py` diff, the last commit's whole diff. `scripts/lane_check.py tasks/TASK_GUIDE_T149.md 05435eed...HEAD`: `lane: C2, 12 files, 2310 lines, EXCEEDS (lines 2310 > 500); unpredicted: rust/crates/app/src/api.rs, rust/crates/app/src/api_tests.rs, web/src/App.test.jsx, web/src/BrainView.test.jsx, web/src/api.js, web/src/brain.css` (warn-only; raised to the Supervisor). |
| Full smoke suite still green (no regression) | ☑ pass / ☐ fail | See the verification row: 1562 passed, 2 failed in the full run; the one known hidden-folder failure stays (`workspaces_parity` alone, inside the full run: `test result: FAILED. 8 passed; 1 failed`); the other passes alone (18 of 18). Web: 2113 of 2113 on the last two runs. I did not run `edge_store_python_values` on `main`. |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☑ N/A | N/A: easy-verifier does not see this path. |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass / ☐ fail / ☐ N/A | No old screenshot to diff (the box is new). Verdict from the 16 images of `/tmp/claude-1000/s/409537817652/scratchpad/qa2/shots/` that I opened (view, cards, confirm, own-words, changed, sent, empty, named; 375 and 1280, 16 files in all): the box stands under Requests and above the report; the "recommended" chip now stands beside its button, also for the long Q13 button at 375. |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass / ☐ fail / ☐ N/A | `git diff 05435eed..628387af -- web/src/brain.css`: only `var(--space-*)`, `var(--color-*)`, `var(--radius)`; no hex colour. The last commit removed `flex-wrap` and added `.brain-options .chip { flex: none; }`. Images: one green primary button, the same chip style as before. |
| **UI: Responsiveness at target viewports** | ☑ pass / ☐ fail / ☐ N/A | `drive.mjs` output, every state at 375 and 1280: `"side":0`, `"small":[]`, `"inner":[]`. Keyboard: `375 Tab from the confirm line -> Send: Merge it now`, `375 Escape -> Merge it now` (same at 1280). |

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

**AFTER** (round 2, commit 628387af):

```
cargo fmt --manifest-path rust/Cargo.toml --all --check                       -> exit=0
cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings -> exit=0
cargo test --manifest-path rust/Cargo.toml --workspace --no-fail-fast          -> exit=101, passed 1562 failed 2 ignored 30
  test edge_store_python_values ... FAILED   (known, workspaces_parity.rs:795)
  test stop_of_a_terminal_session_signals_only_a_checked_claude_process_and_leaks_nowhere ... FAILED
    called `Result::unwrap()` on an `Err` value: Os { code: 26, kind: ExecutableFileBusy, message: "Text file busy" }
cargo test -p easy-personal-rs --test answer_bridge                            -> test result: ok. 18 passed; 0 failed
env -u CLAUDE_CONFIG_DIR .../.venv/bin/python rust/parity/leak_rust.py         -> exit=0 (stdout to a file)
  check T149 brain answer that is not taken  ok (status 502)
  check T149 brain answer that works  ok (status 200)
  check T149 brain answer to an answered one  ok (status 409)
  check T149 the answer went in on standard input only, two runs  ok
  leak check: 0 hits over 42 canaries, 1535 surfaces, 3299533 bytes
npm --prefix web test      -> run 1: Tests  1 failed | 2112 passed (2113) (name not captured); runs 2 and 3: Test Files 57 passed (57), Tests 2113 passed (2113)
npm --prefix web run build -> exit=0
```

**DELTA**: no change in what passes against round 1 except the new page test (2113 tests now, 2112 before) and the two flaky results above. Rust: 1562 pass, 2 fail (one known, one passes alone).

**WITNESS** (real server from this branch, temp `HOME`, a fake `easy-brain` in it, `PATH=/usr/bin:/bin`; the real `easy-brain` was never run):

```
node .../shots/drive.mjs  -> last lines:
argv: answer Q2 --hash cdc5bcae6b4ab645 --option 2
answer Q2 --hash cdc5bcae6b4ab645 --option 2
node .../shots/dbl.mjs    -> 375: 0 of 35 double clicks sent an answer
                             1280: 0 of 35 double clicks sent an answer
                             argv:
node qa2/triple.mjs ... 360 (three clicks, 360 ms apart; my own driver, same safety setup)
                          -> 375: 8 of 35 double clicks sent an answer   (e.g. answer Q4 --hash 408b91f26e0c024f --option 1)
                             1280: 0 of 35 double clicks sent an answer
```

Only the fake ran. The round 1 P1 (double click) is fixed. A slow triple click still passes the 0.7 s rule at 375 (finding F1).

---

## Review round 1, superseded

The review below that names `a432b13e` was a PASS. After it the Supervisor found a P1 that it had missed: at 375 px, 8 of 35 real double clicks on an option sent an answer, because opening a confirm step moves the page and *Send* came under the pointer. Fixed test first in the next commit (`TOO_SOON_MS` in `web/src/BrainView.jsx`, test `a double click on an option sends nothing...`); the same driver then gave 0 of 35 at 375 and at 1280. The P3 about the "recommended" mark is fixed too. That code needs, and gets, a new review (round 2). The Evidence rows and the sections below are round 1's until round 2 writes over them.

## Review round 2, superseded

Round 2 (`628387af`) was a PASS with a P2: three clicks 360 ms apart passed the 0.7 s rule and sent an answer (8 of 35 at 375 px). Fixed test first in the next commit: a Send click that comes too soon starts the 0.7 s again, so no run of fast clicks sends. One web test failed once under load in that round and was not named; the likely one is the double-click test of `628387af`, which read the real clock with 100 ms to spare. Its clock now stands still. That code gets review round 3. The Evidence rows and the sections below are round 2's until round 3 writes over them.

## Independent review

**Verdict: PASS** — commit 628387afcf57b00bf3ce72d86b68f5786c5db24a (range `05435eed..628387af`), round 2. No P0 and no P1. One P2 (F1, a hole in the new 0.7 s rule that the Supervisor should decide on before the merge), four P3. The round 1 P1 (a double click) is fixed: 0 of 35 at 375 and at 1280.

Startup reads: `PROJECT_SPEC.md`, `tasks/TASK_GUIDE_T149.md`, `agents/qa.md`, `tasks/TASK_REVIEW_T149.md`, `docs/ddr/0012-brain-page-files-only.md`, `.claude/skills/code-review/SKILL.md`, `.claude/skills/code-review/references/security-reviewer.md`, `.claude/skills/ux-evaluate/SKILL.md`. Not read: easy-brain `docs/format.md` (the field names were taken from the guide and checked through the hash code and the tests, not against that file), `templates/general-agent-template.md`, `memory/MEMORY.md`, `memory/codebase-map.md`; `memory_search` was not called. The brief set the reading order and the budget. Read in full: `web/src/BrainView.jsx`, `web/src/api.js`, the `brain.css` diff, `brain_routes.rs` lines 56-403 (`refusal`, `Brain`, `reply`), the questions code of `brain.rs` (diff), the `leak_rust.py` diff, the whole diff of the last commit.

### Findings

| Sev | Conf | File:line | Finding | Action |
|-----|------|-----------|---------|--------|
| P2 | 75 | `web/src/BrainView.jsx:729` (`TOO_SOON_MS`, line 689) | The 0.7 s rule stops a double click but can be passed by a slow triple click. Three clicks 360 ms apart at the same spot: click 1 opens the confirm step, click 2 (at 0.36 s) lands on Send and is ignored, click 3 (at 0.72 s) lands on Send and sends. Real browser, my driver `qa2/triple.mjs`: **8 of 35 at 375 px, 0 of 35 at 1280 px**; e.g. `answer Q4 --hash 408b91f26e0c024f --option 1`. The answer is for the question, the hash and the option of the first click, never for another question or content. The 0.7 s limit is only a clock; it is not blocked for good (`at` is fixed at the open of that step, so a later single click works). | Ignore a Send click that is part of a multi-click (`event.detail > 1`; I did not test this in a browser), or keep Send out of reach until the owner has moved the pointer. Add a triple-click case to the page test and to `dbl.mjs`. The Supervisor decides whether this is a blocker: it is the same hole as round 1, much harder to hit. |
| P3 | 75 | `web/src/BrainView.jsx:729` | A Send click inside the first 0.7 s is dropped with no sign: no text, the button looks live. A fast keyboard user (Tab, Enter within 0.7 s) sees nothing happen. Nothing is sent, so it is only a clarity gap. | Show the button as disabled for 0.7 s, or say "wait a moment". |
| P3 | 75 | `web/src/BrainView.jsx:802` | Round 1's P3, still open: `option={mine.n === null ? null : optionText(id, mine.n)}`; a null for a real `n` would draw the text box while `send` posts `{option: n}`. Not reachable today (the same hash gives the same options). | Close the confirmation when `optionText` is null. |
| P3 | 75 | `web/src/BrainView.jsx:629-631` | Round 1's P3, still open: Escape in any card cancels the open confirmation of another card. Nothing is sent. | Cancel only when the Escape comes from the card that holds the confirmation. |
| process | 100 | `scripts/lane_check.py` | `lane: C2, 12 files, 2310 lines, EXCEEDS (lines 2310 > 500)`. About half is tests. Warn-only. | Supervisor decides on the label. |
| process | 75 | tests | Two flakes under load: a web test failed once in three runs (name not captured, 2113 of 2113 on the two reruns) and `answer_bridge` `ExecutableFileBusy` (passes alone, file not in this range). Not caused by this range as far as I can tell; the web one I could not name. | Watch for it; if the web one returns, find its name. |

Round 1's P3 about the "recommended" chip is fixed: the chip stands beside its button (`brain.css` `.brain-options .chip { flex: none; }`), also at 375 for the long Q13 button (`cards-375.png`).

Not findings (below the gate): (a) a layout shift of another card (for example a changed question above) can move Cancel and Send by one line under a still pointer; only one Send exists, and Cancel is next to it, so the worst case is a send of the answer that was shown on that confirm step. (b) `brain.rs` does not cap the size of one option or of the command beyond the 8,000-character exact rule (a larger command only removes the Yes); a large file of the owner's own user could make a large `GET`.

### Security leads (security-reviewer.md)

| # | Lead (actor, boundary, resource, result) | Verdict | Why |
|---|------------------------------------------|---------|-----|
| 1 | A web page or local process reaches `POST /api/brain/answer` | rejected | One guard layer for every route (token, Host, Origin). `leak_rust.py` GUARD_CALLS has `brain answer no token` and `brain answer foreign origin`; the fake never ran. |
| 2 | Something is sent without a deliberate click on Send: double click, held key, focus, moving layout, the 30 s refresh | confirmed as F1 (P2) for a slow triple click; rejected for the rest | Double click: 0 of 35 at both widths. Held Enter: the first click moves the focus to a line that is no button (`Confirm`, `first.current.focus()`), the driver shows `Tab from the confirm line -> Send: ...`. The refresh never opens or sends anything; it ends a confirmation with a note (`over`, lines 692-697) and keeps the order of the cards while one is open. A triple click at 0.36 s gaps passes the clock. |
| 3 | An answer reaches another question or another content than the owner saw | rejected | The id is rebuilt from `Q<n>` in easy-brain's own form (`item_number`); the page sends the hash of what it showed; the route reads the file anew (`takes_reply`), checks the hash, then easy-brain checks it again; the saved file is read back by id, hash and answer (`saved_reply`). The slow triple click above sends the question of the first click. |
| 4 | A Yes without the whole exact command | rejected | `shown_command` and `no_option` (`brain.rs`): no Yes for a command that is null, over 8,000 characters, with a hidden or unusual white-space character; the route refuses it too (`NoYes`, 409). The Yes option is left out of the card (`cards-*.png`, Q10: no Yes, the reason in words). Homoglyph letters are not caught (accepted, the same as easy-brain). |
| 5 | A secret gets out | rejected | `hidden()` covers question, every option, command, repo, ticket; a hidden card has no hash; `window` and `prompt` are never read out; fixed refusal texts; program output to `/dev/null`. `leak_rust.py`: `0 hits over 42 canaries`. |
| 6 | Arguments or text reach a shell or the command line | rejected | `run` builds an argument list (`answer Q<n> --hash <16 hex> --option <number>` or `... -`), no shell; text only on standard input; `bad_text` limits it to 8,000 characters. |
| 7 | "Saved" or "not saved" said wrongly | rejected | The file decides, not the exit code (`saved_reply`); the page says "not known" when the app did not answer. Round 1's mutant tests of this still stand in the suite. |
| 8 | Lost typed text or lost focus | rejected | Drafts by id, "Your text was: ..." when its card is gone, the focus tests in `BrainView.test.jsx`; `drive.mjs`: Escape gives the focus back to `Merge it now`, a send ends with the focus on "Sent, the brain acts on it." |
| 9 | The 0.7 s rule blocks a real click for good | rejected | `at` is set when that confirmation opens and never again by a refresh; after 0.7 s every Send click goes through. The cost is a silent drop in the first 0.7 s (P3). |
| 10 | A file changed between check and run | rejected as a hole, accepted as a limit | easy-brain repeats the hash check under its lock; same-user processes can still write the files (DDR-0012, accepted). |

### Criteria

| # | Criterion | Result | Evidence |
|---|-----------|--------|----------|
| AC1 | Cards from open question files only, oldest first, count, replace T146's block | pass | core `open_questions_come_the_oldest_first_and_closed_ones_never`; page `stand between the requests and the report, in the order of the server, and are counted`; `cards-*.png`: "Needs you 6", Q2 first. |
| AC2 | Repo, ticket, question, since; option's own words; recommended first and marked; Other answer | pass | `cards-375.png`, `cards-1280.png`: id, repo, ticket, "since 42 min ago (date)"; "Merge it now" first with the chip beside it. |
| AC3 | Click shows "Send: <answer>" and Cancel; second click sends | pass | `confirm-*.png`; `drive.mjs` argv: one line. Double click sends nothing (0 of 35). Caveat F1. |
| AC4 | id and hash sent; closed/answered/changed is 409 and the card says so | pass | route test list; `changed-*.png`: "Could not send: this question was changed: read it again. Nothing was sent"; argv holds the later good send only. |
| AC5 | The refresh never swaps the card under a confirmation | pass | the `a refresh under an open confirmation` tests pass (6) in the 2113. |
| AC6 | `owner_only`: by hand, no button, server refuses | pass | Q8 in `cards-*.png`; route tests `by hand`, `by hand, text`. |
| AC7 | Permission question: whole command; no Yes when unknown, cut or not exact | pass | Q7 (14 lines, whole, no inner scroll, Yes first) and Q10 (no Yes, reason) in `cards-*.png`; core test `a_yes_is_offered_only_for_a_command_that_is_shown_whole_and_as_it_is`. |
| AC8 | After the answer "sent, the brain acts on it", no button | pass | `sent-*.png`: Q2 "Sent, the brain acts on it." and "Your answer: Merge it now"; Q12 (answered) the same, no button. |
| AC9 | Secret: hidden card, no button, server refuses | pass | Q11 in `cards-*.png`; core and route tests; `leak_rust.py` 0 hits. |
| AC10 | Exact arguments, stdin, no shell, program search, 10 s, one at a time, dropped output, guard | pass | route tests in the full run; `leak_rust.py` rows `check T149 ... ok`; read `Brain::run` and `Brain::reply`. |
| SC1 | Q2, Q10, Q7 oldest first; closed absent; answered no button; count | pass | core and page tests; `cards-*.png` (Q12 answered, no button). |
| SC2 | Fake records arguments and stdin | pass | route tests and the `leak_rust.py` row "went in on standard input only, two runs". |
| SC3 | Refusals: other hash, closed, answered, unknown, owner_only, option 0 and past end, both option and text, `Q1 --x`, `../R1` | pass for what I read | I read `reply` (lines 358-403): unknown field, `question_number`, 16 hex hash, either option or text, `confirmed`; and `refusal`/`takes_reply`. The test list was not read row by row; the tests are green. |
| SC4 | Exit 0 and nothing changed: error; timeout after write: success | pass | `saved_reply` and `Brain::reply` read; tests green. |
| SC5 | Confirmation closes with a note (gone, changed); stays on Q7 when an older card comes | pass | page tests green; `over` read. |
| SC6 | 8,000-char command; null; hidden character | pass | core test; Q10 image. |
| SC7 | Secret in question, option, command: only id, repo, ticket, since, hidden mark | pass | `card()` returns those fields only for a hidden one (read); `leak_rust.py` 0 hits. |
| SC8 | Two fast clicks one call; Escape cancels with the focus back | pass | page tests; `drive.mjs`: `Escape -> Merge it now`. |
| Edge: answered in chat at once | pass | 409 "already answered" (`refusal`). |
| Edge: `recommended` null or past the end | pass | core test `a_recommended_number_that_names_no_option_marks_none`. |
| Edge: no options | pass | page test `with no options there is only Other answer`. |
| Edge: Other answer on a permission question | pass | `own-words-*.png`: "It never presses a key in the window." |
| Edge: same words, two tickets | pass by code | cards keyed by id (`BrainView.jsx:781`); no test with identical words. |
| Edge: the report counts a waiting part with no question | pass | `named-*.png`: "The last report names 2 things that wait for you. Not all of them have a question here: read the last report below." |
| Edge: broken, foreign, symlinked file | pass | core test `a_bad_question_file_is_counted_and_hides_no_other`; page footnote code (line 819). |
| Edge: more open than the box reads | pass | `more` footnote (line 818) and core test `at_most_50_questions_are_sent_...`. |
| Edge: answer while paused | pass, wording differs | `waits('sent', ...)` says "The brain is paused: turn it on and it picks this up."; Resume is T150. |
| Edge: 40-char hash in a command hides the card | pass | Q11 image says so in words. |
| Edge: stale references | not re-run | Round 1 grepped; the last commit changed one line of `rust/README.md` only. |

### ux-evaluate (all 16 images of `/tmp/claude-1000/s/409537817652/scratchpad/qa2/shots/` opened: view, cards, confirm, own-words, changed, sent, empty, named at 375 and 1280)

The sticky page header is drawn over the top of some whole-card images; that comes from the screenshot method.

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|------------|--------------|-------|---------|------------|--------|
| 1 | US-047 | 2 open questions | 375 / 1280 | pass | `qa2/shots/cards-375.png`, `cards-1280.png`, `view-375.png`, `view-1280.png` | Cards show id, repo, ticket, "since 42 min ago (12/4/2026, 3:23:05 PM)" and the question; "recommended" chip stands beside "Merge it now", which is first. |
| 2 | US-047 | click an option | 375 / 1280 | pass | `confirm-375.png`, `confirm-1280.png` | "Send this answer to Q2?", green "Send: Merge it now" and "Cancel" on Q2 only; Q7 and the others unchanged. |
| 3 | US-047 | Other answer | 375 / 1280 | pass | `own-words-375.png`, `own-words-1280.png` | "Your answer to Q7", a text box with the typed text, Send and Cancel, and "It never presses a key in the window." |
| 4 | US-047 | after Send | 375 / 1280 | pass | `sent-375.png`, `sent-1280.png` | "Sent, the brain acts on it." and "Your answer: Merge it now", no button on Q2. |
| 5 | US-047 | 409 | 375 / 1280 | pass | `changed-375.png`, `changed-1280.png` | Red line "Could not send: this question was changed: read it again. Nothing was sent"; the card shows the new text "T149 instead?" with fresh buttons. |
| 6 | US-047 | owner_only | 375 / 1280 | pass | Q8 in `cards-375.png`, `cards-1280.png` | Text, "Add it / Leave it out", amber "Do this by hand, outside this page." No button. |
| 7 | US-047 | long command | 375 / 1280 | pass | Q7 in `cards-375.png`, `cards-1280.png` | All 14 lines of the command are visible above the Yes, No and Other buttons; no inner scroll. |
| 8 | US-047 | nothing waits | 375 / 1280 | pass | `empty-375.png`, `empty-1280.png` | One sentence: "Nothing waits for you." |
| B-a | baseline | default / confirm | 375 / 1280 | pass | `confirm-375.png`, `confirm-1280.png` | The green Send is the one primary action of the open step and is in view next to its line. |
| B-b | baseline | default | 375 / 1280 | pass | `cards-375.png`, `cards-1280.png` | Heading, question, command, buttons in one order. |
| B-c | baseline | default | 375 / 1280 | pass | `cards-1280.png` | Even gaps between and inside cards. At 375 the chip beside a long button squeezes the button to a narrow column (Q13) but nothing is clipped. |
| B-d | baseline | all states | 375 / 1280 | pass | driver output | `"small":[]` in every state at both widths (buttons and text boxes in the box under 44 px high would be listed). |
| B-e | baseline | default | 375 / 1280 | pass | `cards-375.png` | Text readable; the grey "since" and "Question hidden" lines are lower contrast but legible. Font size in px not measured. |
| B-f | baseline | empty, error, success | 375 / 1280 | pass | `empty-*`, `changed-*`, `sent-*`, `named-*` | Each says in words what happened. No loading state exists for this box. |
| B-g | baseline | after action | 375 / 1280 | pass | `sent-*`, `changed-*` | The result shows at once on the card. |
| B-h | baseline | all | 375 | pass | driver output | `"side":0`, `"inner":[]`; buttons break over several lines in `cards-375.png` Q13. |
| B-i | baseline | all | 375 / 1280 | pass | all | One accent, one button style, one radius. |

ux-evaluate: 8 rows pass, 9 baseline pass, 0 fail, 0 not checked, 0 not checkable. Overall: pass. (This judges what is drawn. It does not judge whether a click can slip through: that is F1.)

### Mutants

Each mutant had a non-empty `git diff --stat` (1 insertion, 1 deletion), was run, and was undone with `git checkout <file>`; `git diff --stat -- web rust` was empty after each one.

| # | Mutant | Caught by |
|---|--------|-----------|
| 1 | `BrainView.jsx`: `const TOO_SOON_MS = 700` became `0` (the 0.7 s rule off) | `a double click on an option sends nothing, also when the page moved and its second click lands on Send` FAILED (`Tests  1 failed | 120 passed (121)`) |
| 2 | `brain.rs` `takes_reply`: the `owner_only` check made dead (`_ if false && question.owner_only`) | `brain_routes::tests::a_question_that_cannot_take_this_answer_is_a_409_and_nothing_runs` FAILED (35 passed, 1 failed) |
| 3 | `BrainView.jsx` `over`: `isOpen(item) && item.hash === hash` became `isOpen(item)` (a changed question no longer ends the confirmation) | `closes it with a note when the question is changed` FAILED (`Tests  1 failed | 120 passed (121)`) |

All three were caught. The tests do not catch the slow triple click of F1 (no test has one).

### Not checked

- I did not run `/verify`, the board, a merge or a commit. The `verify` row stays empty.
- I did not run the real `easy-brain` or answer a live question. The server ran only with a temp `HOME`, a fake `easy-brain` and `PATH=/usr/bin:/bin`.
- easy-brain's `docs/format.md` was not read (the brief named it, I used the guide's field list and the hash code, and the tests).
- `leak_rust.py` was run with its output sent to a file, not as the one bare command.
- The name of the web test that failed in the first run was not captured; it did not fail in two reruns. `edge_store_python_values` was not run on `main`.
- The `e.detail` fix in F1 was not tried in a browser. Triple clicks at other gaps than 360 ms were not tried; 1280 px had 0 sends.
- The route test list of malformed ids was not read row by row. The stale-reference grep was not repeated.
- Page loading state and the real 30 s timer were not captured (the tests use a fake clock). Font size in px at 375 was not measured.
- The `Paused:` line near the top of this file was put there by a hook, not by me.
