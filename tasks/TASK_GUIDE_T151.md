# TASK_GUIDE — T151: Live chat 1 — Chat look and formatted text
**Date**: 2026-12-03
**Complexity Level**: C2
**Risk Level**: Medium
**Priority**: P1
**Assigned agent**: Supervisor (DDR-0011)
**Agent guide**: `agents/frontend.md`

> First of three: T151 look, T152 steps, T153 frame. One after the other, because they change the same files.
> Risk Medium: the page starts to read formatting from untrusted text.

---

## Mandatory Startup (Do Not Skip)

Read `PROJECT_SPEC.md`, this file, `agents/frontend.md`, `docs/design/live-chat/README.md` and its pictures (the approved mock-up), `docs/ddr/0007-live-transcript-show-never-store.md`, `docs/ddr/0008-live-subagent-logs-and-steering.md`, and PRD FR-151, FR-115, FR-123, FR-128, FR-130 and NFR-002. Read `memory/codebase-map.md` (C2). Read relevant files from `docs/legacy/` before making any code changes (the folder does not exist today).

---

## Requirement (Pillar 1)

The owner, 2026-12-03: "hey, make the session to show the steps from live in personal like an chat screen, look like the claude will be the best". After the mock-up: "Q4 yes". Q4 was: build all three tickets as in the mock-up, with these choices: a closed step shows only the first word of a command; links in Claude's text are shown as text, not clickable, at first; a narrow session list stays beside the chat.

Those are the owner's decisions. Everything else in this guide is the Supervisor's choice and may change for a good reason (say it in the review).

**Restated intent**:
> The conversation of an open session reads like a chat with Claude: the owner's messages are bubbles, and Claude's texts show their headings, lists and code as such.

**Out of scope**:
- The lines of tool steps and sub-agents (T152); the header, height and message box (T153)
- A change of the conversation route, its cuts or its paging
- Clickable links (owner: not at first), pictures, coloured code, a copy button, a light mode

**Requirement Refs**: FR-151, FR-115, FR-123, FR-128, FR-130, NFR-002, US-043.

### Requirement Fidelity Gate
- [x] Restated intent matches the owner's words and the mock-up he approved (2026-12-03, PRD question 52)
- [x] Terms align with the glossary (*app session*, *Terminal session*, *stream*)
- [x] Every criterion traces to the requirement
- [x] Refs exist in `PRD.md`

---

## Dependencies & Reachability

**Depends on**: T145 — its button opens a session in Live, and that way must be tested with the new look

**Entry point**: `<Transcript>` in `web/src/Transcript.jsx`, drawn when a session is opened in Live or Past

---

## Acceptance Criteria

| # | Criterion (testable) | Traces to |
|---|---|---|
| 1 | The owner's messages (`user`) are bubbles on the right, with line breaks and spaces as typed and no formatting read from them | "like an chat screen", FR-151 |
| 2 | A `reply` is the same bubble and keeps the visible label "Reply from the app" | FR-151 |
| 3 | Claude's texts (`assistant`) stand without a frame. Headings, paragraphs, numbered and plain lists (nested too), bold, italic, quotes, simple tables, inline code and code blocks are drawn as such | "look like the claude", FR-151 |
| 4 | No text is lost: what is not understood, and a text that ends in the middle of a mark, a table or a code block, shows all its words | FR-151 |
| 5 | HTML in any text stays visible text. No `script`, `img`, `iframe`, `svg`, `style` or `a` element is ever made from a text | untrusted text, FR-151 |
| 6 | A link shows its words and its whole address as text, and is not clickable. An image mark shows its words and address too, and nothing is loaded | owner decision 3, FR-151 |
| 7 | A long line never widens the page: it wraps, and a code block or a table scrolls inside itself and can be scrolled with the keyboard | FR-151, FR-128 |
| 8 | Reading a text of the longest allowed size stays fast, also when it is made to be slow, and a text that did not change is not read again on the 2 s refresh | FR-123 |
| 9 | "You" and "Claude" are still there for a screen reader. In a sub-agent's log the first bubble is named "Prompt", because the owner did not write it | FR-130 |
| 10 | The same look in a live session, a past session, a sub-agent's log, and an app session before its session id is known | FR-128, FR-130, FR-133 |
| 11 | The cut note, *Load earlier*, "N other records", "N of M entries cannot be shown", the stale note and following new entries at the bottom work as before | FR-123, FR-128 |

## Evaluation & Acceptance

### Success Criteria

| # | Given | Expect | How it's checked |
|---|---|---|---|
| 1 | a `user` text with `**x**`, `# y`, two spaces and line breaks | exactly these characters, in one bubble | page test |
| 2 | an `assistant` text with each kind of formatting of criterion 3; a list that starts at 3; a list in a list | `h3` to `h6` (the panel heading is above them), `ul`, `ol` with its start number, `strong`, `em`, `blockquote`, `table`, `code`, `pre` | unit test of `Markdown.jsx` |
| 3 | `<script>window.__pwned=1</script>`, `<img src=x onerror=...>`, `<svg onload=...>`, the same inside a code block, in a table cell, in a heading and in a link's words | the characters are shown; none of the elements exists; `window.__pwned` is undefined | unit and page test |
| 4 | `[a](javascript:alert(1))`, `[a](data:text/html,x)`, `[a](https://example.com)`, `![a](https://example.com/p.png)`, a bare address | words and address as text; no `a` and no `img` | unit test |
| 5 | an unclosed code fence, `**bold` with no end, a table with a missing cell, a text cut at 16,000 characters inside a code block | all words are there; after the open fence the rest is code | unit test |
| 6 | 16,000 characters of each: `*`, `_`, `` ` ``, `[`, `>`, `\|`, `- ` at growing depth, one line with no space | each drawn in under 1 s, no error, at most 10 levels deep | unit test with a time limit |
| 7 | `snake_case_name`, `2 * 3 * 4`, `src/**/*.js`, the visible codes of hidden characters such as `\u{202e}` | shown unchanged, no italic, no lost backslash | unit test |
| 8 | 20 entries shown, then a refresh with one new entry | the old texts are not read again (count the calls) | page test |
| 9 | the route's own golden answers | `TranscriptContract.test.jsx` still finds every text and every tool name | page test |

### Verification Command

```bash
(cd web && npm test && npm run build) && python3 scripts/check_static.py
```

### Evidence

> **Moved.** Filled by the reviewer at Stage 4/5 in `tasks/TASK_REVIEW_T151.md`.

---

## Demonstration

> **Moved.** See `tasks/TASK_REVIEW_T151.md`.

---

## UI / Design Acceptance Criteria

The design is `docs/design/live-chat/`. Tokens of `web/src/tokens.css` only, no new colour, dark only. Where the mock-up and this guide differ, this guide wins. Checked with `ux-evaluate` on screenshots of the real app, read one by one.

### 1. Visual Regression

| Screen / Component | Verification method | Expected result |
|---|---|---|
| An open session in Live with an owner message, a heading, a list, a code block and steps | screenshot beside `docs/design/live-chat/desktop-1280-whole-chat.png` and `phone-375-whole-chat.png` | bubbles and texts as in the picture; steps and header may still look as today |
| A past session and a sub-agent's log | screenshot | the same look |

### 2. Design-System Compliance

| Criterion | Verification method | Expected result |
|---|---|---|
| Colours, sizes, spaces | `web/src/shell.test.js` and a read of the CSS diff | tokens only; no colour, font family or font size literal outside `tokens.css` |
| Fonts | screenshot and `shell.test.js` | text is Inter; commands, code, ids and tool input or output are Plex Mono |
| Motion | page test or CSS read | no animation with `prefers-reduced-motion` |

### 3. Layout / Responsiveness

| Viewport | Verification method | Expected result |
|---|---|---|
| Phone (375 px) | screenshot | no sideways scroll of the page; a bubble is at most about 90 % wide; code and tables scroll inside themselves |
| Desktop (1280 px) | screenshot | a text line is at most about 46rem long; the panel keeps its place beside the list |

### 4. UX Acceptance Criteria

| User story | User goal | Flow / state | Pass condition (observable) |
|---|---|---|---|
| US-043 | read Claude's answer | a text with a heading, a list and code | no raw `#`, `**` or code fence is seen |
| US-043 | find my own messages | a long conversation | my messages stand out on the right without reading them |
| US-043 | copy a command | select text in a code block and copy | the exact characters, no line numbers and no marks |
| US-043 | read it with the keyboard | Tab to the log and to a wide code block | both take the focus with a visible ring and scroll with the arrow keys |
| US-043 | know why it is empty | loading, error, no entries | the same lines as today |

## Approach

**Pattern reference**: `web/src/Transcript.jsx` (`readTodos`: read untrusted text, fall back to showing it); `web/src/BrainView.jsx` `toBlocks` (a reader of lines that loses no text: imitate it, do not change it).

**Vital slice**: `Markdown.jsx`, and the `user`, `reply` and `assistant` entries of `Transcript.jsx`.
**Cut list**:
- A markdown library: the repo has none, and the set is small. If the own file grows past about 250 lines, stop and tell the Supervisor instead of adding a library
- Full CommonMark: link definitions, footnotes, task boxes, raw HTML, setext headings
- Tidying of the owner's texts that Claude Code wraps in marks such as `<command-name>`: shown as text, as today

New file `web/src/Markdown.jsx`: `<Markdown text={...} />` goes through the lines once, makes blocks, then reads the marks inside a line once from left to right. It returns React elements and nothing else. Use no regular expression that can run back over the text again and again, and no recursion without the depth limit of 10; deeper text is drawn flat. Wrap it in `memo`.

Facts checked on 2026-12-03 (`main` at `6f87e82`):
- The page gets `{kind, text, cut, offset}` for texts, already cut at 16,000 characters, with hidden characters as visible codes (FR-115). It keeps at most 2,000 entries, so an entry must stay cheap. `Entry` is in `memo` already.
- `SessionPanel.jsx` `Turn` draws an app session's own items only until its Claude session id is known. It uses the same classes.
- The server sends `default-src 'self'; img-src 'self' data:` as content policy. It is a second wall, not the rule: the page itself must make no such element.
- Nothing in the conversation is redacted (owner, DDR-0007). This ticket shows no text that is not shown today.

**Untrusted text.** Every text of a conversation can come from a web page, a file or another program. It is data: it never becomes HTML, a style, an address the page opens, or code. No `dangerouslySetInnerHTML`, `innerHTML` or `DOMParser` in this ticket. It stays in React state only: no `localStorage`, URL, console or request (DDR-0007).

## Edge Case Checklist

- [x] An empty text, a text of spaces only, a text with `\r\n`
- [x] Two texts of Claude in a row, and a text right after a step
- [x] A bubble with one very long word, and one with 16,000 characters
- [x] Arabic or Hebrew text, emoji, and an IME text stay whole
- [x] A code block with a very long first line and a language name: the name is not drawn as code
- [x] A new entry while the owner has scrolled up, or has text selected: the place and the selection stay
- [x] The brain chat opened from the Brain page (T145's button)
- [x] Pin-test pre-flight: the `Pre-existing pin tests` row below is filled before work starts
- [x] Stale references: grep `README.md`, `rust/README.md`, `PRD.md` and comments for the old wording of what this ticket changes

## Files to Change (Predicted)

| File | Change |
|---|---|
| `web/src/Markdown.jsx`, `web/src/Markdown.test.jsx` | new: the reader and its tests |
| `web/src/Transcript.jsx` | bubbles, formatted texts, hidden names, "Prompt" in a sub-agent's log |
| `web/src/SessionPanel.jsx` | `Turn` only |
| `web/src/appsession.css` | the look of `.turn-user`, `.turn-reply`, `.turn-assistant` and of formatted text |
| `web/src/LivePanel.test.jsx`, `LiveAppPanel.test.jsx`, `SubAgents.test.jsx`, `shell.test.js` | new cases |
| Pre-existing pin tests | `LivePanel.test.jsx` "every text is React text, never HTML": its hostile text holds `**not bold**`, which is now bold in a text of Claude; narrow that one assert, keep every assert on HTML, and keep the owner's bubble and the tool blocks exact. `.turn-text` and the order of "You" / "Claude" in `LivePanel.test.jsx` and `LiveAppPanel.test.jsx`: repoint only where the element changes. `shell.test.js` fonts of `.turn-who` and `.turn-pre`: keep. `TranscriptContract.test.jsx`: must stay as it is. Sending, queueing, answering and stopping tests keep their asserts. |

## Files Must NOT Touch

| File | Reason |
|---|---|
| `web/src/Composer.jsx`, `web/src/ReplyBox.jsx`, `web/src/PromptCard.jsx`, `web/src/LiveView.jsx` | Not part of the look of the conversation |
| `web/src/BrainView.jsx`, `web/src/brain.css`, `web/src/BrainView.test.jsx`, `web/src/api.js`, `rust/crates/core/src/brain.rs`, `rust/crates/app/src/brain_routes.rs`, `rust/parity/leak_rust.py` | T147 to T150 work in them at the same time |
| Everything else in `rust/` and `src/` | No server change: the conversation route already gives all that is needed |
| `web/src/TermPanel.jsx`, `web/src/TermWindow.jsx`, `web/src/termChannel.js` | The terminal panel and its own window stay as they are |
| `web/package.json`, `web/package-lock.json` | No new dependency |
| `.claude/settings*.json`, `.claude/hooks/`, `skills/` | Kit-managed; standing owner rule |

## Test Plan

Unit tests of `Markdown.jsx` first, red before the code, the hostile ones included; then the page tests; then the code.

Then the real app from this branch, with a temp `HOME` and `EASY_PERSONAL_HOME`, a made-up transcript folder (`EASY_PERSONAL_CLAUDE_PROJECTS`) and `PATH=/usr/bin:/bin`, at both widths. Plain `chrome --screenshot` hangs on the live stream: drive the page over the browser's debug port, as earlier web tickets did.

**Safety, also for the auto verify run**: type, send, queue, answer, interrupt or stop nothing in a real session of the owner, and open no real conversation. Use made-up transcripts, and the fake servers of `web/src/test/` for sending and answering. Never run the installed `easy-brain`. Leave the owner's running app and its port alone. Push nothing.

## Completion Checklist

- [x] Implementation done, test first
- [ ] `code-review` and `security-review` run (Medium risk)
- [ ] Verification Command passes, output in `tasks/TASK_REVIEW_T151.md` (Hard-Stop Gate 5)
- [ ] The three UI Evidence rows are filled (Hard-Stop Gate 6)
- [ ] Auto verify run passed
- [ ] New learnings flagged to the Supervisor
