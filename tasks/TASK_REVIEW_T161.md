# TASK_REVIEW — T161: Live chat 7 — In the brain chat, Claude's answers to automatic messages fold into the grey line too

> **Safety rule for every run of this task, also `/verify`**: open no real conversation and never run the installed `easy-brain`.
> Start the app only with a temp `HOME`, a temp `EASY_PERSONAL_HOME`, an empty folder as `EASY_PERSONAL_AGENT_ROOT`, a fake
> `easy-brain` and `PATH=/usr/bin:/bin`, on made-up data. Leave the owner's running app and its port alone. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T161.md`. "Auto decisions", "Supervisor's real run" and "Demonstration" are by the Supervisor (who
> wrote the code); the rest is filled by the reviewer (fresh context).

---

## Auto decisions

Mode: auto
1. The steps of an automatic turn fold with its texts, and the line counts both ("2 automatic updates · 1 answer · 3 steps") — RULE: `tasks/TASK_GUIDE_T161.md § Acceptance Criteria` (2)
2. A call with no result folds as a step when the session does not work; it stays in view only while it runs — FACT: `web/src/steps.js:50 "\`running\` only while the session works"`
3. Opened, a turn draws its automatic messages as plain text (no nested "1 automatic update" lines) and its finished steps in a row as one T152 line — RULE: `tasks/TASK_GUIDE_T161.md § Acceptance Criteria` (7)
4. A turn's open state is kept by the `k` of its automatic messages only, so opening a turn never opens the step lines inside it — RULE: `tasks/TASK_GUIDE_T161.md § Approach` (`useOpened` keys by the members' own `k`)
5. The grey line's words wrap at 375 px (`.turn-autos .turn-words` as `.turn-group .turn-words`): before, "24 automatic updates · 24 answers · 36 steps" ran under its arrow — RULE: `tasks/TASK_GUIDE_T161.md § Acceptance Criteria` (10)
6. The screenshots use a fake server with the built page; the run on the real server is the auto verify run — RULE: `tasks/TASK_GUIDE_T161.md § Evaluation & Acceptance` (Success Criterion 8)
Checks: tests `npm test` in `web` on the tree of `edd56ef6` — 2220 passed, 58 files; `npm run build` — built; `python3 scripts/check_static.py` — `check_static: ok`; red run of the 3 test files against `main`'s `web/` (`720f8bed`) — 14 failed, 133 passed; ux-evaluate by the Supervisor — pass (below); reviews — pending (`Reviewer: T161`)
Memory: pending (after the auto verify pass)
Not done: merge (admin: after the auto verify pass); auto verify: not started; push (told not to)

## Supervisor's real run (2026-12-05, built page of `edd56ef6`)

Driver: `/tmp/claude-1000/s/036061655149/scratchpad/ux161/fake.mjs` (a fake server: the built page of this branch, made-up Live
snapshots and a made-up brain chat of 13 automatic turns, 2 typed messages; `after` answers no new entries) and `drive.mjs` (headless
Chrome over its debug port). Not the Rust server. Nothing real was read or sent. Pictures in `out/` beside the driver, each opened with Read.

| # | Check | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|
| 1 | AC 2, 3, 4: closed lines, typed turns and the newest answer | 375 / 1280 | pass | `brain-closed-375.png`, `brain-closed-1280.png` | "24 automatic updates · 24 answers · 36 steps", the two typed bubbles and their answers, then "2 automatic updates · 1 answer · 3 steps" and the newest answer "Made-up: noted the report of helper 13." under it |
| 2 | AC 7: open the last line | 375 / 1280 | pass | `brain-open-375.png`, `brain-open-1280.png` | the tick and the report as plain indented text, "Made-up: tick 13 …" as Claude's text, "Read 2 files, ran 1 command" as one step line, arrow turned |
| 3 | AC 8: open state and focus through a 2 s refresh | 375 / 1280 | pass | (measured) | `aria-expanded` `true` before and after, `document.activeElement` the line's button |
| 4 | AC 1: another session | 375 / 1280 | pass | `plain-closed-375.png`, `plain-closed-1280.png` | the same entries draw as on `main`: "1 automatic update" lines, Claude's texts and "Read 2 files, ran 1 command" in view |
| 5 | AC 10: fit | 375 / 1280 | pass | `brain-closed-375.png` | the line wraps to two lines beside its arrow; no sideways scroll of the page or the log; 44 px high at 375, 32 px at 1280; 16 px words |
| B-a | one primary action | 375 / 1280 | pass | `brain-closed-*.png` | the box and Send stay the screen's action, in view; the change adds no action |
| B-b | hierarchy | 375 / 1280 | pass | `brain-closed-*.png` | bubbles, Claude's text, then the quieter grey lines |
| B-c | spacing | 375 / 1280 | pass | `brain-open-1280.png` | open members on the same indent and border as T152 / T156 |
| B-d | touch targets | 375 | pass | `brain-closed-375.png` | measured 351 x 44 px |
| B-e | readable text | 375 / 1280 | pass | all | computed 16 px; muted colour as T156 |
| B-f | states | 375 / 1280 | pass | `brain-closed-*`, `brain-open-*` | closed and open; loading and error unchanged |
| B-g | feedback | 375 / 1280 | pass | `brain-open-*.png` | the arrow turns and the turn's entries show |
| B-h | phone layout | 375 | pass | `brain-closed-375.png` | the long line wraps, nothing clipped, no sideways scroll |
| B-i | one visual language | 375 / 1280 | pass | all | the existing fold look and tokens only |

ux-evaluate: 14 pass, 0 fail, 0 not checked, 0 not checkable. Overall: pass. Page exceptions: none.

---

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☐ pass / ☐ fail | |
| Verification command run | ☐ pass / ☐ fail | |
| Negative cases hold | ☐ pass / ☐ fail | |
| verify | ☐ pass / ☐ fail / ☐ N/A | |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☐ pass / ☐ fail | |
| Full smoke suite still green (no regression) | ☐ pass / ☐ fail | |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Visual regression (diff or verdict pasted)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☐ pass / ☐ fail / ☐ N/A | |
| **UI: Responsiveness at target viewports** | ☐ pass / ☐ fail / ☐ N/A | |

---

## Demonstration

**BEFORE** (2026-12-05T09:24:00Z, the 3 test files of `edd56ef6` run against `main`'s `web/` at `720f8bed`, in a scratch copy):

```
     × an automatic turn is one line with its answers and steps; the owner's turn after it is not folded (SC 1)
     × the newest text of the conversation stays in view under its line; the line counts the rest (SC 3)
     × a running step stays in view while the session works; with no work it is a step of the line (SC 4)
     × a note ends the turn and is never folded (SC 5)
     × the answers of an automatic turn are in its closed line; the owner's turn after it is not (AC 2, 3)
     × opened, it shows every message, answer and step in order, drawn as today; a step opens to its input (AC 7)
     × the newest answer stays in view; when a newer one comes, it goes into its line (AC 4)
     × stays open, with its focus, through the refresh, when entries join it and after Load earlier; nothing it showed is drawn anew (AC 8)
     × the brain chat folds its answers; another session draws as before
 Test Files  3 failed (3)
      Tests  14 failed | 133 passed (147)
```

**AFTER**: the same 3 files on `edd56ef6`: all pass; `npm test` 2220 passed, 58 files.

**DELTA**: in the brain chat, Claude's answers and steps for loop ticks and helper reports sit inside the grey line, so the screen shows what the owner typed, Claude's answers to it and Claude's newest text; every line still opens.

**WITNESS**: the Supervisor's run above; the reviewer's own runs below.

---

## Independent review

(Filled by `Reviewer: T161`.)
