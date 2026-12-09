# 0013. Scheduled jobs the app makes: systemd user timers, preset commands only

**Status**: Accepted
**Date**: 2026-12-09
**Deciders**: thunderkds (owner), Supervisor
**Related**: US-019 · FR-040 (amended), FR-159 · NFR-002, NFR-003, NFR-008 · T172 (server), T173 (screen) · PRD question 56

---

## Context

The owner, 2026-12-08, via the brain: "the scheduled jobs in the personal, I dont know the way to use it, no setting up, nothing to do". FR-040 says the app "never creates, edits, starts or stops a job". The Jobs view lists the owner's timers and crontab lines, read-only, and shows only the first word of each command.

The owner was asked two questions (T172 guide, D1 and D2) and answered on 2026-12-09:

- **D1 = A**: the jobs live as systemd user timers, one `easy-personal-job-<id>.service` and `.timer` pair in `~/.config/systemd/user/`, with `Persistent=true`.
- **D2 = A**: a job runs only a preset from a fixed list. Free text is only a preset's prompt or argument, never a command line.

Gate: (1) hard to reverse: partly (files on the owner's machine, run by systemd without the app); (2) surprising without context: yes (FR-040 said never); (3) genuine trade-off: yes (power against a scheduled command line). 3 of 3: DDR.

---

## Decision

1. **Where** (owner, D1-A). A job the app makes is a pair of unit files, `easy-personal-job-<id>.service` and `easy-personal-job-<id>.timer`, in the user unit folder (`$XDG_CONFIG_HOME/systemd/user`, else `~/.config/systemd/user`). `<id>` is 8 random lowercase hex characters. The timer has `Persistent=true`, so a run missed while the machine was off runs at the next start. The output goes to the user journal. The jobs run without the app.
2. **What** (owner, D2-A). The presets are `claude` (`claude -p <prompt>` in a registered workspace repo, with a chosen confirmed Claude account, under the agent run's account rules), `ingest` (this program's `ingest`) and `brain-next` (`easy-brain next`). The prompt is the only free text that reaches a command, as one argument. `ExecStart` is an argument list with every word quoted and escaped for systemd, so a quote, a `$`, a `%`, a `;` or a line break in the prompt never makes a second word, a variable, a specifier or a second line.
3. **Which jobs are the app's**. A job is the app's only when both files carry the app's marker line, the service holds the job's settings as one JSON comment line, and rendering those settings again gives both files byte for byte. A file edited by hand, or any other timer, is shown read-only with the reason. No write route acts on it.
4. **Actions**. Create and edit write both files (mode 0600, written to a temporary file, then renamed), then `daemon-reload` and `enable --now` (create), or `restart` the timer when it is on (edit). Pause is `disable --now` of the timer; resume is `enable --now`; run now is `start --no-block` of the service; delete is `disable --now` of the timer, both files removed, `daemon-reload`. Every call is an argument list of a fixed allow-list (`systemctl --user`, `systemd-analyze calendar`, `journalctl --user -u`), with no shell, in its own process group, with a time limit, one write at a time (a second one is a 409).
5. **Schedules**. Hourly, daily at HH:MM, weekdays at HH:MM, weekly on a day at HH:MM, or a custom `OnCalendar` value. `systemd-analyze calendar` checks each value and gives the next 3 runs for the preview.
6. **Ninth NFR-002 exception** (owner, D2 and the request "reports each job's ... output"). For the app's own jobs only, the Jobs page shows the job's settings with the prompt, and, on request, the last 50 lines of its journal output. Both are read on demand; the app keeps no copy outside the two unit files (which hold the prompt, in `ExecStart` and the settings line), and never logs, caches or sends them to the tray, a popup, MCP or the CLI. A prompt that looks like a secret is refused when it is saved. An output line that looks like a secret is shown as `(hidden: looks like a secret)`.
7. **Rust only** (AC 7). The routes exist only in the Rust app, like the Brain page routes. Python keeps FR-040 as it was. For a job the app made, the Rust list shows it as the app's own, and Python shows it as any other timer.

---

## Alternatives Considered

| Alternative | Why not chosen |
|---|---|
| D1-B crontab lines with a marker comment | No `Persistent=`, so a run is lost while the machine is off. Writing the crontab rewrites the owner's whole table. No journal, so output needs a log file the app must rotate |
| D1-C the app's own scheduler | Runs only while the app runs (owner: not recommended) |
| D2-B any command line | A typed command runs unattended on a schedule: far wider risk (owner chose A) |
| Settings in a separate JSON file under `~/.easy-personal/jobs/` | A second source of truth that can drift from the unit files. The marker line keeps one file per side, and a hand edit shows up |
| The prompt in a file read through `StandardInput=file:` | A third file per job. Quoting the prompt in `ExecStart` is exact and tested |
| `easy-personal save-report …` preset (named in D2-A) | Neither the Rust nor the Python CLI has a `save-report` command. Left out and asked again (PRD question 56) |

---

## Consequences

- A job the app made keeps running after the app is removed. Deleting it from the app removes it. By hand: `systemctl --user disable --now easy-personal-job-<id>.timer`, then delete both files.
- A `claude` job bills the account it names. Its unit unsets the known API-key and provider variables (`UNSET`); the agent run drops every `ANTHROPIC_*` by prefix, but `UnsetEnvironment=` takes no pattern, so a new `ANTHROPIC_*` name in the user manager's environment is not unset until it is added. It runs without a person, so a tool that asks for permission is refused (`-p` mode). A prompt may not start with `-` (`claude` would read it as an option).
- Any later change to the render (`UNSET`, the marker, the layout, `RUN_LIMIT`) makes every job saved by an older build read-only ("changed by hand") until it is saved again; the settings line's `v` is the place for a later re-save step.
- `Persistent=true`: resuming a paused job after a missed time runs it once at once (systemd's catch-up).
- `claude` and `easy-brain` are written into the unit as the absolute paths found when the job is saved. A program that moves later breaks the job until it is saved again.
- The page cannot edit a job whose files were changed by hand. The owner deletes or fixes it by hand.
- The Python dashboard shows app-made jobs as plain timers (first word only).
