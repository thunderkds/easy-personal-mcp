# 0012. Brain page: easy-brain's files shown, one switch relayed

**Status**: Accepted
**Date**: 2026-12-02
**Deciders**: thunderkds (owner), Supervisor
**Related**: US-046 · FR-142..FR-145 · NFR-002, NFR-008 · DDR-0005, DDR-0010 · PRD question 50

> Number 0011 is skipped: guides here cite the kit's own DDR-0011 (who writes the code, who reviews it).

---

## Context

The owner wants easy-brain in the dashboard. The proposal in the PRD was written before easy-brain was built. On 2026-12-02 its question, decision and policy files do not exist, only one brain chat may run, and that chat's settings allow `Bash`, `Edit` and `Write` with no prompt.

Gate: (1) hard to reverse: no; (2) surprising without context: yes (no inbox, no chat start); (3) genuine trade-off: yes (older data against a stable format). 2 of 3: DDR.

---

## Decision

1. **Files only** (owner). The page reads four files of `~/.easy-brain/` in format `v` 1 and runs no easy-brain command to read.
2. **Count and whole report** (owner). The report is text written by a model; it is never split into items.
3. **One action** (owner): on or off, by running the installed `easy-brain`. The app never writes easy-brain's files.
4. **The chat is opened, not started** (owner): a button opens the running brain chat in Live.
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
