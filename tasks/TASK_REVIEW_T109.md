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
4. Fix of the two P1 drawing faults (reviewer and auto verify): own-flow tiles show the step's position; the gates of one edge share one pill reading "N gates", all texts in its panel — DEBATED: that change (Advocate 1: option 1, one pill per edge and position tiles; Advocate 2: the same). Cost: grouped texts are not visible at a glance, and a copy of Easy kit shows tiles 1-6 beside "Stage 0"-"Stage 5"; PRD FR-118 says so ⚠ decided for you — please review
5. Fix round 1 after the auto verify fail on `27798df` (the failed verify row is replaced by the unwritten one; the record stays in git history) — RULE: docs/claude-md/tracks.md § Admin tag
6. Reviewer P2 (a flow of the same id made in a second window is replaced) and the three P3s stay open — RULE: .claude/skills/code-review/SKILL.md § Severity Scale
Checks: tests `<command>` — <result>; reviews <skill — result>; real run `<command>` — printed `<what it printed>` (auto-checked, not /verify)
Memory: <each entry the memory pass wrote, as `file — entry` | nothing new>
Not done: merge (yours); <auto verify: running (T182) | auto verify: <result> | /verify (yours), with [admin] only after the one retry also ended blocked>

-->

## Auto decisions

Mode: auto
1. Brought step A up to date by cherry-picking `7cd1ec5` onto `T109-r2` from `main` (conflicts kept both sides), the method the owner chose for old branches — RULE: tasks/TASK_REVIEW_T109.md § Auto decisions (owner answers 2026-11-27: "Cherry-pick, new branch", "continue till we completed all the todo and pending task")
2. T109 delivers the editor; placing agents on own flows is follow-up T139, and the page says positions are shown on built-in flows only — RULE: tasks/TASK_REVIEW_T109.md § Auto decisions (owner answer 2026-11-27, "Editor now, placement later")
3. AC 8 "the token never goes in a URL" is met by this task's calls (header only); `/api/live?token=` is the live route's older, recorded design and is left as it is — FACT: memory/decisions.md:234 "token in the query for that route"
Checks: tests (2026-11-27) step A: `cargo test --workspace --no-fail-fast` — 1478 passed, 0 failed, 30 ignored; clippy (both feature sets), `cargo fmt --check` clean; leak gate 0 hits over 1491 surfaces. Step B: `npm test` — 1706 passed (51 files); `npm run build`, `check_static` ok; cargo suite again 1478 passed; real `serve` on temp folders with invented data; ux-evaluate by the implementer: pass at 375 and 1280. Reviews: independent reviewer on `27798df` FAIL (2 P1, 2 P2, 3 P3; security no finding), auto verify on `27798df` fail (the first P1); after the fix: `npm test` 1708 passed, build and `check_static` ok (Rust unchanged since the 1478/0 run); real run left to the auto verify.
Memory: memory/decisions.md — 2026-11-27 T109: editor now, agent placement on own flows later (T139)
Not done: merge (admin: after the auto verify pass); auto verify: ☑ pass (session 9780cd9a-7bb7-43ab-a94a-fd59e680de66, commit 2cbff8ec4e4e5ebc574389132d09481852b79085, log .claude/verify-runs/T109-2cbff8ec4e4e.log); agent placement on own flows (T139); `html-report` pages and the companion score not made; readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)
Closed: row moved to Done 2026-11-27 — auto verify pass (session 9780cd9a-7bb7-43ab-a94a-fd59e680de66, commit 2cbff8ec4e4e5ebc574389132d09481852b79085); Gates 5 and 6 checked

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass / ☐ fail | Step A only (replayed on `ad52771`, commits `9c8359b` + `1707c04`). `rust/crates/app/src/api_tests.rs` (`flows_*`: AC 1, 2, 3, 4), `rust/crates/core/src/workflow.rs` (`mod tests`, own flows), `rust/parity/leak_rust.py` (AC 8). AC 5, 6, 7, 9 are step B Step B: `web/src/FlowEditor.test.jsx` (17 tests: AC 5, 6, 9 labels; token in the header, never the URL, for the editor's calls) and `web/src/WorkflowView.test.jsx` (4 new: AC 7 session of `repo-a` on its own flow, `constructor` / `toString` flow ids, a step id with a colon). |
| Verification command run | ☑ pass / ☐ fail | 2026-11-27, Rust parts: `cargo test -p easy-personal-rs --bin easy-personal-rs flows` → `12 passed; 0 failed`; `cargo test -p easy-personal-core workflow` → `15 passed; 0 failed`. `cargo clippy --workspace --all-targets -- -D warnings` exit 0, again with `--features easy-personal-rs/window` exit 0, `cargo fmt --check` exit 0, `cargo build` exit 0; `env -u CLAUDE_CONFIG_DIR <main>/rust/parity/.venv/bin/python parity/leak_rust.py` → `leak check: 0 hits over 42 canaries, 1491 surfaces, 3296307 bytes`, `check api own flow put works ok (status 200)`. Not run for step A: `npx vitest run`, `npm run build` (`web/` unchanged; step B). `python3 scripts/check_static.py` → `FAIL: static build missing` in this worktree (no web build yet; step B) Step B, 2026-11-27: `cd web && npm ci && npm test` → `Test Files  51 passed (51)`, `Tests  1706 passed (1706)`; `npm run build` → `check_static: ok`; `python3 scripts/check_static.py` → `check_static: ok`. Clippy, fmt and the leak gate were not rerun in step B (no file under `rust/crates` or `rust/parity` changed). |
| Negative cases hold | ☑ pass / ☐ fail | Red before implementation: the BEFORE capture below (10 failed). Replay fix, red against the replayed `flows.rs` (fixed temp name, removed first): `test api::tests::flows_put_leaves_another_writers_temp_file_alone ... FAILED` / `left: None  right: Some("half")`; green after `1707c04`. 400, 403, 404 and 409 also seen on a real `serve` (AFTER) Step B red before implementation (2026-11-27, `npx vitest run src/FlowEditor.test.jsx src/WorkflowView.test.jsx`): `Tests  21 failed | 51 passed (72)`; after: `72 passed (72)`. Covered: a 400 keeps the form, a refused repo map after a saved flow, a refused delete (409), `own_error` disables the editor, an unreadable repo list leaves the map alone. |
| verify | ☑ pass | auto-run by hook, session 9780cd9a-7bb7-43ab-a94a-fd59e680de66, commit 2cbff8ec4e4e5ebc574389132d09481852b79085, log .claude/verify-runs/T109-2cbff8ec4e4e.log — pass |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☐ pass / ☐ fail | [what was reviewed vs. skipped, and why] |
| Full smoke suite still green (no regression) | ☑ pass / ☐ fail | `cargo test --workspace --no-fail-fast` (with `1707c04`'s changes) exit 0: 101 result lines, 1478 passed, 0 failed, 30 ignored (not run) Step B, `cargo test --workspace --no-fail-fast` once in this worktree: exit 0, 101 result lines, 1478 passed, 0 failed, 30 ignored (not run). |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☐ N/A | [`overall` and `change_risk` as the tool returned them, the scope, the ref, and the absolute path of the verifier report after a literal `report:` label — e.g. "overall 86 (>= 80), change_risk pass, scope changes, ref `main...HEAD`, report: `/home/me/.easy-verifier-reports/kit/score_changes_20261028T0530Z.html`". The gate reads the path that follows `report:` and nothing else, so with no label, or a path that is absent, the row is unscored — write ☑ N/A instead. ☑ N/A with a reason when neither companion tool was run: the merge gate blocks on ☑ fail only, never on an absent or N/A row] |
| **UI: Visual regression | ☑ pass / ☐ fail / ☐ N/A | LLM verdict on real screenshots (`ux-evaluate`, by the implementing agent): B-a to B-i pass on the new and changed parts; no pixel baseline exists, so no diff. Final images in `/home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp-wt/T109-r2/tasks/evidence-T109/` (tab, editor empty / filled / 400, saved own flow, delete confirm, copy form, long names, `own_error`). One fix found on them and re-shot: the check boxes were browser blue at 1280, now the accent. Older, not from this diff: gate pills sit close together on the wrapped Easy kit line at 1280 |
| **UI: Design-system compliance | ☑ pass / ☐ fail / ☐ N/A | `git diff web/src/app.css`, added lines: 0 colour literals or new font families; colours, spacing, radius and font sizes come from `tokens.css` variables (the only literal lengths are layout: `60rem`, `8rem`, `1px` borders). Reuses `.field`, `.form-grid`, `.actions`, `.picks`, `.group`, `.hint`, `.error`, `.muted`, `.danger`, `.periods`, and the First run `.solid` button rule. No package change |
| **UI: Responsiveness | ☑ pass / ☐ fail / ☐ N/A | 375 and 1280 px in headless Chrome. At 375, all 11 captured states: `scrollWidth` 375 = `clientWidth` 375, 0 buttons, inputs, selects or check box rows in `main.workflow` under 44x44 px, 0 elements past the edge (outside the flow canvas); fields stack in one column. At 1280 no sideways scroll, two columns. A 64-character flow name and a long repo name wrap. Keyboard (Tab through the filled editor, both widths): 32 of 32 enabled controls reached, each with a focus ring and none hidden under the Save bar. A full-page capture draws the sticky Save bar mid-page (a capture artifact); the viewport captures show it at the foot |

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

**BEFORE** (step B, 2026-11-27T11:13:16Z, before the first step B commit; run against the committed head `9f0474d`, with the step B edits still uncommitted in the work tree): the Workflow tab has no "New flow" control on this branch: `git grep -n "New flow" HEAD -- web/src` printed nothing (exit 1).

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

**AFTER** (step B, 2026-11-27, about 11:12Z; a real `serve --static-dir` of this branch's build with temp `HOME`, `EASY_PERSONAL_HOME` and `XDG_RUNTIME_DIR`, invented repos and one invented transcript, `PATH=/usr/bin:/bin` (no `claude`), headless Chrome at 375 and 1280, the account dialog answered "Not now"):

```
account dialog: Not now
focus on open: Flow name
keyboard 375: reached 32 of 32 enabled controls; hidden or without a focus ring: []
400 line: flow bad: name is missing or not valid | step 1 kept: Collect
flows.json mode 0o600
picked: Release notes | focused: Release notes | start card: Live sessions1 live | note: Agent positions are shown on the built-in flows only. A session on this flow counts on the start card.
copied: Easy kit -> Easy kit copy
copied: Plain prompts (no kit) -> AveryLongFlowNameWithoutAnySpaceToBreakAtAllInTheWholeNameXXXXXX
served: ['easy-kit', 'plain', 'release-notes', 'easy-kit-copy', 'averylongflownamewithoutanyspacetobreakatallinthewholenamexx']
disabled: New flow:true, Copy to my flows:true        (after flows.json was overwritten with `not json`)
page errors: []
URLs holding the token: ['/api/live?token=<token>']   (the live stream, older than this task: web/src/LiveView.jsx:406)
requests: 132 | off 127.0.0.1: []
```

Screenshots: `/home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp-wt/T109-r2/tasks/evidence-T109/`.

**Open for step B** (read from the code, not changed here): live placement (T113) covers the built-in flows only, so an `agents` row has no `steps[<own flow id>]`. For a session whose repo maps to an own flow, `web/src/WorkflowView.jsx` (`placeSession`) puts it on that flow with every step null: the start card counts it, every step reads `idle`, and the line below reads `step not known yet: <project>`. It is on neither built-in line.

**Resolved in step B** (owner, 2026-11-27, "Editor now, placement later"; placement is T139): an own flow's page says "Agent positions are shown on the built-in flows only. A session on this flow counts on the start card.", shows no `idle` and no `step not known yet`; `steps[flow.id]` is read with `Object.hasOwn`.

**DELTA**: Step A: the owner can store, replace and delete own flows and a repo-to-flow map through three guarded routes, and `GET /api/kit/workflow` serves them after the built-ins. Step B: the Workflow tab creates, edits, deletes and copies own flows and picks their repos; a session of an assigned repo counts on its flow's start card (no step is highlighted on an own flow).

**WITNESS**: [who ran it and when — derived from `memory/event-trace/Txxx.jsonl`, never the
implementing agent alone]

---

## Review findings (independent reviewer, 2026-11-27)

Reviewed `main...27798df56a14145d23478aa96d5ddb40433a06d6` with `code-review` and the security rules, in worktree `T109-r2`.
Agent placement on own flows is out of scope (T139) and is not reported.

**Verdict: FAIL** (P0: 0, P1: 2, P2: 2, P3: 3). Every finding is confidence 100 (seen on a real `serve`) unless a line says otherwise. No fix was applied (review only).

Lane check (warn only): `C2, 32 files, 2257 lines, EXCEEDS (files 32 > 14; lines 2257 > 500)`; unpredicted includes `flows.rs`, `main.rs` and the screenshots. Declared entry points (three routes, **New flow**) are reachable. The implementer's `Startup reads` line was not in the repo-only input: not checked.

### P1-1: step cards of an own flow show numbers in the wrong order (reproduced)
- `web/src/WorkflowView.jsx:127` (`monogram` shows `step.id` when it is 3 characters or less) with `web/src/FlowEditor.jsx` `addStep` (the app makes the ids `1`, `2`, ... and reuses the smallest free one).
- Input: **New flow** `Release notes`; step 1 `Collect`; **Add step** `Draft`; **Add step** `Publish`; **Move left: step 3**; **Save flow**. The line would read `1 Collect`, `3 Publish`, `2 Draft` (computed from the code, not run).
- Run on a real `serve`: the same three steps, then **Remove step 1**, **Add step** `Announce`, **Move left: step 3**, **Save flow**. The line reads `2 Draft`, `1 Announce`, `3 Publish`.
- The owner never sees or types an id, and the editor numbers steps by position (`Step 2`, `2. Announce` in the gate pickers), so the drawing contradicts the form. Saved data is correct.
- Smallest fix: on an own flow, make the tile the step's position (or the name's first letter); add a test that moves a step and reads the tiles.

### P1-2: two or more gates after one step cover the step's name at 375px and sit on the wrong edge at 1280px
- `web/src/WorkflowView.jsx:200` stacks pills 56px apart round the edge's middle. The drawing is T108's, but only own flows (this diff) can put several gates on one edge; the built-ins have one each.
- Input at 375px: steps `Draft`, `Announce`, `Publish`; **Add gate** three times with the default ends (after step 1, before step 2); texts `Owner agrees on the draft`, `Second check here`, `Third check here`; save. The first pill sits on top of the `Draft` card and its name cannot be read.
- Input at 1280px: steps `First`, `Second`; three default gates `Check number 1..3`. `Check number 1` is drawn between `Live sessions` and `First`, as if it came before step 1.
- With two gates the same formula puts the top pill over the lower half of the upper card (computed, not seen).
- Each new gate defaults to the same ends, and the server allows 12, so ordinary use reaches this. Smallest fix: one pill per edge that opens a panel with all its gates, or an edge long enough for the stack; add a test with two gates after one step.

### P2-1: New flow / Copy can silently replace a flow the page has not loaded (reproduced)
- `web/src/FlowEditor.jsx:170`: the new id comes from `flows` as loaded when the tab opened, and `PUT` is create-or-replace.
- Input: open the Workflow tab; from a second client `PUT /api/kit/flows/notes` (step `Kept from window B`); in the first page **New flow** `Notes`, step `From window A`, **Save flow**. The server then holds only `notes` = `From window A`; no warning. The same path applies to a hand edit of `flows.json` while the tab is open.
- Needs a second writer and the same name, so not ordinary use. Fix: read `GET /api/kit/workflow` again before `newId` in the new and copy modes.

### P2-2: the guide has no UX Acceptance Criteria rows (process)
- `tasks/TASK_GUIDE_T109.md` has AC 9 and a short UI section, no `UX Acceptance Criteria` table, so `ux-evaluate` ran the baseline checks only (`no UX criteria — baseline checks only`).

### P3
- P3-1: removing the step a gate names as **Before step** turns it into `No step (end of the flow)` and **Save flow** stores `before: null` with no message (seen on a real `serve`). The comment at `web/src/FlowEditor.jsx:145` says the end stays blank until the owner picks one, but blank and "end of the flow" are the same value for `before`; `FlowEditor.test.jsx:148` asserts the `null`.
- P3-2: a write from the page rewrites a hand-formatted `flows.json` as one line (`rust/crates/app/src/flows.rs:159`, `to_vec`).
- P3-3: the 120-character gate text limit (`rust/crates/core/src/workflow.rs:521`) is in neither FR-119, AC 2 nor the form's hint; the refusal says only `text is missing or not valid`.

### Security (rules of `references/security-reviewer.md`)
No `confirmed` and no `needs_validation` lead. Rejected, each with the control that disproves it:
- Another origin or a rebound host writes the file: no token, a foreign `Origin` and a foreign `Host` each answered 403 on all three writes and the GET; the file was unchanged.
- Path traversal through `{id}`: the id never forms a path (fixed file name); `DELETE ..%2f..%2fx` is 404.
- Writing or reading through a symlink: a live and a dangling symlink gave `own_error` and 409, and neither target was written or created; a FIFO was refused.
- Echo of file or body text in errors: planted text did not appear in the `own_error` or 400 lines seen; the leak gate had 0 hits.
- Script injection through names or gate texts: rendered as React text; no raw HTML sink in the diff.

### Checks run (real output)
| Check | Result |
|---|---|
| `cargo test --workspace` | exit 0; 101 result lines, 1478 passed, 0 failed, 30 ignored |
| `cargo test -p easy-personal-rs flows` / `-p easy-personal-core workflow` | 12 passed / 15 passed |
| `cargo clippy --workspace --all-targets -- -D warnings`, also with `--features easy-personal-rs/window` | both finished, no error |
| `cargo fmt --check` | ok |
| `npx vitest run` | 1705 passed, 1 failed: `LivePanel.test.jsx` "only the newest MAX_KEPT entries" timed out at 20s under load average 27; the file is not in the diff and passes alone (67/67) |
| `npm run build`, `python3 scripts/check_static.py` | built; `check_static: ok` |
| `parity/leak_rust.py` | `0 hits over 42 canaries, 437 surfaces`; own flow PUT check ok; **exit 1** with 3 failed checks (T133 terminal strings, T106 bridge ran, bridge pending). I ran it with a very long `TMPDIR` (session scratchpad); my inference is the Unix socket path limit, not this diff. **Not confirmed**: rerun with the default `TMPDIR` before merge |
| Real `serve --no-ingest`, temp `HOME` / `EASY_PERSONAL_HOME` | AC 1 to 4 held: 0600 file in a 0700 folder, no temp file left, 400/403/404/409/413/415 as expected, 14 parallel PUTs all landed, the 21st flow refused, both built-ins copy and save unchanged |

### UX (`ux-evaluate`, `no UX criteria — baseline checks only`)
Images opened. From my own headless Chrome run, in `/tmp/claude-1000/-home-hungnguyenhuu-workspace-pets-hungnguyen111-easy-personal-mcp/c633890d-7131-4495-828f-d95ba8375965/scratchpad/qa/`: `b-saved-1280.png`, `c-saved-375.png`, `d-edit-375.png`, `e-delete-375.png`, `f-400-1280.png`, `h-gates-1280.png`. The implementer's, in `tasks/evidence-T109/`: `3-editor-filled-top-1280.png`, `8-copy-form-375.png`, `11-own-error-375.png`. No others.

| Check | Verdict | Reason |
|---|---|---|
| B-a primary action | pass | **New flow** and **Save flow** are solid and in view at both widths |
| B-b hierarchy | pass | title, picker or form, then actions |
| B-c spacing | fail | stacked gate pills collide with cards and other edges (P1-2) |
| B-d touch targets | pass | editor at 375: 0 of 50 controls under 44px high or past the right edge (width of each not re-measured by me) |
| B-e readable text | pass | form text reads clearly; the small mono legends and pills are the existing tokens |
| B-f states | not checked: one state not in an opened image | success, delete confirm, 400 and `own_error` seen; the "no repository stored" line was not in an image I opened (not checked) |
| B-g feedback | pass | `Flow saved.`, the 400 line above Save |
| B-h 375 layout | fail | a step name is hidden under a gate pill (P1-2); no sideways scroll on view or editor |
| B-i one visual language | pass | one accent, existing button and field styles |

Keyboard (at 375): Tab reached 48 of 48 enabled editor controls; the one flag, no focus ring on the first field, came from my scripted `focus()`. No page errors.

ux-evaluate: 6 pass, 2 fail, 1 not checked, 0 not checkable. Overall: fail

---

## Second review (independent reviewer, 2026-11-27)

Narrow pass on `git diff 27798df..2cbff8e -- web PRD.md` (the fix of P1-1 and P1-2) at `2cbff8ec4e4e5ebc574389132d09481852b79085`.

**Verdict: PASS** (new in this diff: P0 0, P1 0, P2 0, P3 0). Both P1s are fixed. No fix was applied (review only). Decision 4's accepted costs and decision 6's open P2/P3 are not repeated.

### Real `serve --no-ingest`
Temp `HOME`, `EASY_PERSONAL_HOME`, `XDG_RUNTIME_DIR` and agent root, invented repos and one invented transcript, `PATH=/usr/bin:/bin` (no `claude`), headless Chrome with real mouse and key events at 1280 and 375, account dialog answered "Not now". The previous build (`web/` of `27798df`) ran beside it for comparison.

| Check | Result |
|---|---|
| P1-1: New flow, `Collect`, `Draft`, `Publish`, **Move left: step 3**, save | drawn `1 Collect, 2 Publish, 3 Draft`; stored ids `1, 3, 2` |
| P1-1: **Remove step 1**, add `Announce`, **Move left: step 3**, save | drawn `1 Publish, 2 Announce, 3 Draft` (ids `3, 1, 2`), the same order and numbers in the reopened editor |
| P1-1: **Move right: step 1**, **Move right: step 2**, save | drawn `1 Announce, 2 Draft, 3 Publish` |
| P1-2: three default gates on `Draft`/`Announce`/`Publish`, and on `First`/`Second` | one pill `3 gates` per flow; at both widths it covers no title, subtitle or tile; at 375 it overlaps each card edge by 4px (the same pill size and place formula as a single gate); at 1280 it sits on the edge after step 1, between the two rows |
| Gates on several edges at once (2 + 1 + 2 on the end edge, mixed `before` ends) | pills `2 gates`, `B only`, `2 gates`; no pill over a pill or a text; each panel lists its own texts |
| 12 gates of 120 characters on one edge | pill `12 gates`; panel holds 12 items, inside the page width at both widths (375: x 16 to 359; `scrollWidth` 375); 1030px tall, the last item is reached by page scroll after a click |
| Panel of each pill in the four gate flows | opens on hover, closes when the pointer leaves, stays after a click, closes on Escape; a pinned panel closes on a change of flow |
| Keyboard | Tab goes card, its pill, next card. The one "no ring" flag is the first card, focused by my script |
| Remove gates 5 and 2 in the editor, save | pills `A to B`, `B only`, `End one` (back to single-gate text) |
| Built-in flows, previous build against this one, 1280 and 375 | Easy kit and Plain prompts: graph DOM the same, gate panel DOM and position the same, full-page PNGs byte-identical |
| Copy of Easy kit | tiles `1`-`6`, four single-gate pills (accepted cost) |
| Page errors; requests off `127.0.0.1`; token in an `/api/kit/` URL | none; 0; 0 |

### Checks run
| Check | Result |
|---|---|
| `cargo test -p easy-personal-rs workflow` / `-p easy-personal-rs flows` / `-p easy-personal-core workflow` (offline) | 1 / 12 / 15 passed, 0 failed |
| `npx vitest run` | `Tests 1708 passed (1708)` |
| `npm run build`, `python3 scripts/check_static.py` | built; `check_static: ok` |
| The new `WorkflowView.test.jsx` against the code of `27798df` | the two new tests fail, `2 failed`, `55 passed (57)`, so they hold the fix |
| Not rerun | full cargo suite, clippy, fmt, leak gate: the diff changes no file under `rust/`. The leak gate rerun with the default `TMPDIR` asked for by the first review is still not done by me |

### Security (the new diff only)
No `confirmed` and no `needs_validation` lead. Rejected: script or markup injection through grouped gate texts (four valid texts holding `<img onerror>`, `<script>` and selector characters were shown as typed in the panel; 0 elements created, nothing ran); selector injection through `data-key` (the grouped key is built from gate indices only). The diff adds no request, route or write.

### Screenshots in `tasks/evidence-T109/`
None replaced: none that I checked shows anything this fix changes. With the same `flows.json`, the graph DOM of `Release notes` (screenshots 6 and 7) is the same before and after. The long-name copy of Plain changes its tiles from `U,P,C,C,S` to `1`-`5`, but `10-picker-long-name-375.png` ends above the first tile. Opened this pass: `6-own-flow-saved-375.png`, `6-own-flow-saved-1280.png`, `7-delete-confirm-375.png`, `7-delete-confirm-1280.png`, `9-copy-long-names-375.png`, `10-picker-long-name-375.png`, `11-own-error-1280.png`. Not opened: 1, 2, 3, 5, 8 and `11-own-error-375.png` (editor or built-in views; `FlowEditor.jsx` is not in the diff and the built-in drawing is identical).

### Note, older than this fix (P3, read from the code, not run)
A gate is drawn after its `after` step and `before` is not used for the place (`web/src/WorkflowView.jsx`, `after(step, i)`; the same at `27798df`). After a reorder that puts the `before` step ahead of the `after` step, the pill stays after the `after` step and neither pill nor panel names the ends.

### UX (`ux-evaluate`, `no UX criteria — baseline checks only`)
Images opened, from my run, in `/tmp/claude-1000/-home-hungnguyenhuu-workspace-pets-hungnguyen111-easy-personal-mcp/c633890d-7131-4495-828f-d95ba8375965/scratchpad/r2/shots/`: `own-reordered-1280.png`, `gates3-375.png`, `gates3-panel-375.png`, `gates-two-steps-1280.png`, `gates-mixed-375.png`, `gates12-view-375.png`, `builtin-kit-1280-new.png`.

| Check | Verdict | Reason |
|---|---|---|
| B-a primary action | pass | **New flow** is solid and in view at both widths |
| B-b hierarchy | pass | title, picker, actions, flow name, graph |
| B-c spacing | pass | one pill per edge; no pill covers a text or another pill; the 4px card overlap at 375 hides nothing |
| B-d touch targets | pass | pill 124x52, measured; the editor is not changed by this diff |
| B-e readable text | pass | tiles, `N gates` and the panel texts read clearly |
| B-f states | not checked | the diff changes no state; the 400 line and "no repository stored" were not run again |
| B-g feedback | pass | `Flow saved.`; the panel opens and closes as above |
| B-h 375 layout | pass | no step name hidden, no sideways scroll, a 12-gate panel stays inside the width |
| B-i one visual language | pass | the grouped pill and panel use the existing gate styles |

ux-evaluate: 8 pass, 0 fail, 1 not checked, 0 not checkable. Overall: pass
