# TASK_REVIEW — T193: Labs switch

> Sibling of `tasks/TASK_GUIDE_T193.md`. Reviewer: fresh context, commit `571e8851`, diff against `bbfada10`.

## Verdict: PASS (no P0/P1; one P2 follow-up, four P3)

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `web/src/Labs.test.jsx` (AC1-AC5, junk/empty/blocked storage, turn-off-on-a-Labs-tab); helper `labsOn` in `web/src/test/pages.js`. AC6 has no test (see P3-2) |
| Verification command run | ☑ pass | `cd web && npx vitest run` -> `Test Files 71 passed (71)`, `Tests 2558 passed (2558)`; `npm run build` -> `✓ built in 1.07s` (only the pre-existing chunk-size warning) |
| Negative cases hold | ☑ pass | Mutation: `PAGES.filter((p) => labs \|\| !p.labs).map` -> `PAGES.map` in `web/src/App.jsx` (`git diff --stat`: 1 file, 1 insertion, 1 deletion). `Labs.test.jsx`: `Failed Tests 7` (AC1, turn-off, both AC4 rail assertions, junk, empty, blocked storage). Reverted with `git checkout`; tree clean |
| verify | ☑ pass | auto-run by hook, session cc93c22b-5321-402c-a297-9f077eab1965, commit 0d05bb1def825d3967e21fedd6aa7b4fe6a92c37, log .claude/verify-runs/T193-0d05bb1def82.log — pass |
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

---

## Review 2 — commit `4ce2af50`, diff `4e56f07b..4ce2af50` (fix of review 1 P2-1, P3-2, P3-4)

### Verdict: PASS (no P0/P1/P2; two P3)

### Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| New tests cover the fix | pass | `web/src/TodayView.test.jsx:112-143` (3 tests, `labs: false`), `web/src/Labs.test.jsx` ("AC4: with Labs off, Today draws no tile ...", "AC4: with Labs on, Today links to Kit", AC1 `toHaveLength(3)`) |
| Verification command | pass | `cd web && npx vitest run` -> `Test Files 71 passed (71)`, `Tests 2562 passed (2562)` (2558 before, +4); `npm run build` -> `✓ built in 4.91s` (only the pre-existing chunk-size warning) |
| Negative cases (mutation, tree restored with `git checkout` after each; `git diff --stat` non-empty each time) | pass | (a) `TodayView.jsx` put back to the `4e56f07b` content (22 ins / 27 del): `Failed Tests 3` (Labs.test AC4 off; TodayView "nothing waits"; TodayView "only the brain asks"). (b) `const brain = labs && brainRead...` -> `const brain = brainRead...` (1 line): `Failed Tests 2` (the same two TodayView tests). (c) `App.jsx` drop `labs={labs}` from `<TodayView>` (1 line): `Failed Tests 1` (Labs.test AC4 off). (d) `App.jsx` scope note back to the fixed string "Filters Usage, Kit and Board." (1 line): `Failed Tests 1` (Labs.test AC4 off). One new test does not fail under any of these (P3-1) |
| verify | left for the auto verify hook | |
| Review scope | pass | Read the full diff (4 files) and all of `TodayView.jsx`; the one caller (`grep "<TodayView"`: `App.jsx:413` only). Not read: hidden pages' views (untouched) |
| Full smoke suite | pass | same run, 2562/2562; no test weakened (the one replaced Labs test, "link on Today to Kit opens it with Labs off", became a Labs-on test, which still pins the link and the open) |
| UI: visual / responsiveness | pass | Viewed `/tmp/claude-1000/s/494666569976/scratchpad/t193/shots/today-labs-off-1280.png` and `-375.png`: two tiles (Usage, Setup), "All clear / Nothing waits for you.", status line "0 running · 0 need you · 5h limit no data", scope note "Filters Usage.", no overflow at 375 |

### Checks asked for

| Check | Verdict | Evidence |
|-------|---------|----------|
| Labs off, Today names no hidden page: tiles | pass | tiles gated `TodayView.jsx:148-171`; test asserts the tile list is exactly Usage, Setup |
| status line | pass | `brain` is null with Labs off (`:75`), so no "brain on" in the line (`:90-96`) |
| brain block and "Answer the brain" | pass | `brainAsks` is 0, so neither the brain block nor `need` counts it |
| scope note | pass | `App.jsx:469` "Filters Usage." |
| First card text and Setup tile text | pass | `TodayView.jsx:113`, `:173` |
| Waiting-session row stays and opens Sessions | pass | `onOpenSession(top.session_id)` unchanged (`:122`); test clicks "Open session →" and expects `onOpenSession('w1')` |
| Labs on unchanged | pass | Old text and tiles restored verbatim in the `labs` branches; old Today tests (default `labs=true`) pass untouched |
| Default `labs = true` right? | pass | Only caller (`App.jsx:413`) passes the real value, so the default never applies in the app; true keeps every pre-T193 test and any bare caller showing the full page (the safe failure mode: extra links, not a missing one). Comment at `TodayView.jsx:64` states it |

### Findings

**P3-1 — the "a session waits" test cannot fail on its negative assertions (`web/src/TodayView.test.jsx:125-135`).** It queries `/more need/` and "Answer the brain" synchronously, before the stubbed `/api/brain` fetch resolves, so `brainAsks` is 0 even without the fix; no mutation in (a)-(d) turned it red. Its positive half (the row shows, "Open session →" calls `onOpenSession('w1')`) is real. The brain-question suppression is pinned by the other two tests (mutation (b)). Fix by awaiting something that appears after the fetch, such as `await screen.findByText(/1 running/)`, before the negative queries. Not a blocker.

**P3-2 — Today still fetches `/api/brain` with Labs off (`web/src/TodayView.jsx:74`).** `useLoad(() => getJson('/api/brain'))` runs regardless; only the use of the result is gated. Harmless (read only, ignored), and `onBrain(null)` clears the sidebar badge, but an unused read of the brain folder happens on every Today load. Optional: skip the load when `labs` is false.

Checked, no finding: with Labs off and two or more waiting sessions, "N more need you →" still shows and opens Sessions (`:138-142`), which keeps the "waiting row opens Sessions" rule and names no page; untested but the same `go('sessions')` path. Review 1's P3-2 (rail tab order) is now pinned by `Labs.test.jsx` AC1 (`getAllByRole('button')` length 3 plus the names). P3-4 (stale wording) is fixed at all three places. P2-1 is resolved.

---

## Review 3 — commit `60d3c583`, diff `0d05bb1d..60d3c583` (delta: site "pages" item back to two sentences)

### Verdict: PASS (no P0-P3 findings)

### Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| Nothing else changed | pass | `git diff --stat 0d05bb1d 60d3c583`: `site/index.html | 2 +-` (1 insertion, 1 deletion), no other file |
| Same meaning | pass | Only change: `... one tile per page. Labs, a switch in Settings, hides ...` -> `... one tile per page, and Labs, a switch in Settings, hides ...`. Every fact kept (six pages, tabs, usage-now box, Today first-card and tiles, Labs switch in Settings, the four hidden items, "by default"); no word dropped or added beyond "and" and the joined comma |
| True to the app | pass | `web/src/App.jsx:32-33` Sessions and Brain `labs: true`, `:49` Kit `labs: true`, `:66` Scheduled jobs tab `labs: true`; `:451` and `:511` hide them when Labs is off; Labs off is the default (`readLabs`, `:128`). The "Six pages" lead still holds because `PAGES` has six entries (test `dashboard_pages() == ["today", "sessions", "brain", "usage", "kit", "setup"]`, `tests/test_site_content.py:337`) |
| Verification command | pass | `uv run pytest -q tests/test_site_content.py` -> `54 passed in 0.64s` (includes `test_dashboard_lists_what_it_does_one_item_per_change`, rule 1-2 sentences, `:586-587`) |
| Negative cases | pass | The failing state is the guide of this delta: the `0d05bb1d` item had 3 sentences and that test failed; the guard test `test_a_dashboard_item_of_three_sentences_or_a_release_promise_fails` (`:640`) still pins the rule. No mutation run (one-sentence HTML change; no code) |
| verify | left for the auto verify hook | |
| Review scope | pass | Full delta (one line), the item's facts against `App.jsx`, the site test. Not re-run: vitest/build (no web file in the delta; Review 2 results stand); no cargo run (memory limit) |
| Full smoke suite | pass | site test file green (54/54); the web suite is unaffected by an HTML-only change |
| UI | N/A | static site text; no layout change |

Note: the working tree held an uncommitted hook-written `verify` row (pass on `0d05bb1d`) in this file when the review started; it is committed together with this section, unchanged.
