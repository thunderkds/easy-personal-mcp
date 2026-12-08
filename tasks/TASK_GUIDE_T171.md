# TASK_GUIDE — T171: Brain page as a chat — type to the brain and read its replies in the Live chat look
**Date**: 2026-12-08
**Complexity Level**: C3
**Risk Level**: Medium
**Priority**: P2
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`, `agents/backend.md`

> Track: extended — C3 (a rework of a whole page, shared chat frame). Tag: `[ticket]`.
> Risk Medium: the request and approval controls move; their safety rules must hold exactly.
> **Open decision D1 below must be answered by the owner before Stage 3.**

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/frontend.md`, `agents/backend.md`, `memory/codebase-map.md`, `docs/ddr/0012-brain-page-files-only.md`, the briefs `/home/hungnguyenhuu/.easy-brain/home/brain-page-plan.md` and `/home/hungnguyenhuu/.easy-brain/home/live-chat/` (`plan.md`, `mockup.html`, the six screenshots), `tasks/TASK_GUIDE_T151.md`–`T153.md`, `T156`, `T157`, `T161` (the chat frame and brain chat in Live), `tasks/TASK_GUIDE_T170.md`, and `web/src/BrainView.jsx`, `SessionPanel.jsx`, `Composer.jsx`, `Transcript.jsx`, `Markdown.jsx`. Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-08, via the brain: "let recheck and update for the chatbot likely". The brain: rework the Brain page into a chatbot-like screen: the owner types to the brain and sees its replies as a chat, in the same look as the Live chat screen (T151–T153 frame: bubbles, message box at the bottom). Keep the approval box rules: a click is the owner's yes for that one item only; merges still need review and verify; never a button for settings or hooks changes.

**Restated intent**:
> The Brain page's main area is a chat with the brain in the Live chat look: the owner's messages as bubbles on the right, the brain's replies as text, a message box at the bottom. Open questions show as cards in the chat with the same answer rules as today. Status (on/off, chat running, windows) moves to a compact header.

**Out of scope**: changes in easy-brain (write needs in the reply); a new store of messages; typing into a terminal other than as decided in D1.

### Open decision D1 (owner) — where the chat's messages come from

| Option | What the owner sees | Rules it keeps | Cost |
|---|---|---|---|
| **A. Requests as chat** (recommended) | own messages = requests (`easy-brain request add -`), replies = each request's `answer`; questions as cards | DDR-0012 files-only, no terminal typing; text never stored | replies come only when the brain does `request done`; no live thinking |
| B. The brain chat's own session | the real `claude` conversation of the brain chat, as in Live (T145/T156/T161), with Live's reply box | Live's rules (DDR-0007/0008), answer bridge | shows everything the chat does, also tool steps; typing goes through Live's reply bridge into the running chat |
| C. Both | A's thread, with "Open full chat" to B | as A | more UI |

The guide is finished for the chosen option before Stage 3; the criteria below hold for all three.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [ ] D1 answered by the owner

---

## UX scan findings (2026-12-08)

From the UI/UX scan of the whole app (owner request (b), 2026-12-08), assigned to this ticket because it changes the same screen. Screenshots under `/tmp/claude-1000/s/633179455875/scratchpad/uxscan/shots` (scratch, may be gone: re-shoot before fixing). Each is fixed here or marked "not reproduced" in the review file.

| ID | Screen | Width | What is wrong | Evidence (scratch) |
|---|---|---|---|---|
| UX-21 | Brain | both | One list has two names ("Needs me" at the top, "Needs you" card); the state shows twice ("On" tile and "Brain: ON" row) | `S2/brain-1280-fold.png` |
| UX-07 (Brain part) | Brain, empty | both | "easy-brain is not set up" with no install hint or link | `E/brain-375.png` |
| UX-14 (Brain part) | Brain | 1280 | "Brain: ON / Pause" and "Chat: not running" rows sit outside cards | `S2/brain-1280-fold.png` |
| UX-22 | Brain, Last 10 restarts | 1280 | The Window column breaks "demo-app/T002" over two lines while When has spare room | `S2/brain-1280-fold.png` |
| UX-25 (Brain part) | Brain read time | 1280 | "Last read 12/8/2026, 6:26:50 PM" differs from Changes' "Read at …"; use the shared helper T177 adds | `S2/brain-1280-fold.png` |

Acceptance: one name for the waiting list and one place for the on/off state in the new header; the not-set-up state names the install step; every part sits in the page's one framing; the restarts table (if kept) gives Window its room; one read-time format.

---

## Dependencies & Reachability

**Depends on**: T170

**Entry point**: the Brain tab

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | The chat uses the T151–T153 frame and components (bubbles, `Markdown.jsx` for the brain's text, message box at the bottom with Enter/Shift+Enter, full height); no second copy of them | owner |
| 2 | An answer card: one click is the yes for that one item only; the confirm step and every refusal rule of T149 stay; `owner_only` questions (settings, hooks) have no button | owner: approval rules |
| 3 | A merge question stays "after review and verify" as easy-brain words it; the page adds no shortcut | owner |
| 4 | The header holds the switch, chat Start/Stop, the Needs me count (T165) and a link to windows and last report; their rules of T144/T150 stay | intent |
| 5 | The text typed survives a refresh and an error (T170 rules) | T170 |
| 6 | 375px and 1280px: no sideways scroll, message box always visible | owner |

## Evaluation & Acceptance

### Success Criteria

> Completed after D1. At least: the existing T144–T150/T165 safety tests pass unchanged; a page test per criterion; `ux-evaluate` screenshots compared with the live-chat mock-up.

### Verification Command

```bash
(cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 parity/leak_rust.py) && (cd web && npm test && npm run build)
```

### Evidence

> Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T171.md`.

---

## Demonstration

> See `tasks/TASK_REVIEW_T171.md`.

---

## UI / Design Acceptance Criteria

| User goal | Flow / state | Pass condition (observable) |
|---|---|---|
| talk to the brain | type, Enter | my bubble on the right; the reply when it comes |
| answer a question | a question card in the chat | options, confirm, sent — as today |
| see brain state | header | on/off, chat running, Needs me count |
| nothing yet | empty chat | one line on what to type, one example |

## Approach

**Pattern reference**: the Live chat frame (T151–T153), `RequestBox`/`NeedsYou` in `BrainView.jsx`.
**Vital slice**: decided after D1.
**Cut list**: thinking, streaming, images, light mode (as in the live-chat plan).

## Edge Case Checklist

- [ ] Brain off; chat not running: the message box says what happens to a message
- [ ] A hidden (secret) question or reply
- [ ] Long replies (8,000 characters) at 375px
- [ ] Pin-test pre-flight: brain tests and chat-frame tests (`LivePanel`, `TranscriptContract`)

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/BrainView.jsx` (split into `BrainChat.jsx`), `brain.css`, tests | the chat |
| `rust/crates/app/src/brain_routes.rs`, `rust/crates/core/src/brain.rs` | only if D1 needs more of the request files (e.g. more than 20) |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `~/.easy-brain/`, the `easy-brain` repo | Owned by easy-brain |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Standing owner rule |

## Test Plan

Tests first, red. Real run with a temp `HOME`, fake easy-brain first on `PATH`, at both widths. **Never run the real `easy-brain`.** Push nothing.

## Completion Checklist

- [ ] D1 answered and the guide completed
- [ ] Implementation done, test first
- [ ] `code-review` and `security-review` run
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T171.md`
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
