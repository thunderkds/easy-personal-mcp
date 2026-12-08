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

> Filled by the reviewer.

## Findings

> Filled by the reviewer.
