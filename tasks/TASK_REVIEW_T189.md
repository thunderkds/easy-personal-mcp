# TASK_REVIEW — T189: Release 0.4.0 docs and site (six-page dashboard, release `.deb`)

Reviewer: T189 (fresh context). Reviewed `git diff 9c16d60a..T189` (one commit, `252775c9`) in `/home/hungnguyenhuu/workspace/pets/hungnguyen111/wt-T189`.

**Verdict: PASS. P0 0, P1 0, P2 0, P3 4.**

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `tests/test_site_content.py` (`dashboard_pages()` reads `PAGES` in `web/src/App.jsx`; `test_dashboard_page_count_is_read_from_the_app`, `test_stat_strip_numbers_come_from_real_sources`, `test_drifted_stat_numbers_fail`, `DASHBOARD_CHANGES` gains `pages`), `tests/test_readme.py::test_status_names_v0_4_0_not_planning` |
| Verification command run | ☑ pass | `uv run pytest -q tests/test_readme.py tests/test_site_content.py tests/test_site_theme.py` -> `91 passed in 0.94s` |
| Negative cases hold | ☑ pass | `test_drifted_stat_numbers_fail` (tools+1, connectors-1, pages+1 each raise), `test_wrong_version_fails`, install-box and screenshots tests: `5 passed` with `-k "drifted or wrong_version or page_count or install_box or screenshots"`. The page-count test is now stricter: it asserts the exact list `["today","sessions","brain","usage","kit","setup"]` (before: `>= 5` and a subset). The README assertion moved from the old tab list to `The sidebar has six pages (T188): **Today**`, a line that exists at `README.md:173`. No assertion weakened. No mutation run (docs-only; I did not edit the worktree). |
| verify | ☐ pass / ☐ fail / ☐ N/A | left for the auto verify hook |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Reviewed all 13 changed files in the diff; facts checked against `rust/Cargo.toml`, `rust/crates/app/tauri.conf.json`, `rust/Cargo.lock`, `rust/packaging/README.md`, `web/src/App.jsx`, both KANBAN boards. `git diff 9c16d60a..T189 --stat -- rust src web` is empty (no code change). No `Outside the list:` line in the commit message. |
| Full smoke suite still green (no regression) | ☑ pass | Full `uv run pytest -q` on the branch: 1861 passed, 2 skipped, 1 xfailed, 2 failed. Both failures also fail on `main` (checked): `tests/leak/test_leak_suite.py::test_easy_memory_layer_really_ran_and_kept_note_text_out` (reads the machine's real easy-memory data) and `tests/test_kit_local_edits.py::test_stage4_always_runs_the_easy_verifier_score` (the owner's uncommitted kit edit on `main`). Neither touches T189 files. |
| **Companion score (easy-verifier)** | ☑ N/A | not run: docs and test-text change, no code |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass | Read all four shots; see AC 1 below |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ N/A | no style change; `tests/test_site_theme.py` green (in the 91) |
| **UI: Responsiveness at target viewports** | ☑ N/A | no new style; shots are 1280x1000 |

## Acceptance Criteria

| # | Result | Evidence |
|---|--------|----------|
| 1 | pass | `site/index.html` "The dashboard": item `pages` (six pages named) first; items name Sessions > Live, Kit > Kit health, Setup > Workspaces, Usage > Fix plan. Four shots, each 1280x1000 PNG, 53 / 55 / 57 / 76 kB (all under 400 kB). I viewed each: only made-up data (`web-shop`, T9/T12/T14/T15/T16 tickets, "Merge T9 after review and verify?"); no owner name, email or home path visible. Each alt text matches its shot (Today: "Do this first" card and six tiles; Usage: Overview tab, four periods, totals, Plan limits card; Brain: status line, Pause, chat left, Asks you / Windows / Ready tickets right; Kit: Workflow tab, Easy kit stage drawing, New flow / Copy / Edit / Assign / Delete). The old `dashboard-warnings.png` and `dashboard-workspaces.png` are deleted and nothing references them (only an old review record quotes them). |
| 2 | pass | Stat `pages` = 6 (`site/index.html:322`); `PAGES` in `web/src/App.jsx:28` holds today, sessions, brain, usage, kit, setup; the test reads it from there. |
| 3 | pass | README (`README.md:24-27`) and site (`site/index.html:533-538`) give `easy-personal-rs_0.4.0_amd64.deb`, release `rust-v0.4.0`, `sudo apt install ./easy-personal-rs_0.4.0_amd64.deb`; the site's install-box rule test passes. The same name and tag appear in `docs/release/rust-v0.4.0.md` and `rust/packaging/README.md:30,63`. |
| 4 | pass | The release plan names `9c16d60a`, adds T136-T188 to scope and notes, and the publish step still attaches the container-built `.deb`. `RUNBOOK.md:195` has the `rust-v0.4.0` row. Version fields: `rust/Cargo.toml:7` `0.4.0`, `tauri.conf.json:4` `0.4.0`, `Cargo.lock` `easy-personal-rs` `0.4.0`. "1,070 commits" is right: `git rev-list --count --no-merges 277ee55..9c16d60a` = 1070 (1179 with the 109 merges; the plan says "(no merges)"). |
| 5 | pass | 91 passed (above). |

## Findings

- **P3-1** The Features line at `docs/release/rust-v0.4.0.md:51` cites `T172–T175`, which includes T174 (board move by drag), and `RUNBOOK.md:195` and the plan's "cards T077–T188" imply every card in the range. `PROJECT_KANBAN.md:12` has T174 Todo and `:13` T182 Todo; `rust/PROJECT_KANBAN.md:16` has T093 (one `.deb` for 22.04/24.04/26.04) still open, yet the plan lists T093 (`docs/release/rust-v0.4.0.md:22,63`). T093 was already in the plan before this task; T174 and T182 are the range wording. Fix: write `T172, T173, T175`, and say "T077-T188 except T093, T174, T182" or keep the existing "Not in this release: anything not Done" line pointing at them.
- **P3-2** `README.md:165,211,213,262,412,435` still use the old page names ("Warnings & plan tab", "Live view", "Workspaces page", "Memory view"). Pre-existing wording from before T188; `README.md:173` now defines the six pages. Not a T189 regression; a later wording pass could map them to Usage > Fix plan, Sessions > Live, Setup > Workspaces.
- **P3-3** `site/index.html:533,537` and `README.md:24` link to `releases/tag/rust-v0.4.0`, which does not exist until the owner tags and publishes. Expected (out of scope in the guide), but the page is dead-linked until then; publish before the site goes live.
- **P3-4** `docs/release/rust-v0.4.0.md` and `RUNBOOK.md:195` leave the placeholder `<T189 merge>` for the tag commit. Expected; the owner fills it after the merge.

## Stale-reference sweep

`grep` over `README.md`, `site/index.html`, `rust/packaging/README.md` for "dashboard views", "0.3.0", old view names: no stale site wording; `rust/packaging/README.md` is all 0.4.0; the `0.3.0` hits in README (`:433,443,452`) are the Python app's store migration, correctly untouched. Remaining old names are P3-2.

## Demonstration

**BEFORE** (from the guide, not re-run): site tests on `main` `9c16d60a`: 4 failed, 68 passed; site showed "10 dashboard views" and shots of the old views.

**AFTER**: `uv run pytest -q tests/test_readme.py tests/test_site_content.py tests/test_site_theme.py` -> `91 passed in 0.94s`; the site shows "6 dashboard pages", the six pages, four new made-up-data shots and a "Download the package" step.

**DELTA**: README, site, release plan and RUNBOOK say what the 0.4.0 Rust app is and how to install it from the release `.deb`; the site and README tests pass again.

**WITNESS**: Reviewer: T189 (this file), 2026-12-20.

## Auto decisions

Mode: auto
1. Fixed the reviewer's P3-1 (the release notes and the RUNBOOK row named T174, T182 and T093, which are not Done) because the owner publishes these notes with the release — RULE: `skills/code-review/SKILL.md` § Severity Scale ("P3 | Style, minor improvement, documentation | Optional"); a wrong fact in published notes is worth the one-line fix
2. Left P3-2 (old page names at `README.md:165,211,213,262,412,435`, from before T188), P3-3 (release link dead until the owner publishes) and P3-4 (`<T189 merge>` placeholder, filled after the merge) — RULE: `skills/code-review/SKILL.md` § Severity Scale ("P3 | … | Optional")
3. Fixed `tests/test_readme.py` (failing since T108: it asked for the old tab list) though the guide did not predict it — RULE: guide AC 5 (the site and README tests pass); lane check `EXCEEDS (files 13 > 6; lines 253 > 250); unpredicted: tests/test_readme.py`, six of the 13 files are screenshots
4. The reviewer's Startup reads line omits `agents/reviewer.md` (a Permanent-Rule read): acknowledged by the Supervisor; the review is docs-only and its evidence was checked against the guide's AC — RULE: `skills/code-review/SKILL.md` § Startup-reads check (P1 process finding)
Checks: tests `uv run pytest -q tests/test_readme.py tests/test_site_content.py tests/test_site_theme.py` — 91 passed (via agent-ws, and after the P3-1 fix); reviews Reviewer: T189 — PASS (0 P0, 0 P1, 0 P2, 4 P3), code-review — 0 P0/P1/P2, 2 P3; package `rust/packaging/build-deb.sh --docker` — built `rust/target/deb/easy-personal-rs_0.4.0_amd64.deb` (Version 0.4.0, Depends libc6 (>= 2.34))
Memory: nothing new
Not done: merge (yours); tag `rust-v0.4.0`, GitHub release and the `.deb` upload (yours); auto verify: running (T182)
