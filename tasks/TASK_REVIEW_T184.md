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
Paused: <only when a stop that stays paused the task: which one, and why>
Checks: tests `<command>` — <result>; reviews <skill — result>; real run `<command>` — printed `<what it printed>` (auto-checked, not /verify)
Memory: <each entry the memory pass wrote, as `file — entry` | nothing new>
Not done: merge (yours); <auto verify: running (T182) | auto verify: <result> | /verify (yours), with [admin] only after the one retry also ended blocked>

-->

Mode: auto
1. The page runs `easy-brain next` and the action commands; `next` is parsed into typed rows (rows whose repo is not in a fresh `config.json` or whose id fails `is_ticket` are dropped and counted); each action answers its printed lines, capped at 40 lines / 8 KiB, cleaned, hidden whole on a secret match, never stored; DDR-0014 amends DDR-0012 decision 1 — DEBATED: option A (Advocate 1: A plus typed `next` rows; Advocate 2: B, port `next` to file reads and drop all output; Advocate 3: C-minus, typed `next` rows and `{ok, reason}` from a closed phrase table); the owner's words "ready tickets (easy-brain next)" and "every action runs the installed easy-brain CLI" rule out B, and "parity with Brain Assistant" (`easy-brain/brain-assistant/src/worker.rs:385` `Controlled {`) favours A over C ⚠ decided for you — please review
2. `send` passes the text as one argument after `--` into the named window, never into the brain chat; DDR-0014 amends DDR-0012 amendment rule 2 for `send` only — FACT: docs/ddr/0012-brain-page-files-only.md:69 "2. An argument list, never a shell. Free text goes on standard input, never as an argument, and never into a terminal." (`easy-brain send` has no standard-input form; all three Advocates named the conflict)
3. One route `POST /api/brain/run` with a closed act table — RULE: rust/crates/app/src/brain_routes.rs:16 "It runs with fixed arguments, never a shell"
4. No path of the page or the server starts the brain chat — RULE: the owner's request of 2026-12-19 ("Never auto-start the brain chat"), tasks/TASK_GUIDE_T184.md § Questions Log Q3
5. The real run uses a copy of `~/.easy-brain` under a temp `HOME` and a fake `easy-brain` — RULE: memory/MEMORY.md "Never run the real easy-brain" (owner 2026-12-03)
6. The implementer is spawned on `claude-opus-5-5` (C3 row of the model table), not the guide's `claude-fable-5-2` — RULE: PROJECT_SPEC.md § CLI Model Table
7. T186's timer switch reads `unavailable` when the installed easy-brain has no `timer` command — FACT: tasks/TASK_GUIDE_T186.md § Questions Log Q1 (`easy-brain timer --help` printed "error: unrecognized subcommand 'timer'" on 2026-12-19)
Checks: tests `cargo test -p easy-personal-core brain` 44 passed, `cargo test -p easy-personal-rs brain_routes` 50 passed, `cargo test --workspace` (implementer) app 599 passed, clippy clean; `npx vitest run src/BrainView.test.jsx` 186 passed, full web 2422 passed, build ok; leak suite 0 hits; reviews: Supervisor code-review 0 P0, 0 P1, 0 P2, 2 P3 (held reason split at the last ` -- `; window buttons 2 by 2 at 1280, the card is 660 px wide), security-review no high-confidence finding (guard on both routes, closed act table, values after `--`, secret check on all printed lines); Supervisor fix: the loop reads as stopped after twice `every` but never before 600 s, as easy-brain `docs/format.md` says (test first, `8e68ad66`); real run (implementer) on a copy of `~/.easy-brain` with a fake `easy-brain`: 32 screenshots in `docs/design/brain-parity/shots/`, ux-evaluate pass at 375 and 1280 (auto-checked, not /verify)
Memory: pending — the memory pass runs after the review
Not done: merge (admin: after the auto verify pass); auto verify: not started yet; readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☐ pass / ☐ fail | [test file path(s) — required before Done] |
| Verification command run | ☐ pass / ☐ fail | [paste actual output] |
| Negative cases hold | ☐ pass / ☐ fail | [paste the red run against the prior content, or the mutation diff (`git diff --stat`, non-empty) before each verdict] |
| verify | ☐ pass / ☐ fail / ☐ N/A | [leave it: the auto verify hook writes this row, with its run record. If you ran /verify yourself, tick pass and make the whole Notes cell "/verify by the user, session <id>, commit <sha>" (the full 40-character commit). The merge gate counts no other row, even with the word "pass" in it] |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☐ pass / ☐ fail | [what was reviewed vs. skipped, and why] |
| Full smoke suite still green (no regression) | ☐ pass / ☐ fail | |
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
