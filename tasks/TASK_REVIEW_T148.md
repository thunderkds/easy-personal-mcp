# TASK_REVIEW — T148: Brain page 6, request box

> **Safety rule for every run of this task, also `/verify`** (owner, 2026-12-03): never run the installed
> `easy-brain`, also not through the app, never send a request to the live brain, and never write in the real `~/.easy-brain`
> files. Start the server only with a temp `HOME` that holds its own `.easy-brain/` files and a fake `easy-brain`, and with
> `PATH=/usr/bin:/bin`. `EASY_PERSONAL_HOME` alone is not enough: the app also looks in `$HOME/.cargo/bin` and `$HOME/.local/bin`.

> Sibling of `tasks/TASK_GUIDE_T148.md`. "Auto decisions" is by the Supervisor; the rest is filled by the reviewer (fresh context).

---

## Auto decisions

Mode: auto
1. One runner for the switch and the request, with the lock held by the caller; the switch keeps its own rule at the time limit — RULE: `tasks/TASK_GUIDE_T148.md § Approach`
2. A file name that is not `R<n>.json` in easy-brain's own form (`R2x.json`, `R05.json`) is no request and is not listed; a request whose file is broken, a link or of another version is listed with its id and its status — RULE: `tasks/TASK_GUIDE_T148.md § Success Criteria` (row 4) and easy-brain `docs/format.md § requests/<id>.json`
3. A text in which nothing can be seen (hidden characters and white space only) counts as empty, 400 — RULE: easy-brain `docs/format.md § Characters that cannot be seen`
4. When the new files cannot all be read and none holds the text, the error says "not known" — RULE: `tasks/TASK_GUIDE_T148.md § Approach` (Success rule)
5. One made-up server answer in `web/src/App.test.jsx` got the new `requests` part; the real server always sends it — RULE: `.claude/skills/code-review/SKILL.md § Phase 0.5` (stale references)
6. `workspaces_parity::edge_store_python_values` fails in this worktree and is left as is — FACT: memory/learnings.md:752 "`edge_store_python_values` passes on `main`"
Checks: tests `cargo test --workspace --no-fail-fast` — 1546 passed, 1 failed (decision 6), 30 ignored; `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` — clean; `npm test` — 2046 passed; `npm run build` — built; `parity/leak_rust.py` — 0 hits over 42 canaries; reviews: `code-review` and `security-review` by the Supervisor (no P0 to P2) and by one fresh-context `Reviewer: T148` (below); real run `easy-personal-rs serve` on a throwaway `HOME` with a fake `easy-brain`, 6 states at 375 and 1280 — printed `Sent as R1` after Enter twice with one request saved, no sideways scroll, no control under 44px (auto-checked, not /verify)
Memory: pending
Not done: merge (admin: after the auto verify pass); auto verify: running (T182); push (told not to); a request to the live brain (yours: the guide's test plan); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)

Refused commands of the Supervisor: one read-only `ls` with shell variables, to find the easy-brain repo and the installed program, was refused by the auto-mode gate ("cannot tell: the command may run git push, merge or pull in a hidden form"). Reported; not tried in another form. That easy-brain's T033 is installed is taken from the owner's request; `docs/format.md` on its `main` was read and describes `requests/`.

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

**BEFORE** (2026-12-04T04:50:40Z, the new tests before any implementation; `cargo test -p easy-personal-rs --bin easy-personal-rs brain`):

```
thread 'brain_routes::tests::a_request_goes_in_on_standard_input_only_and_its_id_is_answered' panicked at crates/app/src/brain_routes.rs:701:13:
  left: (404, Null)
 right: (200, Object {"id": String("R1")})
test result: FAILED. 18 passed; 10 failed; 0 ignored; 0 measured; 498 filtered out
```

**AFTER**: [reviewer]

**DELTA**: [reviewer]

**WITNESS**: [reviewer]
