# TASK_GUIDE — T063: Retire the Python app; Rust is the only app
**Date**: 2026-11-27
**Complexity Level**: C3
**Risk Level**: High
**Priority**: P3
**Assigned agent**: common-infrastructure
**Agent guide**: `agents/common-infrastructure.md`

> Read relevant files from `docs/legacy/` before making any code changes. (This repo has no `docs/legacy/`; its sources of truth are `PROJECT_SPEC.md`, `rust/PROJECT_SPEC.md`, `PRD.md` and `rust/docs/`.)

---

## Mandatory Startup (Do Not Skip)
1. Read `PROJECT_SPEC.md`, `rust/PROJECT_SPEC.md`, `rust/docs/PYTHON_RETIREMENT_PLAN.md`, `rust/docs/CUTOVER.md`
2. Read this file completely, then `agents/common-infrastructure.md`
3. Read `rust/parity/README.md` (leak gate) and `skills/verify/SKILL.md`
- Never run the real `claude`. Never write under `~/.easy-personal`, `~/.claude*`, `~/.local`, `~/.config`. Never run an `#[ignore]` test.

---

## Requirement (Pillar 1 — Adapt the requirement)
**Original request** (owner, 2026-11-13): "plan to remove the python in the app, let Rust do that. For the repo's config, keep." Go-ahead 2026-11-27: "Yes, retire Python".

**Restated intent** (Supervisor's interpretation):
> 1. The Python app is removed: `src/easy_personal/`, its tests under `tests/`, `pyproject.toml`, `uv.lock`.
> 2. Everything that stays keeps working without it: the Rust build and tests, the leak gate, the web build, the .deb, the verify recipe, the site and its tests, the kit.
> 3. The owner's connector entries are re-pointed at the Rust launcher before the Python install stops being usable (an operator step on this machine, after the merge).
> 4. One branch, reversible by reverting its merge.

**Out of scope**: macOS and Windows; a Rust migration for stores older than schema v11; rewriting historical docs (`docs/release/*`, parity reports, task files); new features.

**Requirement Refs**: `PRD.md` NFR-007; `rust/docs/PYTHON_RETIREMENT_PLAN.md` T063

### Requirement Fidelity Gate
- [x] Restated intent confirmed: auto (Supervisor), 2026-11-27, session tag `[admin]`; scope item go-ahead: owner, 2026-11-27 (AskUserQuestion "Yes, retire Python")
- [x] Every Acceptance Criterion traces to the Requirement

---

## Dependencies & Reachability
**Depends on**: None
**Dependency notes**: T062 (the cutover, on the Rust board `rust/PROJECT_KANBAN.md`) is done; the week of use ended about 2026-11-22
**Entry point**: Standalone — N/A (a removal; every entry point of the Rust app stays)

## Acceptance Criteria
| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | `prices.yaml` and `rules.yaml` live inside `rust/` (byte-identical), `core/src/prices.rs` and `rules.rs` include them from there; the workspace builds with `src/` absent | intent 2 |
| 2 | The three Rust tests that compare with Python files (`connectors_parity.rs` two, `schedule_cli.rs` one) are removed or compare with the Rust copies; tests that read `tests/fixtures/claude_code` still pass; `cargo test --workspace` passes with `src/` absent; `cutover_doc.rs` passes (CUTOVER keeps what it pins, or the test and the doc change together) | intent 2 |
| 3 | The leak gate runs without the app: `Fake`/`Handler`/`srv` move out of `gen_context.py` into a module with no `easy_personal` import; a pinned `rust/parity/requirements.txt` builds its venv; proved with a **fresh** venv in a checkout where `src/` is absent (the old venv has an editable `.pth` to the main checkout's `src`, which can pass falsely): 0 hits | intent 2 |
| 4 | Parity generators and `run_parity.py` that need the app are deleted (goldens, stores and fixtures stay and their Rust tests pass); `parity/README.md` says the goldens are frozen | intent 2 |
| 5 | The web build writes outside `src/` (`web/dist`); `vite.config.js`, `scripts/check_static.py` (wheel code removed), `.gitignore`, `rust/packaging/build-deb.sh`, `rust/scripts/smoke_real.sh`, `rust/docs/CUTOVER.md` agree; `npm run build && python3 scripts/check_static.py` ok and `src/` is not recreated; the .deb builds and `rust/packaging/test_deb.sh` passes | intent 2 |
| 6 | `tests/`: keep `fixtures/claude_code`, `fixtures/leak`, `fixtures_check`, `leak/canaries.py`, `leak/__init__.py`, `fakes/jobs_fakes.py`, `fakes/mcp_server.py`, `test_icons.py`, `test_kit_local_edits.py`, `test_site_*.py`, `test_web_toolchain.py`, `conftest.py` (trimmed); delete the app tests; the kept tests run with a documented command without `pyproject.toml` and pass | intent 1, 2 |
| 7 | `skills/verify/SKILL.md` builds and drives the Rust app only; the hook's verdict line shape is unchanged | intent 2 |
| 8 | `README.md`, `rust/README.md`, `RUNBOOK.md`, `site/index.html` give no Python install or `uv` step for the app; the site version pill and its test read the version from `rust/Cargo.toml`; `PRD.md` NFR-007 and `PROJECT_SPEC.md` say Rust | intent 1, 2 |
| 9 | Product strings that tell the user to run the Python app or `uv tool install` are changed to the Rust command, with their pinning tests and goldens updated by hand | intent 2 |
| 10 | `git grep -n 'src/easy_personal'` outside `tasks/`, `memory/`, `docs/`, `BRAINSTORMING_LOG*`, frozen reports and code comments returns nothing that is read at build or run time | intent 1 |
| 11 | Operator step after merge (not in the branch): back up the Claude settings files, re-point every connector entry from `~/.local/bin/easy-personal-launch` to the Rust launcher, and `easy-personal-rs doctor` shows each connector ok; nothing is removed from the owner's machine | intent 3 |

## Evaluation & Acceptance
### Success Criteria
- A fresh clone of the branch builds, tests and packages with no Python app present.
- The leak gate scans at least as many surfaces as on `main`.

### Verification Command
```bash
cd rust && cargo test --workspace --no-fail-fast && cd ../web && npm ci && npm test && npm run build && cd .. && python3 scripts/check_static.py && test ! -e src/easy_personal && test ! -e pyproject.toml
```

### Evidence (filled by reviewer at Stage 4/5)
> In `tasks/TASK_REVIEW_T063.md`.

## Demonstration
BEFORE: `git ls-files src tests pyproject.toml uv.lock | wc -l` on `main`, and the leak gate's last line. AFTER: the same count, the leak gate's last line from a fresh venv, and `ls rust/target/deb`.

## Approach
**Pattern reference**: `rust/docs/PYTHON_RETIREMENT_PLAN.md`
Order, one commit each so a step can be checked alone: (1) move the two YAML files and the leak-gate helpers; (2) move the web output; (3) rewrite the verify recipe; (4) delete the app, its tests and the dead generators; (5) docs, site and product strings.
**Vital slice**: AC 1-7 (nothing builds or verifies without them).
**Cut list**: rewriting Rust header comments that cite old Python paths; a v10 migration.

## Edge Case Checklist
- `check_static.py --write-stamp` must not recreate `src/`
- A worktree using the main checkout's venv passes the leak gate falsely
- Stores older than v11: the error text must not tell the user to run a program that is gone
- `emptyOutDir: true` on the new output path must not wipe anything else

## Files to Change (Predicted)
| File | Change |
|------|--------|
| `rust/crates/core/src/{prices,rules}.rs`, `rust/crates/core/` data files | new homes of the YAML |
| `rust/parity/**`, `rust/crates/**/tests/**` | leak gate, removed and repointed tests |
| `web/vite.config.js`, `web/package.json`, `scripts/check_static.py`, `.gitignore`, `rust/packaging/build-deb.sh`, `rust/scripts/smoke_real.sh` | output path |
| `skills/verify/SKILL.md` | Rust recipe |
| `README.md`, `rust/README.md`, `RUNBOOK.md`, `rust/docs/CUTOVER.md`, `site/index.html`, `PRD.md`, `PROJECT_SPEC.md` | docs |
| `src/easy_personal/**`, app tests, `pyproject.toml`, `uv.lock` | deleted |

## Files Must NOT Touch
| File | Reason |
|------|--------|
| `.claude/hooks/**`, `AGENTS.md`, `CLAUDE.md`, `agents/`, `templates/`, `skills/` other than verify | the kit stays; several have uncommitted edits in the main checkout |
| `rust/parity/golden*/**` except strings of AC 9 | frozen oracle |

## Test Plan
The Verification Command; the leak gate from a fresh venv; clippy (both feature sets) and fmt; the .deb build and its test; the kept pytest files.

## Completion Checklist
- [ ] Implementation done
- [ ] Lint passes
- [ ] Tests pass
- [ ] Smoke test confirmed
- [ ] Operator step done (AC 11)
- [ ] TASK_GUIDE marked complete

## Questions Log
- 2026-11-27 Go-ahead → owner: "Yes, retire Python" (AskUserQuestion)
- 2026-11-28 DEBATE the kit test that fails on `main` (AC 6) → merge with AC 6 recorded as not met, T140, owner's yes before the merge (Advocate 1: that, owner agrees first; Advocate 2: that, owner yes before the merge; Advocate 3: that, owner accepts it) ⚠ decided for you — please review
