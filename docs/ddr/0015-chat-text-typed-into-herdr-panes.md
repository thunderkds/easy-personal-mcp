# 0015. Chat text goes into the herdr pane of a Claude session

**Status**: Accepted · amends FR-122, FR-125 and FR-156 for sessions that run in a herdr pane, and FR-164 ("only the CLI, metadata only")
**Date**: 2026-12-22
**Deciders**: thunderkds (owner, 2026-12-22: "run all, I will check the final result", after the options were shown), Supervisor (T198)
**Related**: FR-168 · NFR-002, NFR-008 · DDR-0006 · T198

---

## Context

The owner, 2026-12-22: "the chat is not like the claude or herder too much, skill or command can not type from the personal app". A terminal session gets the app's text through its `Stop` hook. That text is feedback for the model, not input of the CLI: `/compact`, `/model` or a skill never runs, and an idle session gets it only at the end of its next turn.

The owner's sessions run in herdr. Its local socket has `agent.prompt`: it types a text and Enter into an agent's own prompt, and refuses (`agent_blocked`) while the agent asks something.

Gate: (1) hard to reverse: no; (2) surprising without context: yes (the app types into a terminal it did not start); (3) genuine trade-off: yes. 2 of 3: DDR.

---

## Decision

1. **Only the owner's Send types.** No timer, alert, queue or retry of the app calls `agent.prompt`.
2. **The pane is found from the process, never guessed from a folder.** Process file (FR-124) → pid → identity checks of Stop → `HERDR_PANE_ID` and `HERDR_SOCKET_PATH` of its environment → `pane.process_info` must list that pid in the foreground. If not (a moved pane, a suspended Claude), the panes herdr calls agents are asked the same; with no match nothing is sent.
3. **The socket, not the CLI.** The text would be in the argument list of `herdr agent prompt`, readable by every user of the computer. The socket must be the owner's own socket file.
4. **herdr's refusal stands.** `agent_blocked` is a 409 that says to answer the question first. `pane.send_text`, which would type over a dialog, is not used.
   **The screen is read first.** herdr 0.9.5 does not see Claude Code's own menus as questions: a text sent while `/model` was open chose a model (live check, 2026-12-22). So `pane.read` must show Claude's prompt, empty: a menu or an unsent draft is a 409. If a later Claude Code draws its prompt another way, the app refuses; it does not guess. The screen text is looked at and dropped.
5. **No blind second send.** After the text left, a lost answer is "it is not known", with a 502, and the page keeps the text.
6. **Control characters are refused** (all but line break and tab), so a text cannot leave the paste and press keys.
7. **A herdr session is not held** at its turn end (FR-121): its prompt takes text at any time. Outside herdr nothing changes.

## Consequences

- A text is what the owner could type there, so `!command` runs a shell command in that session without a permission prompt. It is no new access: the holder of the page's token can already open a terminal session.
- No answer bridge is needed to write to a herdr session.
- The text is in the app's memory for the request only, never stored or logged (NFR-002).
- `EASY_PERSONAL_HERDR=off` turns this off too.
- Remote herdr machines are out: only local processes are looked at.
