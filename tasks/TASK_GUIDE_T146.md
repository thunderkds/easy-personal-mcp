# TASK_GUIDE — T146: Brain page 4 — Readable report
**Date**: 2026-12-03
**Complexity Level**: C1
**Risk Level**: Low
**Priority**: P1
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`, `agents/backend.md`

> EP-1 of the Brain page plan (`~/.easy-brain/home/brain-page-plan.md`, section 6). This guide holds all that is needed from it.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `docs/ddr/0012-brain-page-files-only.md` (with its amendment), PRD FR-143 and FR-146, and `checkpoint.json` in the sibling repo's `easy-brain/docs/format.md`. Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-03, after looking at the Brain page: "The last report should be readable not the long text with messy like current", and "yes for all" to the plan (PRD question 51).

**Restated intent**:
> The owner sees at a glance what each repo did and what waits for them. Nothing of the report is lost: the whole text is one click away.

**Out of scope**:
- Buttons that answer or send (T148, T149); any write
- A change in easy-brain
- A "since" time of a waiting part: no file holds it

**Requirement Refs**: FR-146, FR-143, US-047.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words (2026-12-03, PRD question 51)
- [x] Terms align with the glossary (*loop turn*, *report*, *waiting count*)
- [x] Every criterion traces to the requirement
- [x] Refs exist in `PRD.md`

---

## Dependencies & Reachability

**Depends on**: T144 — the Brain page with its switch

**Entry point**: `Show full text`

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|----------------------|-----------|
| 1 | A report with the two characters `\n` directly before `<registered repo name>:` shows one block for each repo. A `\n` anywhere else (a regex, a path) stays as it is | FR-146 |
| 2 | In a repo's block, parts joined by `; ` show as separate lines, but the part from `waiting for the owner:` to the end of that repo's text stays whole, also when it holds a `;` | FR-146 |
| 3 | Each such part also stands in *Needs you*, with its repo, above the blocks. With none, the block says that nothing waits | FR-146 |
| 4 | No text is lost: *Show full text* shows the report exactly as the server sent it. A report of unknown shape shows as plain text | FR-146 |
| 5 | `no change` and `brain is off` as the whole report show as one plain sentence | FR-146 |
| 6 | The secret check, the 4,000-character cut with its note and text-only drawing stay. A hidden report gives no block and no item, and *Needs you* then does not say that nothing waits | FR-143, FR-146 |
| 7 | When `checkpoint.json` has `report_lines`, the page uses its entries as the lines, grouped by repo, and splits nothing. The secret check and the cut cover them too. Without the field, criteria 1 and 2 apply | FR-146 |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|-------|--------|------------------|
| 1 | repos `a`, `b`; `a: x; y\nb: waiting for the owner: p; q or r?` with a literal `\n` | block `a` with 2 lines; block `b` with 1 line; *Needs you* has that one part, whole | page test |
| 2 | `a: the pattern \d\n+ and C:\new` | one block, the text unchanged | page test |
| 3 | `report_lines` with 3 entries, 2 of one repo, one of them with `; ` and a real backslash and `n` | 2 blocks, 3 lines, nothing split | core and page test |
| 4 | no repo name in the text; also an empty report | plain text; the present "empty" sentence | page test |
| 5 | a secret only in `report_lines`, and one past character 4,000 of either field | no text and no lines in the answer, the hidden sentence | core test and `leak_rust.py` |
| 6 | `<b>x</b>` and `&amp;` in a part | drawn as those characters | page test |
| 7 | `report_lines` that is not a list of strings | `checkpoint` is `unreadable`, as for any field of another type; the other parts still show | core test |

### Verification Command

```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py) && (cd web && npm test && npm run build)
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T146.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T146.md`.

---

## UI / Design Acceptance Criteria

Existing tokens and work-view styles only; no new colour. Checked with `ux-evaluate` screenshots at 375px and 1280px, read one by one: no sideways scroll, and the rest of the page unchanged.

| User story | User goal | Flow / state | Pass condition (observable) |
|------------|-----------|--------------|-----------------------------|
| US-047 | see what waits for me | one part waits | *Needs you* stands above the report's blocks and names the repo and the whole question |
| US-047 | see that nothing waits | no part waits | one sentence that says so |
| US-047 | read the report at a glance | 3 repos | 3 named blocks with short lines, no `\n` on screen |
| US-047 | read everything | *Show full text* open | the whole text; opened and closed with the keyboard, and the control says whether it is open |
| US-047 | a hidden report | it looks like a secret | the present sentence, no block, no item |

## Approach

**Pattern reference**: `Report` in `web/src/BrainView.jsx`; `report()` in `rust/crates/core/src/brain.rs` (the check before the cut); `<details>` as used elsewhere in `web/src/`.

**Vital slice**: the blocks and *Needs you*.
**Cut list**:
- Links from a ticket ID or commit in a line
- Counting the waiting parts in the tile: it keeps `loop.json` `waiting`, easy-brain's own count

Facts checked on 2026-12-03 at `875a4fb`:
- easy-brain saves `report` with each line break as the two characters `\n` and escapes no backslash. So the split without `report_lines` is a guess. It is safe only because it needs a registered name and a `:` right after the `\n`.
- `report_lines` is optional. Its name is fixed by the sibling repo's guide T033 and is in that branch's `docs/format.md`: the non-empty lines, in order, each with its control characters escaped. That ticket may not be merged yet; this one works without it.
- `config.repos` in the answer holds at most 100 names. Only these split.
- The answer's `report` is `{text, cut, hidden}`. Add `lines`: a list of strings, or null without the field. `hidden` is one flag for both fields, so a match in either hides both.

Split in the page with small pure functions that take the text and the repo names. With `report_lines` the page groups by the registered name before the first `: `; a line with no such name goes to a block without a name.

## Edge Case Checklist

- [ ] The cut falls inside or before a waiting part: *Needs you* says that the report was cut, and never that nothing waits
- [ ] `loop.json` counts waiting parts and the report shows none (it can be older than the loop turn): never "nothing waits"; point to the full text
- [ ] One repo name is the start of another (`easy` and `easy-kit`): the whole name and its `:` decide
- [ ] `config.json` is not readable: no names, so plain text
- [ ] The first repo stands at the start of the text, with no `\n` before it
- [ ] Two lines of one repo that are not next to each other: one block
- [ ] The 30 s refresh does not close an open *Show full text*
- [ ] Pin-test pre-flight: the row below is filled before work starts
- [ ] Stale references: grep `README.md`, `rust/README.md` ("Free text, never split") and comments ("never split")

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `rust/crates/core/src/brain.rs` | `report_lines`, its check and cut |
| `web/src/BrainView.jsx`, `web/src/brain.css`, `web/src/BrainView.test.jsx` | blocks, *Needs you*, full text |
| `rust/parity/leak_rust.py`, `rust/README.md` | the new field |
| Pre-existing pin tests | `brain.rs` `the_four_files_give_the_shown_fields_and_nothing_else` and `api_tests.rs` `brain_answers_the_shown_fields_of_the_four_files_and_reads_no_store`: add `lines`. `BrainView.test.jsx` tests that pin the report as one text: repoint to the full text |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `~/.easy-brain/`, the `easy-brain` repo | Owned by easy-brain; tests use a temp home |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Kit-managed; standing owner rule |
| `schema_v11.sql`, the MCP tool list | Nothing is stored; no new tool |
| `rust/crates/core/src/secret.rs` | The check itself does not change |

## Test Plan

Core and page tests first, red before the code. Then the app from this branch on a server with a temp `HOME` and `PATH=/usr/bin:/bin`, with a real-looking report in its `.easy-brain/`, at both widths. Never run the real `easy-brain`.

## Completion Checklist

- [ ] Implementation done, test first
- [ ] `code-review` run; `security-review` optional (Low risk)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T146.md` (Hard-Stop Gate 5)
- [ ] The three UI Evidence rows are filled (Hard-Stop Gate 6)
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
