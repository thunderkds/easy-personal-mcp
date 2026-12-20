# TASK_GUIDE — T189: Release 0.4.0 docs and site (six-page dashboard, release `.deb`)
**Date**: 2026-12-20
**Complexity Level**: C1
**Risk Level**: Low
**Priority**: P1 · **Model**: `claude-opus-5-5` (session model)
**Assigned agent**: Supervisor
**Agent guide**: `agents/implementer.md`

---

## Mandatory Startup (Do Not Skip)

Before writing any code:
1. Read `PROJECT_SPEC.md`
2. Read the memory slice in your spawn prompt (`<!-- memory-slice -->`). Read `memory/MEMORY.md` in full only if your work reaches a file, hook, skill or decision the slice does not cover
3. Read this file completely
4. Read `agents/implementer.md`
5. Note the **Complexity Level** above and apply the matching process from the Complexity matrix in `agents/implementer.md`
6. C1, docs and one test file: `memory/codebase-map.md` not needed.

Read relevant files from `docs/legacy/` before making any code changes. (This repo has no `docs/legacy/`; `PROJECT_SPEC.md` stands in.)

---

## Requirement (Pillar 1 — Adapt the requirement)

Owner, 2026-12-20, verbatim:
> let update the document, the site relate for new version, give me the path of the deb file so I will upload it to the release

Before it, same day: "let bump for 0.4.0 and push to main" (done on `main` in `9c16d60a`: `rust/Cargo.toml`, `rust/crates/app/tauri.conf.json`, `rust/Cargo.lock`, `rust/packaging/README.md`).

**Restated intent**:
> The README, the site (`site/index.html`), the 0.4.0 release plan and the RUNBOOK say what the Rust app 0.4.0 is: the six-page dashboard of T188 and everything Done since the plan was written (T136–T188), and how to install it from the `.deb` attached to the GitHub release. The site tests pass again.

**Out of scope**:
- The tag, the GitHub release and the upload (the owner does them).
- Any code change in `src/`, `rust/` or `web/src`.
- The Python app's history in README/RUNBOOK (its own `v0.x` versions).

**Requirement Refs**: FR-162 (T188 dashboard pages, README already updated by T188).

### Requirement Fidelity Gate (sign off BEFORE implementation)

- [x] Restated intent confirmed to match the user's request (Supervisor)
- [x] Domain terms align with `PROJECT_SPEC.md` glossary
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] All Requirement Refs exist in `PRD.md` and are fully covered by the Acceptance Criteria above

---

## Dependencies & Reachability

**Depends on**: T188 — the six pages in `web/src/App.jsx` (`PAGES`)

**Entry point**: Standalone — N/A: docs and the static site page; nothing calls them.

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | The site's "The dashboard" section describes the six pages (Today, Sessions, Brain, Usage, Kit, Setup), its list of what the dashboard does uses the new homes (Sessions › Live, Usage › Fix plan, Setup › Workspaces), and its 2–4 screenshots are shots of the new dashboard (made-up data), each ≤ 400 kB | "the site relate for new version" |
| 2 | The site's stat strip shows the dashboard's page count read from `PAGES` in `web/src/App.jsx` (6), and the site test reads that count from the app | "the site relate for new version" |
| 3 | README and site offer the release download as an install path: download `easy-personal-rs_0.4.0_amd64.deb` from the GitHub release `rust-v0.4.0`, then `sudo apt install ./easy-personal-rs_0.4.0_amd64.deb`; every command line the site shows is a README line (the existing site rule) | "give me the path of the deb file so I will upload it to the release" |
| 4 | `docs/release/rust-v0.4.0.md` names the version bump commit, adds T136–T188 to the scope and the release notes, and its publish line attaches the container-built `.deb`; `RUNBOOK.md` Release Log has a `rust-v0.4.0` row | "update the document … for new version" |
| 5 | `uv run pytest tests/test_site_content.py tests/test_site_theme.py` passes (4 tests fail on `main` before: 2 from T188's `App.jsx`, 2 from T093's README build line) | regression |

---

## Evaluation & Acceptance

### Success Criteria (observable, pass/fail)

| # | Given (input/state) | Expect (output/behavior) | How it's checked |
|---|---------------------|--------------------------|------------------|
| 1 | the site page | 6 pages in the stat strip, the six pages named, new screenshots | `tests/test_site_content.py` |
| 2 | a site stat one off from `PAGES` | the test fails | `test_drifted_stat_numbers_fail` |
| 3 | a site command line not in README | the test fails | `test_install_box_commands_are_readme_lines_and_copy_button_works` |

### Verification Command (exact, runnable)

```bash
uv run pytest -q tests/test_site_content.py tests/test_site_theme.py
```

### Evidence (filled by reviewer at Stage 4/5)

> In `tasks/TASK_REVIEW_T189.md`.

---

## Demonstration

BEFORE: site test run on `main` (`9c16d60a`): 4 failed, 68 passed; the site shows "10 dashboard views" and four screenshots of the old views.
AFTER: `uv run pytest -q tests/test_readme.py tests/test_site_content.py tests/test_site_theme.py`: 91 passed; the site shows "6 dashboard pages", the six pages in its list, four shots of the new dashboard (made-up data, 1280×1000, 53–76 kB) and a *Download the package* step for release `rust-v0.4.0`.
DELTA: site 4 failed → 0; `test_readme.py` 1 failed (since T108) → 0; README, site, release plan and RUNBOOK name 0.4.0 and the release file.
WITNESS: Reviewer: T189 (`tasks/TASK_REVIEW_T189.md`).

---

## UI / Design Acceptance Criteria

The site page only: the existing theme tests (`tests/test_site_theme.py`) stay green; no new style.

---

## Approach

- `tests/test_site_content.py`: `dashboard_views()` becomes `dashboard_pages()`, read from `PAGES` (an entry with `id`, `label` and `title`); stat key `views` → `pages`; `DASHBOARD_CHANGES` gains `pages` first.
- `site/index.html`: stat `pages` = 6; a `pages` item first in "What the dashboard does"; the other items name the new homes; four screenshots from `docs/design/redesign-v2/shots/after-*-1280.png` cut to 1280×1000 (Today, Usage › Overview, Brain, Kit › Board), saved as `site/dashboard-*.png`; install box and section get the release download.
- `README.md`: the build block lists the host build on its own line (as the site shows it) and names `--docker` in a sentence; a release-download block.
- `docs/release/rust-v0.4.0.md`, `RUNBOOK.md`: as AC 4.

## Edge Case Checklist

- Screenshot ≤ 400 kB (site rule); alt text ≥ 20 characters.
- The list text must not say "release" or a version above 0.4 (site rule).

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `site/index.html` | stat, list, screenshots, release download |
| `site/dashboard-*.png` | new shots |
| `tests/test_site_content.py` | page count from `PAGES`, `pages` item |
| `README.md` | build line, release download |
| `docs/release/rust-v0.4.0.md` | scope, notes, publish |
| `RUNBOOK.md` | Release Log row |
| `tasks/TASK_GUIDE_T189.md`, `tasks/TASK_REVIEW_T189.md` | this task |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `src/`, `rust/crates/`, `web/src/` | docs-only task |
| `.claude/`, kit files | owner's uncommitted kit update on `main` |

## Test Plan

Run the verification command before (4 failed) and after (0 failed). Look at the four new screenshots.

## Completion Checklist

- [x] Implementation done
- [x] Tests pass
- [ ] Review done (`Reviewer: T189`)
- [ ] KANBAN updated
