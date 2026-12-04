# TASK_REVIEW — T156: Live chat 5 — Automatic messages fold

> **Safety rule for every run of this task, also `/verify`**: open no real conversation, and send, queue or answer nothing in a
> real session of the owner. Never run the installed `easy-brain`. Start the server only with a temp `HOME`, a temp
> `EASY_PERSONAL_HOME` and `PATH=/usr/bin:/bin`, on made-up data. Leave the owner's running app and its port alone. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T156.md`. "Auto decisions" and "Supervisor's real run" are by the Supervisor (who wrote the code);
> the rest is filled by the reviewer (fresh context).

---

## Auto decisions

Mode: auto
1. `origin`, `prompt` and `source_uuid` of a queued message are read from the attachment, not from the record around it: checked in the program (Claude Code 2.1.336) with the owner's yes — RULE: `tasks/TASK_GUIDE_T156.md § Approach` (facts checked)
2. A text that this app sent only to another session gives `note`, not `auto` (a fork can carry the record over), and so does every unknown feedback once a sent text was pushed out of the list — RULE: `tasks/TASK_GUIDE_T156.md § Acceptance Criteria` (8: never `auto`)
3. A text with both `<bash-stdout>` and `<bash-stderr>` is not one element, so it stays the owner's bubble as today — RULE: `tasks/TASK_GUIDE_T156.md § Approach` (table: "one element")
4. The page lists a typed message that comes again with the same id at another offset once — RULE: `tasks/TASK_GUIDE_T156.md § Edge Case Checklist` (`source_uuid`)
5. `edge_store_python_values` is left alone: it passes on `main` and fails in two worktrees under a hidden folder, one of them without this change — RULE: `tasks/TASK_GUIDE_T156.md § Files to Change (Predicted)`
Checks: tests `npm test` in `web` on the tree of `41adeb09` — 2138 passed, 57 files; `npm run build` — built; `python3 scripts/check_static.py` — `check_static: ok`; `cargo fmt --check` — clean; `cargo clippy --workspace --all-targets -- -D warnings` — clean; `cargo test --workspace --no-fail-fast` — one failure, `edge_store_python_values` (below); `python3 parity/leak_rust.py` — `0 hits over 42 canaries, 1535 surfaces`, no failed check; real run: `easy-personal-rs serve` on a throwaway `HOME` — see "Supervisor's real run" (auto-checked, not /verify)
Memory: pending until the auto verify pass
Not done: merge (admin: after the auto verify pass); auto verify: not run yet; push (told not to)

Refused commands of the Supervisor, each reported, each followed by the owner's yes: (1) a read-only search of the Claude Code program, "Auto-mode gate — cannot push/merge: • cannot tell"; (2) one long command for the golden file, the page tests and `npm test`, the same text; after that files were written only with the Edit and Write tools, and tests and git run as short single commands; (3) a plain `grep` at the step limit ("T156 has exceeded 90 tool calls without reaching Ready for Review ...").

`edge_store_python_values`, checked on 2026-12-04 with `cargo test -p easy-personal-core --test workspaces_parity`: main checkout (`d4c1cf24`) 9 passed, 0 failed; T153 worktree (no T156 code, also under `~/.easy-brain`) 8 passed, 1 failed, with the same assertion at `workspaces_parity.rs:795`; T156 worktree the same 1 failed.

## Supervisor's real run (2026-12-04, build of `41adeb09` beside an earlier build)

Driver: `/tmp/claude-1000/s/959948155363/scratchpad/ui/run.py` with `t156.mjs`. The transcripts are made up and written into a throwaway `HOME`; the real server reads them and the real page draws them, nothing is mocked and nothing is sent. Earlier build: the T153 binary with the page of T155 (both without T156). Pictures: `out-t156/` and `out-main/` beside the driver. No exception in the page.

| What | earlier build | branch |
|---|---|---|
| right-hand "You" bubbles in the brain chat (three were typed) | 9: the raw command tags, 6 raw reports, 1 typed, 1 unknown marker | 3: `/loop 10m look at the board` and the two typed texts, one of them typed while Claude worked |
| automatic messages | raw, or "5 other records" | "12 automatic updates", "1 automatic update" |
| feedback of a hook the app did not send | "Reply from the app" | "Stop hook feedback", on the left |
| `<task-notification>` in sight with all lines closed | yes | no |
| a session without automatic messages, 375 and 1280 px | | the same picture, pixel by pixel (4 of 4) |

The line opens with Enter, keeps the focus and stays open over a refresh. It is 44 px high at 375 px with touch, 32 px at 1280 px. Opened text, note, closed line and steps line are 16 px. No sideways scroll at either width; a long path wraps.

**"Reply from the app" was seen only in the route test** (`transcript_route.rs`, a fake `hook ask` client), not in the real app: the answer bridge was off in the throwaway `HOME`. So the real run shows feedback as a `note` only, never as `reply` or `auto`.

## Open points

- A summary can carry a queued message over (`carriedByCompaction`). What its id is then was not checked; with another id the message could show twice.
- A text that an earlier run of the app sent just before it ended, whose record is written after the next run began to listen, would be `auto`. This is the guide's rule taken literally.
- Once a text was pushed out of the list, every feedback the app does not know is a `note` for the rest of that run.

---

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☐ pass / ☐ fail | |
| Verification command run | ☐ pass / ☐ fail | |
| Negative cases hold | ☐ pass / ☐ fail | |
| verify | ☐ pass / ☐ fail / ☐ N/A | |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☐ pass / ☐ fail | |
| Full smoke suite still green (no regression) | ☐ pass / ☐ fail | |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Visual regression (diff or verdict pasted)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Responsiveness at target viewports** | ☐ pass / ☐ fail / ☐ N/A | |

---

## Demonstration

**BEFORE** (2026-12-04, 17:45, the new page tests before any page code and before any commit; `npm test -- src/steps.test.js src/Steps.test.jsx src/TranscriptContract.test.jsx --reporter=dot`):

```
 FAIL  src/Steps.test.jsx > automatic messages (T156) > in a row are one closed line with their number, other records not counted
AssertionError: expected [] to deeply equal [ '12 automatic updates', …(1) ]
 FAIL  src/TranscriptContract.test.jsx > the page over the route's own answer > draws every entry of the session golden answer: its exact text and its tool names, and no cannot-show line
AssertionError: expected '9 of 26 entries cannot be shown on th…' not to match /entries cannot be shown on this page/
 Test Files  3 failed (3)
      Tests  14 failed | 66 passed (80)
```

**AFTER**:

**DELTA**:

**WITNESS**:

---

## Independent review

