# easy-personal-mcp

The Easy Kit plug-in about you, not a repo: it turns your local Claude Code activity into usage numbers, warnings and an improvement plan, and manages your personal tool connectors.

Local-first. No network at runtime. Metadata only, never message content. No LLM inside.

Status: v0.4.0. It runs natively on Linux. See `PRD.md` (what and why), `PROJECT_SPEC.md` (how) and `docs/ddr/` (design decisions).

## What it reads

easy-personal reads metadata only. It never stores message text, tool input or output, file contents or secrets.

- Claude Code transcripts in `~/.claude/projects/`: token counts, model, time, project folder and tool names.
- For the Agents page, from each Claude account folder: the account email, plan and organization (three keys of `<folder>/.claude.json`, no other key) and the plan-limit snapshot `<folder>/easy-personal-limits.json` that your status line writes. A missing file shows as empty.
- Easy Kit parts, when you have them: kernel traces, easy-verifier score JSON, easy-ui reports and the easy-context index.
- Local git history, for index freshness.

It reads these files and never changes them. Everything goes into one SQLite store in `~/.easy-personal/`. Cost is shown as API-equivalent cost: tokens times a dated price table. It is not what your subscription charges.

## Install

### Ubuntu package (Rust app)

**Download it.** The GitHub release of the Rust app 0.4.0 (tag `rust-v0.4.0`, https://github.com/thunderkds/easy-personal-mcp/releases/tag/rust-v0.4.0) has the package `easy-personal-rs_0.4.0_amd64.deb` attached. It installs on Ubuntu 22.04, 24.04 and 26.04. Download it, then run this in the folder that holds it:

```bash
sudo apt install ./easy-personal-rs_0.4.0_amd64.deb
```

**Or build it.** Build the `.deb` package and install it. The first build takes several minutes. There are two ways to build it:

- **Container build (installs on Ubuntu 22.04, 24.04 and 26.04).** You need Docker, Rust stable and Node.js. It builds inside an Ubuntu 22.04 container.
- **Host build (installs on the Ubuntu version of the build computer, or newer).** You need Rust stable, Node.js and `dpkg-dev`. A package built on Ubuntu 26.04 does not install on 22.04: `apt` reports `Depends: libc6 (>= 2.39) but ... is to be installed`. Use the container build when the package must run on an older Ubuntu.

```bash
git clone https://github.com/thunderkds/easy-personal-mcp.git
cd easy-personal-mcp
rust/packaging/build-deb.sh
sudo apt install ./rust/target/deb/easy-personal-rs_*_amd64.deb
```

That is the host build. For the container build, run `rust/packaging/build-deb.sh --docker` in place of the third line. Both commands write the same file name, so the one that ran last is the file in `rust/target/deb/`.

The package holds files only. It changes nothing in your home folder. Run these steps as your own user:

```bash
easy-personal-rs --version
easy-personal-rs schedule install
claude mcp add --scope user easy-personal -- /usr/bin/easy-personal-rs mcp
easy-personal-rs app --static-dir /usr/share/easy-personal-rs/static
```

`schedule install` starts a systemd user timer that ingests every day. Restart Claude Code after `claude mcp add`. Use the full path `/usr/bin/easy-personal-rs`, because a copy in `~/.local/bin` can come first on `PATH`. The `app` command opens the dashboard window. The menu entry "Easy Personal" opens it too.

To run the tray at login, start it with `--autostart on`:

```bash
easy-personal-rs tray --static-dir /usr/share/easy-personal-rs/static --autostart on
```

The tray icon shows one state: idle, active, attention or problem. The menu shows the sessions, the plan limits and the machine load. Below them, the "Recent alerts" block lists the newest 5 alerts. Besides waiting and failing sessions, plan limits at 90 % and machine pressure, an alert warns when a plan limit is filling fast enough to be full before it resets ("5-hour limit at 60 %: full in about 40 min at this pace, resets in 3 h 2 min") and when a live session passes each 1,000 tool calls. When there are more, the row "All alerts in dashboard…" opens the dashboard. The block stays while alerts are paused. The tray needs a tray host. On Ubuntu GNOME that is the "Ubuntu AppIndicators" extension. If the tray prints `no tray area (no StatusNotifier host)`, enable the extension and log in again. The command is in [`rust/packaging/README.md`](rust/packaging/README.md). Alerts work without it.

### herdr

If you work in [herdr](https://herdr.dev), the tray (or the dashboard window) also sends what needs you there. Plan-limit, limit-pace and runaway-session alerts show as herdr notifications. Every herdr workspace gets two labels, `ep_5h` and `ep_7d`, with the plan-limit use, and the pane of an agent whose project passed 1,000 tool calls gets `ep_burn`. The labels expire 5 minutes after the app stops. herdr shows labels only where its `config.toml` asks for them. Add the names to the sidebar rows, for example:

```toml
[ui.sidebar.spaces]
rows = [["state_icon", "workspace"], ["branch", "git_status"], ["$ep_5h", "$ep_7d"]]

[ui.sidebar.agents]
rows = [["$ep_burn"]]
```

Keep your own rows and add the `$ep_…` names to them. The app never changes herdr's config. To turn the herdr part off, start the app with `EASY_PERSONAL_HERDR=off`.

To see whether Claude actually reads the app's findings, run `easy-personal-rs adoption` (add `--weeks 8` or `--json`). It prints, per week, how many sessions there were and how many of them called an easy-personal MCP tool.

To remove the package:

```bash
sudo apt remove easy-personal-rs
```

Your store, timer and MCP registration stay. The details are in [`rust/packaging/README.md`](rust/packaging/README.md).

### Python app

The Python app is the second option. You need Python 3.11 or newer, [uv](https://docs.astral.sh/uv/) and Node.js. The dashboard page is built from `web/` and is not in git, so build it before you install.

```bash
git clone https://github.com/thunderkds/easy-personal-mcp.git
cd easy-personal-mcp
npm --prefix web ci && npm --prefix web run build
uv tool install --reinstall --no-cache .
```

Check the install:

```bash
easy-personal --version
easy-personal ping
```

The first command prints `0.4.0`. The install adds two commands: `easy-personal` and `easy-personal-launch`.

## Rust app (default from T062)

On Ubuntu, the Rust app `easy-personal-rs` is now the default. It replaces the MCP server, the daily ingest timer, the connectors and the dashboard. The Python app stays installed for one week as the way back. The numbered steps, the checks and the rollback are in [`rust/docs/CUTOVER.md`](rust/docs/CUTOVER.md). macOS and Windows are not planned.

## Quick start

### First ingest

Copy the metadata of your Claude Code sessions into the store. Claude Code deletes old transcripts after 30 days, so ingest often.

```bash
easy-personal ingest
```

Then read the numbers:

```bash
easy-personal usage
easy-personal usage --by project
easy-personal outliers
easy-personal warnings
easy-personal plan
easy-personal kit
easy-personal kit-findings --json
easy-personal store-check
```

`store-check [--json] [--full]` is a read-only health check of the store: file and `-wal` size, the schema version beside the newest migration the program knows, the verdict of `PRAGMA integrity_check` and `PRAGMA foreign_key_check` (the verdict only, never a row), the row count of every table, the newest record time and abstained count per source (`no data` when a source never ran) and the `store.sqlite.bak-v<N>` backups by name. It writes nothing and runs no migration. The default run stops after 1.5 seconds. On a store over 32 MB it runs `PRAGMA quick_check` and then usually reports `not fully checked`: run `easy-personal store-check --full` to get the integrity verdict (no time limit, it can take minutes, Ctrl-C stops it). Exit code: 0 healthy, 1 a problem was found, 3 not fully checked, 130 stopped with Ctrl-C. The dashboard serves the same answer at `GET /api/store/health` (never `--full`; `healthy` is `null` when not fully checked). `kit-findings` compares sessions with and without each Easy Kit MCP server (see Kit performance below; `--limit`, `--since`). `usage --by` takes `day`, `model`, `project` or `tool`. `usage --by project` and the MCP tool `usage_breakdown` put every scratch folder into one group named `Scratch` (with `scratch: true` and a `folders` list of the same numbers per folder name). A scratch folder is a project path under the system temp folder, a folder that no longer exists, a folder outside any git repo, or one inside a hidden folder; a gone worktree is still counted under its repo. The totals do not change. `usage` and `outliers` take `--since` and `--until` (ISO dates). `ingest --retention-days N` deletes events older than N days.

Group repos into workspaces and filter usage by one. A workspace counts events whose project path equals or sits under one of its repo paths. The name is a slug (`orphan` is reserved for the built-in workspace). The email is information only. The dashboard also serves the real projects that have usage but sit in no workspace at `GET /api/workspaces/unassigned` (all stored time, newest use first; read only).

```bash
easy-personal workspace add company --repo ~/work/app --repo ~/work/api
easy-personal workspace list
easy-personal workspace edit company --rename acme --add-repo ~/work/web
easy-personal usage --workspace acme
easy-personal workspace delete acme   # its connectors move to orphan
```

### Register the MCP server

Add easy-personal to Claude Code with the `claude` CLI:

```bash
claude mcp add --scope user easy-personal -- easy-personal mcp
```

Restart Claude Code. The server speaks stdio by default. For streamable HTTP, run the server yourself:

```bash
easy-personal mcp --transport http
```

It binds `127.0.0.1` and port 8765 unless you pass `--port`.

### MCP tools

The server has 12 tools. None of them writes config or returns a secret. Only `save_report` writes, and only a report to the store (see the prompt below).

- `ping`
- `usage_summary`
- `usage_breakdown`
- `session_outliers`
- `warnings`
- `improvement_plan`
- `kit_summary`
- `kit_findings`
- `connector_catalog`
- `connector_status`
- `connector_suggestions`
- `save_report`

### MCP prompt

The server also offers one prompt, `investigate`. In Claude Code, type `/mcp__easy-personal__investigate` (optional arguments `workspace` and `account`). It asks your own Claude session to read the warnings, the plan, usage by project and model for the last 7 days, and the session outliers. Then it explains what caused each warning and suggests at most 5 fixes, each with a number from a tool result. The last step asks your session to call `save_report` once with its summary (at most 2,000 characters) and fixes (at most 5, each at most 300 characters). The server refuses the whole call, naming the field, when a limit is passed, the scope is unknown or the text looks like a secret (a key prefix such as `sk-` or `AKIA`, a private-key header, or a run of 32 or more letters and digits). It then stores the report with its own numbers for every rule at that moment, and `GET /api/reports` and `GET /api/reports/{id}` (dashboard token needed) serve them with a before / now line per rule. The Warnings & plan tab shows them under **Saved reports**, newest first. An opened report shows its summary, its fixes and each rule as the value saved then next to the value measured now. The tab cannot edit or delete a report. This report text is the one text the store keeps, and it stays on your machine. The prompt text is fixed. The server calls no model and no network; your Claude Code session does the reasoning.

### Dashboard

```bash
easy-personal dashboard
```

This runs an ingest, then starts the page on `127.0.0.1` with a free port. It prints a URL like `http://127.0.0.1:<port>/#<token>` and opens your browser. The token is new on every launch. Press Ctrl-C to stop. The sidebar has six pages (T188): **Today** (what waits for you first, then one tile per page), **Sessions** (Live and Past), **Brain**, **Usage** (Overview with plan limits and this machine, Breakdown, Sessions, Fix plan; periods Last 24 hours, 7 days, 30 days, All time), **Kit** (Board, Workflow, Changes, Memory, Kit health) and **Setup** (Get started, Workspaces, Accounts, Scheduled jobs, Settings). T193: by default the sidebar shows only **Today**, **Usage** and **Setup**; Setup > Settings > *Show Labs pages* (Labs, kept in the browser) brings back Sessions, Brain, Kit and Scheduled jobs, and a link or alert that opens one of them still works. Under it, the *usage now* box shows the 5-hour and weekly limits of the account you pick, and today's tokens and cost. The Brain page puts its status line and *Pause* in the title row, the chat on the left and *Asks you*, *Windows* and *Ready tickets* on the right; in the box, `/` lists commands (`/status`, `/next`, `/questions`, `/requests`, `/report`, `/restarts`, `/read`, `/help`, `/clear` only show what the page holds; `/on`, `/off`, `/chat`, `/notify`, `/stop`, `/start`, `/send` and `/answer` act after you confirm, as the buttons do). The Rust app's **Brain** tab is a chat with the brain, from what easy-brain's files in `~/.easy-brain/` say. Its first screen is one header (on or off with *Pause*/*Resume*, the brain chat with *Start chat*/*Stop chat*, the *Needs me* count) and the chat: your requests as bubbles with their state, each one's answer as the brain's reply, the open questions as cards in *Asks you* beside the chat, and the box *Request to the brain* at the bottom. The chat is one timeline by time, oldest at the top: the last report, your requests and their answers, the questions and your answers, and the loop's last turn, each with its time. A request the brain has taken says "Thinking… since <time>" until its answer comes, or "Waits for the brain chat" when none runs. *Follow up* on an answer opens the box with that request quoted: what you send starts with `Follow-up to R<n>: "<its first 120 characters>"`. Below it comes *Needs me*: one item for each open question and for each line of the last report that waits for you with no question; a click on one brings its card or its report line into view. Then: the last report (a block for each repo, and the full text on request), the windows with the last loop turn, the last 10 restarts and the registered repos. It reads every 30 s while the page is open and visible, and stores nothing; a report, a name, a request, a question or an answer that looks like it holds a secret is not shown. Five things act, each after you confirm. *Questions* shows each open question of easy-brain with its options: after you choose and confirm, it runs your installed `easy-brain answer` for that one question. The round Send of *Request to the brain* (or Enter) gives the brain a request: it runs your installed `easy-brain request add -` with your text on its standard input, and the page then shows the request from easy-brain's own files: sent, picked up, or done with the answer, and why it waits when that is known. *Pause* and *Resume* run your installed `easy-brain off` or `easy-brain on`, and sessions that are already running keep running. *Start chat* and *Stop chat* run `easy-brain chat --detach` or `easy-brain chat --stop`: the chat goes on when this app ends, and ticket windows go on when the chat ends. *Stop* and *Start* in the row of one window run `easy-brain stop` or `easy-brain resume` for that window: its files stay, and it stays stopped until you start it again. *Open the brain chat* opens the brain chat's session in Live when Live lists it. *Settings* (read by easy-brain when you open it) shows the Claude Code profile, the registered repos with *Register a repo*, the brain folder (*Set up*, *Update the chat's instructions*), desktop notices, *Install the MCP server* for Claude Desktop, the loop interval, Remote Control and "Loop runs as code: on/off" (easy-brain's timer); each change runs one `easy-brain` command after you confirm, and none starts or stops the brain chat. With no `~/.easy-brain` folder the tab offers *Set up the brain folder*, which runs `easy-brain init`. The Rust app's top bar has a **Note** button on every page: it opens a small box, and *Save* runs your installed `easy-note add -- <text>`, so easy-note keeps the note and this app keeps none. The Rust app's **Workspaces** cards with repos have an **Add-ons** part: per repo, turn the easy-ui and easy-memory MCP servers on or off. After you confirm the shown command it runs `claude mcp add-json` or `claude mcp remove` with `--scope project` in that repo, which writes only the repo's `.mcp.json`; Claude Code then asks you once to approve the server. It never writes a settings or hooks file. The Rust app's **Changes** tab (also a *Changes* button on a Live session) reads a workspace repo's git changes: uncommitted, branch against `main`, one commit, or any two refs. It is view only: it never writes to the repo or runs a program the repo's git config names, and it shows file contents without storing them. The Rust app's **Workflow** tab (under `// kit`) draws a flow as one horizontal line of steps (name, parts, agents) with the checks between them. Two flows are built in: **Easy kit** (the kit's Stage 0 to Stage 5) and **Plain prompts (no kit)** (Understand, Plan, Change, Check, Ship). The live service puts each agent of a live session on a step and the page draws it: on Easy kit by the agent's own stage, its sub-agent type or the session's kit stage, on Plain prompts by the agent's newest matching call. Agents working in the last 5 minutes are highlighted, and the Easy kit line shows the board counts of the chosen scope by status. It reads only the live stream and the board, and stores nothing. Your own flows (another kit, or your own process) live in one owner-only file, `flows.json` in the app's data folder (`~/.easy-personal`, or `EASY_PERSONAL_HOME`); the Rust app serves them after the built-in flows and can write the file (`PUT /api/kit/flows/{id}`, `DELETE /api/kit/flows/{id}`, `PUT /api/kit/flow-projects`). The tab lists the flows in two groups, **Built-in** and **My flows** (with none yet, My flows says what one is for and offers **New flow**), and one bar of actions in the same order for every flow: **New flow**, **Copy**, **Edit**, **Assign to repositories** (the editor, at its Repositories part) and **Delete**; on a built-in, Edit, Assign and Delete are off ("Built-in: copy it to change it."); repositories are picked from the ones your workspaces hold. Each list field (agents, stages, skills, sub-agent types, tools, commands) offers the values your flows hold plus the names the app has already seen: the kit's, tools and shell commands from your stored sessions, and skills and sub-agent types from the live sessions (`GET /api/kit/flow-names`); you can still type any name. The live service also places the agents of a repo assigned to your own flow on that flow's steps, from each step's signals (stages, skills, agents, tools, commands), and counts the time at a step on that flow; a change to `flows.json` is used within a second, with no restart.

### Memory view

The Memory tab draws one project's memory notes as rings: `memory/MEMORY.md` in the centre, then the other kit notes, then Claude notes, then unresolved `[[links]]`. It reads the files live and stores nothing. A note body is never sent to the page.

If you use easy-memory, a fourth, outer ring draws the files its notes cite (the 30 most cited, bigger when cited more). A file that changed since the newest note that cites it, or is gone, gets a mark. A cited file that is also a kit memory note is drawn once, as that note. Click a node to see its path, how many notes cite it, the date of the newest one and its state. A panel beside the graph shows notes saved per day for the last 30 days, how often notes were injected into prompts, files not drawn and notes that could not be read. The project list shows the easy-memory note count beside the kit and Claude counts.

easy-memory is read as files in `$EASY_MEMORY_HOME` (else `~/.easy-memory`), never through its MCP server, and never written. From a note only its time and the file paths it cites are read. Its prompt, answer and session id are never read out, and neither is its `trash/` folder.

### Live view

The Live tab shows what Claude Code is doing now. It runs only while `easy-personal dashboard` is open. There is nothing to install. It adds no hooks and no OpenTelemetry, and it changes no Claude config file.

While the dashboard runs, a background tail follows the transcripts of every confirmed Claude account and checks for new lines about every 100 ms. It reads them through the normal ingest path. The tail and the scheduled ingest share one read position, so no event is counted twice. The page gets the new events over `GET /api/live` (Server-Sent Events). That route uses the same `127.0.0.1` and token guard as the rest of the API.

The tab shows:

- Active sessions, one **session row** for each session that wrote a record in the last 5 minutes (or has an open call), grouped by account. In the Rust app easy-brain's chat stands apart, at the top, under its account's name; its row and its chat are named **Brain chat** unless you named it. A row shows the project, a short session id, the attention badges below, active or idle with the time since the last record, and three bars for tokens (in + out), API-equivalent cost and tool calls, each with its number. A full bar is the largest value of that measure among the listed rows. An unknown model price shows "unknown price", never a bar for $0.
- The **kit stage** of a session as a chip on its row, such as `Stage 4 · code-review`. It is the stage of the newest `Skill` call whose skill is in a fixed map of the kit stages (0.5 to 5). There is no chip until the tail has seen such a call, live or in the warm start replay below. A slash command that you type is not seen.
- A feed of tool calls for one session at a time. Click a row, or press Enter or Space on it, to open the feed in place under the row. Click the row again, use its Close control or press Escape to close it. The feed lists the newest call first, the last 50, one line each: the time, who made the call (`main` or the sub-agent type) and the call with its label. A label is the skill name, the sub-agent type, the first word of a Bash command, or the MCP server and tool. Nothing else of a call's input is shown.
- Running totals of tokens and API-equivalent cost. An unknown model price is named, never counted as $0.

Each session can carry an **attention state**. The tail works it out, and the page only shows it as a badge that names the tool, a border and a count in the Live header. Active sessions with a state sort first. There are three states in the Python app and four in the Rust app (`rust/`, the fourth is **your turn** below):

- **failing**: one stream of the session ended its last 3 tool results in a row with an error. The next successful result in that stream clears it. A denied permission counts as an error. A stream is the main thread or one subagent.
- **waiting for you**: the session has an open `AskUserQuestion` or `ExitPlanMode` call. It shows at once. An open call is a tool call whose result has not arrived yet.
- **needs attention**: another open call is older than 10 minutes and the whole session (main thread and subagents) wrote nothing in that time. It means the call is hung or waits for a permission. A long subagent that keeps writing is not flagged.
- **your turn** (Rust app only): the main thread of a typed-work session ended its turn (`stop_reason` `end_turn`) and no later record came. A session started by the SDK or of unknown origin, and a subagent, never has it.

Two settings change the limits. Put them under `thresholds:` in `~/.easy-personal/config.yaml`:

```yaml
thresholds:
  live_failing_streak: 3
  live_open_call_minutes: 10
```

`live_failing_streak` is the number of failed results in a row (default 3). `live_open_call_minutes` is the age of an open call in minutes (default 10). Only the Live view shows attention states. The MCP tools and the CLI do not. The Python app sends no notification.

The Rust app adds two things for a waiting session. The Live view shows the question the session asks as plain text under its badge (the question only: never an option, a header or a plan; it is held in memory, never stored). And its `tray` command lists each session that is waiting for you, at your turn or failing as one clickable row in the tray menu (`question · <project> · <short session id>`, `plan to approve`, `your turn`, `failing`; at most 5, then `+N more in dashboard…`; the rows never hold question text). A click opens the dashboard on the Live view with that session selected. The tray's alerts add a desktop notification for *your turn*, raised only after the state has held for 60 s; a click on a notification does what a click on that row does, and a click on a notification that sums several alerts opens the Live view. A notification service without the capability `actions` gets the notification with no click.

The tail pairs a call with its result in memory only. It stores and sends no call id. An open call is dropped after 24 hours.

Two dashboards can run at once, and the scheduled ingest can run beside them. Each tab shows every new line, even when another process stored it first. A line that another process already stored is shown but not stored again, so the event count is the same as with one writer.

Warm start: when the dashboard starts, the tail replays each transcript file (main thread and subagents) that changed in the last hour, up to the saved read position. It replays them into session state only: totals, project, kit stage, open calls, failure streaks and sub-agent types. A session that is active, or has an open call, is then listed at once after a restart, with its whole-session totals. The replay adds nothing to the feed and stores nothing again, so the feed still shows only calls since the page opened.

Known limit: the warm start reads only files changed in the last hour, and only the last part of a very large file. A call that opened before `easy-personal dashboard` started, outside that replay, is not seen as open. Its session gets no state from that call.

The totals add up the listed session rows. The tab never shows message text, tool input or tool output, except the labels above. It shows only tool names, those labels, counts and times. Claude Code itself writes some records a little late, so an event can show up a second or two after it happened.

#### An open session (Rust app)

Click a row to open the session as a chat. The chat fills the window: a short header, the conversation, and the message box at the bottom. Only the conversation scrolls. A permission request, a question or a plan stands right above the message box. A long card scrolls as a whole, so *Allow* comes after the last line of the command. The list stays beside the chat as a narrow column with a **Filters** button that names the filters you set. On a phone the chat has the whole width, and the arrow goes back to the list.

A bubble on the right is something you wrote. Messages that a program wrote, such as a report of a helper or a loop tick, are one grey line, "12 automatic updates". Click it to read them. In the brain chat the line also holds what Claude said and did in answer to them, "3 automatic updates · 2 answers · 4 steps"; Claude's newest answer stays in view. A message whose writer is not certain stays in full view on the left, with a small label.

The header has the name, the project and branch, the state in words, **Changes**, **Details** and **Stop**. **Details** holds the rest: the session id, account, folder, changed files, *Rename*, *Context*, *Resume in app* or *Fork in app*, *Close* for an ended session, and the sub-agents. For a session you started in the app, the model, mode and effort are in the message box, beside **Interrupt** and **Send**. A past session opens in the same way, read-only.

A Claude Code session that runs in a terminal has the same message box and round **Send** button, when its account answers from the app (Settings, *Answer terminal sessions from the app*). A short line under the box says when the text goes in: at the end of this turn, now while Claude waits for you, or at the end of the next turn of an idle session. A text that waits for its turn stands above the box with *Edit* and *Cancel queued text*; it is kept in memory only. *Hand back to terminal* and *Reply from the app* are small buttons beside **Send**. When answering is off, the box's place says so, with **Turn on in Settings**, and a session that runs already must be started again after you turn it on (for the brain chat: *Stop chat* and *Start chat* on the Brain page).

#### Terminal sessions (Rust app)

**New session** offers **Chat** (the default) or **Terminal**. Terminal runs your own interactive `claude` in a terminal drawn inside the Live page (xterm), for the repo, account, model and permission mode you pick. There is no prompt field: a permission request or a question shows in the terminal, not as a card. A phone gets an on-screen key row (Esc, Tab, Ctrl-C, Enter, the arrows). Every page that opens the session can type, and the panel says how many pages are attached. The screen is shown and never stored: the app keeps it in memory while the session runs, and drops it when the session has ended and its panel is closed, and at exit. The page keeps nothing of it. **Stop** closes the terminal; quitting the tray ends the session. The Terminal choice shows only when the app has the terminal routes.

#### Past sessions and names (Rust app)

`GET /api/sessions/past` lists past sessions from the store's metadata only (no message text): `id`, `project` (folder name), `branch`, `first` and `last` event time, `kind`, `account` (label), `model` and your `name`, newest `last` first, 50 a page. Filters: `project` (a folder name or a full path, matched exactly), `branch`, `from`, `to` (ISO 8601 date or datetime; no offset means local time), `kind` (`terminal` or `headless`) and `account` (id or label). `next` in the answer is the `before` value for the following page; it is `null` on the last page. A bad value is a 400 with one fixed line that never echoes your input.

With no `from`, a page covers the **last 30 days** (the 30 days before `to` when you give one), so that the time index serves it, and the answer says so in `window: {from, to, default: true}`. Any `from`, however old, lifts the window (`default: false`). Inside a window, `first` and `last` are the first and last event in it.

Known limit: the store cannot tell an app session from a headless `claude -p` run, because both write the entrypoint `sdk-cli`. So `kind` is `headless` for every `sdk*` entrypoint and `terminal` for any other, and there is no `app` kind. The Live page marks an app session from the app-session list it already has.

`PUT /api/sessions/{id}/name` with `{"name": "<text>" | null, "confirmed": true}` sets or removes your own name for a session (1 to 80 characters after hidden characters are removed and line breaks become spaces; a longer one is refused, not cut). The names live in one owner-only file, `session_names.json`, in the data folder (at most 2,000; the oldest goes first). A bad entry in that file, or a top-level key other than `names`, is skipped when the names are shown. A file that cannot be used (a symlink, a mode others can write, not your user's, too big, not valid JSON) shows no names. A `PUT` over either kind of file is refused with a 500 and one line, and the file is left as it is, so nothing in it is lost: fix or remove it. The name is shown in the past list and on the Live snapshot of that session, and goes to no log, MCP tool, CLI output, tray row or notification.

### Kit view and report folders

The Kit tab has a **Kit by workspace** block, with one row for each workspace except `orphan`. It reads only what is already stored, and it follows the account and the period that you picked.

- easy-verifier: how many repos of the workspace have a score, the lowest score with its repo folder name, the mean of the scored repos and the time of the newest report. A repo with no score counts as no score, never as 0. A workspace with no scored repo says "no data".
- easy-ui: the sessions in the period that called an `mcp__easy-ui__*` tool, the number of those calls and the time of the last one. A workspace with no call says "not used". The easy-ui check results (passed, failed, actions) stay overall, labelled "not split by workspace", because a session file names no project.

Under each workspace row the block lists the **report folders** of its repos, as a reference only. A report folder is a folder directly inside a workspace repo (for example `reports` or `smoke-reports`) with `report` in its name. A line shows `<repo folder>/<report folder>`, the number of files in it, how many of them are `session-*.json` files and the newest file time. It never shows an absolute path. A workspace with no such folder says "no report folders".

Click a report folder line to list its files, newest first. Click a file to open it in a new tab. Only `html`, `htm`, `md`, `txt`, `json`, `png`, `jpg`, `jpeg` and `pdf` files open, up to 10 MB. The page fetches the file with the dashboard token in a header and opens it as a `blob:` page, so the token is never in a URL. The report keeps its own CSS and shows its embedded `data:` screenshots. A script in a report does not run. Nothing is written, moved, deleted or stored.

### Scratch folders and unassigned repos

In Usage, the project lists put every throwaway folder into one `Scratch` row: a folder under the system temp folder, a folder that is gone and belongs to no repo, a folder that is not inside a repo, or one in a hidden folder. Click the row to list its folders with their own numbers. The Workspaces page lists every repo with usage that is in no workspace, with its sessions, cost and last-used date. Pick a workspace in the `Add to` control of a row to add the repo to it. The row then leaves the list.

### Kit performance

The MCP tool `kit_findings` and the command `easy-personal kit-findings` answer one question: which Easy Kit servers are linked to cheaper or better sessions on your own history. The four kit servers are easy-ui, easy-verifier, easy-context and easy-memory. A session used a kit server when one of its tool calls is named `mcp__<server>__...`. Subagent calls count for their session.

```bash
easy-personal kit-findings
easy-personal kit-findings --json --limit 5 --since 2026-10-01
```

The comparison is like with like. A session that used a kit server is compared with sessions that did not, in the same project, with the same main model and a similar number of tool calls. Sessions with no tool call are not compared. Three measures are compared: tokens per tool call, API-equivalent cost per tool call and the share of good results. Raw totals are not compared, because a long session always has more tokens.

A **good result** is a session that has a commit on its own git branch between its first event and 30 minutes after its last event, and a tool-error rate of at most `kit_error_rate` (failed tool results divided by tool calls). A session on `main`, `master` or `HEAD`, or with no branch, has an unknown result. It is not a bad result. A session whose errors were never counted also has an unknown result.

The result has three lists:

- `findings`: comparisons where the server side is better by at least 5 %. Each one has a fixed habit text, such as use the server before you start. At most 3 are returned (`--limit`, up to 10).
- `other`: every other comparison that has enough sessions. It has the same numbers and no habit. A gap smaller than 5 % goes here.
- `not_enough`: servers that have fewer than 10 pooled sessions on either side, with their session counts.

A comparison needs at least 10 pooled sessions on each side. The text always says "linked to", never "caused": the numbers show a link in your history, not a cause. Nothing is stored: the result is worked out from the event store on every call. No LLM writes any text.

Set the limit for a good result under `thresholds:`:

```yaml
thresholds:
  kit_error_rate: 0.04
```

The default 0.04 is the median tool-error rate of the owner's sessions. The git check reads local branches only, never fetches, and stops after 2 seconds. Whatever it did not check in time is unknown.

The kit kernel's `wake` skill will read `kit_findings` at session start and add at most 3 lines from `findings`. That change belongs to the kernel repo (XR-2) and is not shipped yet. Until then, ask Claude to call `kit_findings`, or run the command.

## Schedule

Run ingest every day with a systemd user timer:

```bash
easy-personal schedule install
```

Preview the unit files first with `easy-personal schedule install --dry-run`. Without a systemd user session, the command prints a cron line and exits with 1. Add `--retention-days N` to prune old events on each run. Check the timer and remove it:

```bash
systemctl --user list-timers | grep easy-personal
easy-personal schedule remove
```

The timer has no shell environment. Put settings in `~/.easy-personal/config.yaml`, not in environment variables.

## Connectors

A connector starts a provider's MCP server for Claude Code and keeps its secrets in the OS keychain. Claude Code runs `easy-personal-launch exec <id>`. The launcher reads the keychain and passes the secrets to the server as environment variables. No secret is in `~/.claude.json` or in a command line.

You never run the launcher by hand. This is the command that Claude Code starts for a connector with the id `slack`:

```bash
easy-personal-launch exec slack
```

Each connector belongs to one workspace and has two names. Its **id** (for example `c1a2b3c4d`) is fixed: it names the keychain item and the launcher argument. Its **alias** is the name in Claude Code. The default alias is `<workspace>-<provider>`, for example `company-slack`. A workspace holds at most one connector per provider.

The catalog has five providers:

- Email: `gmail`, `sendgrid`
- Messaging: `slack`, `teams`, `discord`

```bash
easy-personal connector list
easy-personal connector add slack --workspace company
easy-personal connector add gmail --workspace company --alias work-mail
easy-personal connector sync
easy-personal connector sync --account 2 --yes
easy-personal connector move c1a2b3c4d side
easy-personal connector alias c1a2b3c4d team-chat
easy-personal connector alias c1a2b3c4d --default
easy-personal connector remove c1a2b3c4d
easy-personal doctor
```

- `connector list` shows the catalog by category, then your connectors (id, alias, provider, workspace). It never shows secret values.
- `connector add` asks for each field, shows what it will change, then asks you to confirm. Add `--yes` to skip the question. It writes the keychain item and stores the connector. It does not change Claude Code. `--workspace` is required. `--alias` sets the Claude Code name.
- `connector sync` shows the plan for each confirmed Claude account: which aliases it will add or remove. Then it asks you to confirm and runs `claude mcp add-json` or `claude mcp remove` with `--scope user` in that account. `--account` limits it to one account. It only removes aliases that it added itself. After `account ignore`, sync removes every alias it added to that account. If an MCP server with the same name already exists, sync refuses that step and changes nothing.
- `connector move` puts a connector in another workspace (`orphan` allowed). It is refused if the target already has that provider. A default alias follows the new workspace name; a custom alias stays. `connector alias` sets a custom alias, or `--default` resets it to `<workspace>-<provider>`. `workspace edit --rename` changes every default alias of that workspace; `workspace delete` moves its connectors to `orphan` and removes them from every account. Each of these shows the plan, asks you to confirm (`--yes` skips it) and then changes only the Claude Code entries (remove the old alias, add the new alias, same id). The keychain is never touched. A connector in `orphan` is active in no account; `connector move <id> <workspace>` assigns it again.
- `connector remove` removes the alias from every account, then deletes the keychain item and the connector. A connector from before workspaces (for example `slack`) is removed only if its Claude Code entry starts `easy-personal-launch`; any other name is refused and nothing is removed.
- `doctor` checks the keychain backend, the `claude` CLI and the connector entries. For each account it checks that every alias it added is still there and still starts the launcher. It reports drift and never removes anything. It exits 0 when all pass.

`connector sync`, `connector remove` and `doctor` need the `claude` CLI on `PATH`. `connector add` and `connector remove` need a keychain backend such as the Secret Service. Without `claude`, `sync` and `remove` write nothing and print the commands to run later. Restart Claude Code after a change.

## Agent accounts

`easy-personal` finds your agent config folders: `~/.claude*` that hold `projects/` or `settings.json`, and `~/.codex*` that hold `config.toml`. Files such as `~/.claude.json` are never accounts. A new folder starts as `detected`. `~/.claude` is confirmed on its own as "Claude default".

```bash
easy-personal account list --by provider
easy-personal account confirm ~/.claude-work --label "Claude work"
easy-personal account ignore ~/.codex
easy-personal account add /mnt/backup/claude-old
easy-personal account use 2 company personal
```

- `account list` finds new folders, then prints every account with its provider, label, folder and status. `--by provider` groups by provider; `--by account` (default) gives one flat list. A folder that is gone shows as `missing`; its row stays.
- `account confirm` names an account (1 to 60 characters). Run it again with a new label to rename.
- `account ignore` hides an account from re-detection. It refuses the default account.
- `account add` accepts a folder anywhere, only if it passes the same content check.
- `account use` sets the workspaces that a confirmed Claude account uses. Give no workspace to clear the list. Codex accounts and the `orphan` workspace are refused. Then run `connector sync` to write the change into that account. The default account `~/.claude` writes to `~/.claude.json`; every other account writes to `<folder>/.claude.json`.

`account ignore` refuses the default `~/.claude` account. The dashboard serves the same data at `/api/accounts`.

On the Agents page, **New account** makes a Claude account for you: you give a name (lower-case letters, digits and `-`, up to 30, for example `work`), and the app makes the folder `~/.claude-work` (only you can open it) with an empty `settings.json`, then shows the command to sign in, `CLAUDE_CONFIG_DIR=~/.claude-work claude`. It refuses a name when anything already exists at that path, and it never changes an existing folder. If something fails after the folder is made, the app removes that folder again. **Remove** on a confirmed account is the same as `account ignore`: the account leaves the list (it waits under "Removed") and stops receiving connectors, but its folder and past usage stay, it is never found again by detection, and the default account cannot be removed. **Use this account** on a removed account brings it back. The route is `POST /api/accounts/create` with `{"name": "work"}` and needs the dashboard token like every write.

### Plan limits on the Agents page

Claude Code never saves your plan limits (5-hour and 7-day usage) to disk. They exist only in the JSON that Claude Code sends to your status-line script on stdin. To show them on the Agents page, add this one line to your status-line script. Put it after the line that reads stdin into `$input`:

```bash
f="${CLAUDE_CONFIG_DIR:-$HOME/.claude}/easy-personal-limits.json"; printf '%s' "$input" | jq -c 'select(.rate_limits) | {five_hour: (.rate_limits.five_hour | {used_percentage, resets_at}), seven_day: (.rate_limits.seven_day | {used_percentage, resets_at}), written_at: now}' > "$f.tmp" && [ -s "$f.tmp" ] && mv "$f.tmp" "$f"; rm -f "$f.tmp"
```

The line needs `jq`. It writes to a temporary file, then moves it, so the dashboard never reads a half-written file. `/api/accounts` returns the snapshot as `limits` in each account's `status_line`: per window `used_percentage`, `resets_at` (UTC) and `stale`, plus `written_at`. A window is `stale` once its reset time has passed. A missing or broken file gives `limits: null`. The dashboard only reads this file; it never changes your status line.

## Agent runs (optional, off by default)

The app can start Claude Code on this machine for you, for one fixed job: *investigate*. Claude reads your usage and warnings through the MCP tools and saves a report, which shows first in *Saved reports* on the Warnings & plan page.

- **It is off until you turn it on.** Open **Settings** in the dashboard, choose one of your confirmed Claude accounts, and confirm. The same choice is offered once, the first time you open the app. **Turn off** in Settings ends it.
- **Run investigate** (Warnings and plan) starts a run for the page's workspace; **Stop** ends it. A run is stopped after 10 minutes.
- **It uses an account you already logged in to Claude Code**, through Claude Code on this machine. A run counts against that account's plan limits.
- **The app never reads your login.** It starts `claude` with that account's folder and reads nothing from its credentials.
- **Linux and the Rust app only.** The Python dashboard shows no Settings block and no Run block.

## Configuration

Settings live in `~/.easy-personal/config.yaml`. The file is optional. An environment variable wins over the file.

```yaml
ui:
  reports_dir: ~/path/to/easy-ui/reports
verifier:
  reports_dir: ~/path/to/easy-verifier-reports
thresholds:
  cache_hit_low: 0.4
  live_failing_streak: 3
  live_open_call_minutes: 10
  kit_error_rate: 0.04
```

- `ui: reports_dir:` is the easy-ui report folder. Without it, UI checks show as no data.
- `verifier: reports_dir:` is the easy-verifier report folder. The default is `~/.easy-verifier-reports`.
- `thresholds:` overrides a rule threshold by rule id. The rules are in `src/easy_personal/data/rules.yaml`. It also takes `live_failing_streak` and `live_open_call_minutes` (see Live view) and `kit_error_rate` (see Kit performance). A value that is not a number is refused.

| Variable | Meaning |
| -- | -- |
| `EASY_PERSONAL_HOME` | Data folder instead of `~/.easy-personal` |
| `EASY_PERSONAL_CLAUDE_PROJECTS` | Transcript folder instead of `~/.claude/projects` |
| `EASY_PERSONAL_UI_REPORTS` | Same as `ui: reports_dir:` |
| `EASY_PERSONAL_VERIFIER_REPORTS` | Same as `verifier: reports_dir:` |
| `EASY_PERSONAL_AGENT_ROOT` | Folder scanned for `.claude*` and `.codex*` accounts (default: your home folder) |
| `EASY_PERSONAL_CONTEXT_URL` | easy-context MCP URL. The default is `http://127.0.0.1:8767/mcp` |

## Upgrade and rollback

To upgrade, pull the new code, rebuild the page and reinstall. Always use `--reinstall --no-cache`. Without it, uv can reuse an old build of the same version.

```bash
git pull
npm --prefix web ci && npm --prefix web run build
uv tool install --reinstall --no-cache .
```

The first command that opens the store applies the pending migrations. Version 0.4.0 moves a store from version 7 to 8 (`m0008_tool_errors`). It adds the column `tool_error_count`, the number of failed tool results in each user record, which the kit performance comparison needs. The migration leaves `store.sqlite.bak-v7` beside the store. The earlier move from version 6 to 7 (0.3.0) left `store.sqlite.bak-v6`.

The next ingest re-reads every Claude Code transcript that is still on disk and fills in the error counts. It adds no row. On a large store this takes about 20 to 45 seconds, once. Error counts of deleted transcripts stay unknown, never 0, and the sessions that need them are not scored. The Live view and the Memory view need no config change.

Before an upgrade, back up the store so you can roll back:

```bash
cp -p ~/.easy-personal/store.sqlite ~/.easy-personal/store.sqlite.backup
```

To roll back, remove the connectors you added since the deploy and the timer, uninstall the tool and restore the store. The 0.3.0 program refuses a version 8 store ("newer than this program"), so restore the store first. Use the backup you made before the upgrade, or the `.bak-v7` file that the migration left, then install the 0.3.0 program:

```bash
easy-personal connector remove slack
easy-personal schedule remove
uv tool uninstall easy-personal-mcp
cp -p ~/.easy-personal/store.sqlite.backup ~/.easy-personal/store.sqlite
```

To restore from the migration's own copy instead, use `cp -p ~/.easy-personal/store.sqlite.bak-v7 ~/.easy-personal/store.sqlite`. Stop the dashboard first. Then install the 0.3.0 program from its tag. A store that went back to version 7 migrates again on the next 0.4.0 run.

The full deploy, health check and rollback steps, and the common failures, are in [`RUNBOOK.md`](RUNBOOK.md).

## Development

```bash
uv run pytest -q
uv run ruff check .
npm --prefix web test
```

Tests never touch your real `~/.claude/`, keychain or `~/.easy-personal/`. The tests use `EASY_PERSONAL_HOME` and fixtures.

## Easy Kit

Part of the Easy Kit family: kernel [easy-kit](https://github.com/thunderkds/easy-kit),
plug-ins [easy-ui-mcp](https://github.com/thunderkds/easy-ui-mcp),
[easy-verifier-mcp](https://github.com/thunderkds/easy-verifier-mcp),
[easy-context-mcp](https://github.com/thunderkds/easy-context-mcp).
