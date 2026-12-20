# TASK_REVIEW — T187: Brain tab parity 4 — chat UX

> Sibling of `tasks/TASK_GUIDE_T187.md`. Everything here is **filled by the reviewer at Stage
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

Reviewer: fresh-context reviewer, 2026-12-20, commit `e1f3ceabeaebc04a1314ba62e3316eabec7b395d` (branch T187), from the repo only.

**Verdict: PASS** (0 P0, 0 P1, 0 P2, 3 P3). Findings are listed after the Demonstration.

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `web/src/BrainChat.test.jsx` (new `T187:` describes: AC 1 timeline x3 tests, AC 2 Thinking x3, AC 3 Follow up x4, AC 4 no `/api/brain/chat` call in the follow-up test), `web/src/BrainView.test.jsx` (3 pins repointed, none deleted), `rust/crates/core/src/brain.rs` test `a_request_and_a_question_give_the_times_easy_brain_wrote_and_null_for_none_or_a_bad_one`, `rust/crates/app/src/api_tests.rs` (1 pin repointed). Grep: no `chat --detach` call added; the only `--detach` text in `web/src/BrainView.jsx` is the existing comment at line 261. |
| Verification command run | ☑ pass | `python3 scripts/agent_ws.py run -- bash -c 'cd web && npx vitest run src/BrainView.test.jsx src/BrainChat.test.jsx && npm run build'` -> ` Test Files  2 passed (2)` / `      Tests  244 passed (244)`; build `✓ built in 175ms` (only the existing chunk-size warning). |
| Negative cases hold | ☑ pass | Four mutations of `web/src/BrainView.jsx`, each `git diff --stat` = `1 file changed, 1 insertion(+), 1 deletion(-)`, each reverted with `git checkout`: M1 sort removed -> 2 failed (timeline order, no-time-last); M2 Thinking without the `answer === null && runs !== false` guard -> 1 failed (no-chat-running); M3 follow-up first line dropped from the POST -> 2 failed; M4 120 -> 12 characters -> 1 failed (`quotes the first 120 characters`). Tree clean afterwards (`git status`: only the untracked `.cargo/`, `web/node_modules`). The new core test was red before the code (BEFORE capture below). |
| verify | ☐ pass / ☐ fail / ☐ N/A | (left for the auto verify hook) |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Reviewed the whole `main...e1f3ceab` diff: `BrainView.jsx` (`BrainChat`, `RequestTurn`, `RequestBox`, new `timeline`, `Answer`, `QuestionTurn`, `Answered`, `LoopItem`, `ReportItem`, `followLine`), `brain.css`, `core/src/brain.rs` (`later_time`, `request`, `question`, `card`; the read's only consumers are `GET /api/brain` and `api_tests.rs`), PRD FR-143, README. Skipped: Settings/Windows/Needs-you code (not touched), other tabs. Checked the untouched-but-adjacent `NeedsYou` cards still sit above the box (test `an open question stands in the timeline and its card ... stays above the box`, and the screenshots). |
| Full smoke suite still green (no regression) | ☑ pass | `cd web && npx vitest run` -> `Test Files  66 passed (66)` / `Tests  2454 passed (2454)`. `cd rust && cargo test -p easy-personal-core` -> all `test result: ok` (23 passed; 1 ignored in the first group; no failure). `cargo test -p easy-personal-rs` -> all `test result: ok` (16, 5, 6, 9, 3, 30, 13, 7, 12, 7, 18, 52, 8, 12, 10, 8, 15, 1 passed; 0 failed). |
| **Companion score (easy-verifier)** | ☑ N/A | Not run: the companion tool was not used in this review. |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | Read 6 of the 12 implementer shots at 375 and 1280 (`docs/design/brain-parity/shots/T187-4-4-timeline-top-1280.png`, `-4-3-thinking-1280.png`, `-4-3-thinking-375.png`, `-4-2a-follow-up-box-375.png`, `-4-5-no-chat-running-375.png`) plus the Brain header: T171's chat look kept (right-aligned owner bubbles, left items for the brain), one list oldest first with a time on each item (Report 10:43 -> R1 10:48 -> Answer to R1 10:53 -> Q1 10:58 -> Your answer 11:03 ...), Follow up button under an answer, the `Follow-up to R2: "Why is T15 held?"` quote above the box with `No follow-up`, `Thinking… since 11:28:35 AM` under R3 (picked up), `Waits for the brain chat.` under each sent request when `Chat: not running`. Data on them is made up (`web-shop`, T9-T16). |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | CSS audit of the diff of `web/src/brain.css`: only `var(--space-*)`, `var(--fs-label)`, `var(--fs-note)`, `var(--color-control)` (defined at `web/src/tokens.css:59`); no new hard-coded colour or font. |
| **UI: Responsiveness at target viewports** | ☑ pass | 375 and 1280 screenshots read: no horizontal scroll, Send visible, the new buttons have `min-height: 44px`, text wraps with `overflow-wrap: anywhere`. Not re-rendered by me (no browser run); the screenshots are the implementer's. |

### Real run by the reviewer (API level, no browser)

Rig in `/tmp/claude-1000/s/547683934479/scratchpad/T187-reviewer/`: the built `easy-personal-rs serve --no-ingest` started with `env -i HOME=<rig>/home PATH=<rig>/bin:/usr/bin:/bin EASY_PERSONAL_HOME=<rig>/home/.easy-personal` (checked in `/proc/<pid>/environ`: exactly those three variables), made-up `config.json`, `loop.json`, `requests/R1..R3.json`, and a fake `easy-brain` that logs its arguments. No real `easy-brain` and no file of the owner's `~/.easy-brain` was read or copied. Output:

```
GET /api/brain -> requests: [('R3','done',None,None), ('R2','taken','2026-12-20T05:01:00Z',None), ('R1','done','2026-12-20T04:01:00Z','2026-12-20T04:10:00Z')]   chat_runs False
   (R3 is a file with no taken_at/done_at, like an older easy-brain: null, still readable)
POST /api/brain/request {"text":"Follow-up to R1: \"made-up request one\"\nand then?","confirmed":true} -> {"id":"R4"}
fake.log: "request add -"      (the only call; no `chat`)
R4.json text: "Follow-up to R1: \"made-up request one\"\nand then?"
GET /api/brain afterwards -> R4 sent, text the same two lines
```

The rig process was stopped by its own pid.

## Demonstration

> Anchors what this task delivered to an observable before/after pair. BEFORE has no `N/A` path:
> if the task changes executable code, BEFORE is a pasted, timestamped terminal capture taken
> **before any implementation commit exists**; if it does not (docs, templates, skill-instruction
> text), BEFORE is the **verbatim prior content** of what changed — a quoted excerpt, not a command.

**BEFORE** (Supervisor, worktree `wt-T187` on `98510a03`, before any implementation commit; the new core test is written, the code unchanged):

```
2026-12-20T04:22:37Z
$ grep -c -E "taken_at|done_at|answered_at|Follow up|Thinking" web/src/BrainView.jsx
0
$ cargo test -p easy-personal-core a_request_and_a_question_give (new test, code unchanged)
thread 'brain::tests::a_request_and_a_question_give_the_times_easy_brain_wrote_and_null_for_none_or_a_bad_one' (234640) panicked at crates/core/src/brain.rs:3050:9:
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 201 filtered out; finished in 0.00s
$ cd web && npx vitest run src/BrainView.test.jsx src/BrainChat.test.jsx
2026-12-20T04:22:44Z
 Test Files  2 passed (2)
      Tests  233 passed (233)
```

**AFTER** (Reviewer, worktree `wt-T187` on `e1f3ceab`, 2026-12-20T04:51:10Z):

```
$ grep -c -E "taken_at|done_at|answered_at|Follow up|Thinking" web/src/BrainView.jsx
10
$ cd web && npx vitest run src/BrainView.test.jsx src/BrainChat.test.jsx
 Test Files  2 passed (2)
      Tests  244 passed (244)
$ cd web && npx vitest run            -> Test Files  66 passed (66) / Tests  2454 passed (2454)
$ cargo test -p easy-personal-core / -p easy-personal-rs   -> every group `test result: ok`, 0 failed
real run (temp HOME, fake easy-brain): GET /api/brain gives taken_at/done_at; POST /api/brain/request with the follow-up line -> {"id":"R4"}; the only call logged: `request add -`
```

**DELTA**: The Brain chat is one list sorted by time (report, requests and their answers, questions and the owner's answers, the loop's last turn, each with its time), shows "Thinking… since <time>" under a request the brain took, or "Waits for the brain chat" when none runs, and *Follow up* on an answer sends a new request that starts with `Follow-up to <R-id>: "<first 120 characters>"`.

**WITNESS**: fresh-context reviewer, 2026-12-20, ran every command above itself on `e1f3ceab`; `memory/event-trace/T187.jsonl` does not exist in the worktree at review time, so the trace is not cited here (the Supervisor's BEFORE capture above is the only other run).

---

## Review findings (code-review and security-review, by the reviewer)

Verdict: **PASS** on `e1f3ceabeaebc04a1314ba62e3316eabec7b395d`. Acceptance criteria: AC 1 (one list by time, no-time last, stable order) pass; AC 2 (Thinking since, gone on answer, "Waits for the brain chat" with no chat) pass; AC 3 (Follow up quotes, POST starts with the fixed line, new request shows) pass; AC 4 (no `chat --detach` path) pass. The `code-review` and `security-review` skills were applied by hand against the diff (the Skill tool was not available to this reviewer).

| # | Sev | Finding |
|---|-----|---------|
| 1 | P3 | `timeline()` adds an answer item only when `answer !== null`, and *Follow up* lives on that item. A request with `state: "done"` and `answer: null` (the core read accepts it: `nullable(request_text)`) therefore has no *Follow up*, while AC 3 says "a done request has Follow up". Whether easy-brain ever writes a done request without an answer is not shown in this repo; if it does, the owner cannot follow up on it. Fix when needed: show *Follow up* on the request item of a done request, not on the answer item. |
| 2 | P3 | Process: the three out-of-list files (`rust/crates/core/src/brain.rs`, `rust/crates/app/src/api_tests.rs`, `tasks/TASK_GUIDE_T187.md` Q1/Q3) are declared in the guide's Questions Log Q3 with the reason, but no commit message carries an `Outside the list:` line. The reason holds (a request has only its sent time `at`; "since <time>" and answer times need `taken_at`/`done_at`/`answered_at`, which easy-brain already writes) and no acceptance criterion was changed. |
| 3 | P3 | A follow-up's first line counts toward the 8000-character limit (`chars` is taken from `full`), so a long typed text can be refused with the counter over the limit while the quote is not in the text field; the counter shows the true total, and *No follow-up* drops the line. Cosmetic. |

Security-review (Risk Medium): no finding. All file text (requests, answers, questions, report, loop line) is rendered as React text, never HTML (the repointed pin still asserts no `<b>`/`<i>` element appears in `.brain-item`). `taken_at`/`done_at`/`answered_at` pass through `time()`: a value that is not a time becomes null and never makes a file unreadable. The follow-up quote is built from the request text the server already marked hidden when it looks like a secret; a hidden request text gets no *Follow up* (test `a request that is not done, or whose text is hidden, has no Follow up`), and the quote is sent through the unchanged `POST /api/brain/request` path (confirmed, one `request add -` run, stdin only). No new route, no new file read, no write to `~/.easy-brain`, no `chat --detach`. Leak check: the 12 screenshots and the tests use made-up data (`web-shop`, `made-up`); none shows an owner's request or question.
