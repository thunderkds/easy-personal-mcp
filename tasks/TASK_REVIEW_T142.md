# TASK_REVIEW — T142: Stop hold follow-up (T141 review): missing tests and stale comments

## Auto decisions

Mode: admin
1. Each test is built to kill exactly one mutant named in the T141 review (P2 1, P2 2, P3 5) — FACT: tasks/TASK_REVIEW_T141.md "## Reviewer findings" (P2 1, P2 2, P3 5 name the mutants)
2. The expired-watch assert goes into `a_stop_of_an_sdk_session_or_an_unlisted_one_is_not_held`, the one test with a real listing (so the listing grace exists to be spent); the other two Rust asserts extend the T141 watch tests — FACT: rust/crates/app/src/answer_bridge.rs `listed_soon` waits `LISTED_GRACE` only for a session the listing does not show
3. Reviewer P3 1 taken (expired record dated 1 ms back, no tie with `now()`); P3 2 left: AC 1 asks for both asserts in one test — RULE: .claude/skills/code-review/SKILL.md § Severity Scale (P3 optional)
4. `workspaces_parity::edge_store_python_values` fails on this branch and on `main`; left as is — FACT: tasks/TASK_REVIEW_T139.md:14 "`edge_store_python_values` fails on this branch and on `main`"
Checks: tests (2026-12-01, branch `T142`) `cd rust && cargo test --workspace --no-fail-fast` — passed 1495 failed 1 (`edge_store_python_values`, decision 4) ignored 30; `cargo fmt --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean; `cd web && npm test` — `Test Files 51 passed (51)`, `Tests 1712 passed (1712)`
Memory: none (no new pattern; the mutant method is already the T141 record's)
Not done: merge (admin: local `main` only after the auto verify pass, no push, by the request); `html-report` pages and the companion score not made; T141 reviewer P2 4 (`ux-evaluate` of T141) and the desktop-window `hasFocus()` check stay out of scope (guide)

## Review findings (independent reviewer)

Reviewer: T142. Date: 2026-12-01. Commit `967a1f4`, diff `main...T142`, 3 files. **Verdict: pass.** P0 0, P1 0, P2 0, P3 2.

| # | Sev | File | Conf | Finding | Outcome |
|---|---|---|---|---|---|
| 1 | P3 | `rust/crates/app/src/answer_bridge.rs` (expired-watch assert) | 60 | `Instant::now()` inserted as the record's end; an exact tie with `wanted`'s `now()` is possible in theory | fixed: `Instant::now() - MS(1)` |
| 2 | P3 | `web/src/ReplyBox.test.jsx` (waiting-prompt test) | 50 | not checked which of the two asserts (no watch, no toggle) the mutant trips | kept: AC 1 asks for both |

AC 6 confirmed by the reviewer: Rust hunks are two doc comments and lines inside `mod tests`; `api.js` a doc comment; `Composer.jsx` and `ReplyBox.jsx` untouched. AC 5: the three comments match the code (`useAttending`, `FAST` fields, module doc). The reviewer ran `answer_bridge::` 7 times (3 serial, 4 parallel): all pass.

### Mutants (Supervisor, then repeated by the reviewer; each undone)
| Mutant | Fails | Output |
|---|---|---|
| `holdable` without `&& !s.pending` (`Composer.jsx`) | `is not sent, and no toggle is shown, for a bridged session that waits on a prompt` | `Tests 1 failed \| 28 passed (29)` |
| no `if (timer !== null) return undefined` (`ReplyBox.jsx`) | `focus and visibilitychange while attended start no second interval: one call per 20 s, none after close` | `Tests 1 failed \| 28 passed (29)` |
| interval calls `call` without the `attended()` re-check | `focus lost with no event stops the calls at the next tick` | `Tests 1 failed \| 28 passed (29)` |
| `wanted`: `.is_some()` (expired record counts) | `a_stop_of_an_sdk_session_or_an_unlisted_one_is_not_held` | `test result: FAILED. 50 passed; 1 failed` |
| `watch`: `if moved && false` (no version bump) | `only_an_attended_or_marked_session_is_held` | `test result: FAILED. 50 passed; 1 failed` |
| cap check without `&& !contains_key(session_id)` | `the_watch_records_are_capped_expire_and_go_with_the_app` | `test result: FAILED. 50 passed; 1 failed` |
| all undone | — | `answer_bridge::` `51 passed`; `ReplyBox.test.jsx` `29 passed` |

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `web/src/ReplyBox.test.jsx` (AC5 block: waiting prompt, one-interval guard, focus lost with no event); `rust/crates/app/src/answer_bridge.rs` `mod tests` (expired watch, version on watch, known id at the cap) |
| Verification command run | ☑ pass | `cargo fmt --check` clean; clippy `-D warnings` clean; `cargo test --workspace --no-fail-fast` → `passed 1495 failed 1 ignored 30` (`edge_store_python_values`, decision 4); `npm test` → `Tests 1712 passed (1712)` |
| Negative cases hold | ☑ pass | each of the 6 named mutants fails its new test (table above) |
| verify | ☑ pass | auto-run by hook, session f1ff046c-1234-4746-b952-d884e271ac36, commit 3ac6117172522b57e39c32d8004e8afc1d5426d8, log .claude/verify-runs/T142-3ac611717252.log — pass |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | `main...T142`, 3 files; mutants in `Composer.jsx`, `ReplyBox.jsx`, `answer_bridge.rs` only |
| Full smoke suite still green (no regression) | ☑ pass | the two suites above |
| **Companion score (easy-verifier)** | ☑ N/A | not run (optional tool) |
| **UI: Visual regression (diff or verdict pasted)** | ☑ N/A | no UI change: tests and comments only |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ N/A | no style change |
| **UI: Responsiveness at target viewports** | ☑ N/A | no UI change |

## Demonstration

**BEFORE** (T141 review, commit `ef64b64`, 2026-11-29, before this task): "survived: `!s.pending`, tick re-check, interval guard" (web, 1708 passing) and "survived: the three in P3 5" (Rust, 51 `answer_bridge::` tests passing).

**AFTER** (`T142`): each of those 6 mutants fails exactly one new test (`Tests 1 failed | 28 passed (29)`; `test result: FAILED. 50 passed; 1 failed`).

**DELTA**: the T141 hold rule's waiting-prompt case, interval guard, per-tick focus check and three server paths are now held by tests; no behaviour changed.

**WITNESS**: Supervisor and the independent reviewer (`Reviewer: T142`), 2026-12-01, both ran the 6 mutants.
