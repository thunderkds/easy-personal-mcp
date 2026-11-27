# TASK_REVIEW — T109: Own flows (flows.json, write routes, flow editor)

> Sibling of `tasks/TASK_GUIDE_T109.md`. Everything here is **filled by the reviewer at Stage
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
Paused: <only when a stop that stays paused the task: which one, and why>
Checks: tests `<command>` — <result>; reviews <skill — result>; real run `<command>` — printed `<what it printed>` (auto-checked, not /verify)
Memory: <each entry the memory pass wrote, as `file — entry` | nothing new>
Not done: merge (yours); <auto verify: running (T182) | auto verify: <result> | /verify (yours), with [admin] only after the one retry also ended blocked>

-->

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass / ☐ fail | Step A only (replayed on `ad52771`, commits `9c8359b` + `1707c04`). `rust/crates/app/src/api_tests.rs` (`flows_*`: AC 1, 2, 3, 4), `rust/crates/core/src/workflow.rs` (`mod tests`, own flows), `rust/parity/leak_rust.py` (AC 8). AC 5, 6, 7, 9 are step B |
| Verification command run | ☑ pass / ☐ fail | 2026-11-27, Rust parts: `cargo test -p easy-personal-rs --bin easy-personal-rs flows` → `12 passed; 0 failed`; `cargo test -p easy-personal-core workflow` → `15 passed; 0 failed`. `cargo clippy --workspace --all-targets -- -D warnings` exit 0, again with `--features easy-personal-rs/window` exit 0, `cargo fmt --check` exit 0, `cargo build` exit 0; `env -u CLAUDE_CONFIG_DIR <main>/rust/parity/.venv/bin/python parity/leak_rust.py` → `leak check: 0 hits over 42 canaries, 1491 surfaces, 3296307 bytes`, `check api own flow put works ok (status 200)`. Not run for step A: `npx vitest run`, `npm run build` (`web/` unchanged; step B). `python3 scripts/check_static.py` → `FAIL: static build missing` in this worktree (no web build yet; step B) |
| Negative cases hold | ☑ pass / ☐ fail | Red before implementation: the BEFORE capture below (10 failed). Replay fix, red against the replayed `flows.rs` (fixed temp name, removed first): `test api::tests::flows_put_leaves_another_writers_temp_file_alone ... FAILED` / `left: None  right: Some("half")`; green after `1707c04`. 400, 403, 404 and 409 also seen on a real `serve` (AFTER) |
| verify | ☐ pass / ☐ fail / ☐ N/A | [leave it: the auto verify hook writes this row, with its run record. If you ran /verify yourself, tick pass and make the whole Notes cell "/verify by the user, session <id>, commit <sha>" (the full 40-character commit). The merge gate counts no other row, even with the word "pass" in it] |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☐ pass / ☐ fail | [what was reviewed vs. skipped, and why] |
| Full smoke suite still green (no regression) | ☑ pass / ☐ fail | `cargo test --workspace --no-fail-fast` (with `1707c04`'s changes) exit 0: 101 result lines, 1478 passed, 0 failed, 30 ignored (not run) |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☐ N/A | [`overall` and `change_risk` as the tool returned them, the scope, the ref, and the absolute path of the verifier report after a literal `report:` label — e.g. "overall 86 (>= 80), change_risk pass, scope changes, ref `main...HEAD`, report: `/home/me/.easy-verifier-reports/kit/score_changes_20261028T0530Z.html`". The gate reads the path that follows `report:` and nothing else, so with no label, or a path that is absent, the row is unscored — write ☑ N/A instead. ☑ N/A with a reason when neither companion tool was run: the merge gate blocks on ☑ fail only, never on an absent or N/A row] |
| **UI: Visual regression (diff or verdict pasted)** | ☐ pass / ☐ fail / ☐ N/A | [screenshot path or LLM verdict — required for UI tasks, Hard-Stop Gate 6] |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☐ pass / ☐ fail / ☐ N/A | [method used + output] |
| **UI: Responsiveness at target viewports** | ☐ pass / ☐ fail / ☐ N/A | [viewports tested, any overflow findings] |

---

## Demonstration

> Anchors what this task delivered to an observable before/after pair. BEFORE has no `N/A` path:
> if the task changes executable code, BEFORE is a pasted, timestamped terminal capture taken
> **before any implementation commit exists**; if it does not (docs, templates, skill-instruction
> text), BEFORE is the **verbatim prior content** of what changed — a quoted excerpt, not a command.

**BEFORE** (step A, captured 2026-11-17T15:32:12Z, before any implementation commit; `cd rust && cargo test -p easy-personal-rs --bin easy-personal-rs flows`; the 10 new route tests fail because the write routes answer 404 and GET reads no `flows.json`):

```
test api::tests::flows_delete_removes_the_flow_and_its_repo_entries ... FAILED
test api::tests::flows_writes_against_an_invalid_file_are_409_and_leave_it_untouched ... FAILED
test api::tests::flows_writes_without_the_token_are_403_and_write_nothing ... FAILED
test api::tests::kit_workflow_is_the_built_in_flows_guarded_read_only_and_reads_no_store ... ok
test api::tests::flows_get_with_a_bad_file_answers_200_with_one_own_error_line ... FAILED
test api::tests::flows_projects_put_replaces_the_repo_map ... FAILED
test api::tests::flows_put_with_a_bad_body_is_400_and_the_old_file_stays ... FAILED
test api::tests::flows_put_creates_and_replaces_one_flow_into_an_owner_only_file ... FAILED
test api::tests::flows_two_writes_in_a_row_and_at_once_both_land ... FAILED
test api::tests::flows_get_answers_the_own_flows_after_the_built_ins_and_the_repo_map ... FAILED
test api::tests::flows_the_validation_rules_of_fr_119_are_enforced ... FAILED
failures:
failures:
test result: FAILED. 1 passed; 10 failed; 0 ignored; 0 measured; 258 filtered out; finished in 0.06s
```

**AFTER** (step A only, replayed on today's main, 2026-11-27T10:51:34Z, `1707c04`; a real `serve --no-ingest` with temp `HOME`, `EASY_PERSONAL_HOME` and `XDG_RUNTIME_DIR`; the tab (step B) is not built):

```
GET /api/kit/workflow -> 200 flows=['easy-kit', 'plain'] projects={}
PUT /api/kit/flows/my-flow -> 200 flows=['easy-kit', 'plain', 'my-flow'] projects={}
flows.json mode 0600, folder 0700, own files ['flows.json']
PUT /api/kit/flow-projects -> 200 flows=['easy-kit', 'plain', 'my-flow'] projects={'repo-a': 'my-flow'}
PUT /api/kit/flows/my-flow -> 400 error='the id in the body must equal the id in the path'
PUT /api/kit/flows/my-flow (no token) -> 403 error='forbidden'
DELETE /api/kit/flows/my-flow -> 200 flows=['easy-kit', 'plain'] projects={}
DELETE /api/kit/flows/my-flow -> 404 error='no such flow'
GET /api/kit/workflow -> 200 flows=['easy-kit', 'plain'] projects={} own_error='flows.json is not valid JSON'
PUT /api/kit/flows/my-flow -> 409 error='flows.json is not valid JSON'
invalid file after the 409: 'not json'
serve exit 0
```

**Open for step B** (read from the code, not changed here): live placement (T113) covers the built-in flows only, so an `agents` row has no `steps[<own flow id>]`. For a session whose repo maps to an own flow, `web/src/WorkflowView.jsx` (`placeSession`) puts it on that flow with every step null: the start card counts it, every step reads `idle`, and the line below reads `step not known yet: <project>`. It is on neither built-in line.

**DELTA**: Step A: the owner can store, replace and delete own flows and a repo-to-flow map through three guarded routes, and `GET /api/kit/workflow` serves them after the built-ins (no page editor yet).

**WITNESS**: [who ran it and when — derived from `memory/event-trace/Txxx.jsonl`, never the
implementing agent alone]
