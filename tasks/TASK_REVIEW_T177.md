# TASK_REVIEW — T177: UX fixes 2 — labels and wording: one name for one thing, no internal words

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, an empty folder as
> `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158), `env -i`, `PATH=<fake bin>:/usr/bin:/bin`, a fake
> `easy-brain`, `easy-note`, `claude`, `systemctl` and `crontab` in that fake bin. Never run the installed `easy-brain`. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T177.md`. "Supervisor's test-first steps", "Supervisor's real run" and "Supervisor's UX check" are by the
> Supervisor (who wrote the code); the rest is filled by the reviewer (fresh context).

---

## Supervisor's test-first steps

- Baseline on `main` `1228927e`: the 14 new tests below did not exist; the suite was green on main (T173 merge: 2346 of 2346).
- `301e9106` (tests only): new `web/src/labels.test.jsx` (UX-02 CSS rule, UX-04, UX-05, UX-06 ×3, UX-20, UX-25, UX-35 ×4) and one test each in
  `LiveView.test.jsx` (UX-20 totals), `WatchView.test.jsx` (UX-05 words), `UnassignedRepos.test.jsx` (UX-10), `WorkspacesView.test.jsx` (UX-33).
  Run before any code over those five files: `Tests  14 failed | 220 passed (234)`, every failure one of the new tests.
- `e7e12546` (code): `App.jsx`, `Rail.jsx`, `WatchView.jsx`, `UsageView.jsx` (comment only), `LiveView.jsx`, `ChangesView.jsx`, `format.js`,
  `KitView.jsx`, `UnassignedRepos.jsx`, `WorkspacesView.jsx`, `app.css`.
- Verification Command on `e7e12546`: `npm test` `Test Files  64 passed (64)`, `Tests  2361 passed (2361)`; `npm run build` exit 0
  (`check_static.py --write-stamp`); `git status --short` empty after it.
- `python3 scripts/lane_check.py tasks/TASK_GUIDE_T177.md main...HEAD`: `lane: C2, 22 files, 312 lines, EXCEEDS (files 22 > 14)` (warn only):
  11 of the 22 files are test files that pin a changed text; 11 code files, of which `UsageView.jsx` is a one-word comment.

Pinned texts changed on purpose (all in `301e9106`):
- `App.test.jsx`: nav labels `Scheduled` → `Scheduled jobs`, `Warnings & plan` → `Warnings and plan`; rail heading `Cache reuse` → `Cache hit ratio`;
  "AC5: the rail shows its three cards" now looks for the rail heading inside `.rail` (the Usage page has a tile of the same name now).
- `Rail.test.jsx`: `Cache reuse` → `Cache hit ratio` (19 places); empty Plan limits `no data` → `No plan limits yet.` (a failed request still says `no data`).
- `WatchView.test.jsx`: `No Claude account yet.` → `No plan limits yet.`
- `UsageView.test.jsx`, `format.test.js`: `abstained: …` → `price not known for …`.
- `KitView.test.jsx`: unit tests of the 10 % rule, the null rate and the "not in use" part now pass all four parts set up (`setUp()`), so only
  the rule under test decides; the two card tests where alpha shows "Not set up here: Verifier" now expect `Partly set up`, not `Healthy`.
- `neon.test.jsx`: the `kpi-cache` region is looked up inside `main` (two regions are named `Cache hit ratio`).

Files outside the guide's predicted list: `UnassignedRepos.jsx` (the empty line of UX-10 lives there, not in `WorkspacesView.jsx`);
`UsageView.jsx` only a comment. `Cost.jsx` needed no change (it calls `costText`). Nothing on the must-not-touch list changed
(`BrainView.jsx`, `brain.css`, `JobsView.jsx`, `FlowEditor.jsx`, `rust/`, `src/`, settings, hooks, skills).

Choices the reviewer should check:
- **UX-02**: `.topbar-scope` drops `white-space: nowrap; overflow: hidden; text-overflow: ellipsis` and gets `overflow-wrap: anywhere`; the
  `title` attribute stays. At 1280 the line takes two rows in the top bar ("scope: All workspaces · All / accounts").
- **UX-04**: one name, `Cache hit ratio` (the API field `cache_hit_ratio`, the Usage tile, the Totals table). The rail card, its ring label and
  its no-data label changed; the rail note "Share of prompt tokens read from cache" stays.
- **UX-05**: `Rail` takes `limits` (default true); App passes `limits={active !== 'watch'}`, so Watch shows Plan limits once. One wording for
  "nothing to show": `NO_LIMITS = 'No plan limits yet.'` in `format.js`, used by the rail and by Watch (which said `No Claude account yet.`).
- **UX-06**: nav = page title, the top bar title follows the nav label: `Scheduled jobs` (nav changed; `JobsView.jsx` is must-not-touch),
  `Warnings and plan` (nav changed, plain "and"), `Kit` (page h1 changed from `Easy Kit`, which is also the name of the family link to the outside site).
- **UX-10**: with no unassigned repo, the line is `No repos with usage yet.` when no workspace lists a repo, else the old
  `Every repo with usage is in a workspace.` The rule is exact: no unassigned repo and no repo in any workspace means no repo with usage.
- **UX-20**: `costText` / `abstainedText` say `price not known for <models>` (and `price not known` with no model named); Live totals pass
  `['some sessions']` (the live feed does not name the model), so "$0.25 + price not known for some sessions". The internal names
  `abstained_models`, `abstainedText` stay in code.
- **UX-25**: `readAtText(ms)` in `format.js` ("Read at" + `toLocaleTimeString()`), used by Changes. Brain already shows the same format since
  T171 (`BrainView.jsx:1340`, `Read at ${…toLocaleTimeString()}`): the "Last read 12/8/2026, …" of the scan is gone; Brain was not touched
  (must-not-touch), so it does not call the helper yet.
- **UX-33**: the Color placeholder is the format `#rrggbb`, not a colour; the picker beside it shows black for an empty field, as before.
- **UX-35**: the Kit badge rule. Before: "Healthy" when no attention reason and any part has data. Now: attention reasons first (unchanged);
  "No kit data" when no part has data (unchanged); else "Partly set up" (`chip-none`, an existing class, no new colour) when any shown part
  (the four known parts plus any extra key, skipping "not in use") is missing or `no data`, exactly the parts the card footer lists as
  "Not set up here"; else "Healthy".

## Supervisor's real run (2026-12-09, built page of `e7e12546`; before shots on the built page of `1228927e`)

Rust `serve` (`.../T173/rust/target/debug/easy-personal-rs`, T173's build, the server code on `main`; T177 changes no server code) with
`--static-dir src/easy_personal/dashboard/static` of this worktree, started by
`/tmp/claude-1000/s/767511928353/scratchpad/t177rig/start.sh`: `env -i PATH=<tmp>/bin:/usr/bin:/bin HOME=<tmp>/fake-home
EASY_PERSONAL_HOME=<tmp>/home` (a copy of `rust/parity/store-v11.sqlite`) `EASY_PERSONAL_AGENT_ROOT=<tmp>/agents` (empty); fake
`easy-brain`, `easy-note`, `claude`, `systemctl`, `crontab` (each `exit 1`). Driver: headless Chrome over its debug port (`shoot.mjs`,
clicks each nav item, 1280x900 and 375x812). Server stopped by PID after. The installed `easy-brain` was never run.

| Check | before (`1228927e`) | after (`e7e12546`) |
|---|---|---|
| Scope line cut (`scrollWidth > clientWidth`) at 1280, Board/Kit/Warnings/Usage/Changes | `true` on all five | `false` on all five |
| Top bar title vs page h1 | `Kit`/`Easy Kit`, `Scheduled`/`Scheduled jobs`, `Warnings & plan`/`Warnings and plan` | equal on all 9 tabs shot, both widths |
| `scrollWidth` at 375, the 9 tabs | 375 on all | 375 on all |

## Supervisor's UX check (`ux-evaluate`, pictures read with Read)

Pictures: `/tmp/claude-1000/s/767511928353/scratchpad/t177rig/before/` and `.../after/` (`<tab>-<width>.png`). Not in the repo.
The rig store has no usage in the window, no workspace, no Kit project and no Claude account, so the filled-data findings cannot be shot
from it; they are pinned by page tests instead.

| Finding | Verdict | Evidence |
|---|---|---|
| UX-02 | pass | `before/kit-1280.png` "scope: All workspaces · All …" vs `after/kit-1280.png` two rows, "All accounts" in full |
| UX-04 | pass | `before/usage-1280.png` rail "Cache reuse" + tile "Cache hit ratio" vs `after/kit-1280.png` rail "Cache hit ratio" |
| UX-05 | pass | `before/watch-1280.png` rail Plan limits "no data" vs `after/watch-1280.png` no Plan limits card in the rail; `after/kit-1280.png` rail "No plan limits yet." |
| UX-06 | pass | `after/kit-1280.png` nav "Kit", top bar "Kit", h1 "Kit"; nav "Scheduled jobs", "Warnings and plan" |
| UX-10 | pass | `before/workspaces-1280.png` "Every repo with usage is in a workspace." vs `after/workspaces-375.png` "No repos with usage yet." |
| UX-20 | not shot: no unpriced model in the rig store | page tests `labels.test.jsx` UX-20, `LiveView.test.jsx` T177 UX-20, `UsageView.test.jsx` (3) |
| UX-25 | not shot: Changes needs a repo with changes | page test `labels.test.jsx` UX-25; `ChangesView.test.jsx` "Read at" tests still pass through the helper |
| UX-33 | not shot (form not opened by the driver) | page test `WorkspacesView.test.jsx` T177 UX-33 |
| UX-35 | not shot: no Kit project in the rig store | `labels.test.jsx` UX-35 (4), `KitView.test.jsx` card tests (alpha "Not set up here: Verifier" → "Partly set up") |

| Baseline check | 375 | 1280 |
|---|---|---|
| B-h nothing cut at the right | pass (`scrollWidth` 375 on 9 tabs) | pass |
| B-c top bar consistency | pass | pass (scope line two rows, Note and chips in place) |
| no new colour (tokens only) | pass | pass |

### Cut list (seen while fixing, not fixed here)

- Live session rows and Watch cost cells still say `unknown price`, the Usage cells now say `price not known for <model>`: two phrasings
  for one state (the finding named only "abstained").
- Kit's details table shows the word `abstained` in a part cell (`KitView.jsx` `Part`, `if (part.status === 'abstained') return 'abstained'`).
- Saved reports show `abstained: <reason>` for a rule that could not be measured (`SavedReports.jsx:29`, `:52`).
- Brain's "Read at" does not call `readAtText` yet (`BrainView.jsx` is must-not-touch here); same text today.

---

## Evidence

> Filled by the reviewer (fresh context).

## Demonstration

> Filled by the reviewer.

## Findings

> Filled by the reviewer.
