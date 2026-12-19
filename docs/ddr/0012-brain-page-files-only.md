# 0012. Brain page: easy-brain's files shown, one switch relayed

**Status**: Accepted · decisions 2, 3 and 4 replaced on 2026-12-03 (see "Amendment"): the page now acts · decision 1 and amendment rule 2 amended on 2026-12-19 by DDR-0014 for `easy-brain next` and the acts of FR-161
**Date**: 2026-12-02
**Deciders**: thunderkds (owner), Supervisor
**Related**: US-046, US-047 · FR-142..FR-150 · NFR-002, NFR-008 · DDR-0005, DDR-0010 · PRD questions 50, 51

> Number 0011 is skipped: guides here cite the kit's own DDR-0011 (who writes the code, who reviews it).

---

## Context

The owner wants easy-brain in the dashboard. The proposal in the PRD was written before easy-brain was built. On 2026-12-02 its question, decision and policy files do not exist, only one brain chat may run, and that chat's settings allow `Bash`, `Edit` and `Write` with no prompt.

Gate: (1) hard to reverse: no; (2) surprising without context: yes (no inbox, no chat start); (3) genuine trade-off: yes (older data against a stable format). 2 of 3: DDR.

---

## Decision

1. **Files only** (owner). The page reads four files of `~/.easy-brain/` in format `v` 1 and runs no easy-brain command to read.
2. *(replaced 2026-12-03)* **Count and whole report** (owner). The report is text written by a model; it is never split into items.
3. *(replaced 2026-12-03, except its last sentence)* **One action** (owner): on or off, by running the installed `easy-brain`. The app never writes easy-brain's files.
4. *(replaced 2026-12-03)* **The chat is opened, not started** (owner): a button opens the running brain chat in Live.
5. **`watch-reported.json` is not read** (owner). It stops repeat prints; it keeps waits that are over.
6. **Eighth NFR-002 exception**: report text, window, branch and repo names, on the Brain page only, never stored. A report that matches the secret check is hidden whole (owner).

---

## Alternatives Considered

| Alternative | Why not chosen |
|---|---|
| Also run `easy-brain status` | Text for people with no fixed format, and it can send a desktop notice |
| Wait for a machine-readable status | The page would wait for another repo |
| Split the report at "waiting for the owner:" | A guess on free text; an item can be cut wrongly or lost |
| Start the chat as an app session | It ends with the tray and stops the loop; no Allow or Deny card would show |
| Show the report with no secret check | A quoted key could be on a shared screen |

---

## Consequences

- The window list is as old as the last loop turn, about 5 minutes; the page shows its time. Without tmux, easy-brain keeps the old checkpoint, so the report can be older than the loop turn.
- Free slots and Claude Desktop sessions are not shown, except when the report names them.
- The chat button works only when the chat's Claude account is one the app follows.
- A new format version shows "not supported" until the app is updated.

---

## Amendment, 2026-12-03: the page now acts

The owner looked at the installed page (T143) and asked for a request box, an approval box, a readable report and stop/start from the page, then said "yes for all" to the plan (PRD question 51). easy-brain gets the commands and files for it (PRD XR-3 to XR-5).

**What replaces what**:

- Decision 2 → the report is shown in blocks per repo, and its waiting parts are listed (FR-146). The old reason against splitting was that an item can be cut wrongly or lost. So the split follows only registered repo names, a waiting part is never cut, the whole text stays one click away, and the list gives way to easy-brain's own question files (FR-149).
- Decision 3 → the page may act, with fixed easy-brain commands only: `on`, `off`, `request add`, `answer`, `chat --detach`, `chat --stop`, `stop`, `resume` (FR-144, FR-148 to FR-150).
- Decision 4 → the page may also start and stop the chat (FR-150). easy-brain starts it in a tmux session of its own, so it is no app session and does not end with the tray. That was the reason against a start.

**What stays**: decision 1, reading is files only and runs no easy-brain command, with `requests/` and `questions/` added to the four files; the app never writes a file of easy-brain; decisions 5 and 6, with the names check of FR-147, and requests and questions under the same NFR-002 exception.

**One exception to "files only"** (owner, 2026-12-03): whether a brain chat runs is in no file of easy-brain. The app looks for it itself, read-only in `/proc`, by easy-brain's own rule.

**Rules for every action**:

1. The NFR-008 guard, the FR-116 rules and `confirmed: true`. The page names no program and no free argument.
2. An argument list, never a shell. Free text goes on standard input, never as an argument, and never into a terminal.
3. Success is read back, never taken from the exit code.
4. One click answers one question id, bound by its content hash. In doubt it is refused and never falls back to another item.
5. A click or a request lifts no gate: no settings or hook change, no merge without its review and verify pass.

**Accepted risk**: easy-brain refuses a request or an answer when a `claude` process stands above it. Every process runs as the same Linux user, so this is a hurdle and not a wall.

| Alternative | Why not chosen |
|---|---|
| Type the request into the chat's terminal, or use Live's queue | It could press keys or answer an open dialog, and it is lost when no chat runs |
| One "stop everything" button | Three separate effects; one wrong click would end all work |
| A bare Approve / Reject | It does not say what is approved; the buttons carry the option's own words |
| easy-brain writes a file that says whether a chat runs | Changes a registered guide of the other repo, and the file is stale after a crash |
| Judge "a chat runs" from Live and the loop time | Wrong when the chat's Claude account is not followed, and up to 10 minutes late |
