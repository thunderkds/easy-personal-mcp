# TASK_REVIEW — T170: Brain page stability — reproduce and fix flicker, lost state, stale data and control glitches

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158), `PATH=<fake bin>:/usr/bin:/bin`, a fake `easy-brain` and a fake
> `~/.easy-brain` in the temp `HOME`. Never run the installed `easy-brain`. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T170.md`. "Supervisor's reproduction", "Supervisor's test-first steps" and "Auto decisions" are by the
> Supervisor (who wrote the code); Evidence and Findings are filled by the reviewer (fresh context).

---

## Supervisor's reproduction (2026-12-08, rig, built page of `b9c54268` = `main`)

Rust `serve` (`rust/target/debug/easy-personal-rs`, default build) with `--static-dir src/easy_personal/dashboard/static`, started through
`env -i PATH=<rig>/fakebin:/usr/bin:/bin HOME=<rig>/fake-home EASY_PERSONAL_HOME=<rig>/home EASY_PERSONAL_AGENT_ROOT=<rig>/agents`
(checked in `/proc/<pid>/environ`; no `easy-brain` in `/usr/bin` or `/bin`). `fake-home/.easy-brain`: `config.json` (2 repos, on),
`loop.json`, `checkpoint.json` (a waiting line, one running window), `restarts.jsonl`, `questions/Q1.json` (open, hash by easy-brain's
FNV-1a rule), empty `requests/`. Fake `easy-brain`: `on`/`off` write `config.json`, `request add -` writes `requests/R<n>.json`, an optional
sleep first. Driver: headless Chrome via `playwright-core` (`drive.mjs` in the session scratchpad), 1280 px.

| Scenario | Result |
|---|---|
| typed request text + caret, open "Other answer" confirm with text, open *Show full text*, scrolled; wait 35 s (one 30 s read) | all kept; focus kept; only 6 time texts changed — **not reproduced** |
| server killed, Refresh | line "Could not load the brain: Failed to fetch. Below is the last good answer." inserted above the page; *Needs me* moved y=152 → y=196 — **P1** |
| 9 s fake program, Pause confirmed, 4 Refresh clicks during it | switch never flipped back; OFF after — **not reproduced** |
| 3 s fake program, Enter sends, second text typed meanwhile | one request R1 listed; the second text stays — **not reproduced** |
| server frozen (`SIGSTOP`) after the first read; Refresh at 2 s and 5 s; wait 33 s | one GET sent; the second Refresh and the 30 s read sent nothing; no line for 36 s; the hung read answered after `SIGCONT` — **P2** |

## Supervisor's test-first steps

- `3dd4623f` (tests only, on `a4c52378`): two tests in `describe('reads')` of `web/src/BrainView.test.jsx`.
  `npx vitest run src/BrainView.test.jsx -t T170`: `Tests  2 failed | 170 skipped`; P1 fails at `toContainElement` (the line is not in
  `.brain-head`), P2 at "Unable to find an accessible element with the role \"alert\"" after 20 s.
- `eac4da0a` (code): `useBrain` in `web/src/BrainView.jsx` sets a 20 s limit per read (`READ_LIMIT_MS`), then it is a failed read and
  the next read can go; the failure line with data stands in `.brain-head` under *Last read* (`.brain-when`), one line, cut with an
  ellipsis (full text in `title` and in the DOM for a screen reader); with no data the old `<p role="alert">` stays where it was.
  `web/src/brain.css`: `.brain-read` no longer wraps, `flex: 1 1 20rem`; `.brain-when` column.
  `npx vitest run src/BrainView.test.jsx`: `Tests  172 passed (172)`; every test that was there passes unchanged.
- Verification Command on `eac4da0a`: `npm test`: `Test Files  59 passed (59)`, `Tests  2259 passed (2259)`; `npm run build`: built.
  `cargo fmt --check`, clippy `-D warnings`: clean. `cargo test --workspace --no-fail-fast`: 1615 passed, 1 failed, 30 ignored; the one
  failure is `edge_store_python_values`, known to fail only in hidden-folder worktrees (no Rust file changed). `leak_rust.py`:
  `leak check: 0 hits over 42 canaries, 1569 surfaces`.

Not checked by the Supervisor: the page measured on the rig after the fix (a 375/1280 run that compares the top of each section of
`main.brain` before and after a failed read). The hook `pre_bash` refused that shell command (its text took it for a hidden `git push`);
it was not run in another form. The reviewer or the auto verify run checks it.

Choices the reviewer should check:
- **Dropped, not aborted** (P2): a read past 20 s is dropped (its late answer is ignored), not aborted: an `AbortSignal` would change the
  `fetch` call that the existing test "asks /api/brain with the token" pins exactly, and AC 5 keeps the existing tests unchanged. Cost: a
  server that never answers keeps one browser connection per dropped read.
- **Text kept**: the failure line keeps the words "Could not load the brain: … Below is the last good answer." (pinned by the existing
  test); only its place changed.
- **No new layout**: the line sits in the head row, whose height the 44 px Refresh button sets; two small lines fit in it.

## Auto decisions

Mode: auto
1. Only reproduced problems get a row, a test and a fix; the rest are listed as checked and cut — RULE: `tasks/TASK_GUIDE_T170.md § Approach` (Vital slice / Cut list)
2. A read with no answer in 20 s is dropped, not aborted, so the pinned `fetch` call of the existing token test stays as it is — RULE: `tasks/TASK_GUIDE_T170.md § Acceptance Criteria` (5)
3. The failure line keeps its words and moves into the head — RULE: `tasks/TASK_GUIDE_T170.md § Acceptance Criteria` (4, 5)
4. `api.js` and `useLoad.js` are not touched (shared by 15+ views) — RULE: `tasks/TASK_GUIDE_T170.md § Files to Change` ("only if the fix belongs there")
5. No server change: no server-side problem was reproduced (files are opened `O_NOFOLLOW | O_NONBLOCK`, `GET` takes no run lock) — FACT: `rust/crates/core/src/report_files.rs:117 "open_at(parent, name, O_NOFOLLOW | O_NONBLOCK)"`
6. Review F1 (P2, guide wording "aborted") is fixed in the guide only; no code or test changed after `eac4da0a`, so the review stands — RULE: `.claude/skills/code-review/SKILL.md § Severity Scale` (P2: recommended)
7. Review F2–F4 (P3) are left open: F2 is the accepted cost of decision 2, F3 (line cut at 375 px) would need a wrap that moves the page, F4 does nothing — RULE: `.claude/skills/code-review/SKILL.md § Severity Scale` (P3: optional)
Checks: tests `npm test` in `web` on `eac4da0a` — 2259 passed, 59 files; `npm run build` — built; red run of the 2 new tests on `3dd4623f` — 2 failed; Rust `cargo test --workspace --no-fail-fast` — 1615 passed, 1 failed (`edge_store_python_values`, known in hidden-folder worktrees), fmt and clippy clean, `leak_rust.py` 0 hits; review — fresh-context `Reviewer: T170` PASS on `eac4da0a` (0 P0, 0 P1, 1 P2, 3 P3), both mutations red, rig at 375 and 1280: section tops unchanged after a failed read, no sideways scroll, state kept over a 35 s read; the Supervisor loaded `code-review` (handed to the fresh reviewer; lane `C2, 4 files, 75 lines, FITS`) and `security-review` (the 3 code files: no finding)
Memory: 1 entry written: auto-memory `pre-bash-gate-false-match` (the push gate refused a git-free rig loop; rig runs go in script files; a refusal is reported, never reworded)
Not done: auto verify: ☑ pass (session 8bde3ae4-08f0-4ffe-9206-ffa017e3aa77, commit e630697d56f2, log .claude/verify-runs/T170-e630697d56f2.log in the main checkout; started from the main checkout after the board row moved there in `7c757e60`; tests 2259 of 2259, build, `--version`, `ping`, MCP stdio, Rust `serve` with a throwaway `HOME`; no browser run: the page checks rest on the two tests and the reviewer's rig run); merge (`[admin]` given on the resume request: tried after the auto verify pass); push (told not to); P3 findings F2–F4 (decision 7) — yours to confirm
Paused: auto-mode check failed — Risk Medium: decision 5 (`FACT`) is a choice — its FACT has no Citation (`path:line "quoted text"`) — so it must be `DEBATED` with exactly 2 Advocates named [report 15e366f62f38]
Paused: done not moved — Gate 5: the tests row is not `☑ pass` with pasted output; Gate 6: the `UI: Visual regression` row is blank; Gate 6: the `UI: Design-system compliance` row is blank; Gate 6: the `UI: Responsiveness` row is blank; Gate 5: no test run in memory/event-trace/T170.jsonl; report incomplete: auto verify slot

## Cut list

- Not reproduced, no change: lost typed text, focus, caret, open confirm or `<details>` on a background read; an older read over a newer
  action; switch flip during a slow program; double send.
- Not checked on the rig: two tabs, laptop sleep (no way to sleep the rig machine; a read after a long gap is an ordinary read).
- Not in this ticket: abort of a dropped read (needs a change of the shared `getJson` and of a pinned test).

## easy-brain needs

None.

---

## Evidence

Reviewer (fresh context), 2026-12-08, worktree `T170`, code at `eac4da0a` (HEAD `522e052e` differs only by this file: `git diff --stat eac4da0a HEAD` = `tasks/TASK_REVIEW_T170.md` only).

| Check | Command / method | Result |
|---|---|---|
| Scope | `git diff --stat main...eac4da0a` | `BrainView.jsx` +20/-7, `brain.css` +4/-1, `BrainView.test.jsx` +38/-0, `TASK_GUIDE_T170.md`, `PROJECT_KANBAN.md` (board row) |
| lane_check | `python3 scripts/lane_check.py tasks/TASK_GUIDE_T170.md main...eac4da0a` | `lane: C2, 4 files, 75 lines, FITS; unpredicted: tasks/TASK_GUIDE_T170.md, web/src/BrainView.test.jsx, web/src/brain.css` (warn-only; the test and CSS are in the guide's first Files-to-Change row, which names three files in one cell) |
| Existing tests unchanged | `git diff main...eac4da0a -- web/src/BrainView.test.jsx \| grep '^-'` | only the `--- a/` header: no line removed or changed, 2 tests added |
| Full web tests | `cd web && npm test` | `Test Files  59 passed (59)`, `Tests  2259 passed (2259)` |
| Build | `cd web && npm run build` | `✓ built in 356ms` (chunk-size warning only, as on main) |
| Mutation 1 (P1 fix reverted: line back as `<p role="alert">` above the page, nothing in the head) | scratch copy of `BrainView.jsx` swapped in, `npx vitest run src/BrainView.test.jsx`, original copied back (`cmp` equal, `git status` clean) | `Tests  1 failed \| 171 passed (172)`; the failed one is "a failed read adds nothing between the head and the page … (T170 P1)" |
| Mutation 2 (P2 fix reverted: no 20 s timer) | same | `Tests  1 failed \| 171 passed (172)`; the failed one is "a read that does not answer in 20 s counts as failed … (T170 P2)" |
| After restore | `npx vitest run src/BrainView.test.jsx` | `Tests  172 passed (172)` |
| Rig: failed read, section tops | page rebuilt; `rig/serve.sh` (each server's `/proc/<pid>/environ`: `HOME=<rig>/fake-home`, `PATH=<rig>/fakebin:/usr/bin:/bin`, `EASY_PERSONAL_HOME=<rig>/home`, `EASY_PERSONAL_AGENT_ROOT=<rig>/agents`); a copy of `drive.mjs` (`jumpx`: tops of `main.brain > *`, head height, `scrollWidth`/`clientWidth`, the `.brain-when` spans); server killed at `down-ready`, then Refresh. At 375 the page is opened at 1280 and resized (the Brain tab is not reachable from the 375 px menu in the driver) | **1280**: tops `[84,152,347,521,…]` ok and failed, `same tops=true`, head 44 px both, `scrollWidth 1280 = clientWidth`. **375**: tops `[129,248,457,817,…]` ok and failed, `same tops=true`, head 95 px both, `scrollWidth 375 = clientWidth`; the failure line is cut (text 466 px in a 243 px box: "Could not load the brain: Failed to f…") |
| Rig: background read keeps state | `keep` scenario, 35 s (one 30 s read), 375 and 1280, 1.5 s settle after the scroll | request text, caret 3, focus in the textarea, open *Show full text*, open "Other answer" with its text, scrollY (550 / 937) all unchanged; no alert; only time texts changed |
| Screenshots | headless `google-chrome` | `rig/shots/review-ok-375.png`, `review-failed-375.png`, `review-ok-1280.png`, `review-failed-1280.png`: last page stays, red line under *Last read* in the head, no sideways scroll |
| Servers | `kill $(cat <rig>/pid)` after each run | every server this review started was killed; the Supervisor's earlier rig server (pid 2249848, same safe environ) was left as found |
| security-review | read of the whole `main...eac4da0a` code diff (the skill's own diff base pulled the whole branch history, 21 MB, so it was scoped by hand to the three code files) | no finding: the message is rendered as React text and a `title` attribute (escaped, no `dangerouslySetInnerHTML`); the `fetch` call, its token header and every action of DDR-0012 are unchanged; no new input, route or command |
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `web/src/BrainView.test.jsx` "a failed read adds nothing between the head and the page … (T170 P1)" (AC 1, 4) and "a read that does not answer in 20 s counts as failed, and the next read goes (T170 P2)" (AC 1, 3, 4); AC 2 and 5: the existing `BrainView.test.jsx` tests, unchanged (row "Existing tests unchanged" above). Row added by the Supervisor after the review, from the evidence above |
| Verification command run | ☑ pass (with one known unrelated failure) | `npm test`: `Test Files  59 passed (59)`, `Tests  2259 passed (2259)`; `npm run build`: built; `cargo fmt --check` 0, clippy `-D warnings` 0; `cargo test --workspace --no-fail-fast`: 1615 passed, 1 failed (`edge_store_python_values`, hidden-folder worktree, no Rust file changed), 30 ignored; `leak check: 0 hits over 42 canaries, 1569 surfaces, 3305643 bytes` (Supervisor on `eac4da0a`; web tests and build again by the reviewer) |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | screenshots `review-ok-375.png`, `review-failed-375.png`, `review-ok-1280.png`, `review-failed-1280.png` (session scratchpad `rig/shots/`, reviewer's run), read by the Supervisor: the page stays as it was; the failure line is red, small, in the head under *Last read*; at 1280 the whole line shows, at 375 it is cut with "…" (F3, P3) |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | `git diff main...eac4da0a -- web/src/brain.css`: only `var(--space-3)` and `var(--fs-small)`, no raw colour or size; the line uses the app's `.field-error` class |
| **UI: Responsiveness at target viewports** | ☑ pass | 375 and 1280 (reviewer's rig run): section tops of `main.brain` the same before and after a failed read, head 95 px / 44 px both times, `scrollWidth` = `clientWidth` (375 = 375, 1280 = 1280): no sideways scroll |
| verify | ☑ pass | auto-run by hook, session 8bde3ae4-08f0-4ffe-9206-ffa017e3aa77, commit e630697d56f229e8054ea5c0bbde5e64170f7f1a, log .claude/verify-runs/T170-e630697d56f2.log — pass; done not moved: Gate 5: the tests row is not `☑ pass` with pasted output; Gate 6: the `UI: Visual regression` row is blank; Gate 6: the `UI: Design-system compliance` row is blank; Gate 6: the `UI: Responsiveness` row is blank; Gate 5: no test run in memory/event-trace/T170.jsonl |

## Findings

| # | Sev | File:line | Finding | Confidence | Action |
|---|---|---|---|---|---|
| F1 | P2 | `tasks/TASK_GUIDE_T170.md:57` | The P2 row's Fix column says "(the request is aborted)" and "a read dropped by an action is aborted too"; the code only drops the late answer (no `AbortController`), as this file's "Dropped, not aborted" says | 100 | Reword the guide row to "dropped (its late answer is ignored), not aborted" |
| F2 | P3 | `web/src/BrainView.jsx:41-42` | Dropped-not-aborted cost: if only `/api/brain` hangs (server otherwise alive), each 30 s read leaves one HTTP/1.1 connection open; past the browser's per-origin limit (6 in Chrome) every other request of the dashboard would queue. Not reproduced (a frozen server stops everything anyway; GET opens files `O_NONBLOCK`). Choice is sound given AC 5 (the pinned `fetch` call) | 75 | Accept; keep "abort of a dropped read" on the cut list as a follow-up |
| F3 | P3 | `web/src/brain.css:7` | At 375 px the failure line is cut to "Could not load the brain: Failed to f…"; the full text is only in `title` (no hover on touch) and for a screen reader | 100 | Optional: a shorter visible text at narrow width; wrapping would move the page, so not a must |
| F4 | P3 | `web/src/BrainView.jsx:41,60` | The 20 s timer is not cleared on unmount; it fires once later and does nothing (`current` is false) | 100 | None needed |

Checked and fine: late answer after the limit is dropped (`open !== mine`); the timer is cleared in `.finally` on every answer; a `reread` drop leaves the old timer harmless (its `end` is a no-op); Refresh during an open read sends nothing until the limit (as before), then the next one goes; the no-data error path keeps its old `<p role="alert">` and text; "Below is the last good answer." still true (the line is above the page); UX rows 1–3 of the guide pass on the rig at 375 and 1280.

Counts: P0 0, P1 0, P2 1, P3 3.

Reviewer: T170 PASS on eac4da0a

## Supervisor's fixes after the review (PASS on `eac4da0a`)

- F1 (P2): `tasks/TASK_GUIDE_T170.md` P2 row reworded to "the late answer is dropped, the request is not aborted". Docs only.
- security-review by the Supervisor on the three code files of `main...eac4da0a`: no finding (the line's text is React text and a
  `title` attribute; `fetch`, its token header and every DDR-0012 action unchanged; `rust/` unchanged).
- The Supervisor's rig server (pid 2249848) stopped after the review.

## Demonstration

- **BEFORE** (`main` `b9c54268`, rig, 1280 px): server killed, Refresh: the line "Could not load the brain: Failed to fetch. Below is the
  last good answer." is inserted above the page and *Needs me* moves from y=152 to y=196. Server frozen with `SIGSTOP`: a second Refresh
  and the 30 s read send nothing and nothing is said for 36 s.
- **AFTER** (`eac4da0a`, rig, reviewer's run): the line stands in the head under *Last read*; the section tops of `main.brain` are the same
  before and after a failed read at 1280 (`[84,152,347,521,…]`) and 375 (`[129,248,457,817,…]`). A read with no answer in 20 s is a
  failed read with the line "Could not load the brain: no answer in 20 s. …", and the next Refresh reads (test "a read that does not
  answer in 20 s …").
- **DELTA**: 0 px page movement on a failed read (was 44 px); a hung read blocks reads for at most 20 s (was: until it answers, for ever
  if never).
- **WITNESS**: `web/src/BrainView.test.jsx` "(T170 P1)" and "(T170 P2)", red on `3dd4623f`, green on `eac4da0a`, each red again when its
  fix is reverted (reviewer's mutations); screenshots `review-ok-*.png` / `review-failed-*.png` in the session scratchpad (not in the repo).
