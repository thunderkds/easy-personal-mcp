# TASK_REVIEW — T193: Labs switch

> Sibling of `tasks/TASK_GUIDE_T193.md`. Reviewer: fresh context, commit `571e8851`, diff against `bbfada10`.

## Verdict: PASS (no P0/P1; one P2 follow-up, four P3)

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `web/src/Labs.test.jsx` (AC1-AC5, junk/empty/blocked storage, turn-off-on-a-Labs-tab); helper `labsOn` in `web/src/test/pages.js`. AC6 has no test (see P3-2) |
| Verification command run | ☑ pass | `cd web && npx vitest run` -> `Test Files 71 passed (71)`, `Tests 2558 passed (2558)`; `npm run build` -> `✓ built in 1.07s` (only the pre-existing chunk-size warning) |
| Negative cases hold | ☑ pass | Mutation: `PAGES.filter((p) => labs \|\| !p.labs).map` -> `PAGES.map` in `web/src/App.jsx` (`git diff --stat`: 1 file, 1 insertion, 1 deletion). `Labs.test.jsx`: `Failed Tests 7` (AC1, turn-off, both AC4 rail assertions, junk, empty, blocked storage). Reverted with `git checkout`; tree clean |
| verify | ☐ pass / ☐ fail / ☐ N/A | left for the auto verify hook |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Read the full diff (13 files), `App.jsx` navigation paths (`show`, `go`, `openSession`, `openTab`, initial `page`), `TodayView.jsx` tiles, `SettingsView.jsx`. Not read: the hidden pages' own views (frozen, untouched: diff has none) |
| Full smoke suite still green (no regression) | ☑ pass | same run as above, 2558/2558 |
| **Companion score (easy-verifier)** | ☑ N/A | not run in this review |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | Viewed `/tmp/claude-1000/s/494666569976/scratchpad/t193/shots/` `rail-labs-off-1280.png` (rail = Today, Usage, Setup), `rail-labs-on-1280.png` (six entries, Scheduled jobs tab back, Labs block on), `settings-labs-off-375.png`. Same style as before |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass | No CSS file in the diff; the block reuses `card`, `bridge-row`, `bridge-status`, `account-text` classes of the answer-bridge block (`SettingsView.jsx:257-265`) |
| **UI: Responsiveness at target viewports** | ☑ pass | 375 px Settings screenshot: Labs card fits, no overflow. (375 rail-on/off and 1280 settings-off shots exist; the three I opened are enough for the verdict) |

## Acceptance criteria

| # | Verdict | Evidence |
|---|---------|----------|
| 1 | pass | `Labs.test.jsx` AC1; screenshot rail-labs-off-1280 |
| 2 | pass | switch `aria-checked=false` by default, note names all four; `SettingsView.jsx:251-268` |
| 3 | pass | `Labs.test.jsx` AC2/AC3 incl. unmount + remount; key `easy-personal.labs` at `App.jsx:100` |
| 4 | pass | Only the rail and tab bar are filtered (`App.jsx:451`, `:511`); `PAGES.find` (`:207`) and `show`/`openSession` untouched. Tests: Today tile to Kit, `?live=` start. Alert -> `openSession` path is the same `show('sessions')` code, not separately tested (P3-3) |
| 5 | pass (vacuous) | See P3-1 |
| 6 | pass (vacuous) | See P3-2 |
| 7 | pass | 2558/2558, build ok. No test weakened: the 11 removed lines are the import lines and the `PAGES.map`/`tabs.map`/signature lines; 7 test files gained one `labsOn()` call with a comment saying why |

## Findings

**P2-1 — Today points at hidden pages (`web/src/TodayView.jsx:147-165`, `:132`, `:138`).** With Labs off, 4 of the 6 tiles (Start a session, Watch and answer sessions, Ask the brain, Follow the kit work) and the "Open brain" / "Sessions" buttons lead to pages that have no rail entry. The owner's stated reason for T193 is that these pages go unused, yet the first screen advertises them, and "Start a session" is the very flow with 0 uses in 30 days. A click works (AC4, and the guide says leave the views alone), but you land on a page the rail does not show, and the only way back is Today. Not a blocker for T193 as scoped (AC4 requires it to open; "views not to be changed"). Recommend a follow-up ticket: with Labs off, Today shows only the Usage and Setup tiles and the "needs you" alert, and the Sessions/Brain/Kit tiles come back with Labs. The alert row for a waiting session must stay.

**P3-1 — AC5 has no code and its test cannot fail.** The app never remembers the last page: `page` starts `'today'` unless `?live=` is present (`App.jsx:188`). The test (`Labs.test.jsx` "AC5") clicks Brain, unmounts, remounts and expects Today, which is true with or without Labs. The behavior is right; the test pins nothing about Labs. Harmless; note it, do not add code.

**P3-2 — AC6 premise is not true of the code.** There is no roving focus in the rail: the rail is plain `<button>`s in tab order (`App.jsx:451-466`), and the phone drawer's focus trap queries the live DOM (`App.jsx:285-292`), so a filtered entry is simply absent. AC6 holds, but no test pins it. A one-line test (tab order of rail buttons equals the three names) would cover it.

**P3-3 — AC4 "alert's open session" is not tested with Labs off.** Same `show('sessions')` code as the covered `?live=` path; low risk.

**P3-4 — stale wording with Labs off.** `App.jsx:~470` scope note "Filters Usage, Kit and Board." and `TodayView.jsx:112` "Sessions and the brain run on their own." (pinned by `TodayView.test.jsx:59`) name hidden pages; the Setup tile says "scheduled jobs". Cosmetic; fold into the P2-1 follow-up.

**P3-5 — switch accessible name.** `SettingsView.jsx:262`: `aria-label="Show Labs pages"` differs from the visible button text "Turn on"/"Turn off" (WCAG 2.5.3 label in name). It copies the shape of the existing answer-bridge row (text + status + Turn on/off button), so consistent; speech-input users say "Turn on". Optional.

Checked, no finding: storage read/write wrapped in try/catch (`App.jsx:127-142`), junk values read as off (tested), blocked storage tested; turning Labs off on a Labs tab stays on it (tested); `FIRST_TAB` computed from the unfiltered `PAGES`, first tab `start` unchanged; badges for hidden pages are computed from the same data as before and simply not drawn (no throw, suite green); `site/index.html` and README edits are the guide's "Stale references" checklist item, not outside the list in spirit (one line each, accurate).
