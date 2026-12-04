# TASK_REVIEW — T148: Brain page 6, request box

> **Safety rule for every run of this task, also `/verify`** (owner, 2026-12-03): never run the installed
> `easy-brain`, also not through the app, never send a request to the live brain, and never write in the real `~/.easy-brain`
> files. Start the server only with a temp `HOME` that holds its own `.easy-brain/` files and a fake `easy-brain`, and with
> `PATH=/usr/bin:/bin`. `EASY_PERSONAL_HOME` alone is not enough: the app also looks in `$HOME/.cargo/bin` and `$HOME/.local/bin`.

> Sibling of `tasks/TASK_GUIDE_T148.md`. "Auto decisions" is by the Supervisor; the rest is filled by the reviewer (fresh context).

---

## Auto decisions

Mode: auto
1. One runner for the switch and the request, with the lock held by the caller; the switch keeps its own rule at the time limit — RULE: `tasks/TASK_GUIDE_T148.md § Approach`
2. A file name that is not `R<n>.json` in easy-brain's own form (`R2x.json`, `R05.json`) is no request and is not listed; a request whose file is broken, a link or of another version is listed with its id and its status — RULE: `tasks/TASK_GUIDE_T148.md § Success Criteria` (row 4) and easy-brain `docs/format.md § requests/<id>.json`
3. A text in which nothing can be seen (hidden characters and white space only) counts as empty, 400 — RULE: easy-brain `docs/format.md § Characters that cannot be seen`
4. When the new files cannot all be read and none holds the text, the error says "not known" — RULE: `tasks/TASK_GUIDE_T148.md § Approach` (Success rule)
5. One made-up server answer in `web/src/App.test.jsx` got the new `requests` part; the real server always sends it — RULE: `.claude/skills/code-review/SKILL.md § Phase 0.5` (stale references)
6. `workspaces_parity::edge_store_python_values` fails in this worktree and is left as is — FACT: memory/learnings.md:752 "`edge_store_python_values` passes on `main`"
7. The P3 of the review (the old error stays when the box turns off) is left as it is: a change would need a new review — RULE: `.claude/skills/code-review/SKILL.md § Severity Scale` (P3 is optional)
Checks: tests `cargo test --workspace --no-fail-fast` — 1546 passed, 1 failed (decision 6), 30 ignored; `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` — clean; `npm test` — 2046 passed; `npm run build` — built; `parity/leak_rust.py` — 0 hits over 42 canaries; reviews: one fresh-context `Reviewer: T148` on `bf724d80` (PASS, no P0 to P2; it did `code-review` and the security review); the Supervisor loaded both skills and read the non-test code of the range after that verdict (nothing more found); HTML pages `reports/code-review_T148_20261204T122424.html` and `reports/security-review_T148_20261204T122424.html` (not in git); real run `easy-personal-rs serve` on a throwaway `HOME` with a fake `easy-brain`, 6 states at 375 and 1280, all 12 images opened by the Supervisor — printed `Sent as R1` after Enter twice with one request saved, no sideways scroll, no control under 44px (auto-checked, not /verify)
Memory: `decisions.md` — the "Brain page acts" entry (T148 status); `learnings.md` — 2026-12-04, the active-task file of a worktree session, the Checks line (T148); `MEMORY.md` — after the merge, on `main`
Not done: merge (admin: after the auto verify pass); auto verify: ☑ pass (session f2a8cbfe-17e7-43e5-99a5-98882e8b62c4, commit 6f5cd1dcc08fd43e04e3170b8d6d1eae6d840f14, log .claude/verify-runs/T148-6f5cd1dcc08f.log); push (told not to); the P3 note of the review (decision 7); a request to the live brain (yours: the guide's test plan); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)

Refused commands of the Supervisor: one read-only `ls` with shell variables, to find the easy-brain repo and the installed program, was refused by the auto-mode gate ("cannot tell: the command may run git push, merge or pull in a hidden form"). Reported; not tried in another form. That easy-brain's T033 is installed is taken from the owner's request; `docs/format.md` on its `main` was read and describes `requests/`.

Notes of the Supervisor after the review:
- UX row 6 (empty list), which the reviewer did not check: pass. `empty-375.png` and `empty-1280.png` (in `/tmp/claude-1000/s/797443795503/scratchpad/ui/shots/`) were opened; both show "Nothing sent yet. A request stands here with its state and the brain's answer." and no empty table. The reviewer's table is left as it wrote it.
- The `Checks:` line was first committed (`86ad3e95`) with "reviews by the Supervisor, no P0 to P2" before the Supervisor had done that reading. It is corrected above.
- The `Paused:` line below is settled: the active-task file was written in this worktree as the hook asked, and `npm --prefix web test` ran again on a clean tree (2046 passed), recorded in `memory/event-trace/T148.jsonl`.

---
Paused: auto-mode check failed — no test run in memory/event-trace/T148.jsonl — write /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T148/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID with the task ID (minimal-track step 1): `mkdir -p /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T148/.claude/hooks/.state/active_task.d && printf '%s\n%s\n' "T148" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T148/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID`, then rerun the task's tests so the trace records them under the task, then stop [report 0b916bcd100a]
Paused: done not moved — Gate 5: no test run in memory/event-trace/T148.jsonl

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass / ☐ fail | `rust/crates/app/src/brain_routes.rs` (10 new route tests: stdin only and the id, file decides not exit code, time limit, only a higher id, not known, refusals, no folder / no program, 409 during a switch, output in no answer); `rust/crates/core/src/brain.rs` (4 new core tests); `rust/crates/app/src/api_tests.rs` (pin test widened); `web/src/BrainView.test.jsx` (+209 lines); `rust/parity/leak_rust.py` (route in the guard and write-call lists, canaries). Mapping in `## Independent review`. |
| Verification command run | ☑ pass / ☐ fail | Parts run by the reviewer on commit `bf724d80` (tree equals it): `cargo fmt --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` -> `Finished dev profile`, no warning; `cargo test --workspace --no-fail-fast` -> `TOTAL passed 1545 failed 2 ignored 30 suites 101`, the 2 failed: `edge_store_python_values` (known, hidden-folder worktree) and `ten_streams_get_the_events_while_one_client_never_reads` (a timing test; the reviewer was running builds and `vitest` at the same time; alone: `test ten_streams_get_the_events_while_one_client_never_reads ... ok`); `leak_rust.py` -> `leak check: 0 hits over 42 canaries, 1522 surfaces, 3284880 bytes`; `npm test` -> `Test Files 56 passed (56)`, `Tests 2046 passed (2046)`; `npm run build` -> built (only the chunk-size warning). Counts are the tool's own output. |
| Negative cases hold | ☑ pass / ☐ fail | Three one-line mutants, each with a non-empty `git diff --stat`, each caught by one test, each undone (`git status --short` shows only this file). 1. `web/src/BrainView.jsx` `if (!ready \|\| open.current) return` -> `if (!ready) return`: `1 failed \| 82 passed`, `Enter twice or a double click sends one request`. 2. `brain_routes.rs` `if request_key(&text).is_empty()` -> `if text.is_empty()`: `a_refused_request_never_runs_the_program ... FAILED`. 3. `brain.rs` `.take_while(\|&n\| n > after)` -> `n >= after`: `only_a_higher_id_with_the_same_text_is_this_request ... FAILED`. |
| verify | ☑ pass | auto-run by hook, session f2a8cbfe-17e7-43e5-99a5-98882e8b62c4, commit 6f5cd1dcc08fd43e04e3170b8d6d1eae6d840f14, log .claude/verify-runs/T148-6f5cd1dcc08f.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T148.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass / ☐ fail | Read in full: the range `main...bf724d80` for `brain.rs`, `brain_routes.rs`, `api.rs`, `api_tests.rs`, `BrainView.jsx`, `api.js`, `brain.css`, `App.test.jsx`; `BrainView.test.jsx`, `leak_rust.py` and the READMEs only by their effect (the green runs, the leak run, the stale-reference grep). Callers: the route is wired only in `api.rs` `routes()`; `Brain::turn` (switch) is the one other user of the widened runner. Not reviewed: unrelated routes and the rest of `web/`. |
| Full smoke suite still green (no regression) | ☑ pass / ☐ fail | Same runs as the verification row; the only red tests are the two named there, neither touches this change (see its note). The switch tests of `brain_routes.rs` are unchanged in the diff and pass. |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☑ N/A | N/A: easy-verifier does not see this path. |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass / ☐ fail / ☐ N/A | Screenshots read one by one (the six in `## Independent review`), `/tmp/claude-1000/s/797443795503/scratchpad/qa/shots/`: sent, failed, list, waits, old at 375 and list at 1280 match the guide's rows. Not opened as images by me: `empty-*`, `sent-1280`, `failed-1280`, `waits-1280`, `old-1280` (only their measured numbers). |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass / ☐ fail / ☐ N/A | `brain.css` diff read: every colour, gap and radius is `var(--...)` (`--color-border`, `--color-amber`, `--color-control`, `--space-*`); the only literals are `44px`, `16rem`, `80ch`, `1px`. The chips are the existing `chip` and `chip chip-ok`. The measured textarea font is `16px`. |
| **UI: Responsiveness at target viewports** | ☑ pass / ☐ fail / ☐ N/A | 375 and 1280, the driver's own numbers for all 14 captures: `scroll == inner`, `out: 0`, `small: []` (no button, textarea or summary of `main.brain` under 44px). The 8,000-character text of R22 and a 31-character-word answer stay inside the card at 375. |

---

## Demonstration

> Anchors what this task delivered to an observable before/after pair. BEFORE has no `N/A` path:
> if the task changes executable code, BEFORE is a pasted, timestamped terminal capture taken
> **before any implementation commit exists**; if it does not (docs, templates, skill-instruction
> text), BEFORE is the **verbatim prior content** of what changed — a quoted excerpt, not a command.

**BEFORE** (2026-12-04T04:50:40Z, the new tests before any implementation; `cargo test -p easy-personal-rs --bin easy-personal-rs brain`):

```
thread 'brain_routes::tests::a_request_goes_in_on_standard_input_only_and_its_id_is_answered' panicked at crates/app/src/brain_routes.rs:701:13:
  left: (404, Null)
 right: (200, Object {"id": String("R1")})
test result: FAILED. 18 passed; 10 failed; 0 ignored; 0 measured; 498 filtered out
```

**AFTER** (2026-12-04, reviewer, commit `bf724d80`; `cargo test --workspace --no-fail-fast`): `TOTAL passed 1545 failed 2 ignored 30 suites 101`, the two failures named in the Evidence table, none in `brain`. `brain_routes` has 24 tests: a mutated build gave `23 passed; 1 failed` for each of the two Rust mutants, so those tests bite. Real run: see WITNESS.

**DELTA**: the 10 failed `brain` tests of BEFORE (404 on `POST /api/brain/request`) are green; `POST /api/brain/request` runs `easy-brain request add -` and answers `{"id":"R1"}`; the page shows the request from `requests/R1.json`.

**WITNESS**: `/tmp/claude-1000/s/797443795503/scratchpad/qa/drive.mjs` (a copy of the Supervisor's driver; the app on a temp `HOME` `/tmp/claude-1000/s/797443795503/scratchpad/qa/home`, `PATH=/usr/bin:/bin`, a fake Python `easy-brain` in `$HOME/.local/bin`). Typing `Start "T40" first; $(id)`, Shift+Enter, `Then tell me what is left.`, Enter twice printed `saved: R1.json Start "T40" first; $(id)` + newline + `Then tell me what is left.` (one file, text byte for byte), the page said `Sent as R1`, the box was empty. The fake logged `['request', 'add', '-']` four times over the two widths (two sends, two refusals). A refusing fake left the text in the box with: `Could not send: easy-brain did not take it; it refuses one when a Claude session started this app: then close it and start the app from the menu. The request is not in the list`. Screenshots: `/tmp/claude-1000/s/797443795503/scratchpad/qa/shots/*.png`.

---

## Independent review

**Verdict: PASS** — commit `bf724d803666e7b88ece4d6e71d8ff46d00e9e2a` (the code of the worktree equals it; only this file is newer). No P0, P1 or P2. Reviewer: fresh context, alone, from the repo only; the safety rule held (no installed `easy-brain` run, no request to the live brain, no write under the real `~/.easy-brain` except this worktree).

Startup reads: PROJECT_SPEC.md, tasks/TASK_GUIDE_T148.md, agents/qa.md, docs/ddr/0012-brain-page-files-only.md, .claude/skills/code-review/SKILL.md, .claude/skills/code-review/references/security-reviewer.md, .claude/skills/ux-evaluate/SKILL.md, easy-brain docs/format.md (sections `requests/<id>.json` and "Characters that cannot be seen", read only), tasks/TASK_REVIEW_T148.md. Not read: `memory/MEMORY.md`, `memory/codebase-map.md`, `templates/general-agent-template.md`, `docs/legacy/` (does not exist); `memory_search` not called (tool budget).

`lane_check`: `lane: C2, 12 files, 1186 lines, EXCEEDS (lines 1186 > 500); unpredicted: rust/crates/app/src/api.rs, web/src/App.test.jsx, web/src/BrainView.test.jsx, web/src/api.js, web/src/brain.css` (warn-only; raised to the Supervisor: the unpredicted files are natural parts of the ticket, `App.test.jsx` is auto decision 5; the size is mostly tests).
Phase 0.5: entry point `POST /api/brain/request` found (`api.rs` `.route("/api/brain/request", post(brain_routes::add))`). Stale-reference sweep (`four files`, `one action`) over README, rust/README, crates, web/src, docs/ddr: the changed comments now say "and its `requests/`"; no stale hit left. The implementer's `Startup reads:` line was not given to me: not checked (DDR-0011: the Supervisor wrote the code).

### Findings

| Sev | Conf | File | Finding | Action |
|-----|------|------|---------|--------|
| P3 | 75 | `web/src/BrainView.jsx` `RequestBox` | The `Could not send: ...` error and the typed text stay when the box turns off (`old-375`: a disabled box shows "Update easy-brain to send requests" together with the old red error "The request is not in the list"). The error clears only at the next send. Two lines that contradict each other for a moment. | Optional: clear `error` when `off` becomes non-null |
| P3 | 75 | `.claude/skills/code-review/SKILL.md` Phase 0 | The command names `${CLAUDE_SKILL_DIR}/../../scripts/lane_check.py` = `.claude/scripts/lane_check.py`, which does not exist here; the script is `scripts/lane_check.py`. Kit-managed file: not this ticket's. | Flag to the Supervisor (kit side) |

Notes, no finding: "Text hidden: ... It was sent as typed." is also shown for a request that came from the CLI, not this page (confidence 50: dropped). The page's `hidden()` is a superset of easy-brain's hidden set (it also removes the joining characters); both sides of the comparison go through `request_key`, so the match is symmetric; a text of only joining characters is refused by the page (400) where easy-brain would accept it, and a text over 8,000 characters that easy-brain would still accept after removing hidden characters is refused: stricter, harmless. B-a: the Requests card sits below the tiles, the switch and the chat line, so at 375 its Send button is not in the first screen (`sent-375`: Send at about 1,114 px); the placement is the guide's own ("between the tiles and *Needs you*") and the page's other primary button ("Turn the brain on/off") is below the fold too: judged not a fail of this change.

**Security review** (`security-reviewer.md`; boundary: the owner's page text, and files in `~/.easy-brain/requests/` written by easy-brain or any process of the user, reaching the program that is run, the page and the answers). Leads and verdicts:
1. Text to a shell or an argument: `Command::new(program).args(...)`, no shell, the text only on standard input (`write_all`, the pipe closes at the end of the `if let`; a broken pipe is ignored). Tested with `$(id)`, backticks, a leading `-`, line breaks, 4-byte characters. `rejected`.
2. Program path: first executable regular `easy-brain` on `PATH`, `~/.cargo/bin`, `~/.local/bin` (T144, unchanged). Whoever writes those already runs code as the user. Hardening note.
3. Guard bypass: the route is behind the same guard (no token, wrong `Host`, foreign `Origin` give 403 and the fake never ran: test), `confirmed: true` is required, unknown fields and non-string text are a 400, GET a 405. `rejected`.
4. Content leak: text and answer pass the secret check (whole text and word by word, also with hidden characters inside) and are `{"hidden": true}` for display only; the server compares from the raw file. They go out only in `GET /api/brain`; errors are `&'static str` constants (tested with `MARK` in the program's output and error text); `taken_by` is never read (`MARK` canary in `taken_by` absent: test); `leak_rust.py` 0 hits over 42 canaries with the new route in its lists. `rejected`.
5. Read side: folder and each file opened without following a link and judged on the handle (owner, regular, size cap); only `R<n>.json` names in easy-brain's own form count; the newest 20 are parsed, names are listed once. A hostile file gives its own `unreadable`/`unsupported` row and hides no other. `rejected`.
6. Mis-attribution (a file with a higher id and the same text written by another process during the run): accepted by design (the guide's "hurdle, not a wall"). Hardening note.
7. XSS: text is drawn as React text nodes, no `dangerouslySetInnerHTML`. `rejected`.
No `confirmed` and no `needs_validation` finding.

### Criteria

| # | Criterion | Verdict | Evidence |
|---|-----------|---------|----------|
| AC1 | exactly `easy-brain request add -`, no shell, stdin, T144's search / 10 s / one at a time | pass | `Brain::run` code; `a_request_goes_in_on_standard_input_only...` asserts argv `[path, "3", "request", "add", "-"]` and the stdin bytes; the fake's real argv `['request', 'add', '-']` |
| AC2 | empty, over 8,000, no `confirmed`, unknown field = 400; no token / Host / Origin refused; never ran | pass | `a_refused_request_never_runs_the_program` (14 bodies, 3 refusals, `home.log()` empty); mutant 2 turns it red |
| AC3 | page shows the request from the file; on failure the text stays and the page says if it is in the list | pass | `the_file_decides_and_not_the_exit_code`, `..._stopped_at_the_limit...`; `sent-375` (empty box, `R1 sent` from the file) and `failed-375` (text kept, "The request is not in the list") |
| AC4 | sent / picked up / done with the answer; waits say why | pass | `list-375`, `waits-375`: `sent`, `picked up`, `done`; "The brain is paused: turn it on and it picks this up. The loop has stopped, so the brain chat may not be running." (sent, brain off, loop stopped); the `taken` row gets only the loop reason |
| AC5 | `GET /api/brain` reads the newest 20 read-only; one bad file never hides the rest | pass | core `the_newest_20_requests_are_read_and_a_bad_one_is_alone` (25 files, broken, symlink, `v` 2, 8 bad names); `list-1280`: R19 broken row between its neighbours |
| AC6 | secret check, text only, in no log / store / MCP / alert / popup, no `taken_by` | pass | security lead 4; `list-375`: R21 "Text hidden", R20 "Answer hidden", ids and times still shown; `leak_rust.py` 0 hits |
| AC7 | Enter sends, Shift+Enter new line, Enter twice sends one | pass | driver: Shift+Enter kept two lines in one text, Enter twice = one file `R1.json`; mutant 1 turns the page test red; the IME guard in `isSend` (`isComposing`, `keyCode 229`) read, its page test not opened by me |
| AC8 | no `request` command = "update easy-brain" line, box off | pass | `an_easy_brain_without_requests_and_no_program_are_refused_without_a_run` (503 "update easy-brain"; symlinked folder: not "update"; the fake never ran); `old-375` (disabled textarea and Send, the line with "The box turns on by itself once the updated easy-brain has run.") |
| SC1-SC3 | fake records args / stdin; exit 0 with no file; exit 1 with the file; sleep past the limit with and without the file; refusals; 8,000 vs 8,001 characters of 4 bytes | pass | the named route tests; `"😀".repeat(8_000)` is 200, `8_001` a 400 |
| SC4 | 25 files, broken, symlink, `R2x.json`, `v` 2 | pass | core test above |
| SC5 | secret in text / answer | pass | core `a_secret_in_a_text_or_an_answer_hides_only_that_one`, route test, leak run |
| SC6 | reasons for sent + brain off, loop stopped, both fine | pass | `waits-375`; the page test by its green run; `waits()` read |
| SC7 | no `requests/` folder: line, box off, POST refused without a run | pass | core `no_requests_folder_is_missing...`, the route test, `old-375` |
| SC8 | IME, Shift+Enter, Enter twice | pass | page tests green; mutant 1; driver run |
| Edge: arrives twice / same text twice | pass | timeout-with-file test; `only_a_higher_id_with_the_same_text...` |
| Edge: secret-looking text sent as typed | pass | route test (`home.stdin() == "use sk-abc123"`, display hidden); the page says "It was sent as typed." |
| Edge: `taken` while the loop has stopped | pass | `waits-375` R23 |
| Edge: switch at the same moment = 409, text stays | pass | `a_request_during_a_switch_is_a_409_and_runs_nothing`; `catch` does not clear the text |
| Edge: 30 s refresh keeps typed text, focus, scroll | partly | state is local to `RequestBox`; the driver's `refresh()` calls kept the typed text (`box: "This one is refused"` in `list-*`, `waits-*`, `old-*`); the 30 s timer itself and the scroll position were not exercised by me |
| Edge: folder a symlink / another user's: unreadable, not "update" | pass | core and route tests |
| Edge: thousands of names | pass by reading | `request_numbers` lists names once, `take(20)` parses; no timing run |
| Edge: 8,000-character text / answer at 375 | pass | `list-375` R22, no overflow (`out: 0`) |
| Edge: pin tests, stale references | pass | pin tests widened (`api_tests.rs`, core test) and green; the switch tests are unchanged in the diff; grep above |

### UX (`ux-evaluate`)

Rows from the guide; screenshots in `/tmp/claude-1000/s/797443795503/scratchpad/qa/shots/` (every image named here was opened; the others only by their numbers).

| # | Story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|-------|--------------|-------|---------|------------|--------|
| 1 | US-047 | type, Send | 375 (1280 by numbers) | pass | `sent-375.png` | Box empty, "Sent as R1", row `R1 sent` with "just now (12/4/2026, 12:13:05 PM)" and the text with its line break. At 1280: `rows:1, box:"", status:"Sent as R1"`, image not opened |
| 2 | US-047 | picked up; done | 375, 1280 | pass | `list-375.png`, `list-1280.png` | `R23 picked up`, `R22 done` with an "Answer:" block under the text |
| 3 | US-047 | sent, the brain is paused | 375 | pass | `waits-375.png` | amber reason "The brain is paused: turn it on and it picks this up. ..." above the text of R24 |
| 4 | US-047 | failed send | 375, 1280 | pass | `failed-375.png`, `list-1280.png` | typed text still in the box, red error ends "The request is not in the list" |
| 5 | US-047 | no `requests/` | 375 | pass | `old-375.png` | dimmed textarea, disabled Send, the "Update easy-brain..." line (see the P3: the old error still shows) |
| 6 | US-047 | empty list | 375, 1280 | not checked | none | the driver has no empty-list capture (`empty-*` has no list but I did not open the image; it shows the box, not the empty-list sentence in a measured way). The sentence is in the code: "Nothing sent yet. A request stands here with its state and the brain's answer."; only the page test covers it |
| B-a | baseline | default | 375 / 1280 | pass | `sent-375.png`, `list-1280.png` | Send is the one green button of the card, in view inside the card; page-level fold noted above |
| B-b | baseline | default | 375 / 1280 | pass | `list-1280.png` | title "Brain", tiles, switch, chat line, "Requests" card, then report; one reading order |
| B-c | baseline | default | 375 / 1280 | pass | `list-375.png`, `list-1280.png` | rows divided by a thin line, same gaps |
| B-d | baseline | default | 375 / 1280 | pass | all 14 captures | measured: `small: []` (no button, textarea or summary under 44px) |
| B-e | baseline | default | 375 | pass | `list-375.png` | textarea font `16px`; muted lines grey on dark, readable |
| B-f | baseline | states | 375 | pass | `failed-375.png`, `old-375.png`, `sent-375.png` | error says what happened and what to do; Send stays |
| B-g | baseline | after action | 375 | pass | `sent-375.png` | "Sent as R1" beside the button, and the new row |
| B-h | baseline | 375 | 375 | pass | `list-375.png` | `scroll 375 == inner 375`, `out: 0`; long answer wrapped inside the card |
| B-i | baseline | default | 375 / 1280 | pass | `waits-375.png`, `list-1280.png` | the existing green Send, existing `chip` styles, amber as on "Needs you" |

ux-evaluate: 14 pass, 0 fail, 1 not checked (row 6), 0 not checkable. Overall: not complete only because of row 6 (reported to the Supervisor; the sentence exists in code and has a page test; not a P1).

### Mutants

| # | File | Mutation | `git diff --stat` | Caught by |
|---|------|----------|-------------------|-----------|
| 1 | `web/src/BrainView.jsx` | `if (!ready \|\| open.current) return` -> `if (!ready) return` | `web/src/BrainView.jsx \| 2 +-` | `Enter twice or a double click sends one request` (1 failed, 82 passed) |
| 2 | `rust/crates/app/src/brain_routes.rs` | `request_key(&text).is_empty()` -> `text.is_empty()` | `rust/crates/app/src/brain_routes.rs \| 2 +-` | `a_refused_request_never_runs_the_program` (23 passed, 1 failed) |
| 3 | `rust/crates/core/src/brain.rs` | `n > after` -> `n >= after` in `find_request` | `rust/crates/core/src/brain.rs \| 2 +-` | `only_a_higher_id_with_the_same_text_is_this_request` (23 passed, 1 failed) |

All three undone with `git checkout <file>`; `git status --short` ended with only ` M tasks/TASK_REVIEW_T148.md`.

### What I could not check

The `ten_streams...` test failed once while I ran other builds at the same time and passed alone: a load-sensitive timing test, not in `brain`, not caused by this diff. The IME page test and the 30 s refresh timer were not opened or run one by one. `sent-1280`, `failed-1280`, `waits-1280`, `old-1280`, `empty-*` images not opened (tool budget). No run of the real `easy-brain` and no request to the live brain (the owner's check). `edge_store_python_values` failed as known.
