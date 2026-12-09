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

### Supervisor's code-review (`code-review` Skill, 2026-12-09, diff `main...e867d5d1`, Risk Low: no security-review)

Lane: `lane: C2, 22 files, 312 lines, EXCEEDS (files 22 > 14)` (warn only; 11 test files pin changed texts). Entry point `App.jsx` nav and
top bar: reachable. Personas: correctness, testing, maintainability, standards, over-engineering (`readAtText`, `NO_LIMITS`, `limits`:
each named by an AC or a finding), ux-evaluate (left to the fresh reviewer, below).

| Sev | File:line | Finding | Conf. | Action |
|---|---|---|---|---|
| P2 | `web/src/UsageView.jsx:153` | the cost KPI's sparkline `aria-label` still said `, abstained: <models>` (AC 6, guide edge case "aria-labels in step") | 100 | fixed test first: `e6782ad7` (test, red: `expected 'API-equivalent cost per day, 2 days, …' to contain 'price not known for mystery-model'`), `a55871ac` (fix) |
| P2 | `README.md:383`, `PRD.md` US-031, US-032, FR-064, FR-074, FR-078, FR-079, FR-104 | stale names `Warnings & plan`, `Cache reuse` (stale-reference sweep) | 100 | fixed in `a55871ac`; the PRD decision log rows 25/26 keep their dated words |
| P3 | `docs/design/graphite-mint/*.dc.html` | the design prototypes still say `Cache reuse`, `Warnings & plan` | 100 | left: dated design files, not the app |

Checked, no finding: `w.repos` is always an array (`rust/crates/core/src/workspaces.rs:62`, so UX-10's `some()` cannot throw);
`notSetUp` lists the same parts as the card footer (`KitView.jsx` `ProjectCard` `present` / `missing`).

Verification Command on `a55871ac`: `npm test` 5 full runs: 4 × `Tests  2361 passed (2361)`, 1 × `1 failed | 2360 passed` (a different
test each time is known for this suite, T163; the failing name was not captured and did not come back in 3 more runs); `npm run build`
exit 0; `git status --short` empty.

The first fresh reviewer (spawned on `e867d5d1`) was stopped by the Supervisor before it wrote anything, because these fixes changed
code after its commit; a new reviewer runs on the new tip.

## Auto decisions

Mode: auto

Tag `[admin]`, Risk Low: the Supervisor decides alone, each with its reason.

| # | Decision | How | Reason |
|---|---|---|---|
| 1 | UX-04 name: `Cache hit ratio` everywhere | FACT | the API field is `cache_hit_ratio`; the Usage tile and Totals table already say it |
| 2 | UX-06: nav `Scheduled jobs` and `Warnings and plan`, page h1 `Kit` | RULE | `JobsView.jsx` is must-not-touch; `Easy Kit` is the family link to the outside site |
| 3 | UX-05: hide the rail's Plan limits on Watch, one `No plan limits yet.` | SIMPLER OPTION | Watch already shows limits per account with graphs |
| 4 | UX-20: Live totals say `price not known for some sessions` | FACT | the live feed gives no model name for an unpriced session |
| 5 | UX-35: new `Partly set up` badge, existing `chip-none` class | RULE | the guide: no new colour; the badge must agree with the footer |
| 6 | UX-25: Brain not changed | RULE | `BrainView.jsx` is must-not-touch; it already shows the same `Read at` format |
| 7 | Fix the two code-review P2s now, stop the first reviewer, spawn a new one | RULE | any code change after a review needs a new review |
| 8 | Leave `unknown price` (Live rows, Watch) and other `abstained` words for a later ticket (cut list) | SAFER OPTION | the guide's vital slice is the listed findings only |
| 9 | Leave the review's 4 P2s (Usage "(abstained)" records line, stale names in `README.md:159/:167` and `RUNBOOK.md`, weak UX-25 pin, 3 findings not shot live) and 4 P3s open for the owner; no code change after the PASS | SAFER OPTION | none breaks an Acceptance Criterion; each is new scope or docs, and a change now would need another review |

Memory: `memory/learnings.md` — 2026-12-09 T177 entry (run the Supervisor's own code-review before the fresh reviewer; a Kit badge must
use the footer's part list).

---
Paused: done not moved — Gate 5: the tests row is not `☑ pass` with pasted output; Gate 5: no test run in memory/event-trace/T177.jsonl; report incomplete: decision line; report incomplete: Checks:; report incomplete: Not done:

## Evidence

Fresh-context reviewer (qa-expert), 2026-12-09, tip `eff50624b1ff79c8fe529e9dabdf1477ec3063ad`, worktree T177. Startup reads: `PROJECT_SPEC.md`,
`tasks/TASK_GUIDE_T177.md`, `agents/qa.md` (no `agents/qa-expert.md` in this repo; the role text came in the spawn), `.claude/skills/code-review/SKILL.md`,
`.claude/skills/ux-evaluate/SKILL.md`, `tasks/TASK_REVIEW_T177.md`. The Supervisor wrote the code itself (DDR-0011), so the Startup-reads-of-an-implementer check does not apply.

| Command | Real result |
|---|---|
| `git rev-parse HEAD` | `eff50624b1ff79c8fe529e9dabdf1477ec3063ad` |
| `(cd web && npm ci)` | `found 0 vulnerabilities` |
| `(cd web && npm test)`, run 1 | `Test Files  1 failed \| 63 passed (64)`, `Tests  1 failed \| 2360 passed (2361)` |
| `npm test`, runs 2, 3 | `Test Files  64 passed (64)`, `Tests  2361 passed (2361)` (both) |
| `npm test`, run 4 | `FAIL  src/FlowEditor.test.jsx > Edit, Delete and Copy to my flows (AC 6) > asks once before it deletes`, `Tests  1 failed \| 2360 passed (2361)` |
| `npx vitest run src/FlowEditor.test.jsx` ×4 | `Tests  32 passed (32)` four times. `FlowEditor.test.jsx` / `FlowEditor.jsx` are not in the diff; this is the known flaky name class (T163). The failing test of run 1 was not captured |
| `(cd web && npm run build)` | exit 0; `✓ built in 227ms` (runs `vite build && python3 ../scripts/check_static.py --write-stamp`) |
| `git status --short` after test and build | empty |
| `python3 scripts/lane_check.py tasks/TASK_GUIDE_T177.md main...eff50624` | `lane: C2, 24 files, 332 lines, EXCEEDS (files 24 > 14); unpredicted: PRD.md, README.md` (warn only; the doc edits are the Supervisor's stale-name fix) |
| `git diff main...eff50624 --name-only` against the must-not-touch list | none of `rust/`, `src/`, `BrainView.jsx`, `brain.css`, `JobsView.jsx`, `FlowEditor.jsx`, `.claude/settings*.json`, `.claude/hooks/`, `skills/` changed |
| `ps` after the rig | my two servers stopped by PID; one other `easy-personal-rs serve` (started 14:50, not mine) left alone |
| tests | ☑ pass | merge commit `c54950da`, `(cd web && npx vitest run && npm run build)`: `Test Files  64 passed (64)`, `Tests  2368 passed (2368)` (Supervisor 1 run, reviewer 2 runs), build exit 0, no tracked change after build. Earlier on `eff50624`: `Tests  2361 passed (2361)` |
| UI: Visual regression | ☑ pass | BEFORE/AFTER at 375 and 1280 (Supervisor `t177rig/before`, `after`; reviewer `rv177b/before*`, `after*`): only the named labels changed; layout the same except the scope line on two rows at 1280 |
| UI: Design-system compliance | ☑ pass | no new colour or token: `overflow-wrap` on `.topbar-scope`; "Partly set up" uses the existing `chip-none` class |
| UI: Responsiveness | ☑ pass | `scrollWidth` 375 on all 15 tabs at 375 (reviewer), nothing cut at 1280; older 44 px fails identical on main are P3-3 |
| verify | ☑ pass | auto-run by hook, session 02940c87-e8de-4eea-b616-aa5929dda42d, commit 3120effffcdfd0c529411293c1ce75e184fbe0f4, log .claude/verify-runs/T177-3120effffcdf.log — pass; done not moved: Gate 5: the tests row is not `☑ pass` with pasted output; Gate 5: no test run in memory/event-trace/T177.jsonl |

### Red checks (one code file back to `main`, matching tests, restored with `git checkout eff50624 -- <file>`)

Script: `/tmp/claude-1000/s/767511928353/scratchpad/rv177b/red.sh`. Tree clean after (`git status --short` empty, `git diff eff50624 --stat` empty).

| Code file reverted to main | Result of its tests | Caught? |
|---|---|---|
| `web/src/App.jsx` | 14+ failures (nav "Scheduled jobs", "Warnings and plan", UX-05 Watch rail, UX-06 titles) | yes |
| `web/src/Rail.jsx` | 14+ failures (every rail test looks for the "Cache hit ratio" heading and times out at 10 s) | yes |
| `web/src/KitView.jsx` | `labels.test.jsx` UX-35 ×2 and UX-06 "Kit", `KitView.test.jsx` ×2: `Tests  5 failed \| 82 passed (87)` | yes |
| `web/src/format.js` | `cost` tests, `readAtText`, LiveView totals red; the run hung on ChangesView (`readAtText` missing) and was stopped by hand | yes |
| `web/src/UnassignedRepos.jsx` | `T177 UX-10 … "No repos with usage yet."` `Tests  1 failed \| 28 passed (29)` | yes |
| `web/src/WorkspacesView.jsx` | `T177 UX-33 …` `Tests  1 failed \| 53 passed (54)` | yes |
| `web/src/app.css` | `UX-02: the scope line > wraps instead of being cut` `Tests  1 failed \| 11 passed (12)` | yes |
| `web/src/WatchView.jsx` | `plan limits (AC1) > says so when there is no Claude account` `Tests  1 failed \| 46 passed (47)` | yes |
| `web/src/LiveView.jsx` | `T177 UX-20: an unknown price in the totals …` `Tests  1 failed \| 115 passed (116)` | yes |
| `web/src/UsageView.jsx` (cost KPI sparkline label) | `cost KPI names abstained models and never shows $0` `Tests  1 failed \| 91 passed (92)` | yes |
| `web/src/ChangesView.jsx` | `labels.test.jsx` + `ChangesView.test.jsx`: `Tests  53 passed (53)` | **NO** (see P2-3) |

## Demonstration

Rig: own folder `/tmp/claude-1000/s/767511928353/scratchpad/rv177b/`. Rust `serve` of T173's debug build with `env -i`, `PATH=<fake bin>:/usr/bin:/bin`
(fake `easy-brain`, `easy-note`, `claude`, `systemctl`, `crontab`, each `exit 1`), temp `HOME`, empty `EASY_PERSONAL_AGENT_ROOT`, temp
`EASY_PERSONAL_HOME` = copy of `rust/parity/store-v11.sqlite` with its 39 made-up events moved to 2026-12-08 (so they fall in the 7-day window; an
unpriced model `claude-fixture-model-1`). After = built page of the tip (`start.sh`, `shoot.mjs`); Before = `main`'s `web/` built into
`.../rv177b/mainbuild/` (`start_before.sh`); headless Chrome on port 99xx, 375x812 and 1280x900, 15 tabs. The installed `easy-brain` was never run; the real HOME was never used.
Pictures (read with Read): `.../rv177b/before/<tab>-<w>.png`, `.../rv177b/after/`, `.../rv177b/after2/`, `before3/`, `after3/`.

### Acceptance criteria 1-9 against the code and the real page

| AC | Finding | Verdict | Evidence |
|---|---|---|---|
| 1 | UX-02 | pass | before `before/kit-1280.png`: "scope: All workspaces · All a…", `scopeCut: true` on Usage, Kit, Warnings, Changes, Board, Memory, Workflow; after `after/kit-1280.png`: two rows, "All accounts" in full, `scopeCut: false` on every tab with a scope line. `app.css:96` drops nowrap/ellipsis, adds `overflow-wrap: anywhere`; `title` kept |
| 2 | UX-04 | pass | before `before/usage-1280.png`: rail "Cache reuse" beside tile "Cache hit ratio"; after `after/usage-1280.png`: both "Cache hit ratio". `Rail.jsx` card title, ring label (`Cache hit ratio 79.0%, last 7 days`) and no-data label in step |
| 3 | UX-05 | pass | before `before/watch-1280.txt`: "Plan limits" twice (line 90 page block "No Claude account yet.", line 110 rail "no data"); after `after/watch-1280.txt`: "Plan limits" once (line 90), "No plan limits yet." once; `after/usage-1280.png` rail "No plan limits yet." Rail `limits={active !== 'watch'}` |
| 4 | UX-06 | pass | after, all tabs shot at both widths: top bar title = h1 = nav label (`Kit`/`Kit`, `Scheduled jobs`, `Warnings and plan`); before `Kit` vs `Easy Kit`; `Scheduled` / `Warnings & plan` nav not found by the new names. The sidebar family link "Easy Kit" (outside site) correctly stays |
| 5 | UX-10 | pass | before `before/workspaces-1280.txt:55` "Every repo with usage is in a workspace."; after `after2/workspaces-375.png`: "Repos not in a workspace (0)" / "No repos with usage yet." (no workspace has a repo). Rule `UnassignedRepos.jsx:107` |
| 6 | UX-20 | pass (cost cells), see P2-1 | before `before/usage-1280.png`: "abstained: claude-fixture-model-1"; after `after/usage-1280.png`: "price not known for claude-fixture-model-1" in the KPI note and 2 table rows (`after/usage-1280.txt` lines 57, 70, 108, 114, 115). Sparkline aria `UsageView.jsx:153` in step (red check). Live totals: not shot (no live session in the rig), pinned by `LiveView.test.jsx` (red check) |
| 7 | UX-25 | **partly**: see P2-3 | `readAtText` exists in `format.js:47`, `ChangesView.jsx:254` calls it; Brain (`BrainView.jsx:1340`) keeps its own copy (must-not-touch); no test fails when `ChangesView.jsx` is reverted. Changes not shot (needs a repo with changes) |
| 8 | UX-33 | pass | before `before3/workspaces-add-workspace-375.png`: placeholder "#0b5fd6" beside a black swatch; after `after/workspaces-add-workspace-375.png`: "#rrggbb" (a format, not a colour) with the help line "Optional. Format #rrggbb, or pick one." |
| 9 | UX-35 | pass by code and test; **not shot** | rule below; needs a real project (git repo outside `/tmp`, see Needs validation) |

### The UX-35 Kit badge rule (checked from the code, `KitView.jsx:54-67`, `:193-195`)

`projectHealth`: reasons (error rate > 10 %, stale index; both only when the part has data) -> `Needs attention`; no part with data -> `No kit data`; else `notSetUp(parts)` ->
`Partly set up` (`level: 'partial'`, class `chip-none`) else `Healthy`. `notSetUp` walks the four known keys plus any extra key, skips `status: 'not in use'`, and
is true when a part is absent or `status: 'no data'`. The card footer builds `shownKeys` the same way (known keys + extra keys, minus `not in use`) and lists those with
`!parts[k] || status === 'no data'` as "Not set up here". An `abstained` part is in neither list, so badge and footer agree on every status the server sends
(`rust/crates/core/src/kit.rs` produces `no data`, `not in use`, `ok`). `rank()` in the list sort treats `partial` like `healthy` (only `none` sorts last): fine. No other reader of `projectHealth().level` exists (`grep`). Four tests pin it; two red-check lines above fail when the code goes back.

### UX-10 rule: `workspaces.some((w) => w.repos.length > 0)`

`w.repos` is always an array (`rust/crates/core/src/workspaces.rs:62`, per the Supervisor; the page's `WorkspacesView` fixtures also always give arrays). With no unassigned repo and no repo in any workspace, "No repos with usage yet." is true; with repos in a workspace the old line is kept. Not a success-looking line when empty any more.

### ux-evaluate (own context, real app, 375 and 1280)

| # | Story / row | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| R1 | understand a number | rail and Usage | 375 / 1280 | pass | `after/usage-1280.png`, `after/usage-375.png` | rail card and tile both read "Cache hit ratio" 79.0% |
| R2 | know where I am | any tab | 375 / 1280 | pass | `after/kit-1280.png`, `after2/warnings-and-plan-375.png`, `after2/scheduled-jobs-1280.png` | nav label = top bar title = h1 on all tabs; `scrollWidth` 375 on all 15 tabs |
| R3 | read a cost | Usage | 375 / 1280 | pass | `after/usage-1280.png` | "no total" + "price not known for claude-fixture-model-1", no "abstained" in cost cells |
| R3b | read a cost | Live | 375 / 1280 | not checked: no live session in the rig | none | pinned by a page test and a red check only |
| UX-25 | one read-time label | Changes | 375 / 1280 | not checked: Changes needs a repo with changes | none | page tests only |
| UX-35 | Kit badge = footer | Kit by project | 375 / 1280 | not checked: a real project needs a git repo outside `/tmp` (`is_scratch` is hard-coded to `/tmp`); not created | `after/kit-1280.png` shows the empty page only | 4 page tests + 2 red checks |
| B-a | one primary action in view | Workspaces, Scheduled jobs | 375 / 1280 | pass | `after2/workspaces-375.png` | "+ Add workspace" is the one action, in view |
| B-b | hierarchy | all | 375 / 1280 | pass | `after/*`, `after2/*` | title, content, secondary, one order |
| B-c | spacing / alignment | all | 375 / 1280 | pass for the changed lines; fail (older): Usage "By model" table is cut at the right edge at 1280 ("Total Ou"), same on `main` (`before/usage-1280.png`) | `after/usage-1280.png` | top bar scope in two rows is tidy next to the Note button and chips |
| B-d | targets >= 44 px at 375 | all 15 tabs | 375 | fail (older): Usage "Scratch (1 folder)" toggle 301x30; Workspaces form colour picker 40x44; both identical on `main` (`before3`, `after3`) | `after/usage-375.png`, `after/workspaces-add-workspace-375.png` | measured with `getBoundingClientRect` over `a, button, input, select, summary`; no other under 44 |
| B-e | readable text | all | 375 / 1280 | pass | `after/usage-375.png` | body text reads clearly (sizes not measured, the diff changes none); the scope line is the existing muted mono caption, unchanged size |
| B-f | states say what and next step | Workspaces empty, Usage, Kit empty | 375 / 1280 | pass | `after2/workspaces-375.png`, `after/kit-1280.png` | "No repos with usage yet." and "+ Add workspace" in view |
| B-g | feedback after an action | n/a (label-only change) | - | pass | - | nothing changed |
| B-h | phone layout | all 15 tabs | 375 | pass | `after2/*-375.png` | `scrollWidth` 375 everywhere (`before` the same) |
| B-i | one visual language | all | 375 / 1280 | pass | `after/*` | no new colour; "Partly set up" reuses `chip-none` (no CSS rule: it renders as a plain `.chip`) |

ux-evaluate: 10 pass (R1-R3, B-a, B-b, B-e..B-i), 2 fail (older) (B-c table clip, B-d two targets; both identical on `main`), 3 not checked (R3b, UX-25, UX-35), 0 not checkable. Overall: not pass because of `not checked`; no `fail` on a changed part.

## Findings

Scope: `git diff main...eff50624`, 11 code files, 14 test files, README/PRD; callers and tests grepped. Personas run: correctness, testing, maintainability, standards, over-engineering
(`readAtText`, `NO_LIMITS` and `limits`: each named by an AC; kept), ux-evaluate. No security-review (Risk Low, texts and styles only). Entry point (`App.jsx` nav/top bar): reachable.

### P0 - Must fix

None.

### P1 - Should fix

None.

### P2 - Recommended

| # | File:line | Finding | Conf. | Action |
|---|---|---|---|---|
| P2-1 | `web/src/UsageView.jsx:201` | The Usage page still shows the internal word on screen: "3 records could not be read (abstained) and are not in these numbers." (`after/usage-1280.txt:110`). It is in a view the diff changed, it is not on the Supervisor's cut list, and the requirement says "no internal word reaches the page". AC 6 names cost cells only, so it is not a failed AC | 100 | Say "could not be read and are not in these numbers" (add it to the cut list at least) |
| P2-2 | `README.md:159`, `README.md:167`, `RUNBOOK.md:58`, `RUNBOOK.md:151` | Stale-reference sweep: the Supervisor fixed `README.md:383` and the PRD, but README still says "The Warnings & plan tab" (159) and lists the tabs "Scheduled, … Warnings & plan" (167); RUNBOOK says "the rail's Cache reuse card" (58) and "Scheduled, Memory, Usage, Warnings & plan" (151) | 100 | Rename in those four lines (`RUNBOOK.md:190` is dated history, leave) |
| P2-3 | `web/src/ChangesView.jsx:254`, `web/src/format.js:47`, `web/src/labels.test.jsx` UX-25 | AC 7 is not pinned and not literally met. Reverting `ChangesView.jsx` to `main` leaves `labels.test.jsx` and `ChangesView.test.jsx` green (53 passed), because `main` already printed the same "Read at <time>"; the `readAtText` test only restates the helper's own body; Brain keeps its own copy (`BrainView.jsx:1340`, must-not-touch), so "one helper" holds for Changes only. On `main` the scan's two formats were already one (T171), so the change is behaviour-neutral | 100 | Pin one caller (e.g. a Changes test that mocks `readAtText` or greps the source), or mark UX-25 "not reproduced" and say Brain adopts the helper in T171's follow-up |
| P2-4 | UX-20 (Live), UX-25 (Changes), UX-35 (Kit) | ux-evaluate `not checked` for three findings (no live session, no repo with changes, no real project in the rig; the Supervisor did not shoot them either). Page tests plus red checks cover the texts and the rule, but no picture shows them (code-review sets `not checked` = P2) | 100 | Shoot them at `/verify` or on the owner's next run with a real repo outside `/tmp` |

### P3 - Optional

| # | File:line | Finding | Conf. | Action |
|---|---|---|---|---|
| P3-1 | `web/src/KitView.jsx:113`, `:140`; `web/src/SavedReports.jsx:29`, `:52`; `web/src/WatchView.jsx` (model table cell "unknown price") | More "abstained" / "unknown price" wording left, all already on the Supervisor's cut list | 100 | Later ticket |
| P3-2 | `web/src/Rail.jsx:54`, `web/src/UsageView.jsx:156` | On Usage the rail card and the KPI tile now share one accessible name, "Cache hit ratio" (two regions with one name; `neon.test.jsx` had to be narrowed to `main`), and show the same 79.0% twice | 75 | Accept, or give the rail card `aria-label` "Cache hit ratio, side rail" |
| P3-3 | `web/src/UsageView.jsx` "By model" table; Usage "Scratch (1 folder)" toggle; Workspaces colour picker | `fail (older)` B-c and B-d items, identical on `main` | 100 | Not this task |
| P3-4 | `web/src/labels.test.jsx` UX-02 | The UX-02 test reads `app.css` text (jsdom has no layout); it passes on any rule that merely lacks the two properties. The real run (`scopeCut` false on 7 tabs at 1280) is the stronger proof | 75 | Fine as is |

### Needs validation

| File:line | Lead | Missing fact | Safe check |
|---|---|---|---|
| `KitView.jsx:147` | "Partly set up" uses `chip-none`, which has no CSS rule (`app.css` has `.chip-ok`, `.chip-attention` only), so it looks like "No kit data" | how a plain `.chip` reads beside "Healthy" and "Needs attention" on a filled Kit page | a Kit project in a git repo outside `/tmp` in a throwaway home, shot at 375 and 1280 |
| `web/src/FlowEditor.test.jsx` "asks once before it deletes" | failed in 2 of 5 full `npm test` runs (the first run's failing name was not captured); 4 of 4 alone | whether T177 changes timing | none needed: not in the diff, matches the known T163 flake; watch for it at merge |

Checked, no finding: `Live` totals "price not known for some sessions" (`LiveView.jsx:230`, pinned); `costText` of a null total with no model: "price not known"; the `limits` prop default keeps Plan limits on every view but Watch; sparkline aria (`UsageView.jsx:153`, fixed by the Supervisor, red check holds); no must-not-touch file changed; PRD edits touch only names (the dated decision rows keep their words).

Verdict: PASS

## Review of merge commit c54950da (Reviewer: T177)

Fresh-context reviewer (qa-expert), 2026-12-09, worktree T177, `HEAD` = `c54950dacd51a5c5879b0418eae0a63d314645f6`
(parents `15d998de` = T177 tip, `14c6d718` = main). Read first: `PROJECT_SPEC.md`, `tasks/TASK_GUIDE_T177.md`, this file, `agents/qa.md`.
The app was not started (optional for a merge review; the safety rule above was not needed). No code or test was changed.

### Evidence

| Command | Real result |
|---|---|
| `git rev-list --parents -n1 c54950da` | `c54950da… 15d998de… 14c6d718…` (two parents: T177 tip and main) |
| `git diff --stat 15d998de c54950da` | 10 files, 403 insertions, 53 deletions: `PRD.md`, `README.md`, `PROJECT_KANBAN.md`, `memory/learnings.md`, `tasks/TASK_REVIEW_T169.md`, `web/src/FlowEditor.jsx`, `FlowEditor.test.jsx`, `WorkflowView.jsx`, `WorkflowView.test.jsx`, `app.css` (+7). Exactly what main brought (T169) plus the two conflict files |
| `git diff --stat main c54950da` | 26 files, 541 insertions, 89 deletions: T177's files only. None of `FlowEditor.*`, `WorkflowView.*`, `TASK_REVIEW_T169.md`, `PROJECT_KANBAN.md` differ from main |
| `git diff 1228927e eff50624` vs `git diff main c54950da`, added/removed lines compared per file (python script over both diffs) | file sets equal except `PROJECT_KANBAN.md` (only in the T177-own diff: main's board taken, as stated); 25 files `same`, 1 `DIFF`: `tasks/TASK_REVIEW_T177.md` (expected: `eff50624..15d998de` added the review text, 138 lines, and board rows) |
| `git diff eff50624 15d998de --stat` | `PROJECT_KANBAN.md` and `tasks/TASK_REVIEW_T177.md` only: no code after the first review's tip |
| conflict markers (`git grep -nE '^(<<<<<<<\|>>>>>>>\|=======$)' c54950da`) | none |
| `git diff main c54950da -- web/src/app.css` | one line: `.topbar-scope` loses `white-space: nowrap; overflow: hidden; text-overflow: ellipsis`, gains `overflow-wrap: anywhere` (line 96) |
| `git diff 1228927e main -- web/src/app.css` | T169's block only: seven lines at the end (`.flow-groups`, `.flow-group`, `main.workflow .flow-group h2`, `.flow-empty`, `.flow-empty p`, `main.workflow .actions > p`), at line ~633. Both hunks present in the merged file, 530 lines apart, no shared selector: no clash |
| `git diff main c54950da -- memory/learnings.md` | +3 lines: the T177 entry after the T169 entry (both kept, T169 then T177) |
| `(cd web && npx vitest run)` run 1 | `Test Files  64 passed (64)`, `Tests  2368 passed (2368)` |
| `(cd web && npx vitest run)` run 2 | `Test Files  64 passed (64)`, `Tests  2368 passed (2368)` (T177 alone was 2361; +7 are T169's new tests) |
| `(cd web && npm run build)` | exit 0 (`✓ built in 639ms`, then `check_static.py --write-stamp`; second run exit 0) |
| `git status --short` after test and build | empty (0 lines): the tracked static output is unchanged |

Gate note: my first attempt at the per-file comparison was a `for f in $(git diff --name-only …); do … done` loop. The pre_bash hook refused it, exact text:
`[hook:pre_bash] Auto-mode gate — cannot push/merge: • cannot tell: the command may run git push, merge or pull in a hidden form (a `$`, brace, glob, quote, backslash, redirect or backtick between or in the git word and its verb, or before it in a wrapper chain such as `env` or `timeout`; a dashed `git-push`; `${IFS}`, `$(…)`, `eval`; an alias set in the environment; or a verb that publishes such as `send-pack`)`.
It was a read-only loop (a false match, same class as `memory/pre-bash-gate-false-match.md`). I did not retry it in that form; I wrote the two diffs to scratch files and compared them with the python script above.

### Acceptance criteria still hold in the merged code (read in the code, pinned by the passing tests)

| AC | Where in `c54950da` | Holds |
|---|---|---|
| 1 UX-02 scope line wraps | `web/src/app.css:96` (`overflow-wrap: anywhere`, no nowrap/ellipsis); `labels.test.jsx` UX-02 | yes |
| 2 UX-04 one cache name | `Rail.jsx:55-56` "Cache hit ratio" (card, ring label, no-data label); `UsageView.jsx:156,158,178` | yes |
| 3 UX-05 Plan limits once, one wording | `App.jsx:416` `limits={active !== 'watch'}`; `format.js:50` `NO_LIMITS = 'No plan limits yet.'` used by `Rail.jsx:111` and `WatchView.jsx:172` | yes |
| 4 UX-06 nav = title | `App.jsx:37` "Scheduled jobs", `:46` "Warnings and plan", `:53` "Kit"; `KitView.jsx:365` `<h1>Kit</h1>`; the family link "Easy Kit" (`App.jsx:78`) stays | yes |
| 5 UX-10 | `UnassignedRepos.jsx:108` "No repos with usage yet." unless a workspace lists a repo | yes |
| 6 UX-20 no "abstained" in cost cells | `format.js:35,44` "price not known" / "price not known for …"; `UsageView.jsx:153` sparkline aria in step; Live totals "price not known for some sessions" (`LiveView.jsx`, pinned by `LiveView.test.jsx`). `grep` of the shown strings: the word "abstained" remains only in code names and the cut-list places | yes |
| 7 UX-25 helper | `format.js:47` `readAtText`; `ChangesView.jsx:3,253` calls it (the first review's P2-3, weak pin, is unchanged by the merge) | yes (as before) |
| 8 UX-33 | `WorkspacesView.jsx:436` placeholder "#rrggbb", `:438,:456` help "Optional. Format #rrggbb, or pick one." | yes |
| 9 UX-35 | `KitView.jsx:67` `Partly set up` / `Healthy` from `notSetUp(project.parts)` | yes |

Must-not-touch list (the merge diff against main): none of `rust/`, `src/`, `BrainView.jsx`, `brain.css`, `JobsView.jsx`, `FlowEditor.jsx`, `.claude/settings*.json`, `.claude/hooks/`, `skills/` is in `git diff main c54950da`. `FlowEditor.jsx` is main's (T169) version byte for byte.

T169 intact: `FlowEditor.jsx`, `FlowEditor.test.jsx`, `WorkflowView.jsx`, `WorkflowView.test.jsx`, `tasks/TASK_REVIEW_T169.md` have no difference from main; its CSS block is in `app.css`; its learning entry is in `memory/learnings.md`. The Workflow tab uses no label T177 renamed.

### Findings

#### P0 - Must fix

None.

#### P1 - Should fix

None.

#### P2 - Recommended

None new. The 4 open P2s of the review on `eff50624` (P2-1 Usage "(abstained)" records line, P2-2 stale names in `README.md:159/:167`, `RUNBOOK.md:58/:151`, P2-3 weak UX-25 pin, P2-4 three findings not shot live) are untouched by the merge and stay open for the owner as decided.

#### P3 - Optional

| # | File | Finding | Action |
|---|---|---|---|
| M-P3-1 | `PROJECT_KANBAN.md` | Main's version was taken, so T177's own board row is whatever main says (T177's board commits `fa0d21c5`, `15d998de` say "board row as on main"): nothing is lost, only worth a look by the Supervisor that the T177 row on main shows Ready for Review / verify pass | none for the merge |
| M-P3-2 | `memory/learnings.md` | Entries run together without a blank line (also the T169 entry before it): existing style of the file | none |

#### Needs validation

None for the merge. The `FlowEditor.test.jsx` "asks once before it deletes" flake of the first review (T163 class) did not appear in 2 full runs here.

Verdict: PASS
