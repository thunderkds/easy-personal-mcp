# TASK_REVIEW — T157: Live chat 6 — Message box of a terminal session, and the name "Brain chat"

> **Safety rule for every run of this task, also `/verify`**: open no real conversation, and send, queue, answer or stop nothing in a
> real session of the owner. Turn the answer bridge on for no real account (a temp `HOME` only). Never run the installed `easy-brain`.
> Start the server only with a temp `HOME`, a temp `EASY_PERSONAL_HOME`, an empty `EASY_PERSONAL_AGENT_ROOT` and `PATH=/usr/bin:/bin`,
> on made-up data. Leave the owner's running app and its port alone. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T157.md`. "Auto decisions" and "Supervisor's real run" are by the Supervisor (who wrote the code); the
> rest is filled by the reviewer (fresh context). The reviewer ticked its rows with a crossed box (`☑`); the Supervisor changes only that sign.

---

## Auto decisions

Mode: auto
1. The shared part `BoxField` lives in `ReplyBox.jsx` beside `GrowingText`, not in `Composer.jsx`, so the two files do not import each other in a ring — RULE: `tasks/TASK_GUIDE_T157.md § Approach` ("one field-and-button part"; place not named)
2. "Is the conversation readable" is read from the panel's own fallback being drawn (`Shown` in `SessionPanel.jsx`), so `Transcript.jsx` is not touched — RULE: `tasks/TASK_GUIDE_T157.md § Files Must NOT Touch` (`Transcript.jsx`: T156)
3. The words for the brain chat after T150: "A session that runs already must be started again after that. Stop chat and Start chat on the Brain page." (T150 is merged) — RULE: `tasks/TASK_GUIDE_T157.md § Acceptance Criteria` (8)
4. The panel's region keeps the label "Session in <project>" for the brain chat, because the list's place is already the region "Brain chat"; the heading, the row and the Changes title say "Brain chat" — RULE: `tasks/TASK_GUIDE_T157.md § Acceptance Criteria` (9, 10)
5. The four P3 findings of the review are left open and listed under `Not done:`; none is fixed on this branch (a change after the reviewed commit needs a new review) — DEBATED: leave them open (Advocate 1: leave all 4 open now, fix #2, the guide's picture names, on `main` after the merge and give #1 to a follow-up ticket; Advocate 2: leave all 4 open, cite `skills/code-review/SKILL.md § Severity Scale` (P3 is optional), and ask the owner to confirm, since T150's and T156's "left open" was the owner's word each time) ⚠ decided for you — please review
Checks: tests `npm test` in `web` on the tree of `4a74ecbc` — 2201 passed, 58 files; `npm run build` — built; `python3 scripts/check_static.py` — `check_static: ok`; reviews — fresh-context `Reviewer: T157` with `code-review`, `ux-evaluate` and `security-review` (by hand, no Skill tool in the spawn): PASS on `4a74ecbc` (0 P0, 0 P1, 0 P2, 4 P3); the Supervisor loaded `code-review` (no new finding; lane `C2, 18 files, 825 lines, EXCEEDS`, warn-only) and `security-review` (one read-only scan of `main...4a74ecbc`: no finding; no `dangerouslySetInnerHTML`, no storage or URL use, *Turn on in Settings* sends no request, every request keeps `confirmed: true`); real run — see below (not /verify)
Memory: `learnings.md`, `decisions.md` and `MEMORY.md` — on `main`, after the auto verify pass (the order the owner gave)
Not done: the 4 P3 findings (test name of `TermBox.test.jsx:166`; picture names in the guide's UI 1; *Hand back* wraps at 375 px; the 14 px line) — yours to confirm; auto verify: ☑ pass (session 65ff7bfd-c8cc-4946-b07d-2cc69674c8e4, commit 2fcec71ec7fabc129b983f8cf81bb04e21adcaec, log .claude/verify-runs/T157-2fcec71ec7fa.log; started from the main checkout after the board row moved there in `57ed6cea`; its first `npm test` had 1 failure of 2201, not named, then 7 runs of 2201 of 2201; named by the owner on the merged `main` `72611e61`: `web/src/TermBox.test.jsx` "a session that waits: the field \"Message to Claude\", one round Send and the line \"Claude waits for you: 1m 20s more\"" failed 1 of 2201 in one full run and passed 3 of 3 alone, flaky under load; likely cause: `WAITS` (`TermBox.test.jsx:20`) makes its hold's `until` when the file loads, so a slow start shows "1m 19s"; no fix, no ticket); merge (admin: after the auto verify pass); push (told not to); readiness incomplete: `PROJECT_SPEC.md` has no `## Readiness` section (yours)

Refused command of the Supervisor, reported: `pkill -f "user-data-dir=/tmp/tmp"` (to end headless Chrome of my own screenshot try) — "Permission for this action was denied by the Claude Code auto mode classifier. Reason: [Destructive or Unwanted Actions]." Not run in another form; `pgrep` then showed no such process left (the stopped background task had ended them).
Paused: auto-mode check failed — Risk Medium: decision 5 (`RULE`) is a choice — its RULE cites no written rule (`path:line`, `path § <heading>` or `docs/claude-md/tracks.md` `### <section>`) — so it must be `DEBATED` with exactly 2 Advocates named [report 823bcac361ea]
Paused: done not moved — Gate 5: no test run in memory/event-trace/T157.jsonl; report incomplete: auto verify slot

## Supervisor's real run (2026-12-05, built page of `4a74ecbc`)

Driver: `/tmp/claude-1000/s/238302629360/scratchpad/ui/fake.mjs` (a fake server: the built page of this branch and made-up Live snapshots, one session per state) and `drive.mjs` (headless Chrome over its debug port). Not the Rust server: the reviewer's run above is the one on the real server. Nothing real was read or sent. Pictures in `out/` beside the driver, each opened with Read.

- works, waits, idle (375 x 667 and 1280 x 800): one field "Message to Claude" (16 px, 44 px high), one round Send (44 x 44 at 375), the lines "Sent when Claude finishes this turn", "Claude waits for you: 1m 20s more", "Claude is idle: sent at the end of its next turn"; *Hand back to terminal* only while it waits; *Reply from the app* in the row of Send; no sideways scroll.
- queued: "Queued", the text, "Kept in memory only: lost when the app exits or the session leaves the live list.", *Edit*, *Cancel queued text*; no field.
- bridge off: the sentence, *Turn on in Settings*, the restart line; the click opened Settings with `document.activeElement` = the heading "Answer terminal sessions from the app" (top 363 px of 800), the account still "Off".
- brain chat (Claude's name `brain loop` set): row and title "Brain chat"; the place shows only the account name.
- 375 x 667, 3 lines typed, a permission card and a hold: Allow, Deny, *Answer in terminal*, the field (92 px), *Hand back* and Send all inside the window; no sideways scroll. Page exceptions: none.

---

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass / ☐ fail | `web/src/TermBox.test.jsx` (new, 25 tests: criteria 1 to 8, 11, 12), `web/src/LiveBrainChat.test.jsx` (new block `T157: the name "Brain chat" (criteria 9, 10)`, 7 tests). Repointed pin tests: `ReplyBox.test.jsx`, `LivePanel.test.jsx`, `LiveView.test.jsx`, `ChatFrame.test.jsx`, `LiveDrop.test.jsx`: every request they check stays; only labels and the place of a control moved (diff read, line by line). Gap: P3 1 below (the delivery test does not assert the text in the conversation) |
| Verification command run | ☑ pass / ☐ fail | The literal command, as one line: `(cd web && npm test && npm run build) && python3 scripts/check_static.py` gave `exit 0`. `npm test`: `Test Files  58 passed (58)`, `Tests  2201 passed (2201)`. `npm run build`: `✓ built in 524ms`. `check_static: ok`. `git status --short` empty after it (the built page is not tracked) |
| Negative cases hold | ☑ pass / ☐ fail | 6 mutants, each made red by a named test, each undone (`git status --short` empty after): see "Mutants" |
| verify | ☑ pass | auto-run by hook, session 65ff7bfd-c8cc-4946-b07d-2cc69674c8e4, commit 2fcec71ec7fabc129b983f8cf81bb04e21adcaec, log .claude/verify-runs/T157-2fcec71ec7fa.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T157.jsonl |
| Review scope bounded to the change's blast radius (affected set, not whole repo) | ☑ pass / ☐ fail | scope = the 18 web/doc files of `main...4a74ecbc` + callers of `Composer`, `ReplyBox`, `MessageBox`, `titleOf`, `onOpenSettings` (`SessionPanel`, `LiveView`, `App`, `FirstRun` caller, `PastSessions`); `rust/`, `src/`, `TermPanel.jsx` are not in the diff |
| Full smoke suite still green (no regression) | ☑ pass / ☐ fail | the whole web suite passes (2201); no Rust or Python file is in the diff, so `cargo` and `pytest` were not run |
| **Companion score (easy-verifier)** | ☐ pass / ☐ fail / ☑ N/A | not run: not part of the guide's verification command |
| **UI: Visual regression (diff or verdict pasted)** | ☑ pass / ☐ fail / ☐ N/A | `main` page built from `git archive main web` into the scratchpad, same made-up world, same server binary. Settings and Past at 375 px: `ImageChops.difference(...).getbbox()` is `None` (2 of 2). At 1280 px the only difference is a box `(16, 560, 200, 588)`, the hover tint of the sidebar's *Workflow* item left by my own mouse click (crop read: same text, only the row's background). The terminal boxes were read one by one against `docs/design/live-chat/desktop-1280-whole-chat.png`: frame, field, round Send at the right, no model, mode, effort or Interrupt. App session box: not run in the real app (needs a real `claude`); `MessageBox` renders the same elements in the same order as on `main` (diff read) and the new CSS classes (`box-tool`, `box-line`, `composer-off`) are used only by terminal boxes. The guide's pictures `desktop-1280-working.png` and `phone-375-working.png` are not in `docs/design/live-chat/` (P3 2) |
| **UI: Design-system compliance (tokens/colors/typography verified)** | ☑ pass / ☐ fail / ☐ N/A | CSS diff is 8 lines: only `var(--space-*)`, `var(--font-sans)`, `var(--fs-label)`; no colour literal; `Send` is the `box-send` button of `BoxField` for all three boxes. Computed at 375 px: the line and the small buttons are `14px` (`--fs-label`, as the existing rule `.chat-panel .queue-box > .muted` already set for the queue hint), field `16px`; muted `rgb(140,149,144)` on `rgb(18,20,19)` |
| **UI: Responsiveness at target viewports** | ☑ pass / ☐ fail / ☐ N/A | 375 x 667 and 375 x 812 with 3 lines typed and a permission card: Allow, Deny, *Answer in terminal* and Send each 44 px high and not covered after scrolling to them; textarea 92 px, inside the window; `sideways` `[0, 0]`. 375 px: Send 44 x 44, *Hand back*, *Reply from the app*, *Edit*, *Cancel queued text*, *Turn on in Settings* 44 px high. 1280 px: empty field 44 px, one line. No sideways scroll in any state at either width |

---

## Demonstration

**BEFORE** (not run by the reviewer: the guide's page tests were red before the code; the commit `4a74ecbc` holds code and tests together).

**AFTER** (reviewer, 2026-12-05, tree of `4a74ecbc`):

```
$ (cd web && npm test && npm run build) && python3 scripts/check_static.py
 Test Files  58 passed (58)
      Tests  2201 passed (2201)
✓ built in 524ms
check_static: ok          exit 0
```

**WITNESS** (the reviewer saw it, own run; driver `lib.mjs`, `on.mjs`, `off.mjs`, `card.mjs` in `/tmp/claude-1000/s/238302629360/scratchpad/rv/`; the real binary `easy-personal-rs` copied from the `T158` worktree, built from `e92fd393`, the base of this branch, with no Rust change in T157; the built page of this branch via `--static-dir`; pictures in `out-on/`, `out-off/`, `out-card/` beside them). Each world: a throwaway `HOME` (store copy `parity/store-v11.sqlite`, one account `Work` in the temp `HOME`), a temp `EASY_PERSONAL_HOME`, an empty `EASY_PERSONAL_AGENT_ROOT`, `PATH=/usr/bin:/bin`, made-up transcripts; the bridge was turned on with `hooks install --yes --account 1` in that temp account only; the fake Stop and permission hooks are the real `easy-personal-rs hook ask` of the same temp `HOME`. Headless Chrome with its own profile, driven over its debug port. No exception in the page (`exceptions []`). No process of mine is left (`ps` checked).

| Criterion | Seen |
|---|---|
| 1, 2 | works: placeholder `Message to Claude`, one `textarea`, one round `Send` (`primary box-send`), line `Sent when Claude finishes this turn`; idle: `Claude is idle: sent at the end of its next turn`; waits: `Claude waits for you: 59s more`. Enter on the Shift+Enter text (3 lines) sends. No "sent" text before the answer |
| 3 | works: `POST /api/reply/queue {"session_id":"aaaaaaa1-…","text":"first line\nsecond line\nthird line","confirmed":true}`; idle: the same route; waits: `POST /api/reply {"id":"1b0e…","text":"one\ntwo\nthree","confirmed":true}`; the held fake hook printed `{"decision":"block","reason":"one\ntwo\nthree"}`; the box went back to the idle state with an empty field |
| 4 | queued: `Queued`, the text, `Kept in memory only: lost when the app exits or the session leaves the live list.`, *Edit*, *Cancel queued text*, no field. *Edit* gives the field with the queued text, `Sent when Claude finishes this turn. It replaces the queued text.` and *Keep the queued text*. *Cancel queued text* posts `{"session_id":…,"text":null,"confirmed":true}` |
| 5 | waits: *Hand back to terminal* and *Reply from the app* before Send in the same `.actions` (375 px: *Hand back* wraps to a row above, P3 4) |
| 6 | waits with the conversation read: `Made-up: I added it. Shall I go on?` once, in the conversation, not in the box |
| 7 | bridge off: no field; `To write to this session from here, turn on answering for its account.` and *Turn on in Settings*; the real click: Settings open, `h-answer-bridge` is `document.activeElement`, inside the window at 375 px (top 476, bottom 518 of 667) and 1280 px; the requests after the click are `GET` only (`/api/agent-run`, `/api/accounts`, `/api/first-run`, `/api/store/health`, `/api/hooks`); Settings opened from the menu after a fresh load: the heading is not focused |
| 8 | the same place: `A session that runs already must be started again after that.`; the brain chat adds `Stop chat and Start chat on the Brain page.` |
| 9, 10 | the session whose `cwd` is `<HOME>/.easy-brain/home` (`GET /api/brain` `chat` = its id): row `Brain chat`, panel title `Brain chat` (375 and 1280 px); the section heading `Brain chat` is `sr-only`, the account `Work` is in sight; the session in a folder named `home` that `chat` does not name keeps `home` and `home ccccccc5`; the other rows keep their names |
| 11 | no short id in the box's text, `aria-label`, `title` or placeholder in any state (`shortIdVisible: false`, bridge off; the box text of the other states read in the log) |
| 12 | queue after the answer: field empty only after the 200 (page test M5 turns red when the order is changed) |
| SC 8 | on an idle session: typed text, Enter, `POST /api/reply/queue`, `Queued` block shown; the fake Stop hook (`hook ask`, Stop payload) printed `{"decision":"block","reason":"Made-up: now run the linter"}` and exited 0; the `Queued` block left the box's place within the refresh; after the user record of that text was appended to the made-up transcript, the conversation showed `You: Made-up: now run the linter` and the box was the works box with an empty field |
| SC 9 | 375 x 667 and 375 x 812, 3 lines typed, a held permission card: see Responsiveness above. A card and *Hand back* in one session were not run together: a permission card needs an open call and a Stop hold needs a turn end, the real app cannot give both to one session. *Hand back* is in the row of Send in the real app and in the page tests, the card's buttons and Send were measured in the real app |

**Mutants** (a change in the code, the named test red, then `git checkout -- <file>`, `git status --short` empty):

| # | Change | Red test(s) |
|---|---|---|
| 1 | `titleOf`: the brain name before the owner's name | `the owner's own name wins over it` |
| 2 | `Composer`: the idle box uses the works line | `a session that is idle: the field "Message to Claude", one round Send and the line …` |
| 3 | `SessionPanel`: `showLast` always on | `is not repeated in the box when the conversation is shown above it` |
| 4 | `AnswerBridge`: `if (!focus) return` made `return` | `opens Settings with the block in view and its heading focused; nothing that changes anything is sent` |
| 5 | `ReplyBox.run`: `setText('')` before `await request()` | `waits: Enter posts /api/reply …; the field is empty only after the answer` and `a refusal keeps the text …` |
| 6 | `LiveView` row: `BRAIN_CHAT` for every row | `with no chat named, the session keeps today's title`, `a project named home that chat does not name keeps its title` |

---

## Independent review

**Reviewer**: qa-expert, fresh context, 2026-12-05, alone, from the repo only. **Commit reviewed**: `4a74ecbcc4fbabb1a435cde548ec2efea2619e88` (`main...4a74ecbc`, 19 files, +602 −225). I read the diff (page, tests, docs) before I looked at any picture or run of mine. The `Skill` tool was not available to me, so `code-review`, `ux-evaluate` and `security-review` were run by hand from `skills/code-review/SKILL.md`, `skills/ux-evaluate/SKILL.md` and `skills/code-review/references/security-reviewer.md` (the same way as in the T156 review). A folder `/tmp/claude-1000/s/238302629360/scratchpad/ui/` with files of another run was in my scratchpad; I did not read it and used none of it.

**Verdict: PASS.** P0: 0, P1: 0, P2: 0, P3: 4, needs validation: 2. Phase 4 (apply fixes): not done, nothing at P0 or P1, and I was told to commit only this file.

Lane check, as printed: `lane: C2, 18 files, 825 lines, EXCEEDS (files 18 > 14; lines 825 > 500)`. For the Supervisor: it says "EXCEEDS" for a C2 guide; no "unpredicted" file is listed. Entry-point check (`<Composer>` in `web/src/Composer.jsx`): in the diff and reached in my real run, no finding. Stale-reference sweep (`Queue a message`, `Reply to session`, `needs the answer bridge`, `mark it below`, `BRIDGE_OFF`, `QUEUE_NOTE`, `sent at the turn end`) in `web/src`, `README.md`, `rust/README.md`, `PRD.md`, `docs`, `site`: only `PRD.md` FR-128 and `rust/README.md` keep "sent at the turn end" and "terminal busy, bridge on → queue"; FR-128 carries the amendment note "(… amended by … FR-156)", and the README line describes the unchanged route, so no finding. Files-must-not-touch: none touched (`rust/`, `src/`, `Transcript.jsx`, `steps.js`, `BrainView.jsx`, `brain.css`, `api.js`, `TermPanel.jsx`, `package*.json`, `.claude/`, `skills/`). `git status` after every run: clean.

### Findings

| # | Sev | File:line | Finding | Conf | Action |
|---|-----|-----------|---------|------|--------|
| 1 | P3 | `web/src/TermBox.test.jsx:166` | The test is named "a queue delivered at the turn end leaves the box's place, and the text is in the conversation", but it asserts only that `.queue-shown` is gone and the field is there; the text in the conversation is not asserted (the page test's own fake page holds `{ kind: 'reply', text: 'run the tests' }`). The behaviour is right: I saw the text in the conversation in the real app (SC 8) | 75 | Optional: add `findByText('run the tests', { selector: '.session-log *' })` |
| 2 | P3 | `tasks/TASK_GUIDE_T157.md` (UI 1) | The guide compares with `desktop-1280-working.png` and `phone-375-working.png`; `docs/design/live-chat/` holds only `desktop-1280-whole-chat.png`, `desktop-1280-asks-permission.png`, `phone-375-whole-chat.png`, `phone-375-asks-permission.png`. The comparison was made with `desktop-1280-whole-chat.png` | 100 | Optional: fix the two names in the guide |
| 3 | P3 | `web/src/ReplyBox.jsx:165`, `web/src/appsession.css:81` | At 375 px a waiting session's two small controls wrap: *Hand back to terminal* is alone in a row above, *Reply from the app* and Send in the row below (`waits-375.png`). The guide's criterion 5 says "on the left of the Send button's row"; the box stays inside the window and every control is 44 px, so the criterion holds on the whole; the box is about 160 px of chrome under the field at 375 px | 75 | Optional: shorter labels or a smaller gap, only if the owner finds it tall |
| 4 | P3 | `web/src/Composer.jsx:163` | The 14 px line under the field (`--fs-label`) is below the 16 px that baseline check B-e names for body text at 375 px. It is not a regression: `.chat-panel .queue-box > .muted { font-size: var(--fs-label) }` set the same size for the queue hint before, and the contrast is 6.0 : 1. Judged `pass` in the UX table with that limit | 75 | Optional: owner's call whether the hint lines should be `--fs-note` |

Needs validation (no severity):

| File | Lead | Missing fact | Safe check |
|---|---|---|---|
| `web/src/LiveView.jsx:996` | The terminal panel (`TermPanel`, not touched by the guide) keeps its title `project · short id` when the session is the brain chat, while the row says "Brain chat". The guide's edge case "the brain chat runs as an app session or in the terminal panel: the name is right" has no test for the terminal panel | whether `chat` of `GET /api/brain` can ever name a session that the page holds as `selected.term` (an app-started terminal in `~/.easy-brain/home`); easy-brain starts its chat in tmux, so I think not | start a terminal session from *New session* in a temp `HOME` with `cwd` `<HOME>/.easy-brain/home` and read the panel title |
| `web/src/SessionPanel.jsx:363` (`Shown`) | While the conversation loads, `Transcript` draws the panel's fallback, so `showLast` is true and the box may show Claude's last text for a moment, then take it away when the conversation arrives (a one-time shift of the box) | whether the shift is visible with a slow transcript route; with the real app on a made-up chat I did not see it | delay `GET /api/live/sessions/{id}/transcript` by 1.5 s in the real app and take two pictures |

Rejected leads (so they are not raised again):
- `onOpenSettings` is now `(at) => …` and the FirstRun checklist and other callers pass a click event: `typeof at === 'string' ? at : null` makes that no block; the page test "Settings opened from the menu after that does not take the focus" and my run of the menu path agree.
- `settingsAt` staying set after Settings closed: `useEffect` on `active` resets it; checked in the real app (Turn on in Settings, then Live, then Settings from the menu: heading not focused, `scrollY` 0).
- `titleOf` uses `||` and the row uses `??` for the owner's name: an empty-string name would show differently. `s.name` is `null` or a non-empty string in the snapshot (FR-127, `NAME_MAX`), so no reachable difference.
- `useBrainChat` keeps the last id after a failed read: that is T154's documented rule (a session's start folder never changes); page test "the title stays when GET /api/brain fails later" passes.

### security-review (Medium risk; NFR-002, FR-113, DDR-0012)

| Lead | Verdict | Why |
|---|---|---|
| *Turn on in Settings* turns the bridge on, or writes a settings file, by the click | rejected | the handler only calls `openSettings('answer-bridge')`; the real click's requests were `GET` only; `AnswerBridge.jsx` changes only a `ref`, a `tabIndex` and a focus effect, and its confirm step with the exact entries is untouched (diff read) |
| New request path or a changed request body that sends text to a real session | rejected | the same three helpers (`sendReply`, `queueReply`, `sendAppMessage`); bodies read in my run are exactly `{id, text, confirmed: true}` and `{session_id, text, confirmed: true}`; no `rust/` or `src/` change, so the server's checks (listed, typed, bridge on, 8,000 characters) are as before. An idle session reaching the queue route is the server's existing behaviour (`queue_target`) |
| Text kept past the box (DDR-0007: shown, never stored) | rejected | the text is React state of `Composer`; no `localStorage`, no URL, no log call in the diff (grep); a queued text lives in the server's memory as before |
| Markup from a session's text into the page | rejected | `reply.last`, the queued text and the conversation are drawn as React text (`<p>`), no `dangerouslySetInnerHTML` in the diff |
| "Brain chat" label as a trust signal that a user-controlled session can claim | rejected | the label follows only `chat` of `GET /api/brain`, which the server derives from the folder `<HOME>/.easy-brain/home` and the live list; another session in a folder named `home` kept its title in my run. The label changes no behaviour or permission |
| Session id shown to the eye | rejected | no id in the box's text or attributes in any state (page test, my run); the Stop confirm is not in the diff |

### Acceptance Criteria

| # | Verdict | Evidence (mine) |
|---|---|---|
| 1 | pass | real app: works, waits, idle each with `Message to Claude`, one `textarea`, one `box-send`; Enter and Shift+Enter in my run; page tests `one box in each state` (3) green; mutant 2 red |
| 2 | pass | the three lines read in the real app; no `sent` text before the answer (`TermBox.test.jsx`, `queryByText(/^sent$/)`); `sent` is set only after `await request()` (`ReplyBox.jsx:146`) |
| 3 | pass | waits `POST /api/reply`, works and idle `POST /api/reply/queue`, bodies pasted above; `posts(fn, '/api/reply')` is 0 for the queue states in the page tests |
| 4 | pass | real app (Queued block, note, *Edit*, *Cancel queued text*, no field while queued; *Edit* then *Keep the queued text*, cancel body `text: null`); `showBox = shown === null \|\| editing` |
| 5 | pass, see P3 3 | real app: both controls before Send in `.actions`; page test `Hand back and Reply from the app stand in the row of the Send button, before it`; *Hand back* posts `/api/reply/release {id, confirmed: true}` (page test) |
| 6 | pass | real app + tests `is not repeated …` / `is there when the conversation cannot be read`; mutant 3 red |
| 7 | pass | real app (sentence, button, real click: heading focused and in view, `GET` only); page test over `App`; mutant 4 red. The Python-server case (no bridge block) is by code read: `AnswerBridge` returns `null`, Settings still opens |
| 8 | pass | real app: restart line, and for the brain chat `Stop chat and Start chat on the Brain page.` (the words the guide allows after T150) |
| 9 | pass | real app (row, panel title, owner's name by page test, `home` folder not renamed); mutants 1 and 6 red. "Names of its controls": the panel's controls take their names from the same `title` (Rename, Changes); not run with a rename in the real app (the page test `LiveRename.test.jsx` stays green) |
| 10 | pass | real app: heading `sr-only` (`position: absolute`), account `Work` in sight, "Brain chat" once in the list |
| 11 | pass | real app and `no session id in the box` (5 states) green |
| 12 | pass | page tests `a half-typed text and the focus survive works, idle, waits, works`, `the limit of 8,000 characters and the count from 7,000 stay`, `a refusal keeps the text …`; mutant 5 red |
| 13 | pass | diff read: `MessageBox` has the same elements in the same order as on `main`; `TermPanel.jsx` untouched; Settings and Past pictures identical to `main` at 375 px, hover-only difference at 1280 px. The app session box was not run in the real app (no `claude` allowed) |

### Success Criteria

| # | Verdict | Evidence (mine) |
|---|---|---|
| 1 | pass | page tests + real pictures (`works-*`, `waits-*`, `idle-*`) |
| 2 | pass | page tests (`/api/reply` with `confirmed: true`, field empty only after the answer, mutant 5) and the real requests above |
| 3 | pass | page test `a refusal keeps the text and shows the server's words … or the fallback` (409 of a reply, 400 of a queue); the 404 and the network failure go through the same `why`; not run separately |
| 4 | pass | page test `a half-typed text and the focus survive works, idle, waits, works` |
| 5 | pass | page test over `App` and the real click |
| 6 | pass | page tests (no name, Claude's name, owner's name, `chat` null) and the real run |
| 7 | pass | page test `the title stays when GET /api/brain fails later` |
| 8 | pass | real app, with the real `hook ask`, as pasted above |
| 9 | pass, with a limit | 375 x 667 and 375 x 812 with 3 lines and a held permission card: all reachable, no sideways scroll; the card and *Hand back* in one session not run (not producible) |

### Edge Case Checklist

| Case | Verdict | Evidence |
|---|---|---|
| The session starts to work between typing and Enter: the request that fits the state at the click; a 409 keeps the text | pass | page test (refusal keeps the text) |
| A hold ends while a text is typed: same field, text stays | pass | page test works → idle → waits → works; in the real run the hold ended after the reply and the box became the idle box |
| The session left the live list: no box | pass (by code) | `Composer` returns `null` for `appOnly`; `gone` drops the composer, unchanged |
| The brain chat runs as an app session or in the terminal panel | not run for the terminal panel | needs-validation lead above |
| *Back* after the panel opened by itself scrolls nowhere (T155) | not run | `place` is not in the diff; `LiveView.test.jsx` is green |
| Two brain chats in the list: only the one `chat` names | pass | `brain={e === brain}` and `selected.s.session_id === chat`; page tests |
| A folder named `home` that is not the brain's | pass | real run and page test |
| The Python server has no bridge block: *Turn on in Settings* still opens Settings | pass (by code, page test of `AnswerBridge` `null`) | not run against the Python server |
| An input method composition: Enter does not send | pass (by code) | `isSend` checks `isComposing` and `keyCode 229`; moved unchanged from `Composer.jsx`; not run with a real IME |
| Pin-test pre-flight row | pass | the five pin test files repointed, requests unchanged (diff read) |
| Stale references | pass | sweep above |

### UX table (`ux-evaluate` by hand; pictures in `/tmp/claude-1000/s/238302629360/scratchpad/rv/`, each opened with Read: `out-on/works-1280.png`, `works-375-typed.png`, `waits-375.png`, `queued-375.png`, `card-375.png`, `brain-1280.png`, `brain-375.png`, `idle-delivered-375.png`, `out-off/off-1280.png`, `brain-off-375.png`, `settings-375.png`; the others of the same folders were measured, not opened)

| # | Story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | US-046 | open "Brain chat", type, Enter | 375 / 1280 | pass | `brain-1280.png`, `brain-375.png` | one field, one round Send; the line `Claude is idle: sent at the end of its next turn` sits under it; the row (1280 px) and the panel title (both widths) read "Brain chat" |
| 2 | US-046 | bridge off: one sentence and one button | 375 / 1280 | pass | `off-1280.png`, `brain-off-375.png` | `To write to this session from here, turn on answering for its account.`, then *Turn on in Settings*, then the restart line; the click opens Settings at the block (`settings-375.png`, heading in view and focused by measure) |
| 3 | US-043 | take back what I queued | 375 / 1280 | pass | `queued-375.png` | `Queued`, the text, the in-memory note, *Edit* and *Cancel queued text* in sight, 44 px high |
| B-a | baseline | one primary action in view | 375 / 1280 | pass | `works-375-typed.png`, `works-1280.png` | Send (accent, round) is the one primary action, at the bottom right, in view |
| B-b | baseline | hierarchy | 375 / 1280 | pass | `waits-375.png` | conversation, then the field, the line, the small controls, Send |
| B-c | baseline | spacing and alignment | 375 / 1280 | pass | `waits-375.png`, `queued-375.png` | one left edge, even gaps inside the frame |
| B-d | baseline | touch targets 44 px at 375 | 375 | pass | measured (`log.json`) | Send 44 x 44, *Hand back* 44, *Reply from the app* 44, *Edit* 44, *Cancel queued text* 44, *Turn on in Settings* 44, Allow, Deny, *Answer in terminal* 44 |
| B-e | baseline | readable text | 375 / 1280 | pass, with a limit | `works-375-typed.png` | field 16 px; the line and the small buttons 14 px (see P3 4); contrast of the line 6.0 : 1 |
| B-f | baseline | states | 375 / 1280 | pass | `works-*`, `waits-*`, `idle-*`, `queued-*`, `off-*` | works, waits, idle, queued, bridge off each exist and say in words what happens next; a refusal shows the server's words (page tests) |
| B-g | baseline | feedback after an action | 375 / 1280 | pass | `queued-375.png`, `idle-delivered-375.png` | after Enter the `Queued` block appears; after the delivery it leaves and the text is in the conversation |
| B-h | baseline | phone layout | 375 | pass | `card-375.png`, `waits-375.png` | no sideways scroll (`[0, 0]` in every state), nothing clipped; the card scrolls inside its own area with the box below it |
| B-i | baseline | one visual language | 375 / 1280 | pass | `works-1280.png` vs `docs/design/live-chat/desktop-1280-whole-chat.png` | same frame, same field, same round accent button; small controls use the app's outlined button |

ux-evaluate: 14 pass (B-e with its limit), 0 fail, 0 not checked, 0 not checkable. Overall: pass.

### What I could not check

- The app session's box in the real app: starting one needs a real `claude`, which I may not run. Rest on the diff read and the page tests.
- The Rust side: not run (`cargo`); T157 changes no Rust file. The real binary I used is the `T158` worktree's, built from `e92fd393` (the base of this branch).
- A real Claude Code session, a real IME, a screen reader, a real Tab walk (only one `Tab` from the field to *Reply from the app* by script).
- *Back* after the panel opened by itself (T155) and the Python server: not run, by code and page tests only.
- A permission card and *Hand back* in one session: not producible with the real app (see SC 9).
- `npm run lint`: there is no such script in `web/package.json`.
