# TASK_REVIEW — T160: Readable text from `warnings`, `improvement_plan` and `save_report`, and readable saved reports

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT`, a temp `EASY_PERSONAL_HOME` and `PATH=/usr/bin:/bin` (T158). Never run the installed
> `easy-brain`. Leave the owner's running app alone. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T160.md`. "Supervisor notes", BEFORE and the ux-evaluate table are by the Supervisor; the
> rest is filled by the reviewer (fresh context).

---

## Auto decisions

Mode: auto
Session tag [admin], owner 2026-12-05.
1. Started before the hold of the guide ("not before 2026-12-06 about 12:00"): the owner chose "Start now" on 2026-12-05 14:19.
2. The prompt words changed in all four prompt goldens (`golden/` and `golden-rich/`, `__all` and `__scoped`), not only the two the guide names: the two in `golden-rich/` hold the same text and the same test reads them.
3. "One short line for the rules that did not fire" is "The other rules that were checked did not fire." with no count: the MCP answer has no list of the rules that were measured and did not fire (`checked` is off for MCP), and a count would be made up.
4. The measured line of a block is the hit's `summary` sentence, already worded by the rule in its own unit (percent, tokens), so AC 5 needs no new number format.
5. In the plan the numbered steps stand under "Fix:" (they are the fix line, split); a hit with no steps shows `Fix: <fix>`. The fix line is not shown twice.
6. `workspaces_parity::edge_store_python_values` fails in this worktree and is left as is: memory "edge_store test fails only in hidden-folder worktrees" (passes on `main`); the diff touches no workspace code.
7. The pre_bash gate refused one long command (env wrapper and `$(…)`) of the UX step; the Supervisor stopped and the owner answered Q25: plain separate commands. So it was done.

Checks (Supervisor, tree of `9ae97f9d`): `cargo fmt --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean;
`cargo test --workspace --no-fail-fast` 1595 passed in the passing binaries, 1 failed (note 6); `npm test` 57 files, 2170 passed.
Memory: `memory/learnings.md` — 2026-12-05, a readable MCP text block; a long test word that looks like a secret (T160)
Supervisor's own Stage 4 skills (2026-12-05, same commit): `code-review` — P0/P1 none; P2: `rust/README.md:179` says the three tools' results equal the Python goldens (true of `structuredContent` only now) and `rust/README.md:600` calls the prompt "Python's prompt text" (it has one more sentence since T160); lane check `C2, 13 files, 564 lines, EXCEEDS (lines 564 > 500)`, warn only, most lines are tests. `security-review` — no finding.
Not done: merge (admin: after the auto verify pass); auto verify: not run yet; push (not asked); the two README lines above and the reviewer's four P3 notes are left as they are (docs and test notes, no code fault), so the reviewed code is the merged code.

---
Paused: auto-mode check failed — tasks/TASK_REVIEW_T160.md has no `## Auto decisions` section starting with `Mode: auto` [report 7d41c61e7676]
Paused: auto-mode check failed — no test run in memory/event-trace/T160.jsonl — write /home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID with the task ID (minimal-track step 1): `mkdir -p /home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp/.claude/hooks/.state/active_task.d && printf '%s\n%s\n' "T160" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > /home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID`, then rerun the task's tests so the trace records them under the task, then stop; extended track, but the trace has no `code-review` Skill call (Stage 4 runs in auto mode); Risk Medium, but the trace has no `security-review` Skill call [report e29e4ae21f33]
Paused: done not moved — Gate 5: no test run in memory/event-trace/T160.jsonl; report incomplete: Checks:; report incomplete: auto verify slot

## Demonstration

**BEFORE** (the new tests before the implementation, 2026-12-05):

```
cargo test -p easy-personal-core --lib readable        -> 10 failed (the builders were stubs returning "")
cargo test -p easy-personal-rs --bin easy-personal-rs mcp::tests
                                                       -> 8 failed (text block still the JSON on one line)
cargo test -p easy-personal-rs --test save_report      -> 1 failed (text block still JSON)
after the four prompt goldens changed                  -> the_investigate_prompt_equals_the_two_goldens... FAILED
npx vitest run src/WarningsPlanView.test.jsx -t T160   -> 1 failed: no `overflow-wrap: anywhere;` in .report-summary
```

Real stdio call (temp `HOME`, copy of `parity/store-rich/store-v11.sqlite`, `PATH=/usr/bin:/bin`), text block of each answer:

```
=== warnings  (structured keys: abstained, as_of_utc, hits)
Warnings, checked 2026-12-05 07:36 UTC

No rule fired.
Not checked (6): Low cache reuse (no prompt tokens in the window); One project uses most of your
tokens (fewer than two projects with tokens in the window); ...
=== improvement_plan {"workspace":"acme"}  (structured keys: groups)
Improvement plan
Scope: workspace acme

Nothing to fix: no rule fired.
=== save_report  (structured keys: id, saved_utc)
Report 3 saved at 2026-12-05 07:36 UTC.
=== warnings {"workspace":"nope"}
Error executing tool warnings: unknown workspace
stderr: (empty)
```

A fired example (frozen clock, default golden) is the exact text in `rust/crates/core/src/readable.rs`
`warnings_of_the_default_golden_read_as_plain_text`.

---

## ux-evaluate (Supervisor, Stage 3)

Saved report 4 made over MCP on the temp home: a summary with a 110-character path, a fix of two lines, a fix with a long path.
`serve --no-ingest --static-dir ../src/easy_personal/dashboard/static` on the temp home; Chrome driven over the DevTools
protocol (`/tmp/claude-1000/s/220472786451/scratchpad/t160-shots/shoot.mjs`): Warnings & plan, open the newest report.
Measured: 375 → page scrollWidth 375 = innerWidth, no element of the opened report wider than its box, fix `white-space: pre-wrap`,
body 16px; 1280 → no element wider than its box. The guide has no `### 4. UX Acceptance Criteria` rows: no UX criteria — baseline checks plus Success Criterion 6.

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| SC6 | owner's words (T160) | opened report | 375 / 1280 | pass | t160-shots/report-375.png, report-1280.png | "Keep the start of your prompts the same." and "Avoid editing CLAUDE.md mid-session." on two lines; both long paths wrap inside the card at 375; nothing runs off |
| B-a | baseline | opened report | 375 / 1280 | pass | same | the row toggle of the open report is in view; the page's Copy action sits above it as before |
| B-b | baseline | opened report | 375 / 1280 | pass | same | Summary, Fixes, "Nothing fired then", Other rules in one order |
| B-c | baseline | opened report | 375 / 1280 | pass | same | fixes keep the list indent; wrapped lines start under the text |
| B-d | baseline | opened report | 375 | not checked: tap_probe works on a static page; the diff changes no control | report-375.png | — |
| B-e | baseline | opened report | 375 / 1280 | pass | same | 16px body, light text on the dark card |
| B-f | baseline | — | — | pass | — | the diff adds no state; empty/error states unchanged (existing tests) |
| B-g | baseline | open a report | 375 / 1280 | pass | same | the report opens under its row, the arrow turns |
| B-h | baseline | opened report | 375 | pass | report-375.png | scrollWidth 375; the top chip row is its own scroller (older, not this diff) |
| B-i | baseline | opened report | 375 / 1280 | pass | same | same chips and accent as before |

ux-evaluate: 9 pass, 0 fail, 1 not checked, 0 not checkable. Overall: not pass (B-d not checked; no control changed by the diff).

---

## Evidence

Reviewer run (fresh context, tree of `b2320198`, worktree `~/.easy-brain/worktrees/easy-personal-mcp/T160`, 2026-12-05), each command plain and alone.

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/core/src/readable.rs` (tests, 10: AC 1, 2, 4, 5, edge cases), `rust/crates/app/src/mcp.rs` `mcp::tests::the_text_block_of_warnings_and_plan_is_the_readable_text_of_the_body` (AC 1, 2, 6), `rust/crates/app/tests/mcp.rs` (`plain_text`; AC 1, 2, 4, 5, empty plan), `rust/crates/app/tests/save_report.rs` `a_call_stores_the_report_and_both_dashboards_routes_show_it` (AC 3, `structuredContent`), `rust/crates/app/tests/mcp_http.rs` (AC 10), `the_investigate_prompt_equals_the_two_goldens_and_quotes_the_scope_like_json_dumps` (AC 8), `web/src/WarningsPlanView.test.jsx` `T160: readable saved report` (AC 9). Map in "Criteria" below. |
| Verification command run | ☑ pass (one known failure) | `cargo fmt --check` -> exit 0, no output. `cargo clippy --workspace --all-targets -- -D warnings` -> `Finished dev profile ... in 0.31s`, no warning. `cargo test --workspace --no-fail-fast` -> exit 101; 101 `test result` lines; summed: 1603 passed, 1 failed, 30 ignored; the one failure `test edge_store_python_values ... FAILED` (`crates/core/tests/workspaces_parity.rs:795`, `test result: FAILED. 8 passed; 1 failed`), the known hidden-folder worktree case (the left side holds paths under `/home/hungnguyenhuu/.easy-brain/wor...`); no other test failed. `npm test` (from `web/`) -> exit 0, `Test Files  57 passed (57)`, `Tests  2170 passed (2170)`. |
| Negative cases hold | ☑ pass | Errors: unknown workspace / account texts asserted unchanged (`mcp.rs` tests 1202-1262, `tests/mcp.rs` 680-695, 1038: `"unknown workspace"`, `"unknown account; valid labels: ..."`); `save_report` refusals `Error executing tool save_report: summary: looks like a secret ...` asserted unchanged (`tests/save_report.rs` 406-434, diff touches none of them). The error path returns by `?` before any text is built (`mcp.rs` arm of `warnings` / `improvement_plan`). Empty store: `Nothing to fix: no rule fired.` and `No rule fired.` asserted. Hit with no steps, causes or why; abstained rule with no reason; non-ASCII width; lone long word: unit tests in `readable.rs`. |
| verify | ☑ pass | auto-run by hook, session 54c28eb8-1a96-4c52-bafd-850978cf458a, commit 094faafb36532a1bd311d5fe9155050b8c7d230d, log .claude/verify-runs/T160-094faafb3653.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T160.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Read: the three `run_tool` arms and `readable_result` in `rust/crates/app/src/mcp.rs`, all of `rust/crates/core/src/readable.rs`, the prompt constants and the four goldens (only the one new sentence differs), the test diffs, `web/src/app.css`, `SavedReports.jsx` (the only user of `report-fixes`), PRD FR-158. `git diff --name-only` shows no hook, `.claude`, `writer.rs`, `api__*` or `mcp__warnings__all` / `mcp__improvement_plan__all` golden touched. |
| Full smoke suite still green (no regression) | ☑ pass | Same runs as "Verification command": only `edge_store_python_values` fails (known); the `mcp`, `mcp_http`, `save_report`, `agent_run` and web tests are green. |
| **Companion score (easy-verifier)** | ☒ N/A | Not asked for this task. |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | Looked at the Supervisor's `report-375.png` and `report-1280.png`: two-line fix on two lines, long paths wrap inside the card, nothing runs off (verdict below, "UI judgement"). |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | Diff adds only `white-space` and `overflow-wrap`; no colour, size or token (`web/src/app.css` 400, 403). |
| **UI: Responsiveness at target viewports** | ☑ pass | 375 px: no horizontal overflow in the screenshot; 1280 px: unchanged layout. Not rebuilt by me. |

---

## Demonstration (reviewer: AFTER, DELTA, WITNESS)

**AFTER** (reviewer, tree of `b2320198`):

```
cargo test --workspace --no-fail-fast   -> 1603 passed, 1 failed (edge_store_python_values, known), 30 ignored
  readable::tests::*                     -> 10 ok (warnings default + rich golden, no hit, no steps, plan, empty plan, fix only, saved, wrap)
  mcp::tests::the_text_block_of_warnings_and_plan_is_the_readable_text_of_the_body -> ok
  the_investigate_prompt_equals_the_two_goldens_and_quotes_the_scope_like_json_dumps -> ok
  a_call_stores_the_report_and_both_dashboards_routes_show_it -> ok
npm test                                 -> 57 files, 2170 passed
```

**DELTA** (what changed for a person, from the code and the goldens):

- `warnings`, `improvement_plan`, `save_report`: `content[0].text` was `body.to_string()` (one JSON line), now plain text from
  `readable.rs`; `structuredContent` is the same `body` value (the golden check in `mcp::tests` stays `assert_eq!(body(&result), golden)`).
  `outputSchema`, tool descriptions and the HTTP API are not in the diff.
- `investigate` prompt step 7 gains one sentence (summary in short paragraphs of about 80 characters, one or two sentences per fix); the 2,000-character
  limit and the rule against keys, tokens and message text are word for word as before (golden diff of the four files is that one sentence).
- Saved reports card: `.report-summary` gains `overflow-wrap: anywhere`; `ol.report-fixes li` gains `white-space: pre-wrap; overflow-wrap: anywhere`.

**WITNESS** (the answer a person reads, from the exact-text unit test `readable::tests::warnings_of_the_default_golden_read_as_plain_text`, run green):

```
Warnings, checked 2026-01-20 00:00 UTC

1 rule fired.

1. Some Claude Code records are unreadable
   Measured: 25% of records from Claude Code 2.1.302 could not be read; target 2% or less, last 7
   days
   Why: Records the parser cannot read are left out of every number you see, so the totals are too
   low.
   Causes:
   - another-unknown-type records from Claude Code 2.1.302: 1 could not be read
   ...
   Steps:
   1. Most unreadable records are another-unknown-type records from Claude Code 2.1.302 (1 records).
   ...
The other rules that were checked did not fire.
Not checked (5): Low cache reuse (less than 7 days of stored history); ...
```

I started no app and ran no MCP call myself; the real stdio call is the Supervisor's BEFORE/real-call block above and the auto verify run's.

---

## Independent review

### UI judgement (ux-evaluate table above)

Agree. I opened `report-375.png` and `report-1280.png`: the two-line fix shows on two lines, both long paths wrap inside the card at 375 px,
the page does not scroll sideways, the list marker and indent are kept at both widths. B-d "not checked" is fair: the diff adds no control.
The "Overall: not pass" line is only that single not-checked row; I would not hold the task for it.

### Findings (P0-P3)

P0: none. P1: none. P2: none.

- **P3** `rust/README.md:600` (confidence 80): says the `investigate` prompt is "Python's prompt text (equal to the goldens ...)". Since this diff, step 7 of the Rust text and the four goldens carry one more sentence than `src/easy_personal/surfaces/mcp.py:28`, so the line is now not exact. The code comment at `rust/crates/app/src/mcp.rs:85-86` says so; the README does not. Doc only.
- **P3** `web/src/WarningsPlanView.test.jsx:464-473` (confidence 90): the first new test (line breaks in `textContent`) would pass on `main` too: jsdom text keeps `\n` with or without CSS. Only the second test (CSS text, line 475 on) is red before, as the BEFORE block shows. The rendering proof is the screenshots, not a test. Not a defect, but "red today" in Success Criterion 6 holds for one of the two tests.
- **P3** `web/src/WarningsPlanView.test.jsx:477-479` (confidence 70): the CSS test reads `src/app.css` by `process.cwd()` and finds `\n<selector> {` by string; it breaks if vitest runs from another folder or the rule is reformatted. Low impact: it fails loudly, not silently.
- **P3** `rust/crates/core/src/readable.rs:85` (confidence 60): in a line that needs wrapping, `split(' ').filter(non-empty)` joins words with one space, so a run of spaces inside a long line is collapsed. The rule texts have none today; no effect found.

Checked and fine: AC 4 lines (`wrap` keeps the hanging indent after `- ` and `N. `, counts characters; a lone long word gets its own line); `readable.rs` `time()` guards `is_char_boundary(16)` so non-ASCII text cannot panic; `block` leaves out an empty `why`, `summary`, `causes`, `steps`; `fix` is shown only when no steps (no double line); text comes from the same `body` value as `structuredContent`, so the numbers cannot differ. `is_error` stays `Some(false)` (`CallToolResult::success`), as `body()` in the tests asserts.

### Security leads

None confirmed. The text block carries (a) fixed words, (b) the hit and abstain fields that `structuredContent` already carries, (c) `Scope: workspace X, account Y` and (d) the report id and save time.

1. Scope names echoed in the heading (`readable.rs:159-173`, called from `mcp.rs` with the caller's own `workspace` / `account`): **rejected**. The arguments come from the same caller and an unknown one is refused first with a fixed text that does not echo the value (`scope.rs:105`, `:148`; the `?` on `with_store` runs before the text is built), so only an existing workspace or account label is echoed. Nothing new reaches the caller.
2. Causes, reasons, project or model names in the text: **rejected**. They are the `causes[].text` and `abstained[].reason` of the body already returned in `structuredContent` and on `/api/warnings`; no new data class and no path or key field is read (the code reads only `title`, `summary`, `why`, `causes[].text`, `steps`, `fix`, `reason`, `priority`, `as_of_utc`).
3. `save_report` text: **rejected**. It holds only `saved.id` and `saved.saved_utc`; the stored summary and fixes are not echoed, so a refused or accepted secret cannot come back through the text. Refusal texts (`looks like a secret ...`) are unchanged and asserted at `tests/save_report.rs:406-434`.
4. Error texts unchanged: **confirmed unchanged** (tests listed in Evidence, "Negative cases").
5. Prompt text (`SAVE_REPORT_STEP`): **rejected** as a lead: it adds a style request and keeps "Do not put keys, tokens or message text in it; the tool refuses them"; the guardrail is the server-side refusal, not the prompt.
6. Control characters in a caller's scope argument: **note, not a finding**: a name with a newline would add a line to the caller's own answer; it needs an existing workspace of that name, so it is the owner's own data.

### Criteria (AC -> test)

| AC | Test or evidence |
|----|------------------|
| 1 warnings text | `readable::tests::warnings_of_the_default_golden_read_as_plain_text` (exact text), `warnings_of_the_rich_golden_are_readable_and_name_every_hit`, `no_hit_and_a_scope_and_an_abstained_rule_with_no_reason`; `tests/mcp.rs` `warnings_and_plan_answer_over_the_fixture_store_...` (`starts_with("Warnings, checked ")`) |
| 2 plan text, empty plan | `the_plan_of_the_default_golden_reads_as_plain_text`, `the_rich_plan_has_one_heading_per_priority_in_order`, `a_plan_with_no_group_says_nothing_to_fix`, `a_hit_with_only_a_fix_line_shows_it`; `tests/mcp.rs` `a_store_with_no_events_gives_an_empty_hits_and_groups_list` (exact empty-plan text) |
| 3 save_report line | `readable::tests::saved_is_one_plain_line`; `tests/save_report.rs:310-316` (exact text `Report 3 saved at YYYY-MM-DD HH:MM UTC.\n`) |
| 4 no line over 100 | `assert_readable` in `readable.rs` tests; `body()` in `mcp.rs` tests; `plain_text()` in `tests/mcp.rs`; `wrap_breaks_at_a_space_...` |
| 5 no JSON, readable numbers | same helpers (`{`, `":`, `\n`, `"rule_id"` absent); numbers come from the rule's own `summary` (percent, thousands in the rich golden: `155,000 tokens`, `93.8%`). No test has a `$` amount: no shipped hit in the goldens has one (not checked for the cost rule) |
| 6 structuredContent and outputSchema unchanged | `mcp::tests::the_text_block_of_..._is_the_readable_text_of_the_body` (`assert_eq!(body(&result), golden)`); the two goldens and `outputSchema` are not in `git diff --name-only`; the older `check_goldens` tests stay green |
| 7 errors unchanged | tests listed under "Negative cases" above, unchanged lines |
| 8 prompt | `the_investigate_prompt_equals_the_two_goldens_...` with the four goldens changed by one sentence; limit and secret rule kept; `agent_run` sends the same constant (it is green) |
| 9 card keeps line breaks, wraps | `WarningsPlanView.test.jsx` `T160: readable saved report` (CSS text) + screenshots at 375 and 1280 |
| 10 stdio = HTTP | `tests/mcp_http.rs` (`unclocked` blanks the time in both the JSON and the new text, then equal) |

### Not checked

- I ran no real MCP call and started no app (auto verify run, Success Criterion 8). The real-call output in "Demonstration" BEFORE is the Supervisor's.
- No test of the red-before state on `main` by me: I trust the Supervisor's BEFORE block (cargo/vitest counts there).
- A `$` money amount in a hit's `summary` (no shipped rule in the goldens has one) and a 1,000+ count other than `155,000`.
- Real rendering in a browser: I judged the two existing screenshots only; I did not rebuild them.
- `tasks/TASK_REVIEW_T160.md` and `memory/learnings.md` showed uncommitted edits made by the Supervisor in this worktree while I worked (the "Supervisor notes" heading renamed "Auto decisions"; a learning added). I kept them as they were and did not review `memory/learnings.md`.
