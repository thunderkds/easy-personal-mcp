# TASK_REVIEW — T[NNN]: [Short Title]

> Sibling of `tasks/TASK_GUIDE_T[NNN].md`. Everything here is **filled by the reviewer at Stage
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

## Auto decisions

Mode: auto
1. T185 is built on branch T184 (`387c9c83`), not on main, because T184 waits for the owner's hand merge and T185 depends on it — FACT: tasks/TASK_GUIDE_T185.md:52 "**Depends on**: T184 — `POST /api/brain/run` act table, output capture and DDR-0014"
2. The decision rows carry `chosen` where AC 1 says `why`: easy-brain's list prints the first line of what was chosen, not the reason — FACT: ../easy-brain/src/core/decisions.rs:136 "\"{}  {}  {place}  {}{answers}  > {first}\","
3. A record read waits for the run before it, while an act stays refused when busy, so two parts opened at once both answer — RULE: tasks/TASK_GUIDE_T185.md § Acceptance Criteria (AC 1, "T184's limits and one-run rule")
4. Each part is read only when opened, not on page load — RULE: docs/design/brain-parity/user-steps.md § 2. Brain records (T185) ("The owner opens *Brain records*")
5. After review 1 (PASS on 92fd32da): fixed its P2-1 (one-word cells `white-space: nowrap`, screenshots taken again) and P2-2 (guide AC 1 `why` → `chosen`, the field easy-brain prints) and P3-1 (citation line 136) — FACT: ../easy-brain/src/core/decisions.rs:136 "\"{}  {}  {place}  {}{answers}  > {first}\","
6. Model: the Supervisor wrote the code itself (C2) — RULE: CLAUDE.md § Hard-Stop Gates ("The Supervisor writes the code itself")
Checks: tests `cargo test -p easy-personal-core brain` 49 passed, `cargo test -p easy-personal-rs brain_routes` 55 passed, clippy clean; `npx vitest run src/BrainView.test.jsx` 193 passed, full web 2429 passed, build ok; leak suite 0 hits; real run on a copy of `~/.easy-brain` with a fake `easy-brain`: 28 screenshots in `docs/design/brain-parity/shots/T185-*`; reviews: Supervisor code-review 0 P0, 0 P1, 1 P2 (ux-evaluate skill not run; 4 of 28 screenshots viewed), 3 P3 (Type column wraps at 1280, `Text` component name, a rule name with two spaces counts as unread); security-review no high-confidence finding (guard covers the route, exact query match, closed verbs, values after `--`, fresh-list check, every text `checked()`)
Memory: nothing new
Not done: merge (admin: after the auto verify pass); auto verify: not started yet; fresh reviewer: not run yet; T184 merge (yours) comes first
Paused: auto-mode check failed — Risk Medium: decision 1 (`FACT`) is a choice — its FACT has no Citation (`path:line "quoted text"`) — so it must be `DEBATED` with exactly 2 Advocates named [report 2d2863fedf88]

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/core/src/brain.rs` (parsers: 5 new tests), `rust/crates/app/src/brain_routes.rs` (5 new route tests: lists, two reads at once, no program / no command, each act's fixed arguments, refusals), `web/src/BrainView.test.jsx` (7 new tests incl. no `/api/brain/chat` call). AC 1-5 each traced to one of these (see the Review section). |
| Verification command run | ☑ pass | reviewer, in the worktree, 2026-12-19: `cargo test -p easy-personal-core brain` -> `49 passed; 0 failed`; `cargo test -p easy-personal-rs brain_routes` -> `55 passed; 0 failed`; `cargo clippy --workspace --all-targets -- -D warnings` -> `Finished dev profile`, 0 warnings; `npm test -- src/BrainView.test.jsx` -> `Tests 193 passed (193)`; `npm run build` -> `built in 1.00s` (chunk-size warning only, as before). |
| Negative cases hold | ☑ pass | Mutation in a scratch copy (`git archive 92fd32da` into the reviewer's scratch folder, never in the worktree): in `Brain::act` the `if !listed { return Err(refused(...)) }` fresh-list check replaced by `let _ = listed;` (diff: `672,674c672`, 3 lines -> 1). Red: `brain_routes::tests::a_record_not_in_the_fresh_list_or_of_a_bad_shape_is_refused_and_nothing_runs ... FAILED` with `{"act":"memory_forget","confirmed":true,"name":"z.md"} ... left: 200 right: 409`; `test result: FAILED. 54 passed; 1 failed`. The unmutated worktree stays 55 passed. |
| verify | ☐ pass / ☐ fail / ☐ N/A | [leave it: the auto verify hook writes this row, with its run record. If you ran /verify yourself, tick pass and make the whole Notes cell "/verify by the user, session <id>, commit <sha>" (the full 40-character commit). The merge gate counts no other row, even with the word "pass" in it] |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Read in full: the diff `main...92fd32da` of `brain_routes.rs`, `api.rs`, core `brain.rs`, `BrainView.jsx`, `api.js`, `brain.css`, `leak_rust.py`, `rust/README.md`, PRD FR-161 text; parsers compared with easy-brain's own print code (`../easy-brain/src/core/{memory,decisions,learned}.rs`, read only). Skipped: unrelated Brain cards (T184 code, unchanged), Python server (no change), the leak suite run (needs `rust/parity/.venv`; the Supervisor's 0 hits is not re-run here). |
| Full smoke suite still green (no regression) | ☑ pass | `cargo test --workspace` -> 101 suites, `1688 passed, 0 failed`; `npm test` (all web) -> `Test Files 66 passed (66)`, `Tests 2429 passed (2429)`. |
| **Companion score (easy-verifier)** | ☑ N/A | not run: neither companion tool was used in this review. |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | Viewed 16 of the 28 shots in `docs/design/brain-parity/shots/T185-*.png` (at 375 and 1280: 2-1 closed (375), 2-2a memory, 2-2b open printed (375), 2-2c forget ask (1280), 2-3 decisions, 2-4a learned, 2-4b accept ask (1280), 2-4d learning-off ask (375), 2-4e learning off (1280), 2-5a empty (375), 2-5b old easy-brain, 2-5c not installed (1280)). Three labelled parts, T184 cards unchanged below. Forget's Ask says the note moves to `~/.easy-brain/forgotten-memory/`; decisions grouped by repo, newest first; Accept/Reject only on the proposed row; switch shows on/off; every empty and error text shows. One finding: State, Kind and Type words break mid-word at 1280 (P2, see Review). |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | CSS audit of the diff (`web/src/brain.css`, 7 added lines): only `var(--space-3)`, existing `card`, `actions`, `chip`, `muted`, `footnote`, `table-frame` classes; no new color or font. Visual: same headings, buttons and Ask box as the T184 cards. |
| **UI: Responsiveness at target viewports** | ☑ pass | 375 and 1280 viewed. No horizontal overflow seen at 375 (rows stack as label/value cards, actions wrap under the text, buttons 44 px high); at 1280 the table fits the card. Mid-word wrapping of narrow columns at 1280 is the P2 finding. |

---

## Demonstration

> Anchors what this task delivered to an observable before/after pair. BEFORE has no `N/A` path:
> if the task changes executable code, BEFORE is a pasted, timestamped terminal capture taken
> **before any implementation commit exists**; if it does not (docs, templates, skill-instruction
> text), BEFORE is the **verbatim prior content** of what changed — a quoted excerpt, not a command.

**BEFORE**: captured on the T184 base (`387c9c83`) before the first T185 commit:

```
2026-12-19T07:34:17Z
$ grep -n "brain/records\|memory_forget\|learned_accept" rust/crates/app/src/api.rs rust/crates/app/src/brain_routes.rs web/src/BrainView.jsx
exit 1 (no match: no records route, no record acts)
```

**AFTER**: [same command, post-change] OR [verbatim excerpt of the new content]

**DELTA**: [one sentence — what a user can now do that they could not before]

**WITNESS**: [who ran it and when — derived from `memory/event-trace/T185.jsonl`, never the
implementing agent alone]


## Review (reviewer, T185, commit 92fd32da, 2026-12-19)

**Verdict: PASS** (0 P0, 0 P1, 2 P2, 2 P3). Fresh context, from the repo only; the checks in the Evidence table were rerun in this worktree, the mutation in a scratch copy.

### Acceptance Criteria

| # | Verdict | Evidence |
|---|---------|----------|
| 1 | pass, one field named differently (P2-2) | `GET /api/brain/records?of=` answers memory `{name, type, description}`, decisions `groups[{repo, rows[{id, at, ticket, kind, asked, chosen}]}]` newest first, learned `{id, state, unused, kind, sources, text}` + `learning`. Route test `records_run_each_list_and_answer_its_rows` (secret row `{"hidden": true}`, bad `of` -> 400 and nothing runs, guard 403); core tests for each parser. Parsers match easy-brain's own print code (`memory.rs` `list`, `decisions.rs` `list`, `learned.rs` `list`). |
| 2 | pass | `each_record_act_reads_its_list_anew_then_runs_its_fixed_arguments` (the seven acts, each `--` before a name or id, `-n.md` runs); `a_record_not_in_the_fresh_list_or_of_a_bad_shape_is_refused_and_nothing_runs` (409 and exactly one run, 400 and none). Mutation: dropping the fresh-list check turns that test red (Evidence row). |
| 3 | pass | vitest 193 passed; screenshots 2-2c, 2-4b, 2-4d: `Ask` for Forget (careful, "moves to ~/.easy-brain/forgotten-memory/"), Accept, Reject, Learning switch; the printed lines show under the control (2-2b, 2-4e). |
| 4 | pass | screenshots 2-5a (three empty texts), 2-5b ("update easy-brain"), 2-5c (not installed) at 375 and 1280; route test `records_say_no_program_and_an_easy_brain_with_no_such_command`; an old easy-brain refuses an act (409) and the other parts still read. |
| 5 | pass | vitest `with no brain chat running every record act works and none of them starts the chat` asserts no call to `/api/brain/chat`; no Rust path in the diff runs `chat`; the act table has no `chat` entry. |

### Findings

- **P0**: none.
- **P1**: none.
- **P2-1 Words break in the middle at 1280.** In the Memory table `feedb/ack`, `proje/ct`, `refer/ence`, and in the Learned table `propo/sed`, `accep/ted`, `rejec/ted`, `habi/t` (shots 2-2a, 2-4a, 2-4b, 2-4e at 1280), while the Text or Description column has room. Cause: the new rule `.brain-records .table-frame tbody :is(th, td) { min-width: 0; }` (`web/src/brain.css`) with the existing `overflow-wrap: anywhere`. It misses the guide's "rows in one line where they fit" and costs the owner readability of State, the word that tells which rows have Accept/Reject. Not blocking: the data, the actions and the 375 layout are right. Fix: give the narrow columns (`Type`, `State`, `Kind`) `white-space: nowrap`, or keep a `min-width` for them. This is the Supervisor's P3 ("Type column wraps") widened: State and Kind do it too, and it is on every learned row.
- **P2-2 The guide's AC 1 is stale.** It says decisions carry `why`; the code and PRD FR-161 carry `chosen` (the first line of what was chosen), because easy-brain's `decision list` prints no reason (`../easy-brain/src/core/decisions.rs` line 136 `"{}  {}  {place}  {}{answers}  > {first}"`; I checked it). The deviation is disclosed (Auto decision 2, PRD, README) and the reason holds, so I did not rate it P1 (a changed criterion). But `tasks/TASK_GUIDE_T185.md` AC 1 still reads `why`: the Supervisor should amend that one word, or the guide contradicts the code.
- **P3-1** Auto decision 2 cites `decisions.rs:135`; line 135 is `lines.push(format!(`, the quoted string is on line 136. Off by one.
- **P3-2** Shot `T185-2-2b-memory-open-printed-*` shows the Supervisor's scratch path (`/tmp/claude-1000/.../T185rig/...`) inside the fake's printed line. Harmless (a fake, a temp folder); noted only because the PNG is committed.

Observations, no action: Memory *Open* runs without an `Ask` (AC 3 asks only for Forget, Accept, Reject and the switch; it matches T184's View). The Supervisor's P2 (the `ux-evaluate` skill not run) is met by this review: 16 of 28 shots viewed, the verdict is in the Evidence UI rows. Not re-run: the leak suite (`rust/parity/leak_rust.py`, needs `rust/parity/.venv`); the Supervisor reported 0 hits and the leak change in the diff is only the route's labels. No real easy-brain, tmux or claude was run; the app was not started (the Supervisor's real-run shots were judged instead).


## Review 2 (reviewer, T185, commit 19e21154, 2026-12-19)

**Verdict: PASS** (0 P0, 0 P1, 0 P2, 3 P3). Fresh context, from the repo only; covers the fixes since 289001ff.

### Review 1 findings

| Finding | Handled? | Evidence |
|---------|----------|----------|
| P2-1 one-word cells break mid-word at 1280 | yes | `BrainView.jsx` wraps Memory Type, Learned State and Learned Kind in `<span className="brain-word">`; `brain.css` adds `.brain-word { white-space: nowrap; }`. Viewed `T185-2-2a-memory-1280.png` (Type `feedback`, `project`, `reference` whole) and `T185-2-4a-learned-1280.png` (State `proposed`, `accepted`, `rejected`, Kind `rule`, `habit` whole; Text column still wraps at spaces). Viewed `T185-2-2a-memory-375.png` and `T185-2-4a-learned-375.png`: label/value cards, no horizontal overflow, words whole. |
| P2-2 guide AC 1 `why` | yes, amendment accepted | Guide AC 1 now reads `{id, repo, at, asked, chosen}` with the dated reason ("`easy-brain decision list` prints the chosen text, not a reason; Auto decision 2, reviewer P2-2"). Acceptable: the criterion's intent (show each decision's content by repo, newest first) is kept; the old word named a field easy-brain does not print, so `why` was unbuildable; the change was disclosed (Auto decision 2, PRD, README) and is a one-word rename, not a narrowing; every other part of AC 1 is unchanged. |
| P3-1 citation line | yes | `../easy-brain/src/core/decisions.rs` line 136 is `"{}  {}  {place}  {}{answers}  > {first}",` (checked with `sed -n 125,145p`). Auto decision 2 cites 136. |

### Scope of the change

`git diff --stat 289001ff 19e21154`: 15 files = 10 re-taken PNGs in `docs/design/brain-parity/shots/`, `tasks/TASK_GUIDE_T185.md` (AC 1, one cell), `tasks/TASK_REVIEW_T185.md`, `web/src/BrainView.jsx` (+5 -3, the three span wraps), `web/src/brain.css` (+1). No Rust, no other code changed. Not touched Rust tests remain valid.

### Auto decisions block

Numbered 1 to 6 in order (the 6/5 swap from the earlier commit is fixed). Cited paths exist: decision 1 `tasks/TASK_GUIDE_T185.md:52` (line 52 is the quoted `**Depends on**: T184 ...`), 2 and 5 `../easy-brain/src/core/decisions.rs:136`, 3 the guide's AC 1, 4 `docs/design/brain-parity/user-steps.md` § 2 (the quoted sentence is line 40), 6 `CLAUDE.md` Hard-Stop Gate 1 (quoted sentence present).

### Rerun

- `npm test -- src/BrainView.test.jsx` (from `web/`) -> `Test Files 1 passed (1)`, `Tests 193 passed (193)`.
- `npm run build` -> built, only the chunk-size warning as before.
- Rust and the rest of web not rerun: no Rust or other web file changed since review 1 (full suites were green there).

### Findings

- **P0**, **P1**, **P2**: none.
- **P3-1** In the Memory table at 1280 a long note name still breaks mid-word (`feedback_sma/ll_tickets.md`, shot 2-2a). It is a long file name in a narrow Note column, not a one-word label, and a name has no space to break at; acceptable, and the 375 layout shows names whole-ish (breaks at `_`).
- **P3-2** Auto decision 5 is a record of the review-1 fixes, but its FACT cites `decisions.rs:136`, which supports only the P3-1 part of it. The path and line are real and the block is complete; the FACT is loosely matched to the decision.
- **P3-3** The report still ends with a `Paused:` line from an earlier auto-mode check ("decision 1 (`FACT`) is a choice ... must be `DEBATED` with exactly 2 Advocates named", report 2d2863fedf88). Decision 1 (build on branch T184 while T184 waits for the owner's merge) is a forced consequence of the guide's `Depends on: T184`, and its citation has the `path:line "quoted text"` shape, but the hook's line is not cleared by anything in these commits. It is the Supervisor's call (or the hook's rerun) whether to leave it, mark decision 1 DEBATED, or let the hook rewrite it; I did not edit it.

Not run: the app, leak suite, real easy-brain, tmux, claude. `verify` row left for the hook. Not merged, not pushed.
