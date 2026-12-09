# Session report — <YYYY-MM-DD> · session <session id short>

> One file per session loop run under a session tag (`docs/claude-md/tracks.md` `### Session tags`,
> **Session report**). After the first ticket ends, the Supervisor copies this template to
> `tasks/SESSION_REPORT_<YYYY-MM-DD>_<session id short>.md` (the first 8 characters of the session id),
> replaces every <...>, and updates it after each ticket. It shows the file when the user asks; when the
> loop ends, the same text is its last chat message. No hook writes or reads this file. Each ticket keeps
> its own final report.

**Tag:** `<[admin] | [ticket]>` · **Ended:** <still running | no ticket ready and none runs | `[stop]`>

## Parked

| Ticket | Reason | Needs from you |
|--------|--------|----------------|
| <ID, or `None`> | <why it is parked> | <the question to answer, or the action to take> |

## <ID> — <title>

**Outcome:** <merged at `<sha>` | paused: `<reason>` | verify `<verdict>`>

| # | Acceptance Criteria | met / not met | Evidence |
|---|---------------------|---------------|----------|
| 1 | <criterion, as the TASK_GUIDE words it> | <met / not met> | <test name, `path:line` or report row> |

<!-- Repeat the `## <ID> — <title>` section, its Outcome line and its table for each ticket the loop
touched, in the order the loop picked them. -->
