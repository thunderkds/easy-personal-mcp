# Brain tab parity with Brain Assistant — user steps

**Date**: 2026-12-19 · **Tickets**: T184 (windows and tickets), T185 (brain records), T186 (settings), T187 (chat UX)
**Source**: the owner's request of 2026-12-19 ([admin]); Brain Assistant at `easy-brain/brain-assistant` (`control.rs`, `worker.rs`).

Written before any code, as the owner asked. Each step says what the owner does and what the tab shows.
The screenshots of the real run go in `docs/design/brain-parity/shots/` (one per numbered step, `<ticket>-<step>.png`).

## Rules for every step

- Every action runs the installed `easy-brain` with a fixed argument list. The app writes no file of easy-brain.
- The tab works with no brain chat running. The loop runs as code (`easy-brain tick`, by its timer). The tab shows
  the last turn from `~/.easy-brain/loop.json` (`at`, `last`, `every`) and the report from `checkpoint.json`.
- The tab never starts the brain chat by itself. Only the owner's click on *Start chat* runs `easy-brain chat --detach`.
- An action that easy-brain refuses shows easy-brain's own words under the button. Nothing is retried.
- An action that changes something asks first (*Ask* box: what runs, then *Do it* / *Cancel*), as today.

## 0. Shared states (all tickets)

| State | What the tab shows |
|---|---|
| **First run** (no `~/.easy-brain/`) | "easy-brain is not set up" and the one step: *Set up the brain folder* (runs `easy-brain init`, T186). No other section. |
| **easy-brain not installed** | "easy-brain was not found" with where it was looked for. Every button is off with that reason. |
| **Brain off** (`config.json` state `off`) | The header says "Paused". *Resume* is the main button. Lists still show; *Start* on a ticket says "the brain is paused: easy-brain refuses new sessions" only if easy-brain refuses it. |
| **No chat running** | The header says "No brain chat runs — the loop runs as code" when the timer is installed, else "No brain chat runs — nothing runs the loop". *Start chat* is a plain button, never pressed by the page. The request box still saves requests (they wait for the chat, and the tab says so). |
| **Loop as code** | "Last loop turn <time> ago: <last>" from `loop.json`. Stale after two intervals (`every` × 2, else 10 min): "The loop has not run since <time>". |
| **Empty lists** | Each list says what is empty and the next step: no ready tickets → "No ticket is ready. Tickets come from the boards of the registered repos." + *Register a repo* (T186); no windows → "No session window runs."; no memory notes → "The brain chat has saved no memory yet."; no decisions → "The brain made no decision for you yet."; no learned entries → "Nothing learned yet." |

## 1. Windows and tickets (T184)

1. The owner opens the Brain tab. *Ready tickets* lists the output of `easy-brain next` (ready, then held with why, then lost), most urgent first: `P1 repo T12 title`.
2. The owner presses *Start* on a ticket. The Ask box shows `easy-brain start --ticket T12 -- repo` and an optional first message. *Do it* runs it. The window appears in *Windows* after the next read.
3. In *Windows*, each window has: *Send text* (a small box; runs `easy-brain send [--ticket ID] -- repo <text>`), *View* (runs `easy-brain view [--ticket ID] -- repo`: a terminal opens on the owner's desktop), *Stop* / *Resume* (as today), *Close* (Ask box, careful: "the window closes; its files and session stay").
4. *Recover* sits above the windows when `next` lists lost windows: runs `easy-brain recover`; easy-brain's lines show under it.
5. *Open in a terminal*: *View chat* (`easy-brain view --chat`; refused by easy-brain when no chat runs, and the tab shows that) and *Shell* (`easy-brain view --shell`).
6. Empty: no ready ticket, no window, nothing lost (see section 0).

## 2. Brain records (T185)

1. The owner opens *Brain records* (a section of the tab with three parts).
2. *Memory*: one row per note from `easy-brain memory list` (name, type, description). *Open* runs `easy-brain memory edit -- <name>` (the note opens in the owner's editor). *Forget* asks first (careful: "the note moves to ~/.easy-brain/forgotten-memory/"), then runs `easy-brain memory forget -- <name>`.
3. *Decisions*: `easy-brain decision list`, grouped by repo, newest first.
4. *Learned*: `easy-brain learned list`: each entry with its state. *Accept* / *Reject* on a proposed entry, *Forget* on any (asks first). A switch *Learning on/off* runs `easy-brain learned on|off`.
5. Empty: each part says it is empty (section 0).

## 3. Settings (T186)

1. The owner opens *Settings* (a section of the tab).
2. *Profile*: the current one and the list from `easy-brain profile --list`; *Use* runs `easy-brain profile -- <name>` (asks first).
3. *Repos*: the registered repos; *Register a repo* takes a folder path and runs `easy-brain repo add -- <path>`.
4. *Brain folder*: *Set up* (`easy-brain init`) and *Update the chat's instructions* (`easy-brain init --update`, asks first).
5. *Desktop notices*: on/off switch (`easy-brain notify on|off`).
6. *Claude Desktop*: *Install the MCP server* (`easy-brain mcp --install`, asks first).
7. *Loop interval*: 1, 2, 5, 10, 15 or 30 min (`easy-brain loop <n>`).
8. *Remote Control*: on/off (`easy-brain remote-control on|off`).
9. *Loop runs as code: on/off*: reads `easy-brain timer`; *on* runs `easy-brain timer install`, *off* runs `easy-brain timer remove` (asks first). An easy-brain with no `timer` command shows "This easy-brain has no timer: update easy-brain".

## 4. Chat UX (T187)

1. The owner types a request; it shows as their bubble with its state.
2. On a done request, *Follow up* opens the box with the request quoted as context; sending makes a new request (`easy-brain request add -`) that names the earlier one.
3. While a request is taken and not answered, a *Thinking…* line shows under it (no fake timer: it says since when).
4. The chat shows one timeline sorted by time: requests, answers, questions and answers to them, and loop reports, each with its time.
5. No chat running: the timeline still shows; new requests say "waits for the brain chat".
