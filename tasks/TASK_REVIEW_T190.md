# TASK_REVIEW — T190: Read Claude Code's `call-started` records (metadata type)

Reviewer: T190 (fresh context). Reviewed commit `6c61618c` against `bbfada10`. Verdict: **PASS** (no P0/P1/P2; two P3 notes).

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `rust/crates/core/tests/ingest_parse_record.rs` `call_started_is_metadata_and_unknown_type_abstains` (AC1, AC3); `tests/sources/test_claude_code.py` `test_call_started_is_metadata_and_unknown_type_still_abstains` (AC2, AC3); fixture row `rust/parity/ingest/fixtures/synthetic/types/all.jsonl:20` + golden S06 (parity, AC1/2). |
| Verification command run | ☑ pass | `cargo test --manifest-path rust/Cargo.toml -p easy-personal-core` (own `CARGO_TARGET_DIR`): every `test result` line `ok`, 0 failed, exit 0; `test call_started_is_metadata_and_unknown_type_abstains ... ok`. `uv run pytest -q tests -k "claude_code or parity or abstain"`: `113 passed, 1761 deselected`. (Run directly, not via `agent_ws.py`, because the owner asked for an own on-disk target folder.) |
| Negative cases hold | ☑ pass | Red run on baseline source: checkout of `bbfada10` with the new Python test copied in: `FAILED tests/sources/test_claude_code.py::test_call_started_is_metadata_and_unknown_type_still_abstains` (`Extra items in the right set: 'call-started'`). Unknown type `made-up-type` abstains in both tests (green on HEAD). Rust red run not built separately: the test's first assert is `!e.abstained`, which can only pass with the list entry. |
| verify | ☐ N/A | Left for the auto verify hook (no `/verify` run by the reviewer). |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass | Reviewed all 14 changed files; grepped `bridge-session`/`api-request-shape` for pin tests and other lists: `src/easy_personal/core/migrations/m0009_metadata_abstained.py:36` holds a frozen 19-name copy on purpose (not touched, guide forbids migrations); `tests/core/test_migrations.py:293` pins that frozen list as a subset; `tests/sources/test_claude_code.py:173` lists the 2.1.316 types only. No stale pin found. |
| Full smoke suite still green (no regression) | ☑ pass | Rust core crate: all green (above). Python `uv run pytest tests` with the 2 known-bad tests deselected: `-x` run ended with no failure output. The 2 deselected tests fail identically on `bbfada10` (see Finding table): `FAILED tests/leak/test_leak_suite.py::test_easy_memory_layer_really_ran_and_kept_note_text_out`, `FAILED tests/test_kit_local_edits.py::test_stage4_always_runs_the_easy_verifier_score`, `2 failed` in a clean detached checkout of `bbfada10` in the reviewer's scratch folder. They are pre-existing, not caused by T190. |
| **Companion score (easy-verifier)** | ☑ N/A | Not run by the reviewer; the merge gate blocks on a fail only. |
| **UI rows** | ☑ N/A | No UI change. |

## Acceptance Criteria trace

| # | Result | Evidence |
|---|--------|----------|
| 1 Rust: metadata event, not abstained, only type/version/time/session | pass | `rust/crates/core/src/ingest/claude_code.rs:44-45` entry, array length 19 -> 20 (`:24`). Test (`ingest_parse_record.rs:300-314`) asserts `abstained == false`, `record_type`, `session_id`, `ts_utc`, and that version, project_path, message_id, signals, tool_names, model are empty. The input line carries `"uuid":"u1"`; `Event` has no uuid field and the existing compile-level guard in the same file (`Event` destructuring, "criterion 10: privacy") forces a review of any new field. |
| 2 Python same | pass | `src/easy_personal/sources/claude_code.py:49-50`. Test stores a line with `uuid: u1`, then asserts the non-null columns of the row are a subset of `{record_type, session_id, ts_utc, version}` and `"u1" not in conn.iterdump()` (no uuid anywhere in the store). |
| 3 Unknown type still abstained | pass | `made-up-type` abstained in both tests; existing `test_unknown_type_beside_2_1_316_types_still_abstained` still green. |
| 4 No regression | pass | See Evidence. |

## Parity and golden diff (done by a script that loads both versions of each golden and compares them)

- Rust list and Python list and `rust/parity/make_fixtures_ingest.py:37-42` carry the same 20 names, in the same order (gen_ingest.py checks this).
- `S06_cold_synthetic.json`: `new_events` and `row_counts.events` 147 -> 148; one new events row: `abstained 0, record_type call-started, session_id, ts_utc 2026-01-10T10:00:19.000000Z, version 2.1.400, entrypoint cli`, every other column null (no project_path, branch, tokens, message id). The remaining diff entries are the later rows moving down one position, with `byte_offset` values shifted by the new line (+134 bytes) and the last source_files row `byte_offset 4132 -> 4266`. Nothing else changed.
- `S06b`, `S06c`, `S06d`, `S11`: after replacing `line \d+` with `line N` in every string, the old and new golden are equal (`equal after normalising 'line N': True` for all four). So only traceback line numbers changed.
- `writer_parity.rs:379` pin 147 -> 148 matches the golden. `manifest.json` hashes updated for the 5 changed goldens and the fixture dir. S06a not regenerated (no change expected; consistent with the report).
- The fixture insert shifted timestamps of the 6 later lines in `all.jsonl` by one second each, so the golden rows for those lines show new `ts_utc` values; this is mechanical and consistent with `cases.json` (offsets +134 and a new "metadata type call-started" case).

## Findings

| Sev | Finding | Where |
|-----|---------|-------|
| P3-1 | Traceback goldens S06b/c/d/S11 carried stale `cli.py` line numbers already on `bbfada10` (`cli.py` 386/167 in the golden vs 405/173 in the regenerated one; `cli.py` is not in this diff, it changed in HUN-244). So the regeneration also repaired drift unrelated to T190, along with the `claude_code.py` 303 -> 305 shift that T190 caused. Harmless (stderr is tokenised for display and not compared as a pass/fail oracle in the tests that ran), but the commit message/guide do not say so. | `rust/parity/ingest/golden/S06b*.json`, `S06c*.json`, `S06d*.json`, `S11*.json` |
| P3-2 | Cut-list consequence for the owner: rows already stored stay `abstained = 1` (no migration, per guide). `records_unreadable` will keep firing on those 1,503 rows until they age out of the 7-day window, up to 7 days after install; the warning clears itself, so "numbers can be trusted again" holds only after that wait. Also the stored `call-started` rows will not be reclassified by a later `m0009`-style frozen list unless a migration is written. The guide records this as cut, so it is not a defect. | `tasks/TASK_GUIDE_T190.md` Out of scope / Cut list |

No P0, P1 or P2 findings. No `Outside the list:` lines in the commit (checked `git log bbfada10..HEAD`: a single commit touching only the predicted files plus the parity fixtures/goldens/generator that the guide's edge-case checklist names; no migration, `alerts.rs`, `tray.rs` or `web/` touched).

## Demonstration

> The change is parser code, so BEFORE is the baseline behaviour.

**BEFORE** (`bbfada10`, new Python test copied in): `FAILED tests/sources/test_claude_code.py::test_call_started_is_metadata_and_unknown_type_still_abstains` — `Extra items in the right set: 'call-started'`.

**AFTER** (`6c61618c`): same test passes; `113 passed, 1761 deselected` for the guide's pytest filter; Rust `call_started_is_metadata_and_unknown_type_abstains ... ok`.

**DELTA**: a `call-started` transcript line is read as a metadata line (type, version, time, session only) and no longer counts toward `records_unreadable`; unknown types still abstain.

**WITNESS**: reviewer T190, 2026-12-20, fresh context, from the repo only.
