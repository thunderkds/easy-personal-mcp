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
Checks: tests `npm test` in `web` on the tree of `41adeb09` — 2138 passed, 57 files; `npm run build` — built; `python3 scripts/check_static.py` — `check_static: ok`; `cargo fmt --check` — clean; `cargo clippy --workspace --all-targets -- -D warnings` — clean; `cargo test --workspace --no-fail-fast` — one failure, `edge_store_python_values` (below); `python3 parity/leak_rust.py` — `0 hits over 42 canaries, 1535 surfaces`, no failed check; reviews — fresh-context `Reviewer: T156` with `code-review`, `ux-evaluate` and `security-review`: PASS on `41adeb09` (0 P0, 0 P1, 0 P2, 3 P3); the Supervisor loaded `code-review` and `security-review` and read the Rust change too, no finding; HTML pages in `reports/` (not in git); real run: `easy-personal-rs serve` on a throwaway `HOME` — see "Supervisor's real run" (auto-checked, not /verify)
Memory: `learnings.md`, `decisions.md` and `MEMORY.md` — on `main`, after the auto verify pass (the order the owner gave)
Not done: merge (admin: after the auto verify pass); auto verify: ☑ pass (session 2a618bd2-f4a0-4857-a4e3-7c5d4c2f360d, commit 3283578fa27cdd342a9625951f423f5ee2975996, log .claude/verify-runs/T156-3283578fa27c.log); push (told not to); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)

Refused commands of the Supervisor, each reported, each followed by the owner's yes: (1) a read-only search of the Claude Code program, "Auto-mode gate — cannot push/merge: • cannot tell"; (2) one long command for the golden file, the page tests and `npm test`, the same text; after that files were written only with the Edit and Write tools, and tests and git run as short single commands; (3) a plain `grep` at the step limit ("T156 has exceeded 90 tool calls without reaching Ready for Review ..."); (4) the same text at the reviewer's last edit, the sentence in row 10 of its criteria.

`edge_store_python_values`, checked on 2026-12-04 with `cargo test -p easy-personal-core --test workspaces_parity`: main checkout (`d4c1cf24`) 9 passed, 0 failed; T153 worktree (no T156 code, also under `~/.easy-brain`) 8 passed, 1 failed, with the same assertion at `workspaces_parity.rs:795`; T156 worktree the same 1 failed.
Paused: done not moved — Gate 5: no test run in memory/event-trace/T156.jsonl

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
- The page lists a typed message by its id once. If Claude Code gave two different queued messages one `source_uuid`, only the first would show. Not checked (the reviewer's `needs_validation`).
- The three P3 findings of the review stay as they are, by the owner's word (2026-12-04): no `reply` in the golden files and the contract test; no sent reply in the conversation of the leak check (a deviation from Success Criterion 9); no automated test for a page of 500 almost only automatic messages (checked by hand with 1,200).

---

## Evidence

The reviewer ticked its rows with a crossed box; the Supervisor changed only that sign to the one the kit's hooks read. No verdict and no note was changed.

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass / ☐ fail | `rust/crates/core/src/transcript.rs` (tests `each_row_of_the_table_gives_its_kind`, `a_missing_or_unknown_marker_is_never_folded_whatever_the_text_says`, `a_slash_command_shows_as_typed_only_when_the_whole_text_is_its_tags`, `a_hook_feedback_is_a_reply_an_update_or_a_note_by_what_the_app_knows`, `an_update_is_cut_and_escaped_and_an_empty_one_is_no_entry`, `a_users_entry_names_its_record_so_a_queued_text_is_not_shown_twice`, `a_sub_agents_log_goes_by_the_same_rows`), `rust/crates/core/tests/transcript_golden.rs` + `transcript_golden/*`, `rust/crates/app/src/answer_bridge.rs` (4 tests of `SentTexts`), `rust/crates/app/src/transcript_route.rs` (`a_sent_text_is_a_reply_another_hooks_is_an_update_and_after_a_new_start_both_are_notes`), `web/src/steps.test.js`, `web/src/Steps.test.jsx`, `web/src/TranscriptContract.test.jsx`, `rust/parity/leak_rust.py`. Gaps: P3 findings 1 to 3 below (no test for 500 `auto` entries; no `reply` in the golden or leak run) |
| Verification command run | ☑ pass / ☐ fail | Run as separate commands, each seen by me. `cargo fmt --check` exit 0. `cargo clippy --workspace --all-targets -- -D warnings` `Finished` with no warning. `cargo test --workspace --no-fail-fast`: 1575 passed, 1 failed, 30 ignored; the one failure is `edge_store_python_values` (`workspaces_parity.rs:795`, a cost `0.01767` against `0.018825`: path-dependent, the hidden-folder rule). **So the literal command exits 1 in this worktree**; I did not run that test on `main` (not allowed to touch it), I rely on the Supervisor's record above and on `git diff --stat` showing no file of `workspaces` or the cost code in this change. `leak_rust.py`: `leak check: 0 hits over 42 canaries, 1535 surfaces, 3311208 bytes`, line `check T115 T156 transcript entries are user, assistant, tool, note, auto  ok`. `npm test`: `Test Files 57 passed (57)`, `Tests 2138 passed (2138)`. `npm run build`: `built in 253ms`. `python3 scripts/check_static.py`: `check_static: ok` |
| Negative cases hold | ☑ pass / ☐ fail | 8 mutants, each made red by a named test, each undone (`git diff --stat` empty after): see "Mutants" below |
| verify | ☑ pass | auto-run by hook, session 2a618bd2-f4a0-4857-a4e3-7c5d4c2f360d, commit 3283578fa27cdd342a9625951f423f5ee2975996, log .claude/verify-runs/T156-3283578fa27c.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T156.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass / ☐ fail | scope = the 19 files of `main...41adeb09`, the callers of `transcript::read`/`parse` (`transcript_route.rs`, the golden test) and the consumers of `groupSteps`/`merge` (`Transcript.jsx`); `live.rs`, the store and MCP are not in the diff |
| Full smoke suite still green (no regression) | ☑ pass / ☐ fail | as above: core 153 unit tests, 33 `live_placement`, 15 `live_waiting`, 15 `live_parity` ok; app crate tests ran (answer bridge, transcript route); only `edge_store_python_values` fails (named above) |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☑ N/A | not run: not part of the guide's verification command |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass / ☐ fail / ☐ N/A | my run of the branch build: the plain session (no automatic message) is pixel-identical to the Supervisor's `out-main` pictures, 4 of 4 (`ImageChops.difference(...).getbbox()` is `None` for plain-top and plain-end at 375 and 1280). I did not make a `main` run myself: the `out-main` pictures are the Supervisor's. The brain chat pictures I read one by one (below) |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass / ☐ fail / ☐ N/A | CSS diff is 2 lines, only `var(--color-muted)`, `var(--space-1)`; `Steps.test.jsx` "the new rules hold no colour literal" passes; computed font size of closed line, steps line, opened text and note is `16px`; `--color-muted` `#8c9590` on `--color-bg` `#121413` is 6.0 : 1 |
| **UI: Responsiveness at target viewports** | ☑ pass / ☐ fail / ☐ N/A | 375 px with touch: the line is `44px` high; 1280 px: `32px`; `sideways` `[0,0]` at both widths with the line closed and opened; the long path wraps (`brain-report-375.png`) |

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

**AFTER** (reviewer, 2026-12-04, tree of `41adeb09`; `npm test -- src/steps.test.js src/Steps.test.jsx src/TranscriptContract.test.jsx --reporter=dot`):

```
 Test Files  3 passed (3)
      Tests  80 passed (80)
```

Rust, same tree: `cargo test -p easy-personal-core --lib transcript` → `27 passed; 0 failed`; `--test transcript_golden` → `4 passed`; `cargo test -p easy-personal-rs -- a_sent_text a_failed_send without_a_time a_reply_to_a_held transcript_route` → `19 passed`. Real app, made-up brain chat, 1280 and 375 px: three right-hand bubbles (`/loop 10m look at the board`, `Please start with the cart ticket.`, `And keep the branch when you are done.`), lines `12 automatic updates` and `1 automatic update`, `<task-notification>` not in sight until the line is opened.

**DELTA**: BEFORE, 14 page tests red (`expected [] to deeply equal [ '12 automatic updates', …(1) ]`, `9 of 26 entries cannot be shown`); AFTER, 80 of 80 green. Each mutant of the code (below) turns one or more of the same tests red again.

**WITNESS** (the reviewer saw it, own run, driver `run.py` + `t156.mjs` from the scratchpad, `out-review/` beside it; temp `HOME`, `PATH=/usr/bin:/bin`, made-up data, nothing sent): at 375 px `brain-top-375.png` shows `12 automatic updates` closed, grey, between Claude's texts, the hook line under "Stop hook feedback"; `brain-open-375.png` shows it open with `Made-up loop tick 1` to `4`, "1 other record" and the raw `<task-notification>` text pre-wrapped; `brain-report-375.png` shows reports 1 and 2 in order, with `# Not a heading`, `**Not bold**` and `<img src=x>` as plain text; at 1280 px `brain-top-1280.png`, `brain-end-1280.png`, `brain-open-1280.png` the same inside the column. Measured: after Enter and 2.5 s (one refresh) `12 automatic updates [true]`, focus still on it. A second made-up chat of 1,200 automatic records (`edge500.mjs`): first view `499 automatic updates` and "Load earlier"; two clicks later `1200 automatic updates`, the button gone, the typed message back. No exception in the page (`exceptions []`).

---

## Independent review

**Reviewer**: qa-expert, fresh context, 2026-12-04, alone, from the repo only. **Commit reviewed**: `41adeb096fee1e621e409cf6daf8ed3e67ede49a` (`main...41adeb09`, 19 files, +1206 −76; the HEAD above it only adds this file). I formed my view of the diff (core, bridge, route, page, tests, docs) before I read the Supervisor's parts of this file.

**Verdict: pass.** P0: 0, P1: 0, P2: 0, P3: 3. Runs: `code-review` by hand (SKILL.md, with Phase 0.5 and the lane check), `ux-evaluate` by hand (375 and 1280 px, pictures opened), `security-review` by hand with `references/security-reviewer.md`. Phase 4 (apply fixes) not done: nothing at P0 or P1, and I was told to change no other file.

Lane check (warn only), as printed: `lane: C2, 19 files, 1282 lines, EXCEEDS (files 19 > 14; lines 1282 > 500); unpredicted: rust/crates/core/tests/transcript_golden/agent.golden.json, .../session.golden.json, .../session.jsonl, tasks/TASK_GUIDE_T156.md, web/src/Steps.test.jsx, web/src/Transcript.jsx, web/src/TranscriptContract.test.jsx, web/src/appsession.css, web/src/test/liveStream.js`. For the Supervisor: the size is C3-like, and the "unpredicted" web files are in the guide's table in a comma-joined cell (the tool cannot read those), so most are a false alarm; the goldens, `liveStream.js` and the guide's own new fact line are real additions, all in the task's lane. Entry-point check: `GET /api/live/sessions/{id}/transcript` / `<Transcript>` in `web/src/Transcript.jsx` are in the diff and were reached in my real run: no finding. Stale-reference sweep (`the owner's typed text`, `what the app sent`, the kind list `user, reply, assistant, tool, skipped`, `type` for `kind`, `isMeta` notes): no hit outside the predicted files; `rust/parity/README.md:491` (live reader skips `isMeta`) is still true because `live.rs` is not in the diff. Files-must-not-touch: none touched.

### Findings

| # | Sev | File:line | Finding | Conf | Action |
|---|---|---|---|---|---|
| 1 | P3 | `rust/crates/core/tests/transcript_golden.rs:41` (kind list), `web/src/TranscriptContract.test.jsx:30` | No golden entry or contract row has the kind `reply` any more (it turned into `note` in the core, as the guide says). The server-to-page contract for `reply` now rests on the route test (server side, literal `"reply"`) and on page tests with hand-made entries; the guide asked that the contract test not get weaker | 75 | Optional: let the route test's answer feed the contract test, or accept and say so |
| 2 | P3 | `rust/parity/leak_rust.py:1633` | Success Criterion 9 lists a canary in "a sent reply". The planted hook feedback is written before the app listens, so it is a `note`; no `reply`-kind entry is in the leak run. The string is still scanned on all surfaces and the hash set holds no text (code read), so no leak is open | 75 | Optional: plant a reply after the socket is on, or note the deviation |
| 3 | P3 | `web/src/Steps.test.jsx:384` (`automatic messages`), `rust/crates/core/src/transcript.rs` tests | Edge case "500 entries of one page are almost all `auto`" has no automated test. I checked it by hand on the real app (1,200 automatic records: `499 automatic updates` + Load earlier, then `1200 automatic updates`, button gone) and it works | 75 | Optional test |

Rejected leads (so they are not raised again):
- `merge()` drops a `user` entry by `id` alone, with no text compare (`web/src/Transcript.jsx`, `again`). It would lose a typed message only if two different queued messages shared a `source_uuid`. Not provable from the repo: the guide says what `source_uuid` is on a carried copy "was not checked". **needs_validation**, one missing fact: whether `source_uuid` is unique per typed message in Claude Code 2.1.336; safe check: the Supervisor's own two queued messages in a made-up session through the real program. Not a finding (confidence 50, no severity); it is also the Supervisor's open point 1.
- An earlier run's reply, whose record is written after the next run began to listen, would be `auto` (Supervisor's open point 2). Code agrees with the guide's rule; the window is milliseconds. Accepted, no finding.

### security-review (Medium risk; NFR-002, DDR-0007)

| Lead | Verdict | Why |
|---|---|---|
| Message text kept after delivery (DDR-0007: shown, never stored) | rejected | `SentTexts` (`answer_bridge.rs`) holds `(u64 hash, usize len)` only, hashed with a per-start random key (`RandomState`); `add` is called with the text but keeps the hash; bounds 64 sessions x 200 texts (tests `a_failed_send_and_a_pushed_out_text...` pass and go red when the bound check is removed). The queued text itself lives in `queued` only until it is taken, as before |
| New text on a surface other than the guarded route | rejected | `leak_rust.py`: 3 new canaries (`auto`, `queued`, `note`) + the old ones: `leak check: 0 hits over 42 canaries, 1535 surfaces`; `18 strings, 1530 surfaces, 6 guarded answers allowed to hold them`; no change to `live.rs`, store, MCP, `/api/live` |
| Markup injection from a transcript line (file written by another process, lower trust) into the page | rejected | page draws `<p className="turn-text">{textOf(e.text)}</p>`, no `dangerouslySetInnerHTML`; my run shows `<img src=x>`, `# Not a heading` and `**Not bold**` as plain text, `exceptions []` |
| Spoofing "You" with a forged `origin.kind` | rejected | needs write access to the owner's own transcript file; no boundary crossed (the folded line still opens to the full text, a `note` is shown in full) |
| Folding hides a real message from the owner | rejected | only the markers of the table give `auto`; missing or unknown marker gives `user` / `note`, never folded (mutant 1 below) |
| Two copies of the app, closed and reopened socket, future or missing time | rejected | `Sent::Unknown` in every case; covered by `without_a_time_inside_the_listening_nothing_is_known` (mutant 5 below); a second app finds a live socket and keeps `since` `None` (`Socket::listen`) |
| New `id` field (record uuid) on the transcript answer | rejected | metadata, on the same guarded route; not in any other answer (leak run) |

### Acceptance Criteria

| # | Verdict | Evidence (mine) |
|---|---|---|
| 1 | pass | `writer()` in `transcript.rs` decides from `isMeta`, `isCompactSummary`, `origin.kind`, `promptSource`, the attachment type; `grep` of non-test web sources: the only tag-like word is the label `Stop hook feedback`, chosen by the server's `hook` flag; table test `each_row_of_the_table_gives_its_kind` (22 rows) green |
| 2 | pass | real app: `12 automatic updates [false]`, `1 automatic update [false]`; 4 ticks + 5 reports + 3 peers with 2 `system` records between them gave one line of 12; steps and a typed message end a line; mutant 6 (`autos: 2`) turns 9 page tests red |
| 3 | pass | Enter opened it, text pre-wrapped, `<img src=x>` shown as text; stayed open after 2.5 s; page tests "stay open, with the focus, when messages join them and after Load earlier" green; mutant 8 (`some`→`every`) turns it red |
| 4 | pass | `a_missing_or_unknown_marker_is_never_folded_whatever_the_text_says` green; real app: `Made-up text from a marker this app does not know.` shown in full under "Not typed in this chat, or not known"; mutant 1 red |
| 5 | pass | real app: `And keep the branch when you are done.` is a right-hand bubble, once (3 bubbles); `queued human` rows in the table test; mutant 7 (dedupe removed) turns `a text queued while Claude worked ... is shown once` red |
| 6 | pass | real app bubble `/loop 10m look at the board`; mutant 2 (lenient `command-args`) turns `a_slash_command_shows_as_typed_only_when_the_whole_text_is_its_tags` red |
| 7 | pass | route test `a_sent_text_is_a_reply_another_hooks_is_an_update_and_after_a_new_start_both_are_notes` (fake `hook ask` client): `reply`, `reply`, `auto`, `note`; mutants 3, 4, 5 red. In my real run the bridge was off, so I saw `note` only (hooks at 3,600 s and 0 s old), never `reply` or `auto` there |
| 8 | pass | code read of `SentTexts`; tests for the 200 and 64 bounds and the failed write; mutant 3 (`lost` ignored) red; mutant 4 (no `add` before the write) red |
| 9 | pass | `an_update_is_cut_and_escaped...` (20,000 chars: `cut: true`, `TEXT_MAX_CHARS`, `\u{202e}` escaped, empty gives no entry); `are text as sent: never HTML, never Markdown, with the note when cut` (page); caps and paging are kind-blind in `fit_alone`/`Reverse` and my 1,200-record run paged correctly |
| 10 | pass | `a_sub_agents_log_goes_by_the_same_rows` (log keeps `auto`; main file drops sidechain); the route test shows that a sub-agent's log gives `note`; that a past session does is by code read only (`transcript_route.rs` hands it `nobody_knows`), not run on its own (sentence corrected by the Supervisor at the reviewer's request, whose own edit the step limit refused); page test "the first message of a sub-agent's log is still its prompt" green (and red under mutant 6) |

### Success Criteria

| # | Verdict | Evidence (mine) |
|---|---|---|
| 1 | pass | `each_row_of_the_table_gives_its_kind`, golden `session.jsonl` (12 new lines) and `session.golden.json`: `transcript_golden` 4 passed |
| 2 | pass | `a_missing_or_unknown_marker...`: `user`, `user`, `note` for `<task-notification>` with `human`, none, `something-new` |
| 3 | pass | real app (12 + 1) and page test; "12 automatic updates", Claude's text, "1 automatic update" |
| 4 | pass | page test + real app after Enter and a refresh; 1,200-record chat after Load earlier |
| 5 | pass | route test, both halves (after a new start: `note`, `note`) |
| 6 | pass | bridge unit tests: future or before-start time `Unknown`; failed half way `!= No`; 201 texts, first `Unknown`; route test `auto` for `lint failed` |
| 7 | pass | core test + page test (see AC 9) |
| 8 | pass | `TranscriptContract.test.jsx` "draws an automatic message only when its line is opened, and tells who wrote the rest (T156)" and the golden test, in the 80 green |
| 9 | pass, see P3 2 | `leak_rust.py` 0 hits; the sent-reply canary is a `note` there |
| 10 | pass | real app: exactly 3 "You" bubbles, `tags: false` with lines closed, `tags: true` only after opening; at 1280 and 375 px |

### Edge Case Checklist

| Case | Verdict | Evidence |
|---|---|---|
| First page starts mid-run; Load earlier joins the parts under one state | pass | page test (Load earlier) + 1,200-record run |
| Steps around an `auto`: a steps line ends there, none lost or doubled | pass | `part a line of steps` test; real run: `Read 2 files`, `1 automatic update`, `Read 2 files` |
| 500 entries almost all `auto` | pass (by hand, no test: P3 3) | `499 automatic updates` + Load earlier works |
| Queued typed message that later also comes as a `user` record | pass for the same id | see mutant 7; id meaning unverified (needs_validation above) |
| Same text sent twice; app text equals a hook's text | pass | `a_sent_text_is_known...` (sent twice, one entry kept); equal text reads as `Yes` by design |
| Two copies of the app | pass | `Bridge::default()` (`since` `None`) gives `Unknown`; `Socket::listen` refuses a live socket |
| Socket closed and opened again | pass | `without_a_time_inside_the_listening_nothing_is_known` |
| No time or future time | pass | same test (mutant 5 red) |
| Empty `auto` after cleaning | pass | `an_update_is_cut_and_escaped...` (`""`, `" \n"` for record and queued) |
| Older page with the new server | not run | would need an old page build; `KINDS` and `undrawable` unchanged in logic |
| Stale references | pass | sweep above |

### UX table (`ux-evaluate`, pictures in `/tmp/claude-1000/s/959948155363/scratchpad/ui/out-review/`, each opened with Read)

| # | Story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | US-046 | find what I wrote: open the brain chat, scroll up | 375 / 1280 | pass | `brain-top-375.png`, `brain-top-1280.png`, `brain-end-375.png`, `brain-end-1280.png` | every right-hand bubble is something typed: `/loop 10m look at the board`, `Please start with the cart ticket.`, `And keep the branch when you are done.`; no raw tag in sight |
| 2 | US-046 | see what a helper reported: open a line | 375 / 1280 | pass | `brain-open-*.png`, `brain-report-*.png` | the reports 1, 2 follow each other in order with the whole text |
| 3 | US-043 | keyboard: Tab to the line | 375 / 1280 | pass, with a limit | `brain-open-375.png`, `brain-open-1280.png` | a real `<button>`; `aria-expanded` read `false` then `true`; its words are "12 automatic updates"; focus ring visible in the pictures. I focused it by script and pressed Enter; I did not Tab through the page |
| 4 | guide UI 3 | 44 px high at 375, long path wraps, no sideways scroll | 375 | pass | `brain-report-375.png` | `44px`, `sideways [0,0]`, the 70-character path breaks across lines |
| 5 | guide UI 3 | one line, no box, in the 46rem column | 1280 | pass | `brain-top-1280.png` | one grey line, no frame |
| 6 | guide UI 1 | session with no automatic message the same as before | 375 / 1280 | pass | `plain-end-375.png`, `plain-top-*.png` | pixel-identical to the Supervisor's `main` pictures (4 of 4); I did not make a `main` run |
| B-a | baseline | one primary action, in view | 375 / 1280 | pass | `brain-top-*.png` | the screen's actions are the existing header buttons, in view; the change adds none |
| B-b | baseline | hierarchy | 375 / 1280 | pass | `brain-top-*.png` | bubble, Claude's text, quiet grey line, in one reading order |
| B-c | baseline | spacing | 375 / 1280 | pass | `brain-top-1280.png` | the line sits on the same rhythm as `Read 2 files` |
| B-d | baseline | touch targets 44 px | 375 | pass | `brain-top-375.png` | measured `44px` (line and steps line); header buttons not in this diff |
| B-e | baseline | readable text | 375 / 1280 | pass | all | computed `16px`; muted on bg 6.0 : 1 |
| B-f | baseline | states | 375 / 1280 | pass | `brain-open-*.png` | closed and open both exist and say so; loading and error states are not changed by this diff (not re-judged) |
| B-g | baseline | feedback after action | 375 / 1280 | pass | `brain-open-*.png` | the arrow turns and the text appears |
| B-h | baseline | phone layout | 375 | pass | `brain-report-375.png` | no sideways scroll, text wraps, nothing clipped |
| B-i | baseline | one visual language | 375 / 1280 | pass | `brain-top-*.png` | same fold look as the steps line, tokens only |

ux-evaluate: 15 pass, 0 fail, 0 not checked, 0 not checkable (row 3 with its limit). Overall: pass.

### Mutants (each: a change in the code, `git diff --stat` non-empty, the named test red, then `git checkout -- <file>`, `git diff --stat` empty)

| # | Change | Red test(s) |
|---|---|---|
| 1 | `transcript.rs` `writer()`: the last `Writer::Kind("note")` made `"auto"` | `each_row_of_the_table_gives_its_kind`, `a_missing_or_unknown_marker_is_never_folded_whatever_the_text_says`, `a_hook_feedback_is_a_reply_an_update_or_a_note_by_what_the_app_knows` (3 failed) |
| 2 | `typed_command`: `only(rest, "command-args")?` made `.unwrap_or(rest)` | `a_slash_command_shows_as_typed_only_when_the_whole_text_is_its_tags` |
| 3 | `SentTexts::ask`: `self.lost \|\|` removed | `a_failed_send_and_a_pushed_out_text_are_never_another_hooks` |
| 4 | `queued_for`: the `sent.add(...)` before the write removed | 4 tests: `a_sent_text_is_known_by_its_session...`, `a_failed_send_and_a_pushed_out_text...`, `without_a_time_inside_the_listening...`, and the route test |
| 5 | `ask`: the listening window widened (`since - 10_000_000_000`) | `without_a_time_inside_the_listening_nothing_is_known`, the route test |
| 6 | `steps.js` `LEAST.autos` 1 → 2 | 9 page tests (`in a row are one closed line...`, `draws an automatic message only when its line is opened...`, `the first message of a sub-agent's log is still its prompt`, ...) |
| 7 | `Transcript.jsx` `merge`: `if (again(e)) continue` removed | `a text queued while Claude worked that comes again as a record of its own is shown once, in either order` |
| 8 | `Transcript.jsx`: `open` uses `.every` instead of `.some` | `stay open, with the focus, when messages join them and after Load earlier` and 2 older group tests |

Not mutated: the bridge's 64-session bound (the test checks it; the `lost` mutant covers the same branch), the `Sent::Yes` path of `reply()` for a hold (`a_reply_to_a_held_session_is_known_as_sent` passes).

### What I could not check

- `edge_store_python_values` on `main`: not run (the main checkout is off limits). My basis: the Supervisor's record above, the failing values (a cost, path-dependent) and that no store or cost code is in this diff.
- "Reply from the app" and `auto` from a hook in the **real app**: the answer bridge was off in my throwaway `HOME` as in the Supervisor's; I saw those two kinds only in the route test and mutants. Turning the bridge on needs hooks written into an account's settings (a temp one) and a fake `hook ask` client; I did not do it.
- Real Claude Code behaviour: no real transcript was opened (safety rule). So: what `source_uuid` is on a carried copy; whether a real sub-agent's first record has an `origin`; whether Claude Code rewrites a reason in a feedback record; `origin` and `promptSource` of versions other than the guide's facts. All rest on the guide's recorded facts.
- Visual regression against `main`: I used the Supervisor's `out-main` pictures, not my own run of `main`.
- Keyboard: no real Tab walk; script focus + Enter only. No screen reader.
- An older page against the new server (edge case): not run.
- `npm run lint` (not in the verification command): not run.
- Exit code of the whole verification command as one line: not run as one line, by instruction; each part run apart.
