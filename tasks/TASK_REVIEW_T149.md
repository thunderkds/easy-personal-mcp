# TASK_REVIEW — T149: Brain page 7, the Approval box

> **Safety rule for every run of this task, also `/verify`** (owner, 2026-12-03): never run the installed
> `easy-brain`, also not through the app, never answer a live question, and never write in the real `~/.easy-brain`
> files. Start the server only with a temp `HOME` that holds its own `.easy-brain/` files and a fake `easy-brain`, and with
> `PATH=/usr/bin:/bin`. `EASY_PERSONAL_HOME` alone is not enough: the app also looks in `$HOME/.cargo/bin` and `$HOME/.local/bin`.

> Sibling of `tasks/TASK_GUIDE_T149.md`. "Auto decisions" and BEFORE are by the Supervisor; the rest is filled by the reviewer (fresh context).

---

## Auto decisions

Mode: auto
1. The field names, the hash and its rule come from easy-brain's `docs/format.md`; a file whose hash is not that of its content is not read — RULE: `tasks/TASK_GUIDE_T149.md § Approach` ("Check these names again at the start") and easy-brain `docs/format.md § questions/<id>.json`
2. A permission question takes no Yes unless the command is shown whole and each character as it is; white space other than space, tab and line break counts as "not as it is" — RULE: `tasks/TASK_GUIDE_T149.md § Acceptance Criteria` (row 7)
3. An answered question whose text is hidden is not listed: it needs nothing more from the owner — RULE: `tasks/TASK_GUIDE_T149.md § Acceptance Criteria` (rows 8 and 9)
4. T146's list of waiting report parts is replaced by the cards; the report keeps its blocks, and the box says so when the report names more than the cards — RULE: `tasks/TASK_GUIDE_T149.md § Files to Change (Predicted)` (the T146 tests are repointed to the question files)
5. `workspaces_parity::edge_store_python_values` fails in this worktree and is left as is — FACT: memory/learnings.md:752 "`edge_store_python_values` passes on `main`"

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
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☑ N/A | N/A: easy-verifier does not see this path. |
| **UI: Visual regression (diff or verdict pasted)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Responsiveness at target viewports** | ☐ pass / ☐ fail / ☐ N/A | |

---

## Demonstration

**BEFORE** (the new tests before any implementation):

```
2026-12-04T08:20:46Z cargo test -p easy-personal-core --lib brain
test result: FAILED. 22 passed; 10 failed; 0 ignored; 0 measured; 114 filtered out
2026-12-04T08:20:53Z cargo test -p easy-personal-rs --bin easy-personal-rs brain
an_option_runs_answer_with_the_id_the_hash_and_its_number: left: (404, Null)  right: (200, Object {"id": String("Q7")})
test result: FAILED. 27 passed; 9 failed; 0 ignored; 0 measured; 498 filtered out
2026-12-04T08:24:51Z npm --prefix web test -- src/BrainView.test.jsx
Failed Tests 42
```

**AFTER**:

**DELTA**:

**WITNESS**:

---

## Independent review
