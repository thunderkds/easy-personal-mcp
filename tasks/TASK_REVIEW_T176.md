# TASK_REVIEW — T176: UX fixes 1 — layout: phone width, wide tables and the top bar

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158), `env -i`, `PATH=<fake bin>:/usr/bin:/bin`, a fake
> `easy-brain`, `easy-note`, `claude`, `systemctl` and `crontab` in that fake bin. Never run the installed `easy-brain`. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T176.md`. "Supervisor's test-first steps", "Supervisor's real run" and "Supervisor's UX check" are by the
> Supervisor (who wrote the code); the rest is filled by the reviewer (fresh context).

---

## Supervisor's test-first steps

- Baseline on `main` `b9c54268`: `npm test` `Tests  2257 passed (2257)`.
- `028f28ef` (tests only): new `web/src/layout.test.jsx` (8 tests, the CSS rules: jsdom applies no CSS); `web/src/App.test.jsx`
  `describe('the phone menu over the page (T176 UX-34)')` (4 tests: dim area, click closes and gives focus back, focus held with
  Tab / Shift+Tab, Escape); `WatchView.test.jsx` and `UsageView.test.jsx` one test each (`cost-cell` class on the cost cells).
  Run before any code: `Tests  15 failed | 189 passed (204)` over the four files, every failure one of the new tests.
  Two later test additions (chips on two rows: gap, padding, order, 44 px only on button chips; timeline title room) were run red
  first too (`2 failed`, then `1 failed`) before their CSS.
- `13f8de56` (code): `App.jsx`, `Breakdown.jsx`, `WatchView.jsx`, `app.css`, `watch.css`.
- Verification Command on `13f8de56`: `npm test` `Test Files  60 passed (60)`, `Tests  2271 passed (2271)` (2257 + 14 new);
  `npm run build` exit 0 with `check_static.py --write-stamp`; `git status --short` empty after it.

Pinned texts changed on purpose:
- `UsageView.test.jsx` "CSS: the model column wraps instead of clipping …" now expects `white-space: nowrap` on
  `.model-table th:first-child` (was `overflow-wrap: anywhere`); renamed "… shows the whole id on one line instead of clipping …".
- `LiveView.test.jsx` "a long tool name is cut by CSS but the whole text is in the title" renamed (the pill now wraps); its check is unchanged.

Files outside the guide's predicted list: `Breakdown.jsx` (By model and By tool tables live there, not in `UsageView.jsx`) and
`watch.css` (the Watch table rules). Neither is on the must-not-touch list. `UsageView.jsx` and `LiveView.jsx` needed no change.

Choices the reviewer should check:
- **UX-01**: only the rule `.topbar-scope + .note-control { margin-left: 0 }` is gone, so the Note button keeps `margin-left: auto`
  after a scope line. At 1280 it sits just before the chips on every tab (the scope line takes the room left).
- **UX-03**: below 40rem the chips wrap; since all are in view, the urgent-first `order` of the scrolling row is dropped there and
  the long ingest chip goes last, so the short ones share a row (two rows in the real run). Only a chip that is a `<button>` keeps
  the 44 px height; a text chip is no touch target.
- **UX-15**: a strip with exactly four tiles uses `clamp()` column widths: 25 % from 47.5rem (4 × the old 11.875rem minimum), 50 % from
  23.75rem, else 100 %. The strip has no gap, so the columns are exact. Strips with another tile count keep the old rule.
- **UX-16 / UX-17**: model ids `white-space: nowrap`; cost cells (`td.cost-cell`) wrap at spaces; the Watch table min width
  44rem → 36rem with `--space-2` cell padding. A table still wider than its card scrolls in its `.table-wrap` with the existing edge cue
  (By model at 1280 in its half-width card, By tool and Watch at 375): AC 4 allows that.
- **UX-19**: `.live-pill` wraps (`overflow-wrap: anywhere`), no ellipsis; the title keeps the text.
- **UX-34**: the dim area (`.menu-scrim`, shown only below 64rem, `aria-hidden`) is rendered only while the menu is open; the drawer is
  `z-index: 4` over it. Focus moves to the first control in the sidebar, Tab and Shift+Tab wrap inside it, Escape or a tap on the dim
  area close it and give focus back to the menu button. "Is it a drawer" is read from the dim area's computed `display`, so on a
  desktop (dim area hidden) nothing is held. No animation was added, so reduced motion needs nothing.

## Supervisor's real run (2026-12-08, built page of `13f8de56` and of `b9c54268` for the before shots)

Rust `serve` (`/home/hungnguyenhuu/workspace/pets/hungnguyen111/easy-personal-mcp/rust/target/debug/easy-personal-rs`) with
`--static-dir <scratch dist>`, through a wrapper: `env -i HOME=<tmp>/fake-home EASY_PERSONAL_HOME=<tmp>/home` (a copy of
`rust/parity/store-v11.sqlite`) `EASY_PERSONAL_AGENT_ROOT=<tmp>/agents` (made-up transcripts of a made-up `demo-app` repo)
`PATH=<tmp>/fakebin:/usr/bin:/bin`; fake `easy-brain`, `easy-note`, `claude`, `systemctl`, `crontab` scripts; a fake
`fake-home/.easy-brain` (seed of the scan). `/proc/<pid>/environ` checked before the first call. Driver: headless Chrome over its debug
port. Server stopped by PID after. Scripts: `/tmp/claude-1000/s/189826984432/scratchpad/ux/` (`seed.sh`, `start.sh`, `restart.sh`,
`shoot.sh`, `shoot.mjs`).

| Check | before (`b9c54268`) | after (`13f8de56`) |
|---|---|---|
| any tab at 375: `scrollWidth` | 375 | 375 |
| chips past the right edge at 375 | 4 (chip right edges 379..599) | 0 |
| chip rows at 375 | one cut row | two rows |
| Note button at 375 on Changes (scope line) | next to the title | at the right edge, as on Live |
| Usage KPI strip at 1280 | 3 + a lone "Cache hit ratio" | 2 × 2 |
| By model id at 1280 / 375 | `claude-` / `sonnet-4-` / `5` | `claude-sonnet-4-5` on one line (cost scrolls in the frame, edge cue) |
| By tool at 1280 | cut at "API-equ…" | whole table, cost wraps |
| Timeline card summary at 375 | `claude-` / `sonnet-4-` / `5 · 6` / `messages` | `claude-sonnet-4-5 · 6 messages` (time on its own line) |
| Watch Effectiveness at 1280 | cut at "Do…" | all 8 columns |
| Live attention badge at 375 | "needs attention: Read · hung or wa…" | whole text on two lines |
| Menu at 375 | no dim | page dimmed; focus on the workspace select (in the sidebar); Escape: `aria-expanded=false`, focus on Menu |
| Menu state forced open at 1280 | — | dim area hidden, focus not moved (nothing held) |

## Supervisor's UX check (`ux-evaluate`, pictures read with Read)

Pictures: `/tmp/claude-1000/s/189826984432/scratchpad/ux/before/`, `.../after/`, `.../after2/`, `.../after3/` (`<tab>-<width>.png` full page,
`-fold.png` the viewport in `after2` and `after3`). Not in the repo. The first-open account prompt covers part of the page in `before`
and `after`; `after2`/`after3` click "Not now" first.

| Finding | Verdict | Evidence |
|---|---|---|
| UX-01 | pass | `after3/changes-375-fold.png` vs `before/changes-375-fold.png` |
| UX-03 | pass | `after3/changes-375-fold.png` (two rows, nothing cut) |
| UX-15 | pass | `after2/usage-1280-fold.png` (2 × 2) |
| UX-16 | pass | `after/usage-1280-fold.png` (By model, By tool), `after3/usage-375-timeline.png` |
| UX-17 | pass | `after3/watch-1280.png` |
| UX-19 | pass | `after/live-375-fold.png` |
| UX-34 | pass | `after2/menu-375-fold.png`, focus lines of the `after3` run |

| Baseline check | 375 | 1280 |
|---|---|---|
| B-h nothing cut at the right | pass (tables scroll inside their frames with the edge cue) | pass |
| B-c consistency of the top bar | pass | pass |
| no new colour (tokens only) | pass | pass |

### Cut list (seen while fixing, not fixed here)

- The timeline start time ("12/8/2026, 7:13:17 PM") still wraps inside its `max-width: 10rem` box, now on its own line.
- The Brain KPI strip has three tiles; at a width with two columns the third sits alone (Brain belongs to T170/T171).
- `brain.css` `scroll-margin-top: 8.5rem` assumes a two-line top bar; with the chips on two rows the phone top bar is a little taller.
- At 1280 the By model table still scrolls in its half-width card when a model abstains (the cost note is long).

---

## Evidence

Reviewer: fresh context, 2026-12-08, commit `a8af5a55` (code `13f8de56`), `code-review` followed by hand (Risk Low, no security-review),
`ux-evaluate` run from my own context. Scratch (not in the repo): `/tmp/claude-1000/s/189826984432/scratchpad/rv176/`.

| # | Command / check | Real result |
|---|---|---|
| 1 | `(cd web && npm test)` | `Test Files  60 passed (60)` / `Tests  2271 passed (2271)` / `Duration  17.02s` (jsdom prints `Not implemented: Window's focus() method` three times, from `LiveView.jsx:693` `window.focus()`, not from this diff) |
| 2 | `(cd web && npm run build)` | exit 0 (`vite build` then `check_static.py --write-stamp`; last lines `index-DwTuJwjX.js 548.93 kB`, `✓ built in 255ms`, the usual chunk-size warning); `git status --short` empty after it |
| 3 | `python3 scripts/lane_check.py tasks/TASK_GUIDE_T176.md main...a8af5a55` | `lane: C2, 10 files, 211 lines, FITS` |
| 4 | Start safety | Rust `serve` through `env -i` wrapper, temp `HOME`, temp `EASY_PERSONAL_HOME`, `EASY_PERSONAL_AGENT_ROOT` = made-up transcripts, `PATH=<fake bin>:/usr/bin:/bin`; `/proc/1823061/environ` read before the first call: only `HOME`, `EASY_PERSONAL_HOME`, `EASY_PERSONAL_AGENT_ROOT`, `PATH`, `LANG`, `TMUX_TMPDIR`, `GIT_CONFIG_NOSYSTEM`, all under my scratch folder. The installed `easy-brain` was never run. Both servers stopped by PID (1823061, 1959234). |
| 5 | Every tab at 375 (after, 15 tabs) | `scrollWidth` 375 on all; no element past the right edge outside a scroll frame (the tables of Watch, Scheduled, Usage, Brain are inside `.table-wrap`) |
| 6 | Top bar at 375 (`getBoundingClientRect`) | Note button `285..351` on all 15 tabs (with and without a scope line); chips `16..336`, none past 375; chip rows: two (button chips h44, text chips h28). Before: chips `385..599` (4 past the edge), Note `165..232` on Changes and `143..209` on Usage |
| 7 | Top bar at 1280 | Note button x = 549..581 by tab (varies with the 15 px scrollbar and `ingest just now` / `1m ago`), always right before the chips |
| 8 | Menu at 375 in Chrome (state read one step after each action) | open: `expanded=true focus=SELECT scrim=true sidebar-display=flex` (scrim `block z3 op0.8 375x812`, sidebar z4, top bar z2); scrim click: `expanded=false focus=Menu scrim=false`; Escape: `expanded=false focus=Menu scrim=false`; Tab on the last control: focus on the first (n=25 controls); Tab at 1280 (scrim hidden): not held |
| 9 | UX-19 real run (made-up open `mcp__claude_ai_Linear__save_issue` call, 14 min) | pill text complete, h56 at 375 (`right=346`, `scrollWidth == clientWidth` 315), h38 at 1280 |
| verify | ☑ pass | auto-run by hook, session 67994361-8e69-47cb-9779-c2482b354cab, commit ef24734900fddafc77931feb81410804d4e670d6, log .claude/verify-runs/T176-ef24734900fd.log — pass |

### Red checks (one change reverted at a time in this worktree, tests run, restored with `git checkout -- <file>`)

| Change reverted | Result |
|---|---|
| `App.jsx` scrim element removed | `Tests  3 failed \| 78 passed (81)` (dim area, focus hold, Escape) |
| `App.jsx` focus move on open removed | `2 failed \| 79 passed` |
| `app.css` `.sidebar` z-index 4 to 3 | `1 failed \| 80 passed` (CSS pin) |
| `app.css` UX-01 rule `.topbar-scope + .note-control` put back | `1 failed \| 7 passed` (`layout.test.jsx`) |
| `app.css` UX-03 chip wrap removed | `1 failed \| 7 passed` |
| `app.css` UX-15 four-tile rule removed | `1 failed \| 7 passed` |
| `app.css` UX-16 model id `nowrap` back to `anywhere` | `2 failed \| 86 passed` (`layout`, `UsageView`) |
| `Breakdown.jsx` `cost-cell` class removed | `1 failed \| 79 passed` |
| `watch.css` min-width 36rem to 44rem | `1 failed \| 7 passed` |
| `WatchView.jsx` `cost-cell` class removed | `1 failed \| 34 passed` |
| `app.css` UX-19 pill back to ellipsis | `1 failed \| 7 passed` |

`git status --short` empty after the last restore. Note: the `layout.test.jsx` checks pin CSS source text (jsdom applies no CSS), so they prove a rule exists, not that
it renders: the real run above is what proves the rendering.

## Demonstration

| | before (`main`, `b9c54268` build) | after (`13f8de56`) | delta | witness |
|---|---|---|---|---|
| UX-01 Note at 375, Changes | x 165..232, next to the title | x 285..351, same as Live | fixed place | `shots-before/changes-375-fold.png` vs `shots-after/changes-375-fold.png` |
| UX-03 chips at 375 | right edges 379, 403, 487, 599; row scrolls | all `<= 336`, two rows | none cut | same pair; metrics `over` 4 vs 0 |
| UX-15 Usage KPI at 1280 | 3 + a lone "Cache hit ratio" | 2 x 2 (content 688 px < 760 px) | no empty cells | `shots-before/usage-1280-fold.png` vs `shots-after/usage-1280-fold.png` |
| UX-16 By model / By tool / timeline | `claude-` `sonnet-4-` `5`; cost cut at "Cos" | `claude-sonnet-4-5` on one line; By tool whole, cost wraps; By model scrolls in its half-width card with an edge cue; timeline `claude-sonnet-4-5 · 6 messages` | no word broken | `shots-after/usage-1280.png`, `usage-375.png` |
| UX-17 Watch table at 1280 | scan: last header cut at "Do..." | 8 columns, all in the card | fits | `shots-after/watch-1280.png` |
| UX-19 badge at 375 | scan: "...hung or wa..." | whole text on 2 to 3 lines | none cut | `shots-stuck/stuck-375.png` |
| UX-34 menu at 375 | no dim, focus stays on body | page dimmed, focus in the sidebar, scrim tap and Escape close it, focus back on Menu | as AC 6 | `shots-after/menu-375-fold.png`, row 8 above |

### UX verdict (`ux-evaluate`, every image opened with Read; Chrome headless, 375x812 and 1280x900, made-up data)

| # | Finding / check | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|
| UX-01 | Note place | 375 / 1280 | pass | `shots-after/changes-375-fold.png`, `usage-1280-fold.png` | 375: fixed at 285..351 on all tabs. 1280: right before the chips (x moves 549..581 by scrollbar and chip text, unchanged from before) |
| UX-03 | chips | 375 | pass | `shots-after/changes-375-fold.png`, `live-375-fold.png` | two rows, nothing cut. Top bar is taller (see P3-3) |
| UX-15 | KPI strip | 1280 / 375 | pass | `usage-1280-fold.png`, `usage-375.png` | 2 x 2 and 1 column, no lone tile |
| UX-16 | tables, timeline | 375 / 1280 | pass | `usage-1280.png`, `usage-375.png` | ids whole; By model and By tool scroll in their frame at 375 with a cue (allowed by AC 4); By model also scrolls at 1280 in its half card (the Supervisor's cut list) |
| UX-17 | Watch table | 1280 | pass | `watch-1280.png` | all columns visible; headers wrap, names do not |
| UX-19 | attention badge | 375 / 1280 | pass | `stuck-375.png` | complete text wrapped |
| UX-34 | drawer | 375 | pass | `menu-375-fold.png` | dim visible, drawer above it; at 1280 no dim |
| B-a | primary action in view | both | pass | `live-375-fold.png` | "New session" in view |
| B-b | hierarchy | both | pass | `usage-1280.png` | title, content, secondary |
| B-c | spacing / alignment | both | pass | `changes-375-fold.png` | consistent top bar; scope line still cut at 1280, see P3-4 (`fail (older)`) |
| B-d | 44 px targets at 375 | 375 | pass | `shots-after/metrics.json` | only text rows or inputs under 44 px on Live row, Memory, Agents, Settings, Usage project row; same kind before; text chips are not buttons |
| B-e | readable text | both | pass | all | no new colour, tokens only |
| B-f | states | both | not checked | n/a | no state is changed by this task |
| B-g | feedback | both | not checked | n/a | no action added |
| B-h | 375 designed for the phone | 375 | pass | all 15 tabs, `scrollWidth` 375 | nothing cut outside scroll frames |
| B-i | one visual language | both | pass | all | no new colour |

ux-evaluate: 14 pass, 0 fail, 2 not checked (B-f, B-g, not in scope of a layout task), 0 not checkable. Overall: pass.

## Findings

Acceptance Criteria: 1 pass (P3-5 note), 2 pass, 3 pass, 4 pass, 5 pass, 6 pass. Findings UX-01, 03, 15, 16, 17, 19, 34 all reproduced on `main` and fixed; none "not reproduced". Success rows 1 to 4 met (row 4: `scrollWidth` 375 on every tab; the 44 px rule holds for buttons). Files outside the guide's predicted list (`Breakdown.jsx`, `watch.css`) are not on the must-not-touch list; `lane_check` says FITS.

### P0
None.

### P1
None.

### P2
None.

### P3

| ID | File:line | Finding | Confidence | Action |
|---|---|---|---|---|
| P3-1 | `web/src/App.jsx:336-339` | Choosing a view in the open drawer closes it but leaves focus on the now hidden button: real run `focus=BODY` after choosing Usage (`shots-menu3/log.txt`). Scrim tap and Escape return focus to Menu; this path does not | 100 | Optional: give focus to the Menu button here too |
| P3-2 | `web/src/App.jsx:242-256` | The key handler is on the `<aside>`, so it only fires with focus inside the sidebar. After a tap on a non-focusable part of the drawer, Tab and Escape do nothing, and the `!contains(activeElement)` branch cannot run (event comes from inside). Not exercised by any test | 75 | Optional: listen on `document` while the drawer is open, or drop the dead condition |
| P3-3 | `web/src/app.css` (chip media query) | The sticky top bar at 375 grows from 113 to 145 px (no scope line) and from 139 to 171 px (scope line): 18 to 21 % of an 812 px phone. AC 2 allows it ("wrap or fold"); the Supervisor's cut list already notes `brain.css` `scroll-margin-top: 8.5rem` | 100 | Accept, or fold the chips into one row later (owner choice) |
| P3-4 | `web/src/app.css` `.topbar-scope` (older, not caused by the diff) | `fail (older)`: on scoped tabs at 1280 the scope line is cut with an ellipsis ("scope: All workspaces · A..."), identical before and after | 100 | New finding for a later UX ticket, not for T176 |
| P3-5 | `web/src/app.css:123` | AC 1 says "one fixed place ... at both widths": at 375 it is fixed (285..351); at 1280 it stays glued to the chips and moves 549..581 with the scrollbar and the `ingest just now` / `1m ago` text. Judged a pass (same as the owner's tabs without a scope line before) | 100 | Note only |
| P3-6 | `web/src/app.css:321`, `web/src/layout.test.jsx` | The UX-15 rule is global and keyed on tile count only (Usage 4 tiles; Kit UI strip has 5 and Brain 3, so neither is hit today), with a `* 999` clamp trick. The new tests pin CSS source text by regex, so they break on a reformat and cannot prove rendering | 75 | Accept: jsdom has no CSS; the real run covers it |

### Needs validation

| File | Line | Lead | Missing fact | Safe check |
|---|---|---|---|---|
| `web/src/app.css` | 321 | `:has()` and `clamp()` with `%` inside `grid-template-columns` render the 2 x 2 / 4 x 1 strip | Only Chrome was run | Open Usage at 375, 700 and 1280 in Firefox and Safari |

### Cut list check

The Supervisor's four cut-list items (timeline start time wrap, Brain three-tile strip, `scroll-margin-top`, By model scrolling in a half card) touch no Acceptance Criterion: AC 3 is about the Usage strip, AC 4 allows a scroll frame with a cue. Not a hole.

### Process notes

An old headless Chrome (PID 3460887 and its renderers, profile `.../scratchpad/ux/prof-uHVBZ1`, port 9740, running 1 h 31 min) from the Supervisor's earlier run is still alive; I did not start it and did not stop it. Mine are all gone (profile folders under `rv176/ux` removed by the driver).

**Verdict: PASS** (P0 0, P1 0, P2 0, P3 6, Needs validation 1)
