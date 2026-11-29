# TASK_REVIEW — T141: Shorter or no `Stop` hold for sessions nobody is watching

> Paused at Stage 0 on 2026-11-29 for the hold rule; resumed the same day on the owner's "A".

## Auto decisions

Mode: auto
1. Cause, found by reading source: `hook ask` holds a `Stop` while any `/api/live` stream is open, and the page opens that stream for the whole app — FACT: web/src/App.jsx:135 "<LiveProvider>"; rust/crates/app/src/answer_bridge.rs:730 "if self.subscribers.load(Ordering::SeqCst) == 0 || !self.listed_soon(session_id, true) {"; rust/crates/app/src/answer_bridge.rs:137 "base: Duration::from_secs(90),"
2. Hold rule: A, hold only a marked or attended session — FACT: PRD.md:364 "Decided by the owner 2026-11-29" (the owner's reply "A" to the paused question; Advocates: 1: A, 2: A, 3: B)
3. Time a session stays attended after the owner leaves its panel: keep 60 s — DEBATED: keep 60 s (Advocate 1: keep 60 s; Advocate 2: 30 s with 10 s calls; Advocate 3: keep 60 s), picked by `AGENTS.md` § Karpathy Engineering Principles (Surgical Changes): FR-121 already said a watch call keeps the hold 60 s ⚠ decided for you — please review
4. The reviewer's 4 P2 and 2 P3 findings go to follow-up T142; the reviewed commit merges unchanged — RULE: `skills/code-review/SKILL.md` § Phase 4 — Apply Safe Fixes ("Present P2/P3 fixes as suggestions only")
Checks: tests `cargo test --workspace` — 1480 passed, 0 failed; `npm test` — 1708 passed; clippy (both) and fmt clean; `parity/leak_rust.py` — 0 hits; reviews code-review (independent reviewer) — pass, P0 0, P1 0, P2 4, P3 2; security-review — no finding; real run, old and new builds on temp folders — unattended turn end 90.1 s before, 0.033 s after (auto-checked, not /verify)
Memory: `memory/decisions.md` — "2026-11-29 — T141 Stop hold rule"; `memory/MEMORY.md` — its index line
Not done: merge (admin: after the auto verify pass); auto verify: not started; html-report and delivery-report pages not rendered; companion score not run; AC 5 not tried in the real desktop window (only the web engine on a virtual display, and headless Chrome); minimize not tried
Paused: auto-mode check failed — Risk High, but no decision was DEBATED with 3 Advocates (a Debate was found before the task's first change in this session; rerun it after the first change) [report bb897ac5a573]
Paused: done not moved — the verify result is not confirmed by its run record (the merge gate's rule); Gate 5: the tests row is not `☑ pass` with pasted output; Gate 6: the `UI: Visual regression` row is blank; Gate 6: the `UI: Design-system compliance` row is blank; Gate 6: the `UI: Responsiveness` row is blank; report incomplete: auto verify slot
Paused: `main` not pushed — the remote `main` has 6 commits (PRD only) that local `main` lacks, and a git pull is the owner's. Branch `T141` pushed; merged into local `main` (`bae6cec`) on 2026-11-29

## Debate notes

DEBATE `Stop` hold rule → unsettled (Advocate 1: A; Advocate 2: A; Advocate 3: B). The owner set the current hybrid rule (`PRD.md` question 42, 2026-11-18); no written rule picks between A and B.

Supervisor's recommendation (not a decision): A. B still delays every unwatched turn end by 15 s.

| | A: marked or attended | B: 15 s base |
|---|---|---|
| Unmarked session nobody watches | no wait | 15 s |
| Reply to an unmarked session opened after its turn ended | lost | possible within 15 s |
| Panel left open in a background window | no new hold after the report goes stale (A1: 60 s, A2: 30 s) | still up to 10 min (needs a visibility check as a follow-up) |
| Marked session | up to 10 min | up to 10 min |
| Size | server remembers "looking" reports, page sends them on focus, mark toggle fix, PRD and tests | one constant, tests, PRD, README |
| Untested | `document.hasFocus()` in the app webview | the 15 s value |

Both options: the *your turn* popup fires after 60 s (`rust/crates/app/src/alerts.rs:37`), so clicking it would find no hold for an unmarked, unviewed session.

Found on the way: an idle, unmarked *your turn* row can read "mark it below" (`web/src/Composer.jsx:264`) while `markable` hides the toggle (`web/src/Composer.jsx:205`). Read from code, not run.

## Reviewer findings

Reviewer: T141. Date: 2026-11-29. Commit `ef64b6478fc3d5a01a96a57e09b7ded9f56e203f`, diff `main...ef64b64` (main `784de18`). code-review and security-review (Risk High), one reviewer, no persona sub-agents.

**Verdict: pass.** P0: 0. P1: 0. P2: 4. P3: 2. Security: 0 confirmed, 0 needs_validation. No source file changed, nothing committed.

### P0 / P1
None.

### P2 (recommended)
| # | Confidence | File:line | Finding | Action |
|---|---|---|---|---|
| 1 | 100 | `web/src/Composer.jsx:205` | No test covers "no waiting prompt" (AC 5, AC 6): with `!s.pending` removed from `holdable`, all 1708 web tests pass. The shipped code is correct. | Add a test: a bridged session with `pending_answer` sends no watch call and shows no toggle. |
| 2 | 100 (tests survive), 75 (effect, read from code) | `web/src/ReplyBox.jsx:42`, `:44` | No test holds the one-interval guard or the re-check on each tick: removing either keeps 1708 passing. Without the guard, `focus` plus `visibilitychange` would leave an interval that cleanup never clears, so a closed panel would keep its session attended. | Add a test: emit `focus` and `visibilitychange` while attended, expect one call per 20 s and none after close. Add one where focus is lost with no event, expect no more calls. |
| 3 | 100 | `web/src/api.js:133` | Stale comment: "every 20 s while the row is open or the box has focus". File is outside the guide's Files to change (stale-reference sweep). | Reword: sent while the session's panel is open and the page is visible and focused. |
| 4 | 100 | `web/src/Composer.jsx`, `web/src/ReplyBox.jsx` | `ux-evaluate` not checked: the nine baseline UX checks were not run (this reviewer has no Skill tool). The guide's two UX rows were checked by hand and pass (see Evidence). | Supervisor runs `ux-evaluate` or waives it. |

### P3 (optional)
| # | Confidence | File:line | Finding | Action |
|---|---|---|---|---|
| 5 | 100 | `rust/crates/app/src/answer_bridge.rs:736`, `:791`, `:802` | Three mutants survive the 51 `answer_bridge::` tests: an expired record counted as wanted (`end()` then drops the hold at once, so only the listing grace and a brief `pending_reply` would show it); `watch` never bumping the version (page countdown goes stale); a full table refusing to refresh a session it already holds. | Add three small asserts: expired record on an unlisted session returns without grace; version moves on a watch of a held session; at 64 records a known id is still extended. |
| 6 | 100 | `rust/crates/app/src/answer_bridge.rs:1834`, `:32-33` | Test helper comment still says "90 s / 60 s / 10 min / 2 s"; the module doc lost an "and" between "stream is open" and "the session has no waiting prompt". | Fix both comments. |

### Needs validation (not a security lead, does not block by itself)
| File:line | Lead | Missing fact | Safe check |
|---|---|---|---|
| `web/src/ReplyBox.jsx:25` | AC 5 holds in headless Chrome; the desktop window (WebKitGTK) is unproven. If `hasFocus()` is false in a focused window, only marked sessions are held there; if true in an unfocused one, an unattended panel still holds. | What `document.hasFocus()` and `visibilityState` return in the app window when focused, unfocused and minimized. | Window build with a temp `HOME` and `EASY_PERSONAL_HOME`, a fixture session's panel open: count watch calls (or the `pending_reply` of a fixture `Stop`) in the three states. |

### Security-review
Lower-trust actor considered: a web page or process without the dashboard token. No data, authority or output path was widened beyond what the token already allowed (`mark` held 10 min before this change).
| Lead | Verdict | Why |
|---|---|---|
| A caller without the token makes terminals wait through `/api/reply/watch`, which now creates a hold in advance | rejected | The route is behind the global guard (`server.rs` `guard_layer`); leak gate: "reply watch no token" gets 403. |
| Watch records grow memory without limit | rejected | At most 64 records, id at most 200 bytes, expired ones dropped on the next watch, all cleared at close; cap, expiry and close each have a failing mutant. |
| The new map leaks session ids or text | rejected | Ids only, never serialized or logged; leak gate 0 hits over 42 canaries, 1492 surfaces. |
| A mark or watch removed during the listing grace still registers a hold | rejected | `hold_over` ends it at the first poll; a reply still needs the token. |

### Notes (no finding)
- By design (AC 2): a turn that ends within 60 s after the panel is closed or blurred still waits for the rest of those 60 s.
- Terminal sessions the app itself started show `TermPanel`, which sends no watch call and has no toggle, so their turn ends now return at once.
- Reachability: `/api/reply/watch` found (`api.rs:324`). Over-engineering: nothing flagged. Startup-reads check: not applicable (assigned agent is the Supervisor; no implementer report given).
- `lane: C2, 8 files, 463 lines, FITS; unpredicted: rust/crates/app/src/live_feed.rs, rust/parity/leak_rust.py` (both are test set-up lines).
- The worktree's copy of this file has an uncommitted `Paused: auto-mode check failed ...` line that this reviewer did not write and did not touch.

### What the reviewer ran
Run on a `git archive` export of `ef64b64` (except where said), temp `HOME`, `EASY_PERSONAL_HOME` and agent root, short `TMPDIR` under `/tmp` (socket path limit), `sccache` off.
| Check | Result |
|---|---|
| `cargo fmt --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings`; same with `-p easy-personal-rs --features window` | both clean |
| `cargo test --workspace --no-fail-fast` | 1479 passed, 1 failed, 30 ignored. The failure is `edge_store_python_values`, whose own assert refuses a target folder under the temp folder (a hidden folder outside it failed too); `cargo test -p easy-personal-core --test workspaces_parity` from the worktree: 9 passed. Crate `core` is not in the diff. |
| `parity/leak_rust.py` (parity venv Python; system `python3` found no `uvicorn` under the temp `HOME`) | exit 0, 0 hits over 42 canaries, 1492 surfaces |
| `npm test` (`node_modules` copied from the main checkout, same lockfile) | 51 files, 1708 passed |
| `answer_bridge::` repeated: 15 serial runs, 80 runs 8 at once | 0 failures |
| Rust mutants (10) | killed: no gate, mark ignored, no expiry sweep, no cap, close keeps records, gate after the grace, cap ignored in `end` (suite hangs past 280 s); survived: the three in P3 5 |
| Web mutants (9) | killed: listeners not removed, hidden ignored, focus ignored, interval not cleared; survived: `!s.pending`, tick re-check, interval guard (P2 1, 2), and `!app`, `!s.appOnly` |
| Real binary and headless Chrome | no watch call before a panel is open; one at once on opening an idle session; unmarked, unopened `Stop`: exit 0, empty, 24 ms; attended `Stop`: held, box shown, "waits 58s more"; another tab in front (hidden, no focus): 0 calls in 23 s; back: 1 call at once; Hand back: exit 0, empty; panel closed: 0 calls in 22 s |
| UX rows, 375 and 1280 px | idle without hold: text and toggle shown; *your turn* with hold: box and toggle shown; at 375 `scrollWidth` 360, no composer element past the edge |

| AC | Result |
|---|---|
| 1, 2, 3, 4, 7 | pass (unit and integration tests; 1 and 2 also in the real run) |
| 5 | pass in jsdom and headless Chrome; desktop window not proven; test gaps P2 1, 2 |
| 6 | pass (test and screenshots); "no waiting prompt" half untested (P2 1) |

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/app/src/answer_bridge.rs` (hold rule, `only_an_attended_or_marked_session_is_held`, `the_watch_records_are_capped_expire_and_go_with_the_app`), `rust/crates/app/tests/answer_bridge.rs`, `web/src/ReplyBox.test.jsx` (AC5 watch call, toggle). The "no waiting prompt" half of AC 6 is untested (reviewer P2, T142) |
| Verification command run | ☑ pass | commit ef64b64, 2026-11-29: `cargo fmt --check`, clippy `-D warnings` (workspace and `--features window`) clean; `cargo test --workspace` → passed 1480 failed 0; `python3 parity/leak_rust.py` → `0 hits over 42 canaries, 1492 surfaces`; `npm test` → `Tests 1708 passed (1708)`; `check_static: ok` |
| Negative cases hold | ☑ pass | web tests before the code: `4 failed \| 22 passed (26)`; with `\|\| !self.wanted(session_id)` removed: `only_an_attended_or_marked_session_is_held ... FAILED` ("never registered: no page saw a hold"). Reviewer mutants: Rust 7 of 10 killed, web 4 of 9 |
| verify | ☑ pass | auto-run by hook, session 2a34996d-3275-44fe-8fd2-4aa8b2ef20bf, commit 7aa84e10a9b31056fea9f498fb079e5830b3759e, log .claude/verify-runs/T141-7aa84e10a9b3.log — pass; done not moved: Gate 5: the tests row is not `☑ pass` with pasted output; Gate 6: the `UI: Visual regression` row is blank; Gate 6: the `UI: Design-system compliance` row is blank; Gate 6: the `UI: Responsiveness` row is blank |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | reviewer: `main...ef64b64`, 8 files; the security scan read the same diff and its guards |
| Full smoke suite still green (no regression) | ☑ pass | the two suites above |
| **Companion score (easy-verifier)** | ☑ N/A | not run |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | screenshots of the idle and held panel at 375 and 1280 read by the Supervisor (not independent): toggle and text shown, reply box and toggle together when held |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ N/A | no style rule changed |
| **UI: Responsiveness at target viewports** | ☑ pass | 375 and 1280: `overflowX false`; buttons 44 px high at 375 |

UX rows: US-043 idle → pass; US-043 your turn with a hold → pass. Baseline: B-d (44 px at 375), B-g (toggle shows pressed) and B-h (no horizontal scroll) pass; older style, not changed here: the toggle is 19 px high at 1280.

## Demonstration

**BEFORE** (installed `easy-personal-rs` 0.3.0, the pre-change build; captured 2026-11-29 on temp folders, after the implementation commit, not before it as the template asks):
`BEFORE (installed 0.3.0) page connected, nobody watching: hook returned after 90.1 s, output b''`

**AFTER** (T141 build, same script):
```
AFTER page connected, nobody watching: hook returned after 0.033 s, output b''
AFTER page closed 62 s ago: hook returned after 0.031 s
AFTER real page open on the session -> held: True hook running: True
AFTER that hold ended 55.5 s after the Stop (page closed in between), output b''
AFTER marked, no page attending -> held: True seconds left: 597
AFTER reply -> {"decision":"block","reason":"go on"}
```

**DELTA**: a terminal turn ends at once unless the owner marked the session or is looking at its panel.

**WITNESS**: Supervisor, 2026-11-29; the independent reviewer repeated the unattended (24 ms), attended, hidden and closed cases.


## Close-out note

Written by the Supervisor on 2026-11-29, after the auto verify pass on `7aa84e1`.

The close-out left the row in Ready for Review (`Paused: done not moved`). Two faults in this file, both the Supervisor's:
- The reviewer's notes had a `### Evidence` subheading above the real `## Evidence` table. The section reader takes the first match, so it saw no tests row, no UI rows and no `verify` row. The subheading is now `### What the reviewer ran`. No evidence row was changed.
- The `Not done:` line says `auto verify: not started` in typed text, so the hook did not fill that slot. It is stale: the `verify` row holds the run's result.

The row is not moved by hand. `release-plan` and the worktree cleanup need the task in Done, so neither ran.
