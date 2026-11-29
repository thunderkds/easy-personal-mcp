# TASK_GUIDE — T141: Hold a `Stop` hook only for a marked or attended session
**Date**: 2026-11-29
**Complexity Level**: C2
**Risk Level**: High
**Priority**: P1
**Assigned agent**: Supervisor
**Agent guide**: `agents/backend.md`

> Read relevant files from `docs/legacy/` before making any code changes. (This repo has no `docs/legacy/`; its sources of truth are `PROJECT_SPEC.md`, `rust/PROJECT_SPEC.md`, `PRD.md` and `docs/ddr/`.)

## Mandatory Startup (Do Not Skip)
1. `PRD.md` FR-121, FR-122, FR-125, questions 42 and 49
2. `tasks/TASK_REVIEW_T141.md` (cause, options, Debate)
3. `rust/crates/app/src/answer_bridge.rs` (`HoldRule`, `add_hold`, `watch`), `web/src/Composer.jsx`, `web/src/ReplyBox.jsx`

## Requirement (Pillar 1 — Adapt the requirement)
Owner 2026-11-29: "the stop hoook from you, make the session in another run to wait for longtime, let check if we can improve that, [admin]". Then, to the two options: "A" (hold only a marked session, or one whose panel is open in a visible, focused app window).

**Restated intent**:
> A terminal turn end waits for the app only when the owner marked the session *Reply from the app*, or is attending it: its panel is open in a visible, focused page. Every other turn end returns at once.

**Out of scope**: the 10 min cap for a marked session; reply from the *your turn* popup after the turn ended; an "I'm away" switch; the hook entry in the settings file; the answer bridge for questions and permission prompts (FR-114); the queue (FR-125).

**Requirement Refs**: FR-121 (hold rule), FR-122 (reply box, watch call, mark toggle)

### Requirement Fidelity Gate (sign off BEFORE implementation)
- [x] Restated intent confirmed to match the user's request — auto (Supervisor), the owner's "A"
- [x] Domain terms align with `PROJECT_SPEC.md` glossary
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] All Requirement Refs exist in `PRD.md` and are covered

## Dependencies & Reachability
**Depends on**: None (T111, T112 are Done)
**Entry point**: `/api/reply/watch`

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | A `Stop` of an unmarked session with no watch call in the last 60 s is handed back at once with no output, with a live stream open, and without the 1 s listing grace | "every other turn end returns at once" |
| 2 | A watch call made before the `Stop` (60 s or less) makes the session held; the hold ends 60 s after the last watch call, never past 10 min | "attending it" |
| 3 | A marked session is held up to 10 min with no watch call; unmarking an unattended hold ends it | "marked" |
| 4 | Watch records are in memory, expire, are bounded (64 sessions) and are dropped at app exit | "attending it" |
| 5 | The page sends the watch call for the open panel of a bridge-enabled terminal session, held or not, only while the page is visible and focused: at once when it becomes so, then every 20 s; it stops when hidden, blurred or closed | "panel is open in a visible, focused app window" |
| 6 | The *Reply from the app* toggle shows for every bridge-enabled terminal session with no waiting prompt, *your turn* included | "marked" (the owner must be able to mark an idle session) |
| 7 | Unchanged: reply, release, Esc, app exit, the 2 s end after the last stream, queued text, the answer bridge | "Out of scope" |

## Approach
`HoldRule` loses `base`. The bridge keeps one keep-until time per watched session (`Held`), replacing `Hold.watched`; `add_hold` returns early unless the session is marked or that time is in the future. The watch interval moves from `ReplyBox` to a hook used by `Composer`.

## Files to change (predicted)
| File | Change |
|------|--------|
| `rust/crates/app/src/answer_bridge.rs` | hold rule, watch record, tests |
| `rust/crates/app/tests/answer_bridge.rs` | route tests: watch or mark before a hold |
| `web/src/Composer.jsx`, `web/src/ReplyBox.jsx` | attending watch call, mark toggle, idle text |
| `web/src/ReplyBox.test.jsx` | tests |
| `rust/README.md`, `PRD.md` | rule text |

## Files must NOT touch
| File | Reason |
|------|--------|
| any real `~/.claude*` file, `.claude/settings.json` | DDR-0001; kernel-owned |
| `src/easy_personal/**` | being removed by T063 |
| `rust/crates/app/src/hooks_cmd.rs` | the installed entry stays |

## Evaluation & Acceptance
### Success Criteria
| # | Given | Expect | How it's checked |
|---|-------|--------|------------------|
| 1 | stream open, unmarked, unwatched `Stop` | empty stdout at once | automated test |
| 2 | watch, then `Stop` | `pending_reply` in the snapshot | automated test |
| 3 | panel open, page blurred or hidden | no watch call | automated test |

### Verification Command
```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo clippy -p easy-personal-rs --features window --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py) && (cd web && npm test)
```

## UI / Design Acceptance Criteria

### 4. UX Acceptance Criteria
| Story / state | Pass condition |
|---|---|
| US-043, idle bridged terminal session, no hold | the panel shows the toggle *Reply from the app* with the text that names it, at 375 px and 1280 px |
| US-043, *your turn* with a hold | reply box and toggle both shown, no overflow at 375 px |

## Completion checklist
- [ ] Implementation done
- [ ] Lint passes
- [ ] Tests pass
- [ ] Smoke test confirmed
- [ ] `docs/` updated (README)
- [ ] `memory/` updated (Supervisor)
- [ ] TASK_GUIDE marked complete

## Questions Log
- 2026-11-29 DEBATE `Stop` hold rule → unsettled (Advocate 1: A; Advocate 2: A; Advocate 3: B); the owner chose A ("A", 2026-11-29)
