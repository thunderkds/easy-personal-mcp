# TASK_REVIEW — T160: Readable text from `warnings`, `improvement_plan` and `save_report`, and readable saved reports

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT`, a temp `EASY_PERSONAL_HOME` and `PATH=/usr/bin:/bin` (T158). Never run the installed
> `easy-brain`. Leave the owner's running app alone. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T160.md`. "Supervisor notes", BEFORE and the ux-evaluate table are by the Supervisor; the
> rest is filled by the reviewer (fresh context).

---

## Supervisor notes

Mode: admin (owner's tag, 2026-12-05)
1. Started before the hold of the guide ("not before 2026-12-06 about 12:00"): the owner chose "Start now" on 2026-12-05 14:19.
2. The prompt words changed in all four prompt goldens (`golden/` and `golden-rich/`, `__all` and `__scoped`), not only the two the guide names: the two in `golden-rich/` hold the same text and the same test reads them.
3. "One short line for the rules that did not fire" is "The other rules that were checked did not fire." with no count: the MCP answer has no list of the rules that were measured and did not fire (`checked` is off for MCP), and a count would be made up.
4. The measured line of a block is the hit's `summary` sentence, already worded by the rule in its own unit (percent, tokens), so AC 5 needs no new number format.
5. In the plan the numbered steps stand under "Fix:" (they are the fix line, split); a hit with no steps shows `Fix: <fix>`. The fix line is not shown twice.
6. `workspaces_parity::edge_store_python_values` fails in this worktree and is left as is: memory "edge_store test fails only in hidden-folder worktrees" (passes on `main`); the diff touches no workspace code.
7. The pre_bash gate refused one long command (env wrapper and `$(…)`) of the UX step; the Supervisor stopped and the owner answered Q25: plain separate commands. So it was done.

Checks (Supervisor, tree of `9ae97f9d`): `cargo fmt --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean;
`cargo test --workspace --no-fail-fast` 1595 passed in the passing binaries, 1 failed (note 6); `npm test` 57 files, 2170 passed.

---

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

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☐ pass / ☐ fail | |
| Verification command run | ☐ pass / ☐ fail | |
| Negative cases hold | ☐ pass / ☐ fail | |
| verify | ☐ pass | |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☐ pass / ☐ fail | |
| Full smoke suite still green (no regression) | ☐ pass / ☐ fail | |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Visual regression (diff or verdict pasted)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Responsiveness at target viewports** | ☐ pass / ☐ fail / ☐ N/A | |

---

## Independent review

(filled by the reviewer)
