# TASK_REVIEW — T145: Brain page 3, open the brain chat in Live

> **Safety rule for every run of this task, also `/verify`** (owner, 2026-12-03): never run the installed
> `easy-brain`, also not through the app, and never write in the real `~/.easy-brain` files. Start the server only with a
> temp `HOME` that holds its own `.easy-brain/` files, and with `PATH=/usr/bin:/bin`. `EASY_PERSONAL_HOME` alone is not
> enough: the app also looks in `$HOME/.cargo/bin` and `$HOME/.local/bin`.

> Sibling of `tasks/TASK_GUIDE_T145.md`. Filled by the reviewer (qa-expert, fresh context) at Stage 4/5; the next section by the Supervisor.

---

## Auto decisions

Mode: auto
1. The chat is matched by the folder the session was started in (the first `cwd` of its transcript, the kit's own `transcript_start_folder`), not by its project folder — RULE: `tasks/TASK_GUIDE_T145.md § Edge Case Checklist` (the home folder can be a git repo); it also stays right when the session moves with `cd`
2. Only a session that Live lists now counts, so the button never points at a row that is not there — RULE: PRD FR-145 ("the live tail knows a live session")
3. `SignInCommand`'s copy row became a shared `CopyLine`, used by both places — RULE: `AGENTS.md § Karpathy Engineering Principles` (no second copy of the same code)
4. The lane check `EXCEEDS (files 13 > 6; lines 341 > 250)` is accepted and the label stays C1: more than half of the lines are tests — RULE: `.claude/skills/code-review/SKILL.md § Phase 0 — Determine Scope` (warn-only)
5. The P2 finding (`PRD.md` FR-142) is fixed on `main` after the merge as a docs-only commit; the two P3 findings are left as they are — RULE: the brain's yes of 2026-12-03 for the PRD line; `.claude/skills/code-review/SKILL.md § Severity Scale` (P3 is optional)
6. The real run used a throwaway home, not the owner's running brain chat as the guide's Test Plan says — RULE: the request of this ticket ("use a throwaway home for real runs")
7. The reviewer's process note on `cargo fmt` needs no change: `cargo fmt --check` run inside `rust/`, as the guide writes it, passed; it fails only with `--manifest-path` and no `--all` — FACT: tasks/TASK_GUIDE_T145.md:66 "(cd rust && cargo fmt --check"
Checks: tests `cargo test --workspace --no-fail-fast` — 1531 passed, 1 failed (`workspaces_parity::edge_store_python_values`, the known hidden-folder case; run once on `main` after the merge); `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` — clean; `npm test` — 1768 passed; `parity/leak_rust.py` — 0 hits over 42 canaries; reviews: one fresh-context `Reviewer: T145` run on `48d97af` (pass), `code-review` loaded by the Supervisor (nothing more to fix), `security-review` not run (Risk Low, optional); real run `easy-personal-rs serve` on a throwaway `HOME` with `PATH=/usr/bin:/bin` at 375 and 1280 — printed `chat = a1b2c3d4-0000-4000-8000-000000000001`, after the click `"title":"Live"` with that one row selected, and `chat = null` with only look-alike sessions (auto-checked, not /verify)
Memory: `decisions.md` — the "Brain page acts" entry (T145 status, files); `learnings.md` — 2026-12-03, a variable as the command word, `CLAUDE_CONFIG_DIR`, start folder of a session (T145)
Not done: merge (admin: after the auto verify pass); auto verify: ☑ pass (session f93a592e-1a9e-4755-b029-b90d4f75ac91, commit a9759e959654b96dccc811d628c043a3dae646ad, log .claude/verify-runs/T145-a9759e959654.log); push (told not to); `html-report` pages of the review (not made, as for T143 to T146; a file on the branch after the review would need a new review); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)

Refused commands of the Supervisor: one command that built the app and ran the leak check with the Python path in a shell variable was refused by the auto-mode gate ("cannot tell: the command may run git push, merge or pull in a hidden form"). It was stopped and reported; after the brain's yes it ran as plain single commands. The leak script then refused by itself (`refusing to run: CLAUDE_CONFIG_DIR points at a real data folder`) and ran in the repo's documented form, `env -u CLAUDE_CONFIG_DIR <python> rust/parity/leak_rust.py`. The reviewer's step-limit refusal is under "Refused commands" below; the reviewer went on after the brain's yes.

**Commit reviewed**: `48d97af4c4c6a31116ae0bc155f06a363a01af6c` (branch T145, diff `main...48d97af4`), 13 files, 313 insertions, 28 deletions.
**Verdict**: **pass**. No P0 or P1 finding. One P2 (a stale spec line, no code change) and two P3 notes. One test of the Rust suite fails (`workspaces_parity::edge_store_python_values`); it is outside this diff and is the known hidden-folder failure (see Evidence, row "Verification command run").
**Reviewer**: qa-expert. Code under test written by the Supervisor (DDR-0011), so the independence rule holds. Nothing was edited and nothing committed; each mutant was undone before the next and `git status --short` ended with only this file.

**lane_check**: `lane: C1, 13 files, 341 lines, EXCEEDS (files 13 > 6; lines 341 > 250); unpredicted: README.md, rust/README.md, rust/crates/app/src/api_tests.rs, rust/crates/app/src/brain_routes.rs, tasks/TASK_GUIDE_T145.md, web/src/App.jsx, web/src/App.test.jsx, web/src/BrainView.jsx, web/src/BrainView.test.jsx, web/src/CopyCommand.jsx, web/src/brain.css`. The guide's table names paths loosely (`{BrainView,App}.jsx`, "tests"), so most "unpredicted" files are expected; roughly 190 of the 341 lines are tests. Raised to the Supervisor, not a block.
Paused: done not moved — Gate 5: no test run in memory/event-trace/T145.jsonl

## Findings

| Sev | Conf | file:line | Finding | Action |
|---|---|---|---|---|
| P2 | 75 | `PRD.md:244` (FR-142) | FR-142 still says "Never sent: session ids, folders, commits, `loop.json` `last`", and `GET /api/brain` now sends one session id in `chat`. `rust/README.md` was corrected ("The checkpoint's session ids ..."); the PRD line and FR-145 were not. The guide's Approach names the exception, but the spec line a reader checks first contradicts the route. Stale-reference sweep hit, outside the guide's files. | Supervisor: add "except `chat` (FR-145)" to FR-142 or one sentence to FR-145. No code change. |
| P3 | 75 | `web/src/BrainView.jsx:206-211` (with `CopyCommand.jsx` `CopyLine`) | In the "no chat" state the empty `aria-live` `<p class="muted">` under the copy row leaves a gap of about 54 px before the next card at 1280 (`none-brain-1280.png`: copy row ends at y 493, next card starts at y 547; with the button: 437 to 462). The pass condition is met; this is spacing only. | Optional. |
| P3 | 50 (under the gate, noted only) | `rust/crates/core/src/live.rs:1226-1237` | `listed_files` sorts by `last_ts` only; two sessions with the same `last_ts` come out in `HashMap` order, so "the newest" is not fixed for an exact tie. The stored time has sub-second digits, so a tie is not likely. | None. |
| Note | - | `web/src/BrainView.jsx:196` | `onOpenSession` has no default, so `BrainView` rendered without it throws on a click. Only `App.jsx` renders it and passes it. | None. |
| Process | 100 | `tasks/TASK_GUIDE_T145.md` Verification Command | `cd rust && cargo fmt --check` fails on the virtual workspace with `Failed to find targets` (exit 1). It needs `--all`. | Supervisor: fix the command in the guide. |

Other checks:
- **Reachability** (Phase 0.5): entry point `Open the brain chat` is at `web/src/BrainView.jsx:201`. No finding.
- **Stale-reference sweep**: `README.md:167` and `rust/README.md` were updated by the diff; "Its one action turns easy-brain on or off" in `README.md` still holds (the new button acts on no easy-brain program or file). `PROJECT_SPEC.md:57` ("the app opens it in Live (FR-145)") matches. One hit: the P2 above.
- **Startup-reads check**: not applicable, the Supervisor wrote the code (DDR-0011), so there is no implementer report.
- **Personas**: always-on four applied. Activated: security-reviewer (a session id now leaves a guarded route; folder compare over transcript files), adversarial (more than 50 changed lines), api-reviewer (a field added to `GET /api/brain`), ux-evaluate (UI files), over-engineering-reviewer (new `CopyLine`, `listed_files`, `live_listed_files`, `is_listed`). Skipped: performance (no query; the read opens only the transcripts of the listed sessions, each up to its first `cwd`), migration (no schema).
- **Over-engineering**: `CopyLine` is the extracted body of `SignInCommand` and has two callers now; `is_listed` is shared with `snapshot` (one definition of "listed", no copy of the rule). No new dependency. No finding.

## Security leads

| Lead | Verdict | Why |
|---|---|---|
| Another folder named `home`, or a path that only contains the brain folder, is taken for the brain chat | `rejected` (control holds) | `brain_routes.rs:105` compares the whole start folder with `==` against `<HOME>/.easy-brain/home` and its canonical form. `a_session_in_another_folder_named_home_is_not_the_chat` has five look-alikes (`/x/home`, `/x/.easy-brain/home`, `<HOME>/home`, `<HOME>/.easy-brain`, `<brain folder>/sub`); mutant R1 (`starts_with`) fails it. The real app had a live session in `<HOME>/x/home` and chose the right one. |
| A session id now leaves in the answer | `rejected` | The route is behind the NFR-008 guard; the id is one the guarded Live stream already shows; only the one matching session's id is sent. The checkpoint's own ids still do not appear: `leak_rust.py` "T143 brain strings scanned ok (15 strings, 1511 surfaces, 3 guarded answers)". |
| A symlinked transcript, or a file replaced between listing and read | `rejected` | `transcript_start_folder` (`memgraph.rs:206`, unchanged) opens the parent with `open_root` and the file with `open_regular`, reads at most `CWD_SCAN_LINES` lines; a file that is gone is "no match". |
| The button runs something | `rejected` | `Chat` calls only `onOpen(id)`; the page test asserts one `fetch` (the read) after a click; `navigator.clipboard.writeText` is the only other effect. `easy-brain chat` is shown text and is never run. |

## Acceptance and success criteria

| # | Criterion | Verdict | Checked by |
|---|---|---|---|
| AC1 | `GET /api/brain` gives the id of the live session whose folder is `~/.easy-brain/home`, the newest, else null | pass | route tests `the_chat_is_the_newest_listed_session_started_in_the_brains_folder`, `a_session_the_live_list_does_not_show_is_not_the_chat`; mutants R3, R4, R6, R7; real app: `chat = a1b2c3d4-0000-4000-8000-000000000001` with the chat, `chat = null` without |
| AC2 | The button opens Live with that session selected | pass | App page test "opens Live with that session selected and its panel open"; real app: after the click title "Live", exactly one selected row `live-row-...0001`, panel present, at 375 and 1280 (`chat-live-*.png`); mutants W2, W3, W4, W5 |
| AC3 | With no such session: "No brain chat seen in Live" and `easy-brain chat` to copy; runs nothing | pass | page tests "with no chat it says so ...; nothing runs" (one `fetch`, one `writeText`) and "a blocked clipboard ..."; real app `none-brain-*.png`, `none-copied-*.png`; mutants W1, W6 |
| AC4 | A session in another folder named `home` is never matched | pass | `a_session_in_another_folder_named_home_is_not_the_chat`; mutants R1, R5; the real app had `<HOME>/x/home` listed and did not choose it |
| SC1 | a live session with that folder gives its id | pass | route test (AC1) |
| SC2 | a live session in `/x/home` gives null | pass | route test AC4 (`/x/home` is the first look-alike) |
| SC3 | two matches: the one with the newest record | pass | route test (`chat-old` 90 s, `chat-mid` 60 s, `chat-new` 30 s, `elsewhere` 1 s in HOME); mutant R3 |
| SC4 | a click on the button: Live is active and the session is selected | pass | App page test and the real app |

| Edge case | Verdict | Checked by |
|---|---|---|
| The home folder is a git repo: match on the session's own folder | pass | `the_start_folder_decides_also_when_the_home_folder_is_a_git_repo` (`git init` in the temp HOME: a session started in HOME is not the chat; one started in the brain folder and moved away is) |
| The session leaves the live list between read and click: Live opens, selects nothing, no error | pass | App page test "a chat that left the list since ..." (no selected row, no `live-panel`, no `alert`) |
| Stale references: README and `PROJECT_SPEC.md` tab or route lists | pass, with the P2 | README and `rust/README.md` updated; `PROJECT_SPEC.md` needs no change; PRD FR-142 hit (finding 1) |
| Extra: `HOME` is a link (Claude Code writes the real path) | pass | `a_home_that_is_a_link_is_the_same_folder`; mutant R2 |
| Extra: no live feed gives null, not an error | pass | `api_tests.rs` pin `"chat": null` in `brain_answers_the_shown_fields_of_the_four_files_and_reads_no_store`, run in the 517 app tests |

## UX table

Screenshots: `/tmp/claude-1000/s/798840741139/scratchpad/qa/shots/<state>-<375|1280>.png`, from the real app (debug binary and web build of this commit) started with a throwaway `HOME` (`/tmp/claude-1000/s/798840741139/scratchpad/qa/home`) and `PATH=/usr/bin:/bin`; the script printed `app environment: HOME=/tmp/claude-1000/s/798840741139/scratchpad/qa/home PATH=/usr/bin:/bin` and `program = false` (no easy-brain was found, none was run). States: `chat-brain` (chat live, plus live sessions in `<HOME>/x/home` and `<HOME>/work`), `chat-live` (after one click), `none-brain`, `none-copied` (Copy pressed; the headless clipboard is blocked, so the text field shows). All eight images were opened with Read.

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | US-046 | the chat is live: button near the state; one click lands on the open session | 375 / 1280 | pass | `chat-brain-375.png`, `chat-brain-1280.png`, `chat-live-375.png`, `chat-live-1280.png` | "Open the brain chat" sits under the on/off row, in view without scrolling (375: y 760-804 of 900). One click gave title "Live", one selected row (`live-row-a1b2c3d4-...0001`) and its panel (1280: "home a1b2c3d4", Session `a1b2c3d4-0000-4000-8000-000000000001`; 375: the panel with "Back to sessions" below the totals) |
| 2 | US-046 | no chat seen: sentence, command, copy button | 375 / 1280 | pass | `none-brain-375.png`, `none-brain-1280.png`, `none-copied-375.png`, `none-copied-1280.png` | "No brain chat seen in Live", "To start it, run this in a terminal.", `easy-brain chat` and a Copy button at both widths; after Copy the line is selected in a text field with "Copy it with Ctrl+C." |
| B-a | baseline | default | 375 / 1280 | pass | `chat-brain-*.png` | The one new action is a single plain button, in view at both widths |
| B-b | baseline | default | 375 / 1280 | pass | `chat-brain-*.png` | Title, tiles, switch, chat button, then the report: one reading order |
| B-c | baseline | default | 375 / 1280 | pass | `none-brain-1280.png` | Same `--space-*` rhythm as the switch row; the extra gap under the copy row is the P3 |
| B-d | baseline | default | 375 | pass | `chat-brain-375.png`, `none-brain-375.png` | Measured in the page: `.brain-chat button` heights `[44]` in both states, so the chat button and Copy are 44 px |
| B-e | baseline | default | 375 | pass | `none-brain-375.png` | Text legible at the page's existing sizes and colours; the diff adds none |
| B-f | baseline | no chat, copied, clipboard blocked | 375 / 1280 | pass | `none-brain-*.png`, `none-copied-*.png` | Each state says in words what happened and what to do next |
| B-g | baseline | click, copy | 375 / 1280 | pass | `chat-live-*.png`, `none-copied-*.png` | The click changes the view at once; Copy shows its note (page test also: "Copied") |
| B-h | baseline | all | 375 | pass | all `*-375.png` | `scrollWidth` 375 in every 375 state; no clipped control, no sideways scroll |
| B-i | baseline | all | 375 / 1280 | pass | all | Existing button style and tokens; `brain.css` adds only `min-height: 44px`, `padding-top: 0`, `border-top: 0` and a `gap`; no new colour |

ux-evaluate: 12 pass, 0 fail, 0 not checked, 0 not checkable. Overall: pass. (At 1280 `scrollWidth` is 1265 where a vertical scrollbar shows; no sideways scroll.)

## Mutants

Each was one line, shown with a non-empty `git diff --stat` and undone with `git checkout -- <file>` before the next. Scripts: `/tmp/claude-1000/s/798840741139/scratchpad/qa/mutate_rust.sh` and `mutate_web.sh`. After the last undo of each, `git status --short` printed only `?? tasks/TASK_REVIEW_T145.md`.

| Mutant | Result |
|---|---|
| R1 `brain_routes.rs` `f == Path::new(&start)` to `Path::new(&start).starts_with(f)` | `a_session_in_another_folder_named_home_is_not_the_chat` FAILED (14 passed, 1 failed) |
| R2 `brain_routes.rs` `[Some(home), real.as_ref().ok()]` to `[Some(home), None]` | `a_home_that_is_a_link_is_the_same_folder` FAILED |
| R3 `live.rs` `b.1.last_ts.cmp(&a.1.last_ts)` to `a.1...cmp(&b.1...)` (oldest first) | `the_chat_is_the_newest_listed_session_started_in_the_brains_folder` FAILED |
| R4 `live.rs` `self.last_ts.as_str() >= cutoff` to `<=` | 4 FAILED (link, not-listed, newest, git-repo tests) |
| R5 `brain_routes.rs` `CHAT_FOLDER` `".easy-brain/home"` to `"home"` | 5 FAILED |
| R6 `brain_routes.rs` `api.live_listed_files()` to `Vec::new()` | 4 FAILED |
| R7 `live.rs` `.filter(\|(_, s)\| s.is_listed(&cutoff))` to `true` | `a_session_the_live_list_does_not_show_is_not_the_chat` FAILED |
| W1 `BrainView.jsx` `if (id) {` to `if (!id) {` | 5 FAILED (3 in `BrainView.test.jsx`, 2 in `App.test.jsx`) |
| W2 `BrainView.jsx` `onOpen(id)` to `onOpen(null)` | 2 FAILED (one in each file) |
| W3 `App.jsx` delete `setWantedId(id)` in `openSession` | `opens Live with that session selected and its panel open` FAILED |
| W4 `App.jsx` line 229 `setActive('live')` removed | 2 FAILED (both T145 App tests) |
| W5 `App.jsx` delete `onOpenSession={openSession}` | 2 FAILED (both T145 App tests) |
| W6 `BrainView.jsx` `easy-brain chat` to `easy-brain chat --detach` | 2 FAILED (`with no chat ...`, `a blocked clipboard ...`) |

13 mutants, 13 killed, none survived. Not tried: a tie in `last_ts` (P3, not a testable rule), and `has_open_call` / `YOUR_TURN` inside `is_listed` (moved from `snapshot`, which its own earlier tests cover).

## Refused commands

- **Step-limit hook, one refusal.** The Write of this very file (the first full version) was refused by: `PreToolUse:Write hook error: [hook:pre_agent_step_limit] T145 has exceeded 90 tool calls without reaching Ready for Review. Killing this call to prevent an infinite loop / token waste. Stop and report to the Supervisor; inspect memory/event-trace/T145.jsonl if available. The counter has been reset automatically, so the next tool call for this task will be allowed.` I stopped and reported it; the Supervisor relayed a go-ahead and this Write is the retry of the same content.
- No gate refused any other command. Two commands did not run as given, both plain errors: `cargo fmt --check --manifest-path rust/Cargo.toml` printed `Failed to find targets` (exit 1; run as `cargo fmt --all --check ...`, exit 0), and my first background `cargo test` wrote its log into a folder that did not exist and ended at once (run again without the redirect).

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/app/src/brain_routes.rs` (5 route tests: newest-in-brain-folder, look-alikes, git-repo home, not-listed, link), `rust/crates/app/src/api_tests.rs` (pin `"chat": null`), `web/src/BrainView.test.jsx` (3 tests), `web/src/App.test.jsx` (2 tests). Every AC1-AC4 and SC1-SC4 row maps to one or more of them (table above). |
| Verification command run | ☑ pass (one known failure outside the diff) | `cargo fmt --all --check --manifest-path rust/Cargo.toml` exit 0. `cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings` printed `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 5.80s`. `cargo test --manifest-path rust/Cargo.toml --workspace --no-fail-fast` exit 101: summed `test result` lines `passed 1531 failed 1 ignored 30`; the app's own unit run `test result: ok. 517 passed; 0 failed; 0 ignored; ... finished in 60.07s` (holds all `brain_routes::tests::` and the `api_tests` pin); the one failure `test edge_store_python_values ... FAILED` at `crates/core/tests/workspaces_parity.rs:795:5` (left has 1 repo and `sessions: 2`, right has more; paths are `/home/hungnguyenhuu/.easy-brain/worktrees/easy-personal-mcp/T145/rust/target/tmp/...`) and `error: 1 target failed: -p easy-personal-core --test workspaces_parity`. The diff touches no workspace, store or scratch-folder code; `memory/MEMORY.md` records this test as failing only in hidden-folder worktrees (`~/.easy-brain` path) and passing on `main`. I did not run it on `main` (the main checkout is not mine to use). `npm --prefix web test`: `Test Files  52 passed (52)`, `Tests  1768 passed (1768)` (run alone, after the cargo runs ended). `npm --prefix web run build`: `✓ built in 1.60s`. Leak check (documented form): `check T143 brain strings scanned  ok (15 strings, 1511 surfaces, 3 guarded answers)` and `leak check: 0 hits over 42 canaries, 1510 surfaces, 3303252 bytes`. |
| Negative cases hold | ☑ pass | 13 one-line mutants, 13 killed (table above); each `git diff --stat` showed `1 file changed` (1 insertion and 1 deletion; W3 and W5 1 deletion) before its test run. Real app with a session in `<HOME>/x/home`: the look-alike was not chosen. |
| verify | ☑ pass | auto-run by hook, session f93a592e-1a9e-4755-b029-b90d4f75ac91, commit a9759e959654b96dccc811d628c043a3dae646ad, log .claude/verify-runs/T145-a9759e959654.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T145.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Reviewed: the 13 files of the diff; callers of `session_origin`, `snapshot` and `transcript_start_folder` (`memgraph.rs`, unchanged); `App.jsx` `wantedId` and Live's use of it; `SignInCommand` and its tests (refactored to `CopyLine`; the whole web suite is green). Skipped: store, ingest, MCP tools, connectors (no change, none reached). |
| Full smoke suite still green (no regression) | ☑ pass (see the Rust note) | Web 1768 of 1768, leak check 0 hits, clippy and fmt clean, Rust 1531 passed with the one hidden-folder failure above; the real app started and answered `GET /api/brain` with and without a chat. |
| **Companion score (easy-verifier)** | ☑ N/A | Not run: the task gave no scope for it, and the easy-verifier tool does not see worktrees under `~/.easy-brain` (`memory/learnings.md`, 2026-12-03, T144 entry). |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | LLM verdict from eight screenshots read with Read (UX table): chat button, Live landing, no-chat sentence, copy field at 375 and 1280. |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | `brain.css` change read in the diff: `min-height: 44px`, `padding-top: 0`, `border-top: 0`, `gap: var(--space-3)`; no new colour or font; the button is the page's existing button. |
| **UI: Responsiveness at target viewports** | ☑ pass | 375 and 1280; `scrollWidth` 375 and 1265 (1280 with a scrollbar); touch targets `[44]`; no overflow. |

---

## Demonstration

> Anchors what this task delivered to an observable before/after pair. BEFORE has no `N/A` path:
> if the task changes executable code, BEFORE is a pasted, timestamped terminal capture taken
> **before any implementation commit exists**; if it does not (docs, templates, skill-instruction
> text), BEFORE is the **verbatim prior content** of what changed — a quoted excerpt, not a command.

**BEFORE**: I took no capture before the implementation commit (I was started after it). What stood before, verbatim, from `main` `rust/crates/app/src/api_tests.rs` (the pin of `GET /api/brain`, `brain_answers_the_shown_fields_of_the_four_files_and_reads_no_store`), is an answer with no `chat` key:

```
json!({
    "folder": "ok",
    "program": false,
    "config": {"status": "ok", "state": "off", "repos": ["kit"], "repos_total": 1},
```

and `web/src/BrainView.jsx` on `main` had no button and no copy line for the brain chat (`Page` rendered `Tiles`, `Switch`, then the report card).

**AFTER** (2026-12-03 about 18:51, real app of commit `48d97af4`, throwaway `HOME`, `PATH=/usr/bin:/bin`, `node shoot.mjs`):

```
app environment: HOME=/tmp/claude-1000/s/798840741139/scratchpad/qa/home PATH=/usr/bin:/bin
chat GET /api/brain: chat = a1b2c3d4-0000-4000-8000-000000000001 program = false
chat 375 {"scrollWidth":375,"chat":"Open the brain chat","heights":[44]}
  clicked: true
  after: {"title":"Live","scrollWidth":375,"selected":["live-row-a1b2c3d4-0000-4000-8000-000000000001"],"panel":true,...}
none GET /api/brain: chat = null program = false
none 1280 {"scrollWidth":1265,"chat":"No brain chat seen in Live\n\nTo start it, run this in a terminal.\n\neasy-brain chat\nCopy",...}
```

The same run had a live session in `<HOME>/x/home`; it was not chosen. 1280 gave the same `selected` row and `panel: true` as 375.

**DELTA**: From the Brain page the owner can open the running brain chat in Live with one click (the right session selected), or, when Live sees none, read "No brain chat seen in Live" and copy `easy-brain chat`.

**WITNESS**: qa-expert, fresh context, 2026-12-03, on commit `48d97af4c4c6a31116ae0bc155f06a363a01af6c`, from the terminal output above; the code was written by the Supervisor (DDR-0011).
