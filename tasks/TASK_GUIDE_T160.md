# TASK_GUIDE — T160: Readable text from `warnings`, `improvement_plan` and `save_report`, and readable saved reports
**Date**: 2026-12-05
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/backend.md`, `agents/frontend.md` (the saved report card only)

> Track: extended, because a guide exists. Risk Medium: it changes what three MCP tools answer (an API contract) and the `investigate` prompt, in 3 or more files.

> **Held**: written 2026-12-05. Do not start before 2026-12-06 about 12:00 (the owner's weekly limit). Start only when the owner or the brain types the tag for T160.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, your `agents/` role file, `rust/crates/app/src/mcp.rs` (`run_tool`, `INVESTIGATE_PROMPT`, `SAVE_REPORT_STEP`), `rust/crates/core/src/plan.rs`, `rust/crates/core/src/rules.rs` (the shape of a hit) and `web/src/SavedReports.jsx`. Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-05: "for the report from the warning and plan, let make the format should be the readable for human, not the machine with long line like the current for easy-personal project".

**Restated intent**:
> When a person reads what `warnings`, `improvement_plan` or `save_report` give back, or reads a saved investigate report, they see short lines, headings and plain words. They never see one long line of JSON.

**Why it looks like that today** (code read on 2026-12-05, `main` at `bc2fd1a7`, not by a run): every tool answer is `CallToolResult::structured(body)` (rmcp 3.12). That puts the same JSON twice: once in `structuredContent`, and once as `content[0].text`, which is `body.to_string()`, the whole JSON on **one line**. Claude Code shows `content[0].text`. So a person sees, for example, `{"as_of_utc":"…","hits":[{"rule_id":…,"why":…,"steps":[…]}…]}`.

**Out of scope**: the other tools (`usage_summary`, `usage_breakdown`, `session_outliers`, `kit_*`, `effectiveness`, `connector_*`); the HTTP API answers (`/api/warnings`, `/api/plan`, `/api/reports`) and their goldens; the rules themselves and their words; the stored row of a saved report (no schema change); the Python app (retired, T063).

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [x] Every criterion traces to it

---

## Dependencies & Reachability

**Depends on**: None

**Entry point**: the MCP server (`easy-personal mcp`, stdio and HTTP): `tools/call` for the three tools; the `investigate` prompt; the *Saved reports* card in the web app.

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | `warnings`: `content[0].text` is plain text, not JSON. It has a heading line, the time of the check, then one block per fired rule: its title, what was measured against the limit, why, and the steps as a numbered list. Then one short line for the rules that did not fire and one for those that abstained (with their reason). | intent |
| 2 | `improvement_plan`: `content[0].text` is plain text: one heading per priority ("Priority 1", …), under it one block per item as in AC 1, ending with its fix line. No fired rule gives one plain sentence ("Nothing to fix: no rule fired."). | intent |
| 3 | `save_report`: `content[0].text` is one or two plain lines, for example "Report 12 saved at 2026-12-06 14:03 UTC." | intent |
| 4 | No line of the text in AC 1 to AC 3 is longer than 100 characters, apart from one word that is longer on its own (a path, a URL). Long text wraps at a space. | "not long lines" |
| 5 | The text has no `{`, `"key":` or `\n` of JSON. Numbers are shown as people read them (a share as a percent, money with `$` and 2 places, big counts with a thousands separator), in the same units the rule uses. | "readable for human" |
| 6 | `structuredContent` of the three tools is unchanged, byte for byte against today's goldens (`rust/parity/golden/mcp__warnings__all.json`, `mcp__improvement_plan__all.json`), so a program that reads it still works. `outputSchema` in `tools/list` is unchanged. | keep the machine form |
| 7 | An error of a tool (unknown scope, store missing) still comes back as today, as an error text. | no regression |
| 8 | The `investigate` prompt asks for a summary in short paragraphs (at most about 80 characters a line, a blank line between topics) and fixes of one or two sentences each. The 2,000-character limit and the rule against keys, tokens and message text stay. | saved reports readable |
| 9 | The *Saved reports* card keeps the line breaks of a fix too (the summary keeps them already: `.report-summary` has `white-space: pre-wrap`; a fix `<li>` has not), and a long word in the summary or a fix wraps instead of running off the side at 375 px (neither has `overflow-wrap` today). | saved reports readable |
| 10 | Same text from stdio and from HTTP MCP. | no regression |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | the store of `mcp__warnings__all.json` and its clock | `content[0].text` is the readable text (AC 1, 4, 5); `structuredContent` equals the golden | new test in `rust/crates/app/tests/mcp.rs`, red today |
| 2 | the same for `improvement_plan`; and a store where no rule fires | the readable text (AC 2); the "Nothing to fix" sentence | new test, red today |
| 3 | a valid `save_report` call on a temp store | one or two plain lines with the id (AC 3); `structuredContent` `{id, saved_utc}` as today | new test in `rust/crates/app/tests/save_report.rs`, red today |
| 4 | every text of tests 1 to 3 | no line over 100 characters; no `{"` | one helper used by all three tests |
| 5 | an unknown `workspace` | the same error text as today | existing test stays green |
| 6 | a saved report whose fix has two lines, and a summary and a fix with a 120-character word | two lines in the fix; nothing runs off at 375 px | new test of the card (`SavedReports.jsx` has no test file of its own today: find the one that renders it, or add `web/src/SavedReports.test.jsx`), red today; ux-evaluate at 375 and 1280 px |
| 7 | `prompts/get investigate` | the new words of AC 8 | change the existing prompt test and its golden in the same commit, with the reason |
| 8 | the real server with a temp `HOME` and a made-up store | a person reads the three answers in a real MCP call | the auto verify run |

### Verification Command

```bash
cd rust && cargo test --workspace && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings
cd web && npm test
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T160.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T160.md`.

---

## Approach

**Pattern reference**: `CallToolResult::success(vec![ContentBlock::text(...)])` plus `structured_content`, as the `ping` arm of `run_tool` already does.

1. In `easy_personal_core`, add one small module (for example `core/src/readable.rs`) with `warnings_text(&Value) -> String`, `plan_text(&Value) -> String` and `saved_text(id, saved_utc) -> String`, and one `wrap(text, 100)` helper. They read the same JSON the tools already build, so the numbers cannot differ.
2. In `run_tool`, for these three tools only, build the result as `ping` does: the text block from step 1, `structured_content` = the body as today.
3. The `investigate` prompt (AC 8) and the card's CSS (AC 9).

**Vital slice**: AC 1, 2, 4, 5, 6 (the two tools the owner named).
**Cut list**: the other tools' text (out of scope, a later ticket if the owner wants it); colour or Markdown tables (Claude Code shows the text as is; plain lines read well everywhere).

**Watch**: some tests read the JSON back from `content[0].text` (`rust/crates/app/tests/mcp.rs` lines 221, 316, 327, 546 on `bc2fd1a7`). For these three tools they must read `structuredContent` instead. Change only the lines of these three tools. Do not change a golden file to make a test pass, apart from the prompt golden of Success Criterion 7.

## Edge Case Checklist

- [ ] A hit with no `steps`, no `causes` or no `detail`: the block leaves the line out, no empty heading
- [ ] An abstained rule with no reason
- [ ] A scope given: the heading names the workspace and/or account
- [ ] Text from a rule that holds a very long path or URL
- [ ] Non-ASCII text in a rule's words (width counted in characters, not bytes)
- [ ] `save_report` refused (secret found, too long): the error text as today
- [ ] The agent run (`agent_run.rs`) sends the same prompt text: it changes with AC 8

## Files to Change (Predicted)

| File | Change |
|---|---|
| `rust/crates/core/src/readable.rs` (new), `core/src/lib.rs` | the text builders and `wrap` |
| `rust/crates/app/src/mcp.rs` | the three arms of `run_tool`; `INVESTIGATE_PROMPT` / `SAVE_REPORT_STEP` |
| `rust/crates/app/tests/mcp.rs`, `tests/save_report.rs` | new tests; the three tools' JSON read from `structuredContent` |
| `rust/parity/golden/mcp__prompt_investigate__all.json`, `__scoped.json` | new prompt words |
| `web/src/app.css` (`.report-summary`, `ol.report-fixes li`), the card's test | line breaks of a fix and wrap |
| `PRD.md` | the FR of the MCP tools' text (new FR line) |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `.claude/settings*.json`, `.claude/hooks/` | Standing owner rule |
| `rust/parity/golden/mcp__warnings__all.json`, `mcp__improvement_plan__all.json`, `api__*` | AC 6: the machine form stays |
| `rust/crates/core/src/rules.rs` rule words, the shipped rule pack | Out of scope |
| store schema, `core/src/writer.rs` | No schema change |

## Test Plan

Tests first, red on `main`: Success Criteria 1 to 4 and 6. Then the builders, then `run_tool`, then the prompt and the card. Then the full Verification Command.

**Safety, also for the auto verify run**: start the app only with a temp `HOME`, an empty folder as `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158). Never run the installed `easy-brain`. Leave the owner's running app alone. Push nothing.

## Completion Checklist

- [ ] Implementation done, test first
- [ ] `code-review` and `security-review` run (Risk Medium)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T160.md` (Hard-Stop Gate 5)
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
