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
6. Send takes no click in the 0.7 s after its confirm step opened or after another click that came too soon — RULE: `tasks/TASK_GUIDE_T149.md § Success Criteria` (row 8, one call for two fast clicks)
7. The P2 (old text of FR-146 in `PRD.md`) and the P3 notes of round 3 are left as they are: a change would need a new review — RULE: `.claude/skills/code-review/SKILL.md § Severity Scale` (P2 is recommended, P3 is optional)
Checks: on `2d79106e`, by the reviewer: `cargo test --workspace --no-fail-fast` — 1563 passed, 1 failed (decision 5), 30 ignored; `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` — clean; `npm test` — 2113 passed; `npm run build` — built; `parity/leak_rust.py` — 0 hits over 42 canaries; by the Supervisor: `npm test` five times, 2113 passed each time; reviews: three fresh-context `Reviewer: T149` rounds, the last on `2d79106e` (PASS, no P0 or P1; it did `code-review` and the security review); the Supervisor loaded both skills after round 1 and found the P1 of the double click; HTML pages `reports/code-review_T149_20261204T165748.html` and `reports/security-review_T149_20261204T165748.html` (not in git); real run `easy-personal-rs serve` on a throwaway `HOME` with a fake `easy-brain`, 8 states at 375 and 1280 — one answer sent for one deliberate Send at each width, 0 of 35 double clicks and 0 of 35 triple clicks (gaps 200, 360 and 500 ms) sent one at each width, no sideways scroll, no control under 44px (auto-checked, not /verify)
Memory: `decisions.md` — the "Brain page acts" entry (T149 status); `learnings.md` — 2026-12-04, a confirm step that moves the page lets a double click confirm (T149); `MEMORY.md` — after the merge, on `main`
Not done: merge (admin: after the auto verify pass); auto verify: ☑ pass (session 60ddd763-8761-4b24-8854-7f1e18645172, commit b7c133f08f65e8c80b5756370f20e1b4bfb98fd1, log .claude/verify-runs/T149-b7c133f08f65.log); push (told not to); follow-up: `PRD.md` FR-146 still describes the old *Needs you* list and FR-142 still says "Four files only" (decision 7); an answer to a live question (yours: the guide's test plan); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)

Refused calls: `pre_agent_step_limit` ("T149 has exceeded 90 tool calls without reaching Ready for Review ... The counter has been reset automatically, so the next tool call for this task will be allowed.") refused the round 3 reviewer's hand-back, which it sent once more, and the Supervisor's `html-report` call. The Supervisor stopped and reported it; the owner's side then said to go on. The calls were three review rounds, no loop.

The `Paused:` line below is settled: the memory pass is done and recorded above.

---
Paused: auto-mode check failed — no `Memory:` line in the report — run the memory pass before you stop and record it there (each entry written, or `Memory: nothing new`) [report 86105550ee85]
Paused: done not moved — Gate 5: no test run in memory/event-trace/T149.jsonl

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass / ☐ fail | `rust/crates/core/src/brain.rs` (9 new question tests, from `a_question_gives_the_shown_fields_and_nothing_else` to `no_questions_folder_is_missing_and_one_that_is_not_real_is_unreadable`), `rust/crates/app/src/brain_routes.rs` (8 new route tests, from `an_option_runs_answer_with_the_id_the_hash_and_its_number` to `the_output_of_answer_is_in_no_answer`), `web/src/BrainView.test.jsx` (`describe('the approval box (T149, FR-149)')`, with `a run of fast clicks on an option sends nothing, also when the page moved and the next ones land on Send`), `rust/parity/leak_rust.py` (`check T149 ...` x4). Every AC row maps to one of them: see the criteria table. Round 3 saw the new run-of-clicks test fail under all three mutants (see Mutants). |
| Verification command run | ☑ pass / ☐ fail | Run piece by piece (the guide's one-liner uses `cd rust`), round 3, on 2d79106e, one command at a time, logs in `/tmp/claude-1000/s/409537817652/scratchpad/qa3/`. `cargo fmt --manifest-path rust/Cargo.toml --all --check`: exit 0. `cargo clippy ... --workspace --all-targets -- -D warnings`: exit 0. `cargo test ... --workspace --no-fail-fast` (`cargo-test.log`): exit 101, sum of the `test result` lines `passed 1563 failed 1 ignored 30`; the one failure is `edge_store_python_values` (`workspaces_parity.rs:795`, known, hidden-folder worktree); `stop_of_a_terminal_session_signals...` PASSED this time (no `Text file busy`). Run alone (`cargo test --manifest-path rust/Cargo.toml -p easy-personal-core --test workspaces_parity`, `wp-alone.log`): exit 101, `test edge_store_python_values ... FAILED` at `workspaces_parity.rs:795`, `test result: FAILED. 8 passed; 1 failed`; the same as in the full run. `leak_rust.py` (stdout to `leak.log`): exit 0, `leak check: 0 hits over 42 canaries, 1535 surfaces, 3300052 bytes`. `npm --prefix web test`: exit 0, `Test Files  57 passed (57)`, `Tests  2113 passed (2113)`. `npm --prefix web run build`: exit 0 (a chunk-size warning only). Pass, with the one known failure. I did not run it on `main`. |
| Negative cases hold | ☑ pass / ☐ fail | Rust route and core tests (green in the full run): answered, closed, another hash, `owner_only`, secret, Yes with an unknown or unseen command, option 0 and past the end: 409 or 400, the fake never ran. `leak_rust.py`: `check T149 brain answer to an answered one  ok (status 409)`, guard rows for no token and foreign origin. Real browser, real clicks: `dbl.mjs` `375: 0 of 35 double clicks sent an answer`, `1280: 0 of 35`, `argv:` empty; `triple.mjs` gap 360 ms `375: 0 of 35`, `1280: 0 of 35`, `argv:` empty (round 2 had 8 of 35 at 375); gap 640 ms `375: 0 of 35`, `1280: 0 of 35`, `argv:` empty. |
| verify | ☑ pass | auto-run by hook, session 60ddd763-8761-4b24-8854-7f1e18645172, commit b7c133f08f65e8c80b5756370f20e1b4bfb98fd1, log .claude/verify-runs/T149-b7c133f08f65.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T149.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass / ☐ fail | `git diff --stat a432b13e..2d79106e`: 5 files (`rust/README.md`, `TASK_REVIEW_T149.md`, `BrainView.jsx` 12 lines, `BrainView.test.jsx`, `brain.css` 3 lines); nothing under `rust/crates` or `rust/parity`. Whole range `05435eed..2d79106e`: 13 files, 2395 insertions, 143 deletions. Read: `BrainView.jsx` lines 440-860 (Confirm, Command, Options, Sent, QuestionCard, Unasked, NeedsYou), `api.js` answer call, the whole `brain.css` diff, `brain_routes.rs` lines 50-420 (`refusal`, `Brain::run`, `Brain::reply`, `reply`), `brain.rs` lines 486-755 (question code), the `leak_rust.py` diff, the last commit's `BrainView.jsx` and test diff. `BrainView.jsx` lines 1-440: read the changed hunks of `git diff 05435eed HEAD -- web/src/BrainView.jsx` (tiles, `Length`, removed report block). The test file was not read in full. `python3 scripts/lane_check.py tasks/TASK_GUIDE_T149.md 05435eed...HEAD` printed: `lane: C2, 12 files, 2317 lines, EXCEEDS (lines 2317 > 500); unpredicted: rust/crates/app/src/api.rs, rust/crates/app/src/api_tests.rs, web/src/App.test.jsx, web/src/BrainView.test.jsx, web/src/api.js, web/src/brain.css` (warn-only; raised to the Supervisor). |
| Full smoke suite still green (no regression) | ☑ pass / ☐ fail | 1563 Rust tests passed, 1 failed (the known `edge_store_python_values`); web 2113 of 2113. I did not run `edge_store_python_values` on `main`. |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☑ N/A | N/A: easy-verifier does not see this path. |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass / ☐ fail / ☐ N/A | No old screenshot to diff (the box is new). Verdict from all 16 images of `/tmp/claude-1000/s/409537817652/scratchpad/qa3/shots/`, each opened with Read (view, cards, confirm, own-words, changed, sent, empty, named, at 375 and 1280). The box stands under Requests and above the report; the "recommended" chip stands beside its button, also for the long Q13 button at 375. |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass / ☐ fail / ☐ N/A | `git diff 05435eed..2d79106e -- web/src/brain.css`: only `var(--space-*)`, `var(--color-*)`, `var(--radius)`; no hex colour. Images: one green primary button, one chip style. |
| **UI: Responsiveness at target viewports** | ☑ pass / ☐ fail / ☐ N/A | `drive.mjs` (`drive.log`), every state at 375 and 1280: `"side":0`, `"small":[]`, `"inner":[]`, no `PAGE ERROR`. Keyboard: `375 Tab from the confirm line -> Send: Merge it now`, `375 Escape -> Merge it now` (same at 1280). |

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

**AFTER** (round 3, commit 2d79106e; logs in `/tmp/claude-1000/s/409537817652/scratchpad/qa3/`):

```
cargo fmt --manifest-path rust/Cargo.toml --all --check                       -> exit=0
cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings -> exit=0
cargo test --manifest-path rust/Cargo.toml --workspace --no-fail-fast          -> exit=101, passed 1563 failed 1 ignored 30
  test edge_store_python_values ... FAILED   (known, workspaces_parity.rs:795)
  test result: FAILED. 8 passed; 1 failed; 0 ignored   (that test file, in the full run)
cargo test --manifest-path rust/Cargo.toml -p easy-personal-core --test workspaces_parity -> exit=101
  test edge_store_python_values ... FAILED   (workspaces_parity.rs:795)
  test result: FAILED. 8 passed; 1 failed; 0 ignored   (run alone, the same as in the full run)
env -u CLAUDE_CONFIG_DIR .../.venv/bin/python rust/parity/leak_rust.py         -> exit=0 (stdout to a file)
  check T149 brain answer that is not taken  ok (status 502)
  check T149 brain answer that works  ok (status 200)
  check T149 brain answer to an answered one  ok (status 409)
  check T149 the answer went in on standard input only, two runs  ok
  leak check: 0 hits over 42 canaries, 1535 surfaces, 3300052 bytes
npm --prefix web test      -> exit=0, Test Files  57 passed (57), Tests  2113 passed (2113)
npm --prefix web run build -> exit=0
```

**DELTA**: against round 2 (628387af): the same 2113 web tests, all green (round 2 had one unnamed failure in its first run; round 3 had none in one run, and the mutant runs failed only the new test). Rust: 1563 pass, 1 fail (the known one); the `answer_bridge` flake did not show. The only code change since a432b13e is `web/src/BrainView.jsx` (12 lines), its test, `brain.css` (3 lines) and a line of `rust/README.md`.

**WITNESS** (real server from this branch, temp `HOME`, a fake `easy-brain` in it, `PATH=/usr/bin:/bin`; `/usr/bin/easy-brain` and `/bin/easy-brain` do not exist; the real `easy-brain` was never run):

```
node .../shots/drive.mjs  -> last lines:
argv: answer Q2 --hash cdc5bcae6b4ab645 --option 2
answer Q2 --hash cdc5bcae6b4ab645 --option 2
node .../shots/dbl.mjs    -> 375: 0 of 35 double clicks sent an answer
                             1280: 0 of 35 double clicks sent an answer
                             argv:
node qa2/triple.mjs ... 360 (three clicks, 360 ms apart)
                          -> 375: 0 of 35 double clicks sent an answer
                             1280: 0 of 35 double clicks sent an answer
                             argv:
node qa2/triple.mjs ... 640 (three clicks, 640 ms apart; I added this one)
                          -> 375: 0 of 35 double clicks sent an answer
                             1280: 0 of 35 double clicks sent an answer
                             argv:
```

Only the fake ran. Round 2's P2 (a slow triple click at 360 ms sent an answer, 8 of 35 at 375 px) is fixed: 0 of 35 at both widths.

---

## Review round 1, superseded

The review below that names `a432b13e` was a PASS. After it the Supervisor found a P1 that it had missed: at 375 px, 8 of 35 real double clicks on an option sent an answer, because opening a confirm step moves the page and *Send* came under the pointer. Fixed test first in the next commit (`TOO_SOON_MS` in `web/src/BrainView.jsx`, test `a double click on an option sends nothing...`); the same driver then gave 0 of 35 at 375 and at 1280. The P3 about the "recommended" mark is fixed too. That code needs, and gets, a new review (round 2). The Evidence rows and the sections below are round 1's until round 2 writes over them.

## Review round 2, superseded

Round 2 (`628387af`) was a PASS with a P2: three clicks 360 ms apart passed the 0.7 s rule and sent an answer (8 of 35 at 375 px). Fixed test first in the next commit: a Send click that comes too soon starts the 0.7 s again, so no run of fast clicks sends. One web test failed once under load in that round and was not named; the likely one is the double-click test of `628387af`, which read the real clock with 100 ms to spare. Its clock now stands still. That code gets review round 3. The Evidence rows and the sections below are round 2's until round 3 writes over them.

## Independent review

**Verdict: PASS** - commit 2d79106e22b5971b36b9f469808ec4e1339d46d5 (range `05435eed..2d79106e`), round 3. No P0, no P1. One P2 (stale PRD text, advisory) and three P3. Round 2's P2 (a slow triple click sent an answer) is fixed in a real browser: 0 of 35 at 375 and 1280 px for double clicks and for triple clicks 360 ms apart. Round 1's P1 stays fixed.

Startup reads: `PROJECT_SPEC.md`, `tasks/TASK_GUIDE_T149.md`, `agents/qa.md`, `tasks/TASK_REVIEW_T149.md`, `docs/ddr/0012-brain-page-files-only.md`, `.claude/skills/code-review/references/security-reviewer.md`, the questions part of easy-brain `docs/format.md` (a grep of every line that names a question, plus lines 232-272; not the rest of the file). Added in the second pass, after the Supervisor's message: `.claude/skills/code-review/SKILL.md` (in full) and `.claude/skills/ux-evaluate/SKILL.md` (in full). **Not read:** `templates/general-agent-template.md`, `memory/MEMORY.md`, `memory/codebase-map.md`. `memory_search` was called once; its notes were written by the Supervisor's own sessions, not opened, not used. The first pass judged the UI without the ux-evaluate rule file and left 7 of the 16 images unopened; the second pass fixed both.

### Findings

| Sev | Conf | File:line | Finding | Action |
|-----|------|-----------|---------|--------|
| P2 | 75 | `PRD.md:248` | Stale reference (code-review Phase 0.5 sweep, outside the guide's Files to Change). FR-146 still says "A read-only *Needs you* block stands first and lists each such waiting part with its repo". The page no longer does that: FR-149 (`PRD.md:251`) says "It replaces FR-146's *Needs you* block", but FR-146 itself is not marked. | Add "(replaced by FR-149)" to FR-146, or waive. |
| P3 | 75 | `PRD.md:244` | FR-142 still says "Four files only"; the route now also reads `requests/` and `questions/` (DDR-0012 amendment, FR-148, FR-149). | Add the two folders to FR-142, or waive. |
| P3 | 75 | `web/src/BrainView.jsx:729-734` | A Send click that comes too soon is dropped with no sign: no text, the button looks live. The new rule also restarts the 0.7 s at every dropped click, so an owner who clicks Send again at gaps under 0.7 s never sends until they pause (a retry 0.4 s after a dropped click is dropped too). It is not blocked for good: one pause of 0.7 s and the next click sends. A held key is blocked, which is wanted. Nothing is sent wrongly; it only looks broken. | Show the button as disabled for 0.7 s, or say "wait a moment". |
| P3 | 75 | `web/src/BrainView.jsx:808` | Round 1's P3, still open: `option={mine.n === null ? null : optionText(id, mine.n)}`. A null for a real `n` would draw the text box while `send` posts `{option: n}`. Not reachable today (the same hash gives the same options). | Close the confirmation when `optionText` is null. |
| P3 | 75 | `web/src/BrainView.jsx:629-631` | Round 1's P3, still open: Escape in any card cancels the open confirmation of another card. Nothing is sent. | Cancel only when the Escape comes from the card that holds the confirmation. |

Not findings: (a) the 30 s refresh can change a card above the open confirmation (its text, or an answer in the chat) and move Cancel and Send by a line under a still pointer, after the 0.7 s (`BrainView.jsx:757-758`); the only Send is the one of the open step, so the worst case sends the answer that the owner chose and saw on that step; I did not reproduce it in a browser, confidence 50, below the gate of 75. (b) `brain.rs` has no cap on one option's size or the command beyond the 8,000-character exact rule (a larger command only removes the Yes). `lane_check.py` (below) says `EXCEEDS`: warn-only, the Supervisor's decision on the label.

How the new rule works (read, `BrainView.jsx:714,729-734,799-802`): `clicked` is set when a confirm step opens and at every Send click that is not already ignored for `going`; a click less than 700 ms after it is dropped. So a run of clicks, each under 0.7 s after the one before, never sends; the first click after a pause of 0.7 s does. Opening another step (`onAsk`) starts the 0.7 s again.

### code-review phases (SKILL.md, second pass)

- **Phase 0, scope.** Range `05435eed..2d79106e`: 13 files (Rust: `brain.rs`, `brain_routes.rs`, `api.rs`, `api_tests.rs`; web: `BrainView.jsx`, `brain.css`, `api.js`, `BrainView.test.jsx`, `App.test.jsx`; `leak_rust.py`, `README.md`, `rust/README.md`, the review file). Callers: `api.rs:335` routes `/api/brain/answer`; `BrainView.jsx:931-937` mounts `Tiles`, `NeedsYou`, `Report`. Lane line, pasted: `lane: C2, 12 files, 2317 lines, EXCEEDS (lines 2317 > 500); unpredicted: rust/crates/app/src/api.rs, rust/crates/app/src/api_tests.rs, web/src/App.test.jsx, web/src/BrainView.test.jsx, web/src/api.js, web/src/brain.css`.
- **Phase 0.5, entry point.** `POST /api/brain/answer` is found in the diff: `api.rs:335` `.route("/api/brain/answer", post(brain_routes::reply))`, and `web/src/api.js` `answerBrainQuestion`. Reachable, no finding.
- **Phase 0.5, stale-reference sweep** over every tracked file (`git ls-files`), for "four files", "Two things act", "how many items wait", "only four", T146's *Needs you* list, "Nothing waits", "at the last turn": comments in `brain.rs:1`, `brain_routes.rs:4`, `api.rs:11`, `api_tests.rs:2091` and `rust/README.md:1275` say "four files ... and its `requests/` and `questions/`", which is true. `README.md:167` says "Three things act" and "how many questions wait for you": updated. `rust/README.md:1320,1327` describe the cards. "Two things act" and "at the last turn" have no hit outside history. Hits that are history and are left: `tasks/TASK_GUIDE_T143.md:22,47,63`, `tasks/TASK_REVIEW_T143.md`, `T144`, `T146`, `T148`, `memory/decisions.md:466`, `docs/ddr/0012...:22,58,62` (decision 1 and its amendment). Two real hits: `PRD.md:248` (P2) and `PRD.md:244` (P3) in the findings table.
- **Startup-reads check (T129).** Not applicable: no implementing agent was spawned (DDR-0011, the Supervisor wrote the code).
- **Phase 1, personas.** correctness (the `send` and `over` logic, `takes_reply`, `saved_reply`): the P3 rows. testing: the run-of-clicks test fails under three mutants; no test has two identical question texts for two tickets (cards keyed by id, read in code; below the gate). maintainability: the new cards code lives inside `BrainView.jsx` (the guide allowed "a file of their own when `BrainView.jsx` gets too long"); not a finding. standards: tokens only in `brain.css` (read in the diff), no hex colour; I did not grep `BrainView.jsx` for `dangerouslySetInnerHTML` this pass (round 2's grep stands). security-reviewer and adversarial-reviewer (security lead, more than 50 lines): the table below. api-reviewer (new endpoint): fixed field list, 400 for an unknown field, 409 words, documented in `rust/README.md`; no finding. ux-evaluate: the table below. over-engineering: `Length` is the one new helper and has two callers (request box and answer box); no new dependency; no finding. performance: one folder read per `GET`, one file read per `POST`, at most 50 cards; no finding. migration: not applicable (nothing is stored).
- **Phase 2, dedup and gate.** No two reviewers gave the same fingerprint, so nothing was promoted. The layout-shift lead (confidence 50) fails the gate for P1-P3 and is under "Not findings". All P3 rows left are at 75.
- **Phase 4.** No P0 or P1, so no fix applied (also: I do not fix in this role).

### Security leads (security-reviewer.md)

| # | Lead (actor, boundary, resource, result) | Verdict | Why |
|---|------------------------------------------|---------|-----|
| 1 | A web page or local process reaches `POST /api/brain/answer` | rejected | One guard layer for every route. `leak_rust.py` GUARD_CALLS has `brain answer no token` and `brain answer foreign origin` (read in the diff); the run is green; the fake never ran there. |
| 2 | Something is sent without a deliberate click on Send: double click, triple click, held key, focus, moving layout, the 30 s refresh | rejected | Real clicks: `dbl.mjs` 0 of 35 and `triple.mjs` 360 ms 0 of 35 at both widths. Held Enter: the first click moves the focus to a line that is no button (`Confirm`, `first.current.focus()`), `drive.mjs`: `Tab from the confirm line -> Send: Merge it now`. The refresh only ends a confirmation with a note (`over`) and keeps the card order while one is open. Layout shift: see the P3 above (only the shown answer can go). |
| 3 | An answer reaches another question or other content than the owner saw | rejected | `question_number` rebuilds `Q<n>`; the page sends the hash it showed; `takes_reply` reads the file anew and checks open, hash, hidden, `owner_only`, option; easy-brain checks again; `saved_reply` reads back by id, hash and answer (`brain_routes.rs:257-280`, `brain.rs:729-755`). |
| 4 | A Yes without the whole exact command | rejected | `shown_command` and `no_option` (`brain.rs:598-630`): no Yes for a null, long, hidden-character or unusual-white-space command, on the card (Q10 image: no Yes, reason in words) and in the route (`NoYes`, 409). Homoglyph letters are not caught (accepted, as in easy-brain). |
| 5 | A secret gets out | rejected | `hidden()` covers question, every option, command, repo, ticket; a hidden card has no hash; `window` and `prompt` are never read out; program output goes to `/dev/null`; fixed refusal texts. `leak_rust.py`: 0 hits over 42 canaries. |
| 6 | Arguments or text reach a shell or a command line | rejected | `Brain::run` builds an argument list (`answer Q<n> --hash <16 lower hex> --option <number>` or `... -`), no shell; text on standard input only; `bad_text` limits it to 8,000 characters. |
| 7 | "Saved" or "not saved" said wrongly | rejected | The file decides, not the exit code (`saved_reply`); the page says "It is not known whether the answer was saved" when the app did not answer (`BrainView.jsx:744-745`). |
| 8 | Lost typed text or lost focus | rejected | Drafts by id, "Your text was: ..." when the card is gone, focus tests; `drive.mjs`: Escape returns focus to `Merge it now`, a send ends with focus on "Sent, the brain acts on it." |
| 9 | The 0.7 s rule blocks a real click for good | rejected | A pause of 0.7 s always lets the next click through; nothing else sets `clicked` except `onAsk` and a Send click. The cost is the silent drop (P3). |
| 10 | A file changed between check and run | rejected as a hole, accepted as a limit | easy-brain checks the hash again under its lock; same-user processes can write the files (DDR-0012, accepted). |

### Criteria

| # | Criterion | Result | Evidence |
|---|-----------|--------|----------|
| AC1 | Cards from open question files only, oldest first, count, replace T146's block | pass | core test `open_questions_come_the_oldest_first_and_closed_ones_never` (green in the full run); `cards-1280.png`: Q2 first, then Q7, Q8, ...; the "Needs you" heading carries a count (`Needs you 6` at the top of `own-words-375.png`). |
| AC2 | Repo, ticket, question, since; option's own words; recommended first and marked; Other answer | pass | `cards-375.png`, `cards-1280.png`: id, repo, ticket, "since 42 min ago (date)"; "Merge it now" first with the chip beside it; "Other answer" last. |
| AC3 | A click shows "Send: <answer>" and Cancel; the second click sends | pass | `confirm-375.png`, `confirm-1280.png`: "Send this answer to Q2?", green "Send: Merge it now", "Cancel", on Q2 only. `drive.mjs` argv: one line `answer Q2 --hash cdc5bcae6b4ab645 --option 2`. |
| AC4 | id and hash sent; closed, answered or changed is a 409 and the card says so | pass | route tests (green); `changed-375.png`: "Could not send: this question was changed: read it again. Nothing was sent". |
| AC5 | The refresh never swaps the card under a confirmation | pass | the `a refresh under an open confirmation` tests in the 2113 (green); `over` read. |
| AC6 | `owner_only`: by hand, no button, server refuses | pass | Q8 in `cards-*.png`: "Do this by hand, outside this page." No button; route tests green. |
| AC7 | Permission question: whole command; no Yes when unknown, cut or not exact | pass | Q7 whole command with Yes first, Q10 (command null) no Yes with the reason, in `cards-*.png`; core test `a_yes_is_offered_only_for_a_command_that_is_shown_whole_and_as_it_is`. |
| AC8 | After the answer "sent, the brain acts on it", no button | pass | `sent-1280.png`: Q2 "Sent, the brain acts on it." and "Your answer: Merge it now"; Q12 (answered) the same, no button. |
| AC9 | Secret: hidden card, no button, server refuses | pass | Q11 in `cards-*.png`: "Question hidden: ... Answer it in the brain chat."; `leak_rust.py` 0 hits. |
| AC10 | Exact arguments, stdin, no shell, program search, 10 s, one at a time, dropped output, guard | pass | `Brain::run`, `Brain::reply` read; route tests green; `leak_rust.py` rows `check T149 ... ok`. |
| SC1 | Q2, Q10, Q7 oldest first; closed absent; answered no button; count | pass | core and page tests; Q12 answered without a button in the images. |
| SC2 | Fake records arguments and stdin | pass | route tests; `leak_rust.py` "went in on standard input only, two runs". |
| SC3 | Refusals: other hash, closed, answered, unknown, owner_only, option 0 and past end, both option and text, `Q1 --x`, `../R1` | pass for what I read | I read `reply` (unknown field, `question_number`, 16 hex hash, option xor text, `confirmed`), `refusal` and `takes_reply`. I did not read the route test list row by row; all green. |
| SC4 | Exit 0 and nothing changed: error; timeout after write: success | pass | `saved_reply` and `Brain::reply` read; tests green. |
| SC5 | Confirmation closes with a note (gone, changed); stays on Q7 when an older card comes | pass | page tests green; `over` and the `cards` sort (`place`) read. |
| SC6 | 8,000-char command; null; hidden character | pass | core test; Q10 image. |
| SC7 | Secret in question, option, command: only id, repo, ticket, since, hidden mark | pass | `card()` for a hidden one read; `leak_rust.py` 0 hits. |
| SC8 | Two fast clicks one call; Escape cancels with focus back | pass | page tests; `drive.mjs`: `Escape -> Merge it now`; real double and triple clicks send nothing. |
| Edge: answered in chat at once | pass | `refusal`: 409 "already answered". |
| Edge: `recommended` null or past the end | pass | core test `a_recommended_number_that_names_no_option_marks_none`; `.filter(offered)` in `card`. |
| Edge: no options | pass | page test `with no options there is only Other answer` (green). |
| Edge: Other answer on a permission question | pass | `own-words-375.png`: "It never presses a key in the window." |
| Edge: same words, two tickets | pass by code | cards keyed by id (`BrainView.jsx:786`); no test with identical words. |
| Edge: report counts a waiting part with no question | pass | `named-1280.png`: "The last report names 2 things that wait for you. Not all of them have a question here: read the last report below." |
| Edge: broken, foreign, symlinked file | pass | core test `a_bad_question_file_is_counted_and_hides_no_other`; footnote at `BrainView.jsx:825`. |
| Edge: more open than the box reads | pass | footnote `more` (line 824); core test `at_most_50_questions_are_sent_...`. |
| Edge: answer while paused | pass, wording differs | `waits('sent', ...)` says the brain is paused and picks it up when turned on; Resume is T150. |
| Edge: 40-char hash in a command hides the card | pass | Q11 image says so in words ("a full commit hash looks like one too"). |
| Edge: stale references | pass with one P2 | Sweep above: the tile "Waiting for you" reads `questions.open` (`BrainView.jsx:101,103`), `README.md` and `rust/README.md` are current; the one stale spot is `PRD.md:248` (FR-146), P2. |

### ux-evaluate (SKILL.md read in full; all 16 images of `/tmp/claude-1000/s/409537817652/scratchpad/qa3/shots/` opened with Read: view, cards, confirm, own-words, changed, sent, empty, named, at 375 and 1280)

The sticky page header is drawn over the top of some whole-card images; that comes from the screenshot method. Rows come from the guide's UI table (US-047). Text sizes and colours were measured in the real page with `/tmp/claude-1000/s/409537817652/scratchpad/shots/fonts.mjs` (`qa3/fonts.log`): at 375 and at 1280 the question text, the command (`pre`), the muted lines, the option buttons and the head line are 16px; the card heading is 18px; the `chip` (count, "recommended") is 14px. Touch targets: the driver listed every button and text box of the box under 44px high: `"small":[]` in every state at both widths.

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|------------|--------------|-------|---------|------------|--------|
| 1 | US-047 | 2 open questions | 375 / 1280 | pass | `cards-375.png`, `cards-1280.png`, `view-375.png`, `view-1280.png` | Each card shows id, repo, ticket, "since 42 min ago (12/4/2026, 3:56:25 PM)" and the question; "Merge it now" stands first with the "recommended" chip beside it, at both widths. |
| 2 | US-047 | click an option | 375 / 1280 | pass | `confirm-375.png`, `confirm-1280.png` | "Send this answer to Q2?", green "Send: Merge it now" and "Cancel" on Q2 only; Q7 and the others have their buttons as before. |
| 3 | US-047 | Other answer | 375 / 1280 | pass | `own-words-375.png`, `own-words-1280.png` | "Your answer to Q7", a text box with the typed text, Send and Cancel on Q7, "The brain chat takes it as your own words. It never presses a key in the window." |
| 4 | US-047 | after Send | 375 / 1280 | pass | `sent-375.png`, `sent-1280.png` | "Sent, the brain acts on it." and "Your answer: Merge it now", no button on Q2. |
| 5 | US-047 | 409 | 375 / 1280 | pass | `changed-375.png`, `changed-1280.png` | Red line "Could not send: this question was changed: read it again. Nothing was sent"; the card shows the new text "T149 instead?" with fresh buttons. |
| 6 | US-047 | owner_only | 375 / 1280 | pass | Q8 in `cards-375.png`, `cards-1280.png` | The text, the options as a list, amber "Do this by hand, outside this page." No button. |
| 7 | US-047 | long command | 375 / 1280 | pass | Q7 in `cards-375.png`, `cards-1280.png` | All 14 lines of the command stand above the Yes, No and Other buttons, no inner scroll, at both widths. |
| 8 | US-047 | nothing waits | 375 / 1280 | pass | `empty-375.png`, `empty-1280.png` | One sentence: "Nothing waits for you." |
| B-a | baseline | default / confirm | 375 / 1280 | pass | `confirm-375.png`, `confirm-1280.png` | The green Send is the one primary action of the open step and sits right under its confirm line and its options, at both widths. |
| B-b | baseline | default | 375 / 1280 | pass | `cards-*.png` | Heading, head line, question, command, buttons in one order. |
| B-c | baseline | default | 375 / 1280 | pass | `cards-1280.png` | Even gaps between and inside cards. At 375 the chip beside the long Q13 button squeezes the button to a narrow column, but nothing is clipped. |
| B-d | baseline | all states | 375 / 1280 | pass | driver output | Measured, not guessed: `"small":[]` for buttons and text boxes in every state. |
| B-e | baseline | default | 375 / 1280 | pass, with a note | `cards-375.png`, `fonts.log` | Body text is 16px at 375 as the rule asks; muted lines `rgb(140,149,144)` on the dark card are legible in the images (contrast ratio not computed). The `chip` labels ("recommended", the count) are 14px: the shared `.chip` style (`--fs-label` in `tokens.css`, not changed by this diff); the T144 review called such 14px labels `fail (older)` P3. I treat the chip as a label beside 16px body text and give no finding. |
| B-f | baseline | empty, error, success, named | 375 / 1280 | pass | `empty-*`, `changed-*`, `sent-*`, `named-*` | Each says in words what happened, with its action. `named-*`: "The last report names 2 things that wait for you. Not all of them have a question here: read the last report below." No loading state of its own exists for this box. |
| B-g | baseline | after action | 375 / 1280 | pass | `sent-*`, `changed-*` | The result shows at once on the card. |
| B-h | baseline | all | 375 | pass | driver output, `cards-375.png` | `"side":0`, `"inner":[]`; long buttons break over lines; no clipped control. |
| B-i | baseline | all | 375 / 1280 | pass | all | One accent colour (green) for the action, one button style, one corner radius. |

ux-evaluate: 8 rows pass, 9 baseline pass (B-e with the 14px chip note), 0 fail, 0 not checked, 0 not checkable. Overall: pass. (This judges what is drawn. Whether a click can slip through is judged by the click drivers and the page tests above.)

### Mutants

Each had a non-empty `git diff --stat` (1 insertion, 1 deletion), was run on `src/BrainView.test.jsx`, and was undone with `git checkout web/src/BrainView.jsx`; `git status --short` was empty after each.

| # | Mutant | Caught by |
|---|--------|-----------|
| 1 | `clicked.current = now` in `send` commented out (the 0.7 s does not start again) | `a run of fast clicks on an option sends nothing, also when the page moved and the next ones land on Send` FAILED (`Tests  1 failed | 120 passed (121)`) |
| 2 | `const TOO_SOON_MS = 700` became `0` (rule off) | the same test FAILED (`1 failed | 120 passed`) |
| 3 | `clicked.current = performance.now()` in `onAsk` commented out (the step opening starts no clock) | the same test FAILED (`1 failed | 120 passed`) |

All three were caught, all by the one new test. No mutant of the Rust code this round (it did not change since a432b13e; round 2's mutants 2 and 3 stand).

### Not checked

- I did not run `/verify`, the board, a merge or a commit. The `verify` row stays as it was.
- I did not run the real `easy-brain` or answer a live question. The server ran only with a temp `HOME`, a fake `easy-brain` and `PATH=/usr/bin:/bin`; `/usr/bin/easy-brain` and `/bin/easy-brain` do not exist.
- Not read: `templates/general-agent-template.md`, `memory/MEMORY.md`, `memory/codebase-map.md`; the format file only in its questions part; the Rust route tests row by row; the web test file in full. `BrainView.jsx` lines 1-440 only as the changed hunks.
- `edge_store_python_values` was not run on `main`. Its alone-run fails the same way in this worktree.
- Contrast ratio was not computed (colours were read, the images are legible). The page loading state and the real 30 s timer were not captured (the tests use a fake clock).
- Triple clicks at gaps other than 360 and 640 ms were not tried; a keyboard Tab and Enter within 0.7 s was not tried in a browser; the layout-shift case (below the gate) was not reproduced.
- The tool-call budget of about 40 was exceeded in both passes.
- The `Paused:` line near the top of this file was put there by a hook, not by me. The files under `memory/` that show as modified are the Supervisor's; I did not touch them.
