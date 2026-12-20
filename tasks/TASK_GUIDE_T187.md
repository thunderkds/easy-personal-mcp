# TASK_GUIDE — T187: Brain tab parity 4 — chat UX (follow-ups, thinking line, one timeline by time)
**Date**: 2026-12-19
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P1 · **Model**: `claude-opus-5-5` (session model: `python3 scripts/ticket_model.py pick`; the owner may override it)
**Assigned agent**: implementer
**Agent guide**: `agents/implementer.md`

---

## Mandatory Startup (Do Not Skip)

Before writing any code:
1. Read `PROJECT_SPEC.md`
2. Read the memory slice in your spawn prompt (`<!-- memory-slice -->`). Read `memory/MEMORY.md` in full only if your work reaches a file, hook, skill or decision the slice does not cover
3. Read this file completely
4. Read `agents/implementer.md`
5. Note the **Complexity Level** above and apply the matching process from the Complexity matrix in `agents/implementer.md`
6. Read `docs/design/brain-parity/user-steps.md` (sections 0 and 4), `web/src/BrainView.jsx` (`BrainChat`, `RequestBox`, `RequestTurn`, `NeedsYou`, `Report`), `web/src/BrainChat.test.jsx`, `tasks/TASK_GUIDE_T171.md` (the chat look)
7. Reference (read only, never run): `easy-brain/brain-assistant/src/chat.rs` and `thinking.rs`

---

## Requirement (Pillar 1 — Adapt the requirement)

Owner, 2026-12-19, `[admin]`: "4. Chat UX: follow-ups on a done request, thinking indicator, one timeline by time." Rules as T184 (CLI actions, no brain chat needed, never auto-start it, user steps first, real-app screenshots before Ready for Review).

**Restated intent**:
> The Brain chat shows one timeline sorted by time (requests and their answers, questions and their answers, loop reports), a *Thinking…* line under a request the brain has taken and not answered, and a *Follow up* on a done request that sends a new request naming the earlier one.

**Out of scope**: a model run from the page; editing or deleting a request; streaming the chat's own transcript (Live does that, FR-154).

**Requirement Refs**: FR-143 (Brain page, chat look since T171), FR-148 (request box). This task amends FR-143's chat paragraph.

### Requirement Fidelity Gate (sign off BEFORE implementation)

- [x] Restated intent confirmed to match the user's request — auto (Supervisor), 2026-12-19
- [x] Domain terms align with `PROJECT_SPEC.md` glossary (request, answer, question, report)
- [x] Every Acceptance Criterion below traces to a line in the Requirement
- [x] All Requirement Refs exist in `PRD.md`

---

## Questions Log

- 2026-12-19 Q1 How does a follow-up name the earlier request, with no `--reply-to` in `easy-brain request add`? → the new request's text starts with one fixed line `Follow-up to <R-id>: "<first 120 chars of the earlier request>"`, then the owner's text; sent by today's `POST /api/brain/request` (FR-148). DECIDED: owner, 2026-12-20, at pickup ("Fixed first line"): this fixed first line, no Debate.
- 2026-12-20 Q3 The read gives a request only its sent time `at`; "since <time>" and a timeline of answers need more. → the core read passes on the times easy-brain already writes: a request's `taken_at` and `done_at`, an answered question's `answered_at` (easy-brain `src/core/requests.rs:274,301`, `questions.rs:399`), each a time or null (null also when missing or bad: an older easy-brain still reads). No new file is read. FACT (Supervisor, 2026-12-20). Outside the list: `rust/crates/core/src/brain.rs`, `rust/crates/app/src/api_tests.rs` (two pin tests repointed with the new fields).
- 2026-12-19 Q2 What is "thinking"? → a request whose file says taken and not answered; the line says since when (the request's taken time) and never shows a fake timer. RULE: `user-steps.md` section 4 step 3.

---

## Dependencies & Reachability

**Depends on**: T186 — the owner's order ("work them in order")

**Entry point**: `BrainChat` in `web/src/BrainView.jsx` (*Follow up* button, `Thinking…` line)

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to requirement |
|---|----------------------|-----------------------|
| 1 | The chat lists requests, their answers, open and answered questions, and the last loop report (`loop.json` `last` and the checkpoint report) in one list sorted by their times, oldest at the top; items with no time go last with "time not known". | "one timeline by time" |
| 2 | A request taken and not answered shows a *Thinking…* line with "since <time>"; it goes when the answer comes (next read). With no brain chat running it says "waits for the brain chat" instead. | "thinking indicator"; "work with NO brain chat running" |
| 3 | A done request has *Follow up*: it opens the request box with the earlier request quoted; sending makes one new request per Q1 through `POST /api/brain/request`; the new request shows in the timeline. | "follow-ups on a done request" |
| 4 | No code path runs `chat --detach`. | "Never auto-start the brain chat" |

---

## Evaluation & Acceptance (How we know the agent worked correctly)

### Success Criteria (observable, pass/fail)

| # | Given (input/state) | Expect (output/behavior) | How it's checked |
|---|---------------------|--------------------------|------------------|
| 1 | requests, questions and a report with mixed times | one list in time order | vitest |
| 2 | a taken, unanswered request; then answered | Thinking line; then the answer | vitest |
| 3 | Follow up on a done request | the POST body text starts with the follow-up line | vitest (fetch log) |
| 4 | real app, temp `HOME` with a copy of `~/.easy-brain`, fake `easy-brain` | one screenshot per step of `user-steps.md` section 4, at 375 and 1280 | real run, `docs/design/brain-parity/shots/T187-*.png` |

### Verification Command (exact, runnable)

```bash
cd web && npx vitest run src/BrainView.test.jsx src/BrainChat.test.jsx && npm run build
```

### Evidence (filled by reviewer at Stage 4/5)

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T187.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T187.md`.

---

## UI / Design Acceptance Criteria

### 1. Visual Regression

| Screen / Component | Verification method | Expected result |
|-------------------|---------------------|-----------------|
| Brain chat | LLM vision on real-run screenshots (`ux-evaluate`) | T171's chat look kept; one list |

### 2. Design-System Compliance

| Criterion | Verification method | Expected result |
|-----------|---------------------|-----------------|
| Colors match design tokens | CSS audit of the diff | existing variables only |
| Typography matches spec | visual | T171 bubble classes |
| Spacing / layout matches spec | visual | times right-aligned in each item |

### 3. Layout / Responsiveness

| Viewport | Verification method | Expected result |
|----------|---------------------|-----------------|
| Mobile (320–480px) | real-run screenshot at 375 | no horizontal scroll; Send visible |
| Tablet (768px) | N/A — 375 and 1280 cover the two layouts | — |
| Desktop (1024px+) | real-run screenshot at 1280 | chat column as T171 |

### 4. UX Acceptance Criteria

| User story | User goal | Flow / state | Pass condition (observable) |
|------------|-----------|--------------|-----------------------------|
| "follow-ups on a done request" | ask more about an answer | Follow up → type → Send | the new request shows, naming the earlier one |
| "thinking indicator" | know the brain works on it | taken request | "Thinking… since <time>" shows |
| "one timeline by time" | read what happened in order | mixed items | items sorted by time, each with its time |
| "work with NO brain chat running" | use the chat with no chat | `chat_runs:false` | new requests say "waits for the brain chat" |

---

## Approach

**Pattern reference**: `web/src/BrainView.jsx` `BrainChat` / `RequestTurn` (T171).

**Vital slice**: the one sorted timeline and the Thinking line.
**Cut list**: threading follow-ups visually under their parent.

---

## Edge Case Checklist

- [ ] Two items with the same time: stable order (requests before their answer).
- [ ] An answer whose request file is gone: shown alone with its time.
- [ ] Pin-test pre-flight: the `Pre-existing pin tests` row below is filled before work starts
- [ ] Stale references: FR-143 chat paragraph, README Brain section

---

## Files to Change (Predicted)

| File | Change |
|------|--------|
| `web/src/BrainView.jsx`, `web/src/brain.css` | timeline, Thinking line, Follow up |
| `web/src/BrainView.test.jsx`, `web/src/BrainChat.test.jsx` | tests |
| `PRD.md` | FR-143 chat paragraph |
| Pre-existing pin tests | grep `BrainChat.test.jsx` for the order of turns; repoint, never delete |

## Files Must NOT Touch

| File | Reason |
|------|--------|
| `~/.easy-brain/**`, the easy-brain repo | the app writes no file of easy-brain |
| `.claude/hooks/**`, `.claude/settings.json` | kit files |

---

## Test Plan

Vitest for AC 1–4; real run as T184.

---

## Completion Checklist

- [ ] Implementation done
- [ ] Self-review: `Skill({ skill: "code-review" })` run
- [ ] Security review: `Skill({ skill: "security-review" })` run (if Medium/High risk)
- [ ] Lint passes
- [ ] Tests written AND pass — output pasted into `tasks/TASK_REVIEW_T187.md`'s Evidence table (Hard-Stop Gate 5)
- [ ] `Skill({ skill: "verify" })` run — feature confirmed working in running app
- [ ] `memory/MEMORY.md` updated (if new patterns or feedback learned)
- [ ] Supervisor notified: task ready for Stage 4 review
