# TASK_REVIEW — T153: Live chat 3 — Chat frame

> Sibling of `tasks/TASK_GUIDE_T153.md`. Filled by the reviewer (fresh context, did not write the code) at Stage 4.

## Auto decisions

Mode: auto
1. A long card scrolls as a whole; the command alone gets no height limit and no scroll box. A first version had one and passed the pinned test only because its CSS rule stood on several lines; it was taken out, and `ChatFrame.test.jsx` now checks rules of any shape — RULE: `web/src/LiveAnswer.test.jsx:271` (T106, T107) and `tasks/TASK_GUIDE_T153.md:62` ("or are reached by scrolling the card")
2. While the New session form is open the page is as before this ticket, and the open chat stays below it with its text — RULE: `tasks/TASK_GUIDE_T153.md:172`
3. With a chat open, notices show at the top of the window — RULE: `tasks/TASK_GUIDE_T153.md:174`
4. The filters beside a chat are one button that names what is set — RULE: `tasks/TASK_GUIDE_T153.md:64`
5. `README.md` is changed, although it is not in the file table — RULE: `tasks/TASK_GUIDE_T153.md:177`
6. The lane check `EXCEEDS (files 20 > 14; lines 1141 > 500)` is accepted, the label stays C2 — RULE: `.claude/skills/code-review/SKILL.md § Phase 0 — Determine Scope` (warn-only)
7. One failure of `LiveTerm.test.jsx` stays unexplained; no comparison with `main` — RULE: `tasks/TASK_REVIEW_T153.md § Known before the review` (the owner's answer, 2026-12-04)
8. `AppControls` is no longer one component: Interrupt stands beside Send, Stop in the header, Close in *Details*, and the three still share one request at a time (`useAct`). The guide says both "`AppControls` stay whole" and "Interrupt stands beside Send" — RULE: `tasks/TASK_GUIDE_T153.md:155` (the place it names) and `tasks/TASK_GUIDE_T153.md:57`
9. On a phone *Changes* stands on the second line of the header, although the mock-up leaves it out — RULE: `tasks/TASK_GUIDE_T153.md:57`, and the guide's § UI / Design Acceptance Criteria ("this guide wins")
Checks: tests `npm --prefix web test` — 57 files, 2043 passed in each of the 6 full runs before the commit, one run before them with 1 failure (decision 7); `npm run build` and `scripts/check_static.py` — ok; reviews: `code-review` and `security-review` loaded by the Supervisor for the mechanical checks on `main...5435a6d6` (no unsafe HTML, new request, storage or link; no forbidden file), `Reviewer: T153` on `5435a6d6` — running; real run `run.py <static> <out> states.mjs` on the commit's page, made-up data, throwaway HOME — printed 109 `ok` and no other line (auto-checked, not /verify)
Memory: `decisions.md` — 2026-12-03, Live as a chat screen (T151-T153), status of T153; `learnings.md` — 2026-12-04, a CSS test that reads lines, and a refused comparison (T153); `MEMORY.md` gets its lines after the merge
Not done: merge (admin: after the auto verify pass); push (told not to); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours); auto verify: not started, it waits for the review
Paused: auto-mode check failed — no test run in memory/event-trace/T153.jsonl — write /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T153/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID with the task ID (minimal-track step 1): `mkdir -p /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T153/.claude/hooks/.state/active_task.d && printf '%s\n%s\n' "T153" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > /home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T153/.claude/hooks/.state/active_task.d/$CLAUDE_CODE_SESSION_ID`, then rerun the task's tests so the trace records them under the task, then stop [report 9daa1387534f]

## Known before the review (note by the Supervisor, 2026-12-04)

**One test failure without an explanation.** In one full run of `npm test`, `web/src/LiveTerm.test.jsx` › "the page asked to open a started terminal session (wantedApp term:<id>): its panel opens once it is listed" failed (1 failed, 2042 passed). Only a comment in `web/src/LiveRename.test.jsx` had changed since the full run before it, which passed. The error text of the failure was not kept. The 6 full runs after it all passed (2043 of 2043 each).

A timing race in the test (it reads `FakeSocket.last` right after the lazily loaded panel shows) is only a guess. It is not proven, and it is not ruled out that the change of this ticket has a part in it. A comparison with `main` under load was refused by the auto-mode gate ("cannot tell") and was not run in any form; the owner decided to go on without it. The reviewer is asked to look at this failure.

## First review, not finished (note by the Supervisor, 2026-12-04)

A first reviewer worked on `5435a6d6` and gave **no verdict**. They stopped at a refused command, as told:

```
sleep 120; ls /tmp/claude-1000/s/596574547852/scratchpad/ui/ | grep r-st; cat /tmp/claude-1000/-home-hungnguyenhuu--easy-brain-worktrees-easy-personal-mcp-T153/791f42e0-e9e5-4b0f-89c0-9e3ccfa1e0e5/tasks/b6vjur2h0.output | head -50
```

The text was: "Blocked: sleep 120 followed by: ls … To wait for a condition, use Monitor with an until-loop … To wait for a command you started, use run_in_background: true. Do not chain shorter sleeps to work around this block." The command was not run in another form. The brain decided on 2026-12-04: it was only a wait on the reviewer's own job, a tool rule and not a gate; the review starts again in full on the commit after the fixes, with a fresh reviewer.

What the first reviewer named, fixed test first after `5435a6d6`: *Changes* was hidden on a phone until *Details* was open (P2); in a window 400 px high with *Details* open the conversation was 8 px high (P3); the error of a refused *Close* went away with *Details* (P3). On the unexplained failure they found no repeat in 3 full runs and 15 runs of the file alone.
