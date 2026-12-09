# TASK_REVIEW — T173: Scheduled jobs 2 — a usable Jobs screen: new job, presets, schedule preview, actions, empty state

> **Safety rule for every run of this task, also `/verify`**: start the app only with a temp `HOME`, a temp `XDG_CONFIG_HOME`, an
> empty folder as `EASY_PERSONAL_AGENT_ROOT` and a temp `EASY_PERSONAL_HOME` (see T158), with T172's fake `systemctl`, `journalctl`,
> `claude`, `easy-brain` first on `PATH` (`tasks/T173_real_run.sh` does all of it). Never run `systemctl --user` on the owner's session,
> the installed `easy-brain` or the real `claude`. Push nothing.

> Sibling of `tasks/TASK_GUIDE_T173.md`. "Supervisor's test-first steps", "Supervisor's real run" and "Supervisor's UX check" are by the
> Supervisor (who wrote the code); the rest is filled by the reviewer (fresh context).

---

## Supervisor's test-first steps

- Branch `T173` from `main` `cec2d4db`; board row In Progress `839a5bf9`.
- `web/src/JobsView.test.jsx`: new `describe('Scheduled jobs made by the app (T173)')` (15 tests) and the old empty-message test
  changed on purpose (pin-test pre-flight: "No agent jobs found." is UX-07's text, now "No jobs made outside this app found." in the
  second section, and the empty state of AC 1 above it). The six column texts of the old table are kept (their test is unchanged).
  Run against the old `JobsView.jsx`: `Tests  15 failed | 7 passed (22)` (every new test, and the changed empty-message test).
- `03d079f3` (code): `web/src/JobEditor.jsx` (new), `web/src/JobsView.jsx`, `web/src/app.css`, the test file, and the real-run rig
  `tasks/T173_real_run.sh` + `tasks/T173_drive.mjs`. `web/src/api.js` not changed (the calls use `getJson`, `sendJson`, `getDiff` as they are).
- A test helper bug found while going green (`[status, body]` pairs were sent as bodies) was fixed in the helper, not in the code.
- One run in ten of the full suite failed `pauses, resumes and runs a job now`: the Run now focus check did not wait for the focus
  effect. Now in `waitFor` like the other focus checks. Also seen once in those runs: `FlowEditor.test.jsx` "asks once before it deletes"
  (not touched by this task; the T163 kind of flake).
- Verification Command on `03d079f3`: `npm test` `Tests  2336 passed (2336)` three runs in a row; `npm run build` `✓ built in 282ms`
  (the usual chunk-size warning); `git status --short` clean after it (the build output is ignored). No lint script in `web/`.

Choices the reviewer should check:
- **What to run is a radio group of the three presets, not T166's pick-or-type control** (guide AC 2 says "T166's control over T172's
  presets"). The guide was written on 2026-12-08, before the owner's D2 = A (2026-12-09): only the presets, free text only as a
  preset's prompt, never a command line. A pick-or-type box would offer typing a command the server always refuses. The free input
  is the Prompt field. Flagged to the owner in the close-out.
- Own jobs are cards at every width (`ul.job-cards`), not rows of the old table: they hold seven facts and five actions. Jobs made
  elsewhere keep the old six-column table, which turns into label/value rows under 40rem (UX-18) by CSS only (`td[data-label]::before`).
- The next-runs preview is asked 300 ms after the last schedule change (`POST /api/jobs/preview`), an older answer dropped; a refusal
  shows by the schedule field (Calendar for Custom, else under the When group). A save refusal shows by the field its first words
  name (`fieldOf`: `name`, `a job with this name`, `preset`, `claude was not found`, `repo`, `account`, `prompt`, `schedule`) and
  once in the summary (`role="alert"`); a field error is not an alert itself, so it is read once.
- Run now sends `{confirmed: true}` on one click (T172's route needs it); only Delete asks first (guide SC 4). Pause/Resume send `{}`.
- After each action the list is read again (not after Run now: a run does not change the row at once). Focus: Pause → Resume of the
  same job, Resume → Pause, Run now stays, Delete → New job, Keep it → Delete, Save → Edit of the saved job, Cancel → the button that
  opened the form. A refused action keeps the focus on its button and shows the server's one line.
- Account choices: the confirmed `claude` accounts of `/api/accounts?by=account` (as Settings), "Default account" sends no `account`.
  Repos: every repo path of `/api/workspaces` (the server needs the absolute path), plus the job's own repo on Edit.
- A hand-edited own job (`editable: false`) shows `Read-only: <reason>` and no button (the server answers 409 to every write on it).

## Supervisor's real run

`tasks/T173_real_run.sh` (from `rust/`, after `cargo build -p easy-personal-rs --bin easy-personal-rs` and `npm run build`): this
worktree's binary serves this branch's build (`--static-dir src/easy_personal/dashboard/static`) with `env -i`, temp `HOME`,
`XDG_CONFIG_HOME`, `EASY_PERSONAL_HOME` (copy of `rust/parity/store-v11.sqlite` plus one workspace repo), empty agent root,
`PATH=<fakes>:/usr/bin:/bin`; fakes: `systemctl` (logs, makes the wants link), `journalctl` (two lines, one with `sk-…`), `claude`,
`easy-brain`, `crontab` (one `claude` line); real `systemd-analyze` only for `calendar`. Headless Chrome over CDP, the same flow at
1280 and 375 (token never printed). Output of the last run:

```
== width 1280 / == width 375 (same lines at both)
next runs: Thursday, December 10 at 08:00 AM | Friday, December 11 at 08:00 AM | Saturday, December 12 at 08:00 AM
custom refused: schedule is not a calendar systemd can read
focus after save: Edit: Morning check
output: 2026-12-09T08:00:00+0700 host claude[1]: done / (hidden: looks like a secret) / A line that looked like a secret is hidden.
after pause: focus Resume: Morning check; status Morning check is paused.
after run now: Morning check started.
after delete: focus New job; status Morning check is deleted.
under 44px in the form (375): none     under 44px in the list (375): none
sideways scroll: false on every shot at both widths
== calls (per width)
systemctl --user show-environment / daemon-reload / enable --now easy-personal-job-<id>.timer
journalctl --user -u easy-personal-job-<id>.service -n 50 --no-pager -o short-iso
systemctl --user disable --now <timer> (pause) / start --no-block <service> (run now) / disable --now <timer>, daemon-reload (delete)
== unit files left: timers.target.wants (empty)
```

The fake `systemctl list-timers` answers `[]`, so the rig's own job shows Next run "—" (the page test covers a real next run).

## Supervisor's UX check (ux-evaluate, 375 and 1280)

Screenshots (scratch): `/tmp/claude-1000/s/132083067259/scratchpad/shots/{empty,form,form-bad,list,output,paused,confirm,deleted}-{375,1280}.png`, all read.

| Row / check | Verdict | Reason |
|---|---|---|
| understand jobs: empty | pass | `empty-375/1280`: the two-line text with the 08:00 example and the green New job under it |
| make a job: New job, fill, Save | pass (next run: page test) | `list-*`: Morning check card with What/When/Next/Last/result; "Job saved."; Next run "—" only because the fake gives no timer state |
| check a job: a row | pass | `output-*`: last run "never", result "—", Output opens the two lines, the hidden one said |
| phone: rows become cards, no sideways scroll | pass | `deleted-375`: the cron job as label/value rows; own jobs are cards; scrollWidth = width on every shot (UX-18 fixed) |
| UX-07 (Scheduled part) | fixed | empty state says what jobs do, with an example and New job |
| B-a primary action in view | pass | New job (accent, only filled button) in the first screen at both widths; Save job sticky at the form's end |
| B-b hierarchy | pass | Scheduled jobs > Jobs made here > cards > Made outside this app |
| B-c spacing | pass | form uses the flow editor's fieldsets, grid and hints; cards on one grid |
| B-d targets ≥ 44 px at 375 | pass | measured: none under 44 px in the form or the list at 375 |
| B-e readable | pass | body text and hints in the existing tokens; no new colour |
| B-f states | pass | empty, loading (existing), error (existing alert), success ("Job saved.", "… is paused.") |
| B-g feedback | pass | status line after every action; refused lines by the field and in the summary (`form-bad-*`) |
| B-h phone layout | pass | radios stack, two-column grid becomes one, table becomes rows |
| B-i one visual language | pass | one accent, the flow editor's buttons and radius; Delete in the danger style |

---

## Reviewer

(fresh context — to be filled)
