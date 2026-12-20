# 0014. Brain page: ready tickets and window actions run by the easy-brain CLI

**Status**: Accepted · amends DDR-0012 decision 1 ("files only") and its amendment rule 2 for `send`, and the dropped output of FR-144, for the routes below only
**Date**: 2026-12-19
**Deciders**: thunderkds (owner, `[admin]` request of 2026-12-19), Supervisor (T184 Questions Log, Q1 debated by 3 Advocates)
**Related**: FR-142..FR-150, FR-161 · NFR-002 (eighth exception), NFR-008 · DDR-0012 · T184 (T185..T187 follow)

---

## Context

The owner, 2026-12-19: "Brain tab parity with Brain Assistant […] 1. Windows & tickets: ready tickets (easy-brain next) + Start, send text, Close, Recover, view window/chat/shell in a terminal." and "every action runs the installed easy-brain CLI. The tab must work with NO brain chat running: the loop now runs as code (easy-brain tick, by its timer); show the last report from ~/.easy-brain/loop.json and checkpoint.json. Never auto-start the brain chat."

DDR-0012 decision 1 says the page "runs no easy-brain command to read", and FR-144 drops a run's output. The ready tickets are in no file of easy-brain: only `easy-brain next` prints them (it reads each registered repo's board). Brain Assistant shows what each control printed (`brain-assistant/src/worker.rs`, `Controlled { … result: Result<Vec<String>, String> }`).

Gate: (1) hard to reverse: no (`lines: null` turns the act answers into `{ok}` with no page change); (2) surprising without context: yes (DDR-0012 says files only); (3) genuine trade-off: yes (parity against text of easy-brain on the page). 2 of 3: DDR.

---

## Decision

1. **`easy-brain next` is run to read** (owner's words "ready tickets (easy-brain next)"). `GET /api/brain/next` runs it with fixed arguments, 10 s, its own process group, one run at a time. The server types its printed sections into rows (`ready`, `held`, `lost`, `errors`). A row whose repo is not in a fresh read of `config.json`, or whose id is no ticket id (`is_ticket`), or a line that is no row of its section, is dropped and counted (`unread`). Every repo, id, title, reason and error line goes through the secret check; a match is a mark, never the text (FR-147's rule).
2. **One route, a closed table of acts** (Q2). `POST /api/brain/run {act, …, confirmed: true}` runs exactly one argument list per act, as Brain Assistant's `Control::commands`: `start [--ticket=<ID>] -- <repo> [<first message>]`, `send [--ticket=<ID>] -- <repo> <text>`, `close [--ticket=<ID>] -- <repo>`, `view [--ticket=<ID>] -- <repo>`, `recover`, `view --chat`, `view --shell`. Never a shell. Each value is checked at the call: a registered repo (fresh `config.json`), a ticket id, for `send`, `close` and `view` a window in a fresh `checkpoint.json`, a text of 1 to 8,000 characters.
3. **What it printed is shown, never stored** (Q1 option A). The answer is `{ok, lines, cut, hidden}`: `ok` is the exit status, `lines` are at most 40 lines and 8 KiB of standard output and error together, cleaned (hidden characters as escapes), and the whole answer is `{lines: null, hidden: true}` when any line looks like a secret. Nothing is stored, logged or cached.
4. **`send` takes the text as one argument** (Q5). easy-brain's `send` has no standard-input form, so DDR-0012 amendment rule 2 ("free text goes on standard input, never as an argument") does not hold for `send`: the text is one argument after `--`, typed into the named ticket or repo window and never into the brain chat. The page's confirm step shows the window and the whole text.
5. **No act starts the brain chat** (Q3, owner's "Never auto-start the brain chat"). There is no `chat` act; `view --chat` with no chat running shows easy-brain's refusal. Only *Start chat* (FR-150) runs `chat --detach`.
6. **The loop's last turn is read from `loop.json`**: `last` (at most 200 characters, a mark when it looks like a secret) and `every`; the loop is stopped after two intervals when `every` is known, else after 600 s.

What stays from DDR-0012: every other read is files only; the app writes no file of easy-brain; decisions 5 and 6; the action rules 1, 3, 4 and 5 for the routes of FR-144 to FR-150.

---

## Alternatives Considered

| Alternative | Why not chosen |
|---|---|
| B: port `next` to files and drop all output (Advocate 2) | The ready tickets live on the repos' boards, not in easy-brain's folder; the owner named `easy-brain next`. Advocate 2's own risk: "B misreads the owner" |
| C: typed `next` rows, acts answer `{ok, reason}` from a closed phrase table (Advocate 3) | Brain Assistant shows each control's printed lines; a phrase table cannot say why easy-brain refused. Kept from C: typed rows, the drop-and-count rule, `why` only after the secret check |
| One route per act | Seven routes with one guard each; one table keeps one guard for T185 and T186 too |
| Text on standard input for `send` | easy-brain `send` has no such form |

---

## Consequences

- The NFR-002 eighth exception widens to `loop.json` `last`, the rows `easy-brain next` prints and the lines an act prints, on the Brain page only (PRD NFR-002).
- `next` reads every registered repo's board, so the Ready tickets card is read when the page opens, after each act and on *Read again*, not every 30 s.
- An act refused by easy-brain is `200 {ok: false, lines}`: the page shows easy-brain's own words. Nothing is retried.
- Reversible: `lines: null` turns decision 3 into option C with no page change.

## Extended by T185 (2026-12-19)

The same decision covers the brain's records: `GET /api/brain/records?of=memory|decisions|learned` runs `easy-brain memory list`, `decision list` or `learned list`, and the act table gains `memory_open` (`memory edit -- <name>`), `memory_forget` (`memory forget -- <name>`), `learned_accept|reject|forget` (`learned <verb> -- <id>`) and `learning` (`learned on|off`). A name or id must be in a fresh run of its list at the call. The page reads a part only when the owner opens it, and a read waits for the run before it, so opening two parts at once is no conflict.

## Extended by T186 (2026-12-19)

The same decision covers the brain's settings: `GET /api/brain/settings` runs `easy-brain profile`, `profile --list`, `notify`, `loop`, `remote-control` and `timer` and types each into one field (`unknown` when its command fails; the timer `unavailable` for an easy-brain with no `timer` command). The act table gains `profile` (`profile -- <name>`, a name of a fresh `profile --list`), `repo_add` (`repo add -- <path>`: absolute, no `..`, a folder of this user at the call), `init`, `init_update`, `notify`, `mcp_install`, `loop` (1, 2, 5, 10, 15 or 30), `remote_control` and `timer` (`install|remove`). The app still writes no file of easy-brain: `init`, `mcp --install` and `timer install` write easy-brain's folder, Claude Desktop's config and a user systemd timer, each by easy-brain on the owner's confirmed click. No act starts or stops the brain chat; the page reads the settings only when the owner opens them.
