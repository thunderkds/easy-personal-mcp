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
5. No server change: no server-side problem was reproduced (files are opened `O_NOFOLLOW | O_NONBLOCK`, `GET` takes no run lock) — FACT: `rust/crates/core/src/report_files.rs:117`
Checks: see "Supervisor's test-first steps"; reviews below
Memory: pending (after the review and the auto verify run)
Not done: the rig measurement after the fix (hook refusal, above); review; auto verify; merge; push (told not to)

## Cut list

- Not reproduced, no change: lost typed text, focus, caret, open confirm or `<details>` on a background read; an older read over a newer
  action; switch flip during a slow program; double send.
- Not checked on the rig: two tabs, laptop sleep (no way to sleep the rig machine; a read after a long gap is an ordinary read).
- Not in this ticket: abort of a dropped read (needs a change of the shared `getJson` and of a pinned test).

## easy-brain needs

None.
