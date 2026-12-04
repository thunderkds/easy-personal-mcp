# TASK_REVIEW — T150: Brain page 8, Start and Stop buttons

> **Safety rule for every run of this task, also `/verify`** (owner, 2026-12-03): never run the installed
> `easy-brain`, also not through the app, never stop the live chat or a live window, and never write in the real `~/.easy-brain`
> files. Start the server only with a temp `HOME` that holds its own `.easy-brain/` files and a fake `easy-brain`, and with
> `PATH=/usr/bin:/bin`. `EASY_PERSONAL_HOME` alone is not enough: the app also looks in `$HOME/.cargo/bin` and `$HOME/.local/bin`.
> Check `/proc/<pid>/environ` of the server before the first call.

> Sibling of `tasks/TASK_GUIDE_T150.md`. "Auto decisions" and BEFORE are by the Supervisor; the rest is filled by the reviewer (fresh context).

---

## Auto decisions

Mode: auto
1. The start condition holds: easy-brain's T035 is merged and installed (binary of 2026-12-03 22:27; its source and `docs/format.md` were read, the program was never run) — RULE: `tasks/TASK_GUIDE_T150.md § Mandatory Startup` ("Start condition")
2. The time limit of the four new commands is 30 s. It comes from the constants in easy-brain's source (15 s for its lock, then 10 s until a chat is seen) and was not measured with easy-brain's own tests — RULE: `tasks/TASK_GUIDE_T150.md § Approach` ("Give these four commands a limit of 30 s")
3. *Start* of the chat and of a window asks first too, because both routes need `confirmed: true` — RULE: `tasks/TASK_GUIDE_T150.md § Acceptance Criteria` (row 1)
4. The acting button of a start or a stop takes no click in the first 0.7 s, as T149's *Send*; *Pause* and *Resume* keep T144's behaviour — RULE: `tasks/TASK_GUIDE_T150.md § Files to Change (Predicted)` (the T144 tests are repointed in their labels only)
5. After a run that was cut off, "stopped" in the file is answered as "not known": easy-brain writes that word before it ends the window — RULE: `tasks/TASK_GUIDE_T150.md § Acceptance Criteria` (row 7)
6. `workspaces_parity::edge_store_python_values` fails in this worktree and is left as is — FACT: memory/learnings.md:752 "`edge_store_python_values` passes on `main`"
Checks: by the Supervisor, on the tree of the commit under review: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` — clean; `cargo test --workspace --no-fail-fast` — 1 failed (decision 6), all others passed; `parity/leak_rust.py` — 0 hits over 42 canaries; `npm test` — 2155 passed; `npm run build` — built; `drive.mjs` at 375px and 1280px — 40 runs of fast clicks ran nothing, no focused line under the top bar
Not done: merge (admin: after the auto verify pass); auto verify: not run yet; push (told not to); the owner's checks on the real programs: (a) start and stop the real chat, (b) stop and start one real window, (c) start the chat from the installed tray app, quit the tray, the chat still runs

Refused calls: `pre_bash` ("Auto-mode gate — cannot push/merge: cannot tell …") refused one long command that edited the page tests and ran them; the owner said to make the edits with the Edit tool and to run `npm test` alone, and so it was done. `pre_agent_step_limit` ("T150 has exceeded 90 tool calls without reaching Ready for Review … The counter has been reset automatically, so the next tool call for this task will be allowed.") refused one run of the screenshot script; the Supervisor stopped, and the owner said to go on.

---

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☐ pass / ☐ fail | |
| Verification command run | ☐ pass / ☐ fail | |
| Negative cases hold | ☐ pass / ☐ fail | |
| verify | ☐ pass / ☐ fail | |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☐ pass / ☐ fail | |
| Full smoke suite still green (no regression) | ☐ pass / ☐ fail | |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Visual regression (diff or verdict pasted)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Responsiveness at target viewports** | ☐ pass / ☐ fail / ☐ N/A | |

---

## Demonstration

**BEFORE** (the new tests before any implementation):

```
2026-12-04T10:27:21Z cargo test -p easy-personal-core --lib brain
the new tests did not compile: no `takes_aim`, `Aim`, `NoAim`, `window_state`, `chat_program`
cargo test -p easy-personal-rs --bin easy-personal-rs brain   (with stubs for the core)
test result: FAILED. 35 passed; 12 failed; 0 ignored; 0 measured; 498 filtered out
2026-12-04T10:36Z npm test -- src/BrainView.test.jsx
src/BrainView.test.jsx (151 tests | 44 failed)
```

**AFTER**: filled by the reviewer.

**DELTA**: filled by the reviewer.

**WITNESS**: filled by the reviewer.
