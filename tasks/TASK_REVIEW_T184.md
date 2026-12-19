# TASK_REVIEW — T184: [Short Title]

> Sibling of `tasks/TASK_GUIDE_T184.md`. Everything here is **filled by the reviewer at Stage
> 4/5** — it is deliberately NOT in the guide, because the implementing agent re-reads the guide on
> every turn and never fills these two sections.
>
> Consumers resolve each section **guide first, this file second** (`.claude/hooks/lib/guide_sections.py`):
> a legacy guide that still carries these sections inline keeps working unchanged, and a stray
> review file can never override an inline section.

---

<!-- Optional: the final report, only for a task run in auto mode (the user's `[auto]` or `[admin]` tag; with `[admin]`, the `Not done:` line names `merge (admin: after the auto verify pass)`,
`docs/claude-md/tracks.md` `## Auto mode`). To use it, copy the block below out of this comment, to this
place, and replace every <...>. Keep `Mode: auto` as its first line, exactly as written: T182's hook reads
it. Write it to this file before the run ends; the chat message is a copy, not the report. The same
block is the Supervisor's final chat message. It is not the `delivery-report` page and not
Evidence. A taste decision (what the user wants) also ends with the flag. Write `DEBATED` only when ≥2
Advocate `Agent` calls ran for that question, naming each Advocate's option. A decision with no Advocates is
labelled `RULE`, `FACT` or `SAFER OPTION`, never `DEBATED`. A decision flagged `⚠ decided for you` is a choice, and is never labelled `FACT`. A
safety action a rule requires (for example the backup before a delete) is `RULE` without the flag.
At Risk Medium or High, a `RULE:` counts only when it names a written rule (`path:line`,
`path § <heading>`, or `docs/claude-md/tracks.md` `### <section>`), and a `FACT:` needs a Citation
(`path:line "quoted text"`); without one it is a choice and must be `DEBATED`. Good: `2. backed up the CSV
— RULE: `docs/claude-md/tracks.md` `### Stops that stay``. Bad: `1. kept recurring.csv — RULE: Surgical Changes`.
`Memory:` records the diff-driven memory pass you run before you stop: each entry written, or `nothing new`.
After an auto verify pass the hook, never you, adds `Closed: row moved to Done <date> — …` and moves the row,
or adds `Paused: done not moved — <reason>`. It moves the row only when this block holds `Mode: auto`, a
numbered decision, `Checks:`, `Memory:`, the `Not done:` auto verify slot with its result, and `Not done:`
naming the merge — no `<...>` left (`docs/claude-md/tracks.md` `### Auto close-out`).
With `/verify (yours)`, your pass goes in the `verify` row below: Result `☑ pass`, Notes `/verify by the user, session <id>, commit <sha>`.

## Auto decisions

Mode: auto
1. <what was decided> — RULE: <the rule>
2. <what was decided> — FACT: <path>:<line> "<quoted text>"
3. <what was decided> — DEBATED: <option> (Advocate 1: <its proposal>; Advocate 2: <its proposal>) ⚠ decided for you — please review
4. <what was decided> — SAFER OPTION: <why> ⚠ decided for you — please review
Checks: tests `<command>` — <result>; reviews <skill — result>; real run `<command>` — printed `<what it printed>` (auto-checked, not /verify)
Memory: <each entry the memory pass wrote, as `file — entry` | nothing new>
Not done: merge (yours); <auto verify: running (T182) | auto verify: <result> | /verify (yours), with [admin] only after the one retry also ended blocked>

-->

## Auto decisions

Mode: auto
1. The page runs `easy-brain next` and the action commands; `next` is parsed into typed rows (rows whose repo is not in a fresh `config.json` or whose id fails `is_ticket` are dropped and counted); each action answers its printed lines, capped at 40 lines / 8 KiB, cleaned, hidden whole on a secret match, never stored; DDR-0014 amends DDR-0012 decision 1 — DEBATED: option A (Advocate 1: A plus typed `next` rows; Advocate 2: B, port `next` to file reads and drop all output; Advocate 3: C-minus, typed `next` rows and `{ok, reason}` from a closed phrase table); the owner's words "ready tickets (easy-brain next)" and "every action runs the installed easy-brain CLI" rule out B, and "parity with Brain Assistant" (`easy-brain/brain-assistant/src/worker.rs:385` `Controlled {`) favours A over C ⚠ decided for you — please review
2. `send` passes the text as one argument after `--` into the named window, never into the brain chat; DDR-0014 amends DDR-0012 amendment rule 2 for `send` only — FACT: docs/ddr/0012-brain-page-files-only.md:69 "2. An argument list, never a shell. Free text goes on standard input, never as an argument, and never into a terminal." (`easy-brain send` has no standard-input form; all three Advocates named the conflict)
3. One route `POST /api/brain/run` with a closed act table — RULE: rust/crates/app/src/brain_routes.rs:16 "It runs with fixed arguments, never a shell"
4. No path of the page or the server starts the brain chat — RULE: the owner's request of 2026-12-19 ("Never auto-start the brain chat"), tasks/TASK_GUIDE_T184.md § Questions Log Q3
5. The real run uses a copy of `~/.easy-brain` under a temp `HOME` and a fake `easy-brain` — RULE: tasks/TASK_GUIDE_T184.md § Questions Log (Q4, the owner's rule of 2026-12-03 "Never run the real easy-brain")
6. The implementer is spawned on `claude-opus-5-5` (C3 row of the model table), not the guide's `claude-fable-5-2` — RULE: PROJECT_SPEC.md § CLI Model Table
7. T186's timer switch reads `unavailable` when the installed easy-brain has no `timer` command — FACT: tasks/TASK_GUIDE_T186.md:46 "FACT: `easy-brain timer --help` on 2026-12-19 printed "error: unrecognized subcommand 'timer'"."
8. AC 5 text changed after registration (`8e68ad66`): the loop reads as stopped after twice `every` but never before 600 s; acknowledged by the Supervisor (review 1 P1-1), the change narrows nothing and follows easy-brain's own written rule — FACT: ~/workspace/pets/hungnguyen111/easy-brain/docs/format.md:188 "`status` reads the loop as stopped when `at` is more than two intervals old: twice `every`, but never less than 600 s"
Checks: tests `cargo test -p easy-personal-core brain` 44 passed, `cargo test -p easy-personal-rs brain_routes` 50 passed, `cargo test --workspace` (implementer) app 599 passed, clippy clean; `npx vitest run src/BrainView.test.jsx` 186 passed, full web 2422 passed, build ok; leak suite 0 hits; reviews: Supervisor code-review 0 P0, 0 P1, 0 P2, 2 P3 (held reason split at the last ` -- `; window buttons 2 by 2 at 1280, the card is 660 px wide), security-review no high-confidence finding (guard on both routes, closed act table, values after `--`, secret check on all printed lines); Supervisor fix: the loop reads as stopped after twice `every` but never before 600 s, as easy-brain `docs/format.md` says (test first, `8e68ad66`); real run (implementer) on a copy of `~/.easy-brain` with a fake `easy-brain`: 32 screenshots in `docs/design/brain-parity/shots/`, ux-evaluate pass at 375 and 1280 (auto-checked, not /verify)
Memory: memory/learnings.md — 2026-12-19 entry (T184): the auto-mode hooks find a task's worktree only from the board row form `worktree` + path + branch in brackets, and the template's Auto decisions heading sits in a comment they strip
Paused: parked — merge gate refusal: "T184 (extended track) has no fresh reviewer record for T184 at 26df592e" twice (after review 1 PASS on e6a6de76 and review 2 PASS on 3410d568); the `SubagentStop` hook wrote no `ReviewerDone` record for either reviewer (memory/event-trace/T184.jsonl holds none) — needs: the owner merges by hand from the main checkout: `git merge --no-ff T184`
Not done: merge (admin: after the auto verify pass); auto verify: pass (session 7b58ba10, commit 0b51b424, log .claude/verify-runs/T184-0b51b424dde2.log); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)

## Review (reviewer, T184, commit e6a6de76, 2026-12-19)

**Verdict: PASS** on the code and the nine Acceptance Criteria as the guide now reads. One P1 process finding (below) needs the Supervisor's acknowledgement; it asks no code change.

| AC | Evidence |
|----|----------|
| 1 `GET /api/brain/next` | `next_runs_easy_brain_next_and_answers_typed_rows` (ready/held/lost/errors, secret title `{hidden:true}`, unregistered row counted in `unread`), `next_with_no_program_says_so_and_a_slow_one_is_killed` (`no_program`, 504, group killed, 403 without token); core `next_gives_typed_rows_…`. Pass |
| 2 argument lists | `each_act_runs_exactly_its_fixed_argument_list`: nine cases, `start --ticket=T9 -- r`, `start -- -r "go -on"`, `send --ticket=T1 -- r "go on"`, `close`, `view`, `recover`, `view --chat`, `view --shell`. Pass |
| 3 checked values | `a_value_that_fails_its_check_is_refused_and_nothing_runs` (16 refusals + 3 `confirmed` forms, fake log empty); mutation of the window check turns it red (Evidence row). Pass |
| 4 answer shape, limits | `the_printed_lines_are_capped_…` (hidden whole on a secret, `ok:false` on exit 2, 40 lines), `a_slow_act_is_killed_at_its_limit_…` (504, printed text dropped, `send` plain limit, `recover` 3x). Pass |
| 5 `last`/`every`/stopped | core `the_loop_gives_its_last_line_capped_and_checked_and_its_interval`, `the_loop_is_stopped_after_two_intervals_but_never_before_600_s_…` (7 boundary rows). Matches easy-brain `docs/format.md:188`. Pass |
| 6 page | vitest 'lists the ready, held and lost…', 'Start asks first…', 'Send text: the confirm step shows the window…', 'Close asks carefully…', 'Recover asks first…', 'View, View chat and Shell…'; shots 1-1 to 1-5b. Pass |
| 7 no chat | vitest 'with no brain chat running…' asserts no `/api/brain/chat` fetch; Rust `an_act_shares_the_one_run_…` rejects `chat`, `chat_detach`, `detach` acts (400); no `chat --detach` in the act table; shot 0-4. Pass |
| 8 empty states | vitest 'empty lists say…'; shots 0-1…0-5 and 1-6 at both widths. Pass |
| 9 docs | DDR-0014 (49 lines), PRD FR-161 and NFR-002 text, `rust/README.md` routes, DDR-0012 status line. Pass |

### Outside the list lines
- `docs/ddr/0012…`, `rust/README.md` (reference for the routes): reason holds.
- `api_tests.rs`: the pin asserted `loop.json` `last` never reaches `GET /api/brain`; AC 5 changes exactly that; repointed, not deleted. Holds.
- `rust/parity/leak_rust.py`: plants `last`, lists routes; adds `brain_last` and the `BRAIN_SAID` labels, allowing printed lines only on the two new answers. Holds.

### Findings
- **P1-1** `tasks/TASK_GUIDE_T184.md` AC 5 was edited after registration (commit `8e68ad66`): "`stopped` uses `every × 2` when `every` is set" became "…but never less than 600 s (easy-brain `docs/format.md`)". The commit message carries no `Outside the list:` line. The change makes the AC match easy-brain's written rule (`format.md:188`), is covered by a test written first, and is named in the final report as a Supervisor fix, so it narrows nothing; but a changed Acceptance Criterion is a P1 by the review rules. Action: the Supervisor acknowledges it (or the owner signs it off). No code change.
- **P2** none.
- **P3-1** `web/src/BrainView.jsx` `Windows` (`const named = windows.map(...)`, near line 1363) shadows the module-level helper `named(...parts)` declared above `Tickets`. Works today; a later edit inside `Windows` that calls the helper would call an array. Rename the local.
- **P3-2** `web/src/BrainView.jsx` `LoopNow`: says "the loop runs as code" for any fresh loop with no chat running. A chat stopped less than `every × 2` ago leaves `loop.json` fresh, so for up to ten minutes the sentence names a timer that may not exist. T186's timer read can replace the guess.
- **P3-3** `rust/crates/core/src/brain.rs` `next_rows`: a held row's `why` is split at the last ` -- `; a `why` that itself holds ` -- ` loses its head to the title. Shown text stays secret-checked; only the split is off. The Supervisor already listed it.
- **P3-4** the `send` row of `each_act_runs_exactly_its_fixed_argument_list` sends `"a\nb"` and reads the log one line per argument, so "one argument" is inferred from `a`, `b` on two lines, not asserted as one. Weak oracle, no defect seen; a fake that logs `$#` would pin it.
- **P3-5** `user-steps.md` section 1 step 2 writes `--ticket T12`, the code runs `--ticket=T12` (the guide's form). Doc wording only.

### Checked and found sound
Process group and kill on the limit for both new routes; `Kept` reads non-blocking and `rest()` is bounded to 64 reads, so a terminal that inherits the pipe cannot hold the call; `drop(command)` closes the parent's write ends; `act` holds the one-run lock across the checks and the run; every value goes after `--` or in `--ticket=<id>` (a repo named `-r` is tested); `confirmed` must be the boolean `true`; unknown fields 400; secret check covers titles, why, error lines, printed lines and `last`; nothing is stored. No path starts the brain chat. `view --shell` and `send` are owner-asked acts behind the guard, the token and a confirm step.

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/app/src/brain_routes.rs` (tests: `next_runs_easy_brain_next_and_answers_typed_rows` AC1, `each_act_runs_exactly_its_fixed_argument_list` AC2, `a_value_that_fails_its_check_is_refused_and_nothing_runs` AC3, `the_printed_lines_are_capped_and_hidden_whole_on_a_secret_and_a_failure_is_ok_false` + `a_slow_act_is_killed_at_its_limit_and_what_it_printed_is_dropped` AC4, `an_act_shares_the_one_run_needs_a_program_and_never_starts_the_chat` AC7 server side); `rust/crates/core/src/brain.rs` (`the_loop_gives_its_last_line_capped_and_checked_and_its_interval`, `the_loop_is_stopped_after_two_intervals_but_never_before_600_s_as_easy_brain_reads_it` AC5, `next_*`, `printed_lines_*`); `web/src/BrainView.test.jsx` (AC6-8: 'lists the ready, held and lost tickets…', 'Start asks first…', 'Send text: the confirm step shows the window and the whole text', 'Close asks carefully…', 'Recover asks first…', 'with no brain chat running… no control starts the chat', 'empty lists say what is empty…'); AC9 by reading `docs/ddr/0014-…md`, `PRD.md` FR-161, NFR-002 |
| Verification command run | ☑ pass | Reviewer rerun in `wt-T184` at `e6a6de76`: `cargo test -p easy-personal-rs brain_routes` → `test result: ok. 50 passed; 0 failed` (EXIT 0); `cargo test -p easy-personal-core brain` → `test result: ok. 44 passed; 0 failed` (EXIT 0); `cargo clippy --workspace --all-targets -- -D warnings` → EXIT 0, no warning; `npx vitest run src/BrainView.test.jsx` → `Test Files 1 passed (1)  Tests 186 passed (186)`; `npm run build` → `✓ built in 234ms`, EXIT 0 |
| Negative cases hold | ☑ pass | Mutation in a scratch copy (`git archive e6a6de76 rust` under the reviewer's scratchpad, never in the worktree): `brain_routes.rs` `if window {` → `if false && window {` (the window-in-checkpoint check of `act`, one changed line). `a_value_that_fails_its_check_is_refused_and_nothing_runs` went red: `assertion left == right failed: {"act":"send",…"ticket":"T9"} {"cut":false,…"lines":["ran"],"ok":true}  left: 200  right: 409`. The test kills the mutant; the other refusals in that table (unregistered repo, `../x`, `-x`, over-long text, unknown field/act, `confirmed` not true, 403 with no token, unreadable `config.json` 503) are asserted with the fake's log empty |
| verify | ☑ pass | auto-run by hook, session 2e0ccff7-b262-4b36-b152-a995117ebadd, commit e26c8b88f489ffac236d7e5442bcc64bb0dae9c9, log .claude/verify-runs/T184-e26c8b88f489.log — pass; done not moved: Gate 6: the `UI: Visual regression` row has no evidence |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Read in full: the diffs of `brain_routes.rs` (run_for, `Kept`, `Act`, `next`, `act`, routes), `core/src/brain.rs`, `api.rs` registration, `leak_rust.py`, `BrainView.jsx`, `api.js`, `brain.css`, tests, DDR/PRD/README lines. Not read line by line: the 38 PNGs (7 viewed), the other 3 old routes (`state`, `request`, `answer`, `chat`, `window`) beyond the `run_for` signature change their tests still pass through (50 brain_routes tests green) |
| Full smoke suite still green (no regression) | ☑ pass | Reviewer ran the brain-scoped suites above plus clippy on the whole workspace with `--all-targets` (clean). Not rerun: the whole `cargo test --workspace` (599 app tests) and `rust/parity/leak_rust.py`, which the Supervisor's report states as green (app 599 passed; leak 0 hits) — reported, not reproduced by the reviewer |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☐ N/A | [`overall` and `change_risk` as the tool returned them, the scope, the ref, and the absolute path of the verifier report after a literal `report:` label — e.g. "overall 86 (>= 80), change_risk pass, scope changes, ref `main...HEAD`, report: `/home/me/.easy-verifier-reports/kit/score_changes_20261028T0530Z.html`". The gate reads the path that follows `report:` and nothing else, so with no label, or a path that is absent, the row is unscored — write ☑ N/A instead. ☑ N/A with a reason when neither companion tool was run: the merge gate blocks on ☑ fail only, never on an absent or N/A row] |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | Viewed `docs/design/brain-parity/shots/T184-1-1-ready-tickets-1280.png` (Ready tickets table with Start, Held, Lost + Recover, Read again, then Last report: order header → Needs me → Ready tickets → report holds), `T184-1-3b-send-confirm-1280.png` (confirm names window `easy-brain` and shows the whole text), `T184-1-5a-view-chat-refused-1280.png` ("easy-brain did not do it: error: no brain chat runs" under the control; window rows with Stop/Send text/View/Close), `T184-0-4-no-chat-loop-as-code-1280.png` ("No brain chat runs — the loop runs as code. Last loop turn 3 min ago … : LAST", Start chat not pressed), `T184-1-6-empty-375.png` ("No ticket is ready. … `easy-brain repo add FOLDER`"). Existing cards unchanged |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | CSS audit of the `brain.css` diff (24 lines): only `var(--space-*)`, `var(--fs-note)`, `var(--color-muted)`, `var(--font-sans)`; no hex or rgb value added; classes `.card`, `.muted`, `.footnote`, `.plan`, `.chip`, `.actions` reused. Screenshots show the same fonts and button style as the existing cards |
| **UI: Responsiveness at target viewports** | ☑ pass | 375 and 1280 (the guide marks 768 N/A). `T184-1-1-ready-tickets-375.png`: rows stack as label/value, Start buttons 44 px, no horizontal scroll; `T184-1-3b-send-confirm-375.png`: confirm, Open in a terminal and window rows wrap, no overflow; `T184-1-6-empty-375.png` fits. 1280: window actions two by two inside the 660 px card, buttons never break a word. Note (P3-3): at 375 the shot's heading sits under the sticky bar, a scroll position of the capture, not a layout fault |

---

## Demonstration

> Anchors what this task delivered to an observable before/after pair. BEFORE has no `N/A` path:
> if the task changes executable code, BEFORE is a pasted, timestamped terminal capture taken
> **before any implementation commit exists**; if it does not (docs, templates, skill-instruction
> text), BEFORE is the **verbatim prior content** of what changed — a quoted excerpt, not a command.

**BEFORE**: captured 2026-12-19T04:53:54Z by the implementer on the unchanged branch `T184` (49bbacb4), app built from it, started by
`/tmp/claude-1000/s/655921467551/scratchpad/T184rig/start.sh` with `HOME` = a temp folder holding a copy of `~/.easy-brain` and
`PATH=<rig>/bin:/usr/bin:/bin` (a fake `easy-brain` that logs its arguments):

```
2026-12-19T04:53:54Z
GET http://127.0.0.1:38201/api/brain/next
404
POST http://127.0.0.1:38201/api/brain/run
 404
fake log:
(empty: the fake never ran)
```

Today's Brain tab (no Ready tickets card, windows have only Stop/Start, no Open in a terminal):
`docs/design/brain-parity/shots/T184-before-1280.png`, `docs/design/brain-parity/shots/T184-before-375.png`.

**AFTER**: same rig and script (`after.sh` = `before.sh` printing the `next` body), branch `T184`, 2026-12-19T05:27:18Z:

```
GET http://127.0.0.1:37213/api/brain/next
{"cut":false,"errors":[],"held":[{"id":"T903","repo":"easy-note-mcp","title":"Sync notes","why":"stopped by the owner; `easy-brain resume easy-note-mcp --ticket T903` goes on with it"},{"id":"T40","repo":"easy-memory-mcp","title":"Prune old notes","why":"waits: T39 is In Progress"}],"lost":[{"id":"T174","repo":"easy-personal-mcp","title":"Live panel polish"}],"ready":[{"id":"T185","priority":1,"repo":"easy-personal-mcp","title":"Brain records: memory, decisions, learned"},{"id":"T090","priority":2,"repo":"easy-brain","title":"Loop runs as code: timer"},{"id":"T12","priority":null,"repo":"idea-… 200
POST http://127.0.0.1:37213/api/brain/run
{"cut":false,"hidden":false,"lines":["reopened easy-personal-mcp/T174 (fake)"],"ok":true} 200
fake log:
[next]
[recover]
```

Step shots: `docs/design/brain-parity/shots/T184-0-*-{1280,375}.png` (section 0) and `T184-1-*-{1280,375}.png` (section 1).

**DELTA**: [one sentence — what a user can now do that they could not before]

**WITNESS**: [who ran it and when — derived from `memory/event-trace/Txxx.jsonl`, never the
implementing agent alone]

## Review 2 (reviewer, T184, commit 3410d568, 2026-12-19)

**Verdict: PASS.** No code changed since review 1; the report and verify row are in the form the close-out reads. Three P3 notes, no change asked.

- Scope: `git diff --stat e6a6de76 3410d568` shows one file, `tasks/TASK_REVIEW_T184.md` (49 insertions, 14 deletions). No other file changed, so review 1's code verdict and the nine AC table stand.
- `## Auto decisions` (outside the template comment): `Mode: auto`, eight numbered decisions, `Checks:`, `Memory:` and `Not done:` (merge named, auto verify slot written with its result) are all present; no `<...>` is left outside the comment. Citations re-read: 2 `docs/ddr/0012-brain-page-files-only.md:69` quote matches; 3 `rust/crates/app/src/brain_routes.rs:16` matches; 1 `easy-brain/brain-assistant/src/worker.rs:385` `Controlled {` matches; 7 `tasks/TASK_GUIDE_T186.md:46` matches; 8 `easy-brain/docs/format.md:188` matches; 6 `PROJECT_SPEC.md § CLI Model Table` exists and gives `claude-opus-5-5` at C3, while the guide header names `claude-fable-5-2`, as the decision says; 4 and 5 point at the guide's `## Questions Log` (Q3, Q4), which exists. Decision 1 is DEBATED with three named Advocates and the flag; it matches the guide's Q1 row.
- Verify row (Evidence): well formed, `☑ pass`, "auto-run by hook", session 2e0ccff7-b262-4b36-b152-a995117ebadd, 40-character commit, log path. The log `.claude/verify-runs/T184-e26c8b88f489.log` exists and ends `verdict: pass`.
- Reruns on 3410d568: `npm test -- src/BrainView.test.jsx` from `web/`: `Test Files 1 passed (1)  Tests 186 passed (186)`. `python3 ../scripts/agent_ws.py run -- cargo test -p easy-personal-rs brain_routes` from `rust/`: EXIT 0, `test result: ok. 50 passed; 0 failed`.

### Findings
- **P3-1** The verify row names commit `e26c8b88` (session 2e0ccff7), not `0b51b424` as the commit message of 3410d568 and the `Not done:` slot do (session 7b58ba10, log `T184-0b51b424dde2.log`, also `verdict: pass`). Both runs passed; the two records name two commits. The row's tail "done not moved: Gate 6: the `UI: Visual regression` row has no evidence" is out of date, the UI rows now hold evidence. The hook's next run should replace it; nothing to edit by hand.
- **P3-2** Both verify logs sit untracked in the main checkout's `.claude/verify-runs/`, not on branch `T184`; the paths in the report resolve only there.
- **P3-3** Decision 2 is labelled FACT, but it amends a written rule (DDR-0012 rule 2 for `send`); the quote proves the conflict, not the choice. It stands under the Q1 debate and DDR-0014, so no relabel is needed; a reader may still expect the flag.
- Carried over: review 1 P3-1 to P3-5 stay open; P1-1 is acknowledged in the report (decision 8). `Not done:` still reads `readiness incomplete: PROJECT_SPEC.md has no ## Readiness section (yours)`, which is the owner's item, not this task's.
