# TASK_REVIEW — T155: Live chat 4 — Small open points of the chat frame

> **Safety rule for every run of this task, also `/verify`**: type, send, queue, answer, interrupt or stop nothing in a real
> session of the owner, and open no real conversation. Never run the installed `easy-brain`. Start the server only with a temp
> `HOME`, a temp `EASY_PERSONAL_HOME` and `PATH=/usr/bin:/bin`, on made-up data. Leave the owner's running app and its port alone.

> Sibling of `tasks/TASK_GUIDE_T155.md`. "Auto decisions" and "Supervisor's real run" are by the Supervisor (who wrote the code);
> the rest is filled by the reviewer (fresh context).

---

## Auto decisions

Mode: auto
1. The cases for `wantedApp`, `wantedId` and a chat that went away by *Close* are in `ChatFrame.test.jsx`, the ones for *Dock back* in `LiveTerm.test.jsx` — RULE: `tasks/TASK_GUIDE_T155.md § Files to Change (Predicted)`
2. The group name in `web/src/LiveAppPanel.test.jsx:67` ("the panel header") stays — RULE: `tasks/TASK_GUIDE_T155.md § Requirement (Pillar 1)` (out of scope)
3. The header's second line is 14 px; it is written down and not judged — RULE: `tasks/TASK_GUIDE_T155.md § Approach`
Checks: tests `npm test` in `web` — 2085 passed, 57 files; `npm run build` — built; `python3 scripts/check_static.py` — `check_static: ok`; reviews — running; real run: `easy-personal-rs serve` on a throwaway `HOME`, driven over Chrome's debug port at 375 and 1280, on `main` and on the branch — see "Supervisor's real run" (auto-checked, not /verify)
Memory: not run yet
Not done: merge (admin: after the auto verify pass); auto verify: running (T182); push (told not to)

## Supervisor's real run (2026-12-04, build of `dd5e2e12` beside a build of `main`)

Driver: `/tmp/claude-1000/s/087614117272/scratchpad/ui/run.py` with `t155.mjs` (a copy of T153's driver). Server: the debug build of the T153 worktree (T155 changes no Rust) with `--static-dir`, temp `HOME`, `PATH=/usr/bin:/bin`. The list, the sessions and the answers are made up inside the page; the only write was one `POST /api/app-sessions`, answered in the page. No exception in the page.

Computed font sizes (Success Criterion 7), the same at 375x812 and 1280x800, root 16 px:

| Element | Size |
|---|---|
| `.turn-user > .turn-text` | 16px |
| `.md p` | 16px |
| `.md li` | 16px |
| `.prompt-text` | 16px |
| `.prompt-summary` | 16px |
| the box's `textarea` | 16px |
| header, second line (`.chat-head p`; not body text) | 14px |

Where *Back* leaves the page (`scrollY`; the focused row was in view each time):

| Flow | `main` 375 | branch 375 | `main` 1280 | branch 1280 |
|---|---|---|---|---|
| a row far down clicked, *Back* | 7412, as before the click | 7412, as before the click | 191, as before the click | 191, as before the click |
| then *New session*, its chat opens, *Back* | 503 | 503 | 191 (the old place) | 0 |
| a row clicked again, *Back*, then *Dock back* of a terminal, *Back* | 639 | 430 | 191 | 191 |

Where `main` and the branch are the same at a flow with no place, the browser itself left the page there or the focus brought the row into view. Pictures: `card`, `chat`, `term` and `back-click` at both widths are the same pixel by pixel on `main` and the branch; only `back-dock-375` and `back-new-1280` differ. Folders `out-main/` and `out-t155/` beside the driver.

The mutant for point 1 (`framed = selected !== null && form === null`, `web/src/LiveView.jsx | 7 +++++--` in `git diff --stat` together with the change): `× does not mark an open terminal as a chat (T155)`, `AssertionError: expected 'true' to be undefined`, `1 failed | 36 passed (37)`. Undone.

---

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☐ pass / ☐ fail | [test file path(s) — required before Done] |
| Verification command run | ☐ pass / ☐ fail | [paste actual output] |
| Negative cases hold | ☐ pass / ☐ fail | [paste the red run against the prior content, or the mutation diff (`git diff --stat`, non-empty) before each verdict] |
| verify | ☐ pass / ☐ fail / ☐ N/A | [leave it: the auto verify hook writes this row, with its run record. If you ran /verify yourself, tick pass and make the whole Notes cell "/verify by the user, session <id>, commit <sha>" (the full 40-character commit). The merge gate counts no other row, even with the word "pass" in it] |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☐ pass / ☐ fail | [what was reviewed vs. skipped, and why] |
| Full smoke suite still green (no regression) | ☐ pass / ☐ fail | |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☑ N/A | N/A: no easy-verifier session was run for this ticket (C1, Low). |
| **UI: Visual regression (diff or verdict pasted)** | ☐ pass / ☐ fail / ☐ N/A | [screenshot path or LLM verdict — required for UI tasks, Hard-Stop Gate 6] |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☐ pass / ☐ fail / ☐ N/A | [method used + output] |
| **UI: Responsiveness at target viewports** | ☐ pass / ☐ fail / ☐ N/A | [viewports tested, any overflow findings] |

---

## Demonstration

**BEFORE** (2026-12-04T08:49:50Z, the new tests before any implementation commit; `npm test -- src/ChatFrame.test.jsx src/LiveTerm.test.jsx`):

```
 FAIL  src/ChatFrame.test.jsx > where Back leaves the list (T155) > a chat opened by wantedApp > after an earlier open from the list: Back scrolls nowhere and the focus goes to its row
 FAIL  src/ChatFrame.test.jsx > where Back leaves the list (T155) > a chat opened by wantedId > after an earlier open from the list: Back scrolls nowhere and the focus goes to its row
AssertionError: expected "vi.fn()" to be called 1 times, but got 2 times
 Test Files  2 failed (2)
      Tests  4 failed | 57 passed (61)
```

The other two red cases: "a chat that went away by Close leaves no place for the next one that opens by itself" and "Back after Dock back scrolls nowhere when no session was open, and the focus goes to the row of the terminal (T155)".

**AFTER**: [reviewer]

**DELTA**: [reviewer]

**WITNESS**: [reviewer]

---

## Independent review

[reviewer]
