# TASK_GUIDE — T161: Live chat 7 — In the brain chat, Claude's answers to automatic messages fold into the grey line too
**Date**: 2026-12-05
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P1
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`

> Track: extended, because a guide exists. Risk Medium: it changes what the conversation shows and the open state of the page, on the same screen as T156 and T157.

> **Waits**: written 2026-12-05. Depends on T157 (same screen). T157, T158 and T160 run in their own windows now. Do not start before T157 is merged into `main`; the brain starts it when a slot is free.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/frontend.md`, `tasks/TASK_GUIDE_T156.md` (the kinds `auto` and `note`, *Approach*), `tasks/TASK_GUIDE_T157.md`, `web/src/steps.js` (`groupSteps`), `web/src/Transcript.jsx` (`Autos`, `useOpened`, `Transcript`), `web/src/SubAgents.jsx`, `web/src/SessionPanel.jsx` and `web/src/LiveView.jsx` (the brain chat id, FR-154). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner approved this ticket on 2026-12-04, and on 2026-12-05 said to write it now: in the brain chat only, Claude's answers to automatic messages fold into the grey line too, as T156 did for the automatic messages themselves; the newest answer stays visible; everything can be opened.

T156 left this open on purpose ("Folding Claude's answers and steps of an automatic turn (the owner has not decided it)"). Its count on the 13 real brain chat files: Claude wrote 1,760 texts after automatic messages and 256 after typed ones. So today the grey lines save little: most of the screen is still Claude answering loop ticks and helper reports.

**Restated intent**:
> In the brain chat, what Claude says and does because of an automatic message goes into that message's grey line. What the owner typed and Claude's answer to it stay as they are. Claude's newest answer is always in view. Nothing is lost: every line opens.

**Out of scope**:
- Every conversation that is not the live brain chat: other live sessions, past sessions, sub-agent logs (they stay as T156 left them)
- Which records are `auto` or `note` (T156's table, the server, `transcript.rs`)
- The message box, the title and the name "Brain chat" (T157)
- A setting to turn the fold on or off

**Requirement Refs**: FR-157 (new, to add to `PRD.md` in the ticket's first commit), FR-155, FR-152, FR-154, FR-156, FR-123, US-043, US-046.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words
- [x] Terms align with the glossary (*brain chat*, *automatic update*)
- [x] Every criterion traces to the requirement
- [x] FR-157 is in `PRD.md` (first commit of the ticket)

---

## Dependencies & Reachability

**Depends on**: T157

**Note**: T157 (Live chat 6) changed the same screen: `SessionPanel.jsx`, `LiveView.jsx` and the brain chat's name.

**Entry point**: the Live tab → *Brain chat* → its panel; `<Transcript>` in `web/src/Transcript.jsx`, drawn through `SubAgents.jsx`.

---

## Acceptance Criteria

Words used here: an **automatic turn** is a run of `auto` entries (T156) and everything after it up to the next `user`, `reply` or `note` entry. Claude's **answers** in it are its `assistant` texts and its `tool` steps.

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | Only the live brain chat (the session that `chat` of `GET /api/brain` names, FR-154) folds answers. Every other conversation, and the brain chat's sub-agent logs, draws exactly as on `main` before this ticket | "in the brain chat only" |
| 2 | In the brain chat, the answers of an automatic turn are in the turn's grey line, closed by default. The line names both counts, for example "3 automatic updates · 2 answers · 4 steps"; a count of 0 is left out | owner's words |
| 3 | A turn that starts with the owner's message (`user` or `reply`) is never folded: the owner's bubble and Claude's answer to it stay as they are | "only answers to automatic messages" |
| 4 | Claude's newest `assistant` text in the whole conversation is always in view under its line, also when it belongs to an automatic turn. When a newer one comes, the old one goes into its line | "the newest answer stays visible" |
| 5 | A step that is still running, and the "Claude is working" line, stay in view | the owner sees what is going on now |
| 6 | A `note` entry is never folded and ends an automatic turn (T156: a message whose writer is not certain stays in full view) | T156 rule |
| 7 | A click, Enter or Space opens the line. Open, it shows every message and answer in order, drawn as today: `auto` as plain text, an answer with T151's formatting, steps as T152's lines and groups, each step opens to its input and result. A sub-agent card keeps *Open log* | "everything can be opened" |
| 8 | An open line stays open through the 2 s refresh, when entries join it, and after *Load earlier*; the focus stays on its button; the page does not jump when an answer goes from "newest" into its line | no regression of T152 / T156 |
| 9 | Cuts, caps, paging, `skipped` and "shown and never stored" do not change. No change on the server | FR-123, DDR-0007 |
| 10 | The line reads well at 375 px and 1280 px (ux-evaluate) | UX |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | entries `auto, auto, assistant, tool, tool, user, assistant` with `brain` on | one line "2 automatic updates · 1 answer · 2 steps"; then the owner's bubble and its answer in view | new unit test of the grouping in `web/src/steps.test.js`, red today |
| 2 | the same entries with `brain` off | exactly today's lines | the same file; stays green |
| 3 | an automatic turn at the end whose last `assistant` text is the newest of the conversation | that text in view under the line; the line counts the rest | new test, red today |
| 4 | a running step in an automatic turn; `working` true | the step and "Claude is working" in view | new test, red today |
| 5 | `auto, note, assistant` | the `note` and the `assistant` in view | new test |
| 6 | the panel of the brain chat and of another live session (fake `/api/brain`) | folding only in the brain chat; open, refresh, *Load earlier*, focus | new cases in `web/src/LiveBrainChat.test.jsx` or `Transcript` tests, red today |
| 7 | a made-up brain chat with long runs, at 375 px and 1280 px | the line fits, nothing runs off | ux-evaluate, screenshots in `tasks/TASK_REVIEW_T161.md` |
| 8 | the real app with a temp `HOME`, a made-up brain chat and a fake `easy-brain` | the fold seen in the browser | the auto verify run |

### Verification Command

```bash
cd web && npm test && npm run build && cd .. && python3 scripts/check_static.py
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T161.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T161.md`.

---

## Approach

**Pattern reference**: `Autos` and `groupSteps` (T156, T152): a line whose members are the next items of the log when it is open, and `useOpened` that keys the open state by the members' own `k`.

1. `groupSteps(entries, { brain })` in `web/src/steps.js`: with `brain` on, an automatic turn's answers join its `auto` run as members of one line; the newest `assistant` entry of the list and running steps are never members. With `brain` off, the result is today's, byte for byte.
2. `Autos` names the counts (AC 2); `Transcript` gets a `brain` prop and hands it on.
3. `SubAgents.jsx` passes `brain` only for the main log (not a sub-agent's) of the session whose id is the brain chat id. Take that id from where T157 leaves it (`LiveView.jsx` reads it today for FR-154); do not add a second read of `GET /api/brain`.

**Vital slice**: AC 1 to 4 and 7.
**Cut list**: the same fold in past sessions of the brain chat and in other sessions (the owner said "brain chat only"); a short own summary of a folded turn ("checked the board"); a setting to turn it off.

Facts by code read on 2026-12-05 (`main` at `e92fd393`), not by a run:
- The page decides the grouping: entries already come with `kind` (`user`, `reply`, `auto`, `note`, `assistant`, `tool`, `skipped`). No server change is needed.
- `Transcript` is drawn by `SubAgents.jsx`, which `SessionPanel.jsx` and `PastSessions.jsx` both use. Only the live panel may pass `brain`.
- T157 changes `SessionPanel.jsx` and `LiveView.jsx` now, in its own window. Start from `main` after T157 is merged, or the merge will conflict.

## Edge Case Checklist

- [ ] An automatic turn with only steps and no text
- [ ] The newest `assistant` text is in a turn the owner started (nothing to keep apart)
- [ ] An open line whose newest answer moves into it at the next refresh
- [ ] An entry kind the page does not know inside an automatic turn (it is not drawn; it does not end the turn)
- [ ] A `skipped` entry inside an automatic turn
- [ ] The brain chat id changes, or `GET /api/brain` has no `chat`: no fold, no error
- [ ] Only `auto` entries and nothing else: the line is as T156's

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/steps.js` and its test | the `brain` option of `groupSteps` |
| `web/src/Transcript.jsx` | `brain` prop, `Autos` words, the newest answer in view |
| `web/src/SubAgents.jsx`, `web/src/SessionPanel.jsx` | pass `brain` for the brain chat's main log only |
| `web/src/LiveBrainChat.test.jsx` or the `Transcript` tests | panel cases |
| `web/src/app.css` | only if the longer line needs it |
| `PRD.md` | FR-157, and the line in the decisions table |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `.claude/settings*.json`, `.claude/hooks/` | Standing owner rule |
| `rust/` (`transcript.rs`, the routes) | No server change (AC 9) |
| `web/src/PastSessions.jsx` | Out of scope |

## Test Plan

Tests first, red on `main` after T157: Success Criteria 1, 3, 4, 5 and 6; Success Criterion 2 green before and after. Then `groupSteps`, then `Transcript`, then the panel. Then the Verification Command and ux-evaluate.

**Test data**: made-up text only. Copy no text from a real brain chat file into the repo.

**Safety, also for the auto verify run**: start the app only with a temp `HOME`, an empty folder as `EASY_PERSONAL_AGENT_ROOT`, a temp `EASY_PERSONAL_HOME` and a fake `easy-brain` on a `PATH` of `/usr/bin:/bin` (see T158). Never run the installed `easy-brain`. Leave the owner's running app alone. Push nothing.

## Completion Checklist

- [ ] FR-157 in `PRD.md`
- [ ] Implementation done, test first
- [ ] `code-review` and `security-review` run (Risk Medium); ux-evaluate
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T161.md` (Hard-Stop Gate 5)
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
