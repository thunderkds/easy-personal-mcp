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

Reviewer: fresh context, Sonnet 5.5, 2026-12-09, from the repo only, on `bbbed085` (`main...bbbed085`). No `Skill` tool in this context:
`skills/code-review/SKILL.md`, `skills/code-review/references/security-reviewer.md` and `skills/ux-evaluate/SKILL.md` were read and followed
by hand (personas: correctness, testing, maintainability, standards, security, adversarial, over-engineering, ux-evaluate; no
performance, migration or api persona: no query, schema or route in the diff). Nothing was changed except this file. Safety rule kept:
only throwaway `HOME`/`XDG_CONFIG_HOME`/`EASY_PERSONAL_HOME`, empty agent root, fake `systemctl`/`journalctl`/`claude`/`easy-brain`/`crontab`
first on `PATH`; the real `systemctl --user`, `easy-brain` and `claude` were never run; no hook or gate refused any command.

### Verification output

`(cd web && npm test && npm run build)`, exit 0:

```
 Test Files  63 passed (63)
      Tests  2336 passed (2336)
vite v8.3.5 building client environment for production...
✓ 83 modules transformed.
✓ built in 247ms
(!) Some chunks are larger than 500 kB after minification.   <- the usual warning
```

`git status --short` empty after it. `npx vitest run src/JobsView.test.jsx` six times in a row: `Tests  22 passed (22)` each time (no flake seen).
`python3 scripts/lane_check.py tasks/TASK_GUIDE_T173.md main...bbbed085`: `lane: C2, 6 files, 1105 lines, EXCEEDS (lines 1105 > 500);
unpredicted: tasks/T173_drive.mjs, tasks/T173_real_run.sh, web/src/JobEditor.jsx, web/src/JobsView.test.jsx, web/src/app.css` (warn-only; most
lines are the test file, the new form and the rig; `JobEditor.jsx` was named in the guide with "(+ `JobEditor.jsx`)"; raised to the Supervisor, no finding).
Entry point `web/src/JobsView.jsx`: present. Stale-reference sweep: "No agent jobs found." now only in the guide's UX table and the changed
test's negative assertion; README, `site/`, `docs/claude-md/` say nothing to update.

### Reviewer's real run

Own rig `/tmp/claude-1000/s/132083067259/scratchpad/reviewer/rig.sh` + `drive.mjs` (same safety shape as the Supervisor's; the fake `systemctl`
also answers `list-timers` and `show` for an enabled job, so Next run and Last result show). The built binary of this worktree serves this branch's
build; headless Chrome over CDP at 1280 and 375. Output (the same lines at both widths unless said):

```
empty text: Scheduled jobs run a command for you at set times, e.g. a daily summary of yesterday's sessions at 08:00.
New job in first viewport: true        focus on open: Name
hourly next runs: Wednesday, December 9 at 02:00 PM | ... 03:00 PM | ... 04:00 PM; time field present: false
secret prompt: field error "prompt looks like it holds a secret; it is not saved" next to: Prompt; summary: Not saved: prompt looks like it holds a secret; it is not saved
weekly next: Friday, December 11 at 05:30 PM | Friday, December 18 ... | Friday, December 25 ...
card text: Secret check / What / Claude: “weekly look” in repo / When / Every Friday at 17:30 / Next run / ... / Last run / 10 d ago / Last result / ✗ 2 / Edit / Pause / Run now / Output / Delete
dup name: a job with this name exists; aria-invalid on Name: true      focus after cancel (new): New job
edit prefilled: name=Secret check prompt=weekly look kind=Ask Claude...,Weekly on day=fri time=17:30 repo=repo
after edit (real PUT, systemctl daemon-reload + restart): focus Edit: Friday look; card ... Every Friday at 18:00
confirm focus: Keep it       after delete focus: New job       sideways scroll: false on every shot at both widths
under 44px at 375: none in the list, none in the form      font px at 375: label/hint/error/next-run/card text 16
== unit files left: timers.target.wants (empty)
```

Then the Supervisor's `tasks/T173_real_run.sh` run by me into a scratch folder: next runs, custom refusal, focus after save, Output with the hidden line and its
sentence, Pause (focus Resume), Run now ("Morning check started."; `systemctl --user start --no-block`), Delete (focus New job) all as in the
Supervisor's block above; `disable --now`, `daemon-reload` seen; unit files left: none. Not run by me: no-user-systemd create (covered by the page test
and the T172 route test only). Screenshots (scratch): `/tmp/claude-1000/s/132083067259/scratchpad/reviewer/shots/r-*-{375,1280}.png` and `.../shots2/`; the ones named below were read.

### ux-evaluate (read by hand, own screenshots at 375 and 1280)

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | understand jobs | empty | 375 / 1280 | pass | `shots/r-empty-375.png`, `r-empty-1280.png` | two-line text with the 08:00 example, green New job under it, both in the first screen |
| 2 | make a job | New job, fill, Save | 375 / 1280 | pass | `r-form-secret-*`, `r-list-*`, `r-edit-375` | filled form, Save job, then a card with "Job saved." and Next run |
| 3 | check a job | a row | 375 / 1280 | pass | `r-list-*`, `shots2/output-375.png` | card shows Last run, Last result "✗ 2", Output opens the two lines and the hidden-line sentence |
| 4 | phone | rows become cards | 375 | pass | `r-list-375.png`, `r-empty-375.png` | own job is a card, cron job is label/value rows, no sideways scroll (scrollWidth = width on every shot) |
| UX-18 | scheduled table | 375 | 375 | pass (fixed) | `r-list-375.png` | foreign row is "Kind / Schedule / Next run / Last run / Last exit" label/value, nothing cut |
| UX-07 | scheduled, empty | both | 375 / 1280 | pass (fixed) | `r-empty-*` | says what jobs do, an example and New job |
| B-a | baseline | default | 375 / 1280 | pass | `r-empty-*`, `r-form-secret-*` | New job is the only filled button, in view; Save job at the form's end, sticky |
| B-b | baseline | default | 375 / 1280 | pass | `r-list-*` | Scheduled jobs > Jobs made here > card title > facts > actions |
| B-c | baseline | default | 375 / 1280 | pass | `r-edit-375`, `r-list-1280` | fieldsets, grid and hints of the flow editor; cards on one grid |
| B-d | baseline | list, form | 375 | pass | rig line "under 44px at 375: none" | measured by getBoundingClientRect on buttons, selects, inputs, textarea, radio labels, both screens (at 1280 the buttons are 32 px high, not required) |
| B-e | baseline | default | 375 | pass | rig font line | 16 px label, hint, error, next runs, card text; muted labels `rgb(140,149,144)` on the dark page read clearly |
| B-f | baseline | empty, error, success | 375 / 1280 | pass | `r-empty-*`, `r-form-dup-375`, `r-list-375` | empty with its button, field error + summary, "Job saved."; loading is the existing Loading |
| B-g | baseline | after an action | 375 / 1280 | pass | `r-list-375`, `shots2/output-375` | status line after save, pause, run, delete (rig lines) |
| B-h | baseline | 375 | 375 | pass | all `*-375.png` | radios stack, grid is one column, no sideways scroll; the Repo select's closed text is cut (see P2 1), a native select, as the flow editor's |
| B-i | baseline | default | 375 / 1280 | pass | `r-list-*` | one green accent, one button style and radius, Delete in the danger colour |

ux-evaluate: 15 pass, 0 fail, 0 not checked, 0 not checkable. Overall: pass.

### Findings

#### P0 — Must Fix
None.

#### P1 — Should Fix
None.

#### P2 — Recommended
| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| `web/src/JobEditor.jsx` (and `JobsView.jsx:24`) | 179-186 | Failure scenario: the Repo select shows each repo as its full absolute path; the closed select clips the end at both widths (`r-form-secret-375.png`: `/tmp/claude-1000/s/1320830672…`; at 1280 the same). A real repo path such as `/home/<user>/workspace/pets/<owner>/<repo>` is cut before the repo name, so after choosing, the owner cannot see which repo is picked; two repos that share a long prefix look equal. The job card then shows only the folder name (`folderName`), so two repos with the same folder name in different parents are indistinguishable. | 75 (seen with a long temp path; real paths inferred) | Show the repo name first (e.g. `repo · /full/parent`) or the full path in a hint under the select; keep the full path as the value |
| `tasks/TASK_GUIDE_T173.md` | 61, 66 | AC 2 and AC 6 still say "What to run = T166's control" and a layout "same as the workflow editor"; the code ships a three-radio group (Supervisor's choice 1, reasoned by D2 = A in `TASK_GUIDE_T172.md:34`). The intent holds (preset + its own fields, one line per preset; flow-editor classes reused), the letter does not. | 75 | Owner/Supervisor to accept the radio group and amend AC 2 in the guide (or record it as accepted), before merge |

#### P3 — Optional
| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| `web/src/JobsView.jsx` | 206-221 | `act()` calls `reload()` inside the same `try`: if the list read fails after a successful Pause/Resume/Delete, the page shows the reload error as if the action failed and keeps the old card (a deleted job stays; a second Delete gets "no such job"). `onSaved` handles this case with its own message, `act` does not. | 75 | Same wording as `onSaved`: "done, but the list could not be read again: …" |
| `web/src/JobEditor.jsx` | 40-54, 192-199 | A saved `account` id that is no longer a confirmed Claude account has no `<option>`: the select shows "Default account" while the state keeps the id; Save then sends it and the server refuses at the Account field. Confusing, recoverable. | 75 | Add the job's own account as an option (as the repo does) or reset it with a hint |
| `web/src/JobEditor.jsx` | 281-292 | The "Next runs" list is not in a live region; a screen-reader user changing the schedule is not told the preview changed (AC 5 does not require it). | 75 | `aria-live="polite"` on the list or its container |
| `web/src/JobEditor.jsx` / `JobsView.jsx` | 38 / 81 | `fieldOf` is exported but used only inside `JobEditor.jsx`; `Output` reads a non-diff GET with `getDiff` (the name is the only reason; `getJson` has no status-code failure shape). | 100 | Drop the `export`; optional alias or comment for `getDiff` |
| `web/src/JobsView.test.jsx` | 186-407 | Not covered: Hourly/Weekdays bodies, the older preview answer being dropped, the `repo`/`account`/`prompt` field mapping of `fieldOf`, Cancel from Edit giving focus to Edit, the reload-failure paths. The behaviours were seen working in the real run (hourly, secret prompt at the Prompt field, cancel focus) but are not pinned. | 75 | A few more page tests, test first |

#### Needs validation
None.

#### Security review (by hand, `security-reviewer.md`)

Boundary checked: a page in the owner's browser (the dashboard, token + Host/Origin guard of T172, unchanged) to routes that write unit files and run `systemctl`.
The diff adds no route and no guard change; it calls T172's routes.

| Lead | Verdict | Why |
|---|---|---|
| React text injection through job name, prompt, calendar, output lines, server error lines | rejected | all rendered as text nodes; no `dangerouslySetInnerHTML`, `innerHTML` or `href` from data in the diff |
| CSS-selector injection through `data-focus` built from `job.id` (`JobsView.jsx:192`) | rejected | ids come from the server, which lists only 8-char lowercase-hex ids (`valid_id`, `jobs_write.rs:137`; `all_own` filters on it) |
| A secret typed in the prompt kept or leaked by the page | rejected | prompt lives in React state only (no storage, no URL, no log); the preview call sends only the schedule; the server refuses a secret-looking prompt and its line does not echo it (`r-form-secret-*`) |
| Output lines show a secret from the journal | rejected (server side) | lines are filtered by the server (`looks_secret`, shown as "(hidden: looks like a secret)", real run) and set as text in `<pre>`; the page says a line was hidden |
| One-click Run now sends `confirmed: true` without a page prompt | note, not a finding | the click is the owner's, the button is named with the job; T172 needs `confirmed`, and the guide asks a confirmation only for Delete; Run now only starts the job the owner made |
| Client builds the write body | rejected | `bodyOf` sends only the T172 fields; repo/account/prompt are left out for the non-claude presets, which the server would refuse; the server stays the validator |

No security finding; no hardening note beyond the P3 above.

### Supervisor's choices (checked)

| Choice | Result |
|---|---|
| What to run is a radio group of the 3 presets, not T166's pick-or-type | Accepted as sound (D2 = A, `TASK_GUIDE_T172.md:34`; `Preset::ALL` has exactly claude/ingest/brain-next in `jobs_write.rs:68`); the free input is the Prompt. Letter of AC 2 / AC 6 differs: P2 2 |
| Own jobs are cards at every width; foreign jobs keep the table with label/value rows under 40rem | Confirmed in `r-list-375.png`; UX-18 fixed; the six column texts and their test are unchanged |
| Preview 300 ms after the last change, older answer dropped; refusal by the schedule field; save refusal by the field it names and once in the summary | Confirmed in the real run (custom refused, secret prompt at Prompt, dup name at Name, `aria-invalid`, one `role=alert`); the "older answer dropped" part has no test (P3) |
| Run now one click with `confirmed: true`, only Delete asks | Matches T172's route and guide SC 4; seen in the run (`start --no-block`) |
| List re-read after each action but not after Run now; focus rules | Confirmed: Pause to Resume, Run now stays, Delete to New job, Keep it to Delete, Save to Edit, Cancel to New job; the reload-failure side is P3 |
| Accounts from `/api/accounts?by=account` (confirmed claude), repos from `/api/workspaces`, own repo kept on Edit | Same filter as `App.jsx:122`; stale-account case is P3 |
| A hand-edited own job is read-only with its reason and no button | Confirmed by the page test (server answers 409 on writes, `jobs_routes.rs:230`) |
| The old empty-message test was changed on purpose (pin-test pre-flight) | Accepted: text moved to the second section; the six column texts test is untouched |

### Acceptance Criteria evidence

| # | Criterion | Result | Evidence |
|---|---|---|---|
| 1 | Empty state text and primary New job | pass | page test "explains itself ..."; real run "empty text: Scheduled jobs run a command ..." and `r-empty-*` |
| 2 | Form: Name; What to run over T172's presets with their fields; When radios with time/day/calendar; Next runs (3, plain words, from the server) | pass, letter differs | real run: hourly (no time field), daily 08:00, weekly Fri 17:30 each show 3 plain-word runs from `/api/jobs/preview`; presets are radios not T166's control: P2 2 |
| 3 | Own row: name, what, when, next, last run, last result with code, Output, Edit/Pause/Run now/Delete (confirmed); foreign "Made outside this app", no actions | pass | card text line; "Keep it"/"Delete job" confirm; page test for foreign table without buttons |
| 4 | Field errors by the field + one summary; server refusal as one line | pass | real run: Prompt, Name and Calendar errors by the field, "Not saved: ..." once; page tests for name, custom and run refusals |
| 5 | Keyboard and screen reader: radio groups with legends, actions named with the job, focus after each action | pass (P3 live region) | `fieldset/legend` "What to run" and "When"; `Edit: <job>` etc.; rig focus lines at each action |
| 6 | Same layout, hint style, button order as the workflow editor | pass, letter differs | reuses `flow-editor`, `field`, `hint`, `flow-save`, Save then Cancel; the What-to-run control is the radio group (P2 2) |

### Success Criteria evidence

| # | Given | Expect | Result |
|---|---|---|---|
| 1 | no jobs | the empty text and New job | pass: page test and real run |
| 2 | Daily at 08:00, Save | the POST body of T172 | pass: page test asserts `{name, preset, repo, prompt, schedule: {kind: 'daily', at: '08:00'}, confirmed: true}`; real run posted it and got 201 |
| 3 | Custom with a bad schedule | the server's line by the field; no job | pass: page test; real run "custom refused: schedule is not a calendar systemd can read", no unit file written |
| 4 | Delete, then Keep it / Delete job | nothing / one DELETE, focus on New job | pass: page test; real run focus "New job"; `disable --now` + `daemon-reload` only after Delete job |
| 5 | real run with fake systemd tools | create, pause, run now, delete work at 375/1280 | pass: my run of `tasks/T173_real_run.sh` (create, Output, pause, run now, delete) and my own rig (create, edit by PUT, dup name, delete), both widths, calls only on fakes, no unit files left |

Verdict: PASS

---

## Supervisor's code-review and security-review (Skill calls, on `bbbed085`)

- `code-review`: lane `C2, 6 files, 1105 lines, EXCEEDS (lines 1105 > 500)`, about half of it tests and the real-run rig; "unpredicted"
  is mostly the guide naming files bare (`JobEditor.jsx`, `app.css`, tests). Entry point `web/src/JobsView.jsx` in the diff. Stale-reference
  sweep: "No agent jobs found." left only in the guide's UX-07 quote and a negative test. P0 0, P1 0, P2 0, P3 4 (all also in the
  reviewer's list: `fieldOf` exported unused; the phone table's `display: block` may drop table semantics in some screen readers; no live
  region for the preview; a failed reload after a landed write shows only the reload error).
- `security-review` on `main...bbbed085`: no finding (React text only, ids through `encodeURIComponent`, the server builds the command
  from its allow-list, token handling unchanged, output lines already hidden by the server).

## Supervisor's fixes after the first review

- P2 1 (Repo select cut): new assertion in `makes a Daily at 08:00 job` (`toHaveDisplayValue('r1 (/home/me/r1)')`, option
  `r2 (/home/me/r2)`), run red first (`Tests  1 failed | 21 passed (22)`), then each option reads `<folder> (<path>)` (`JobEditor.jsx`).
  `npm test` `Tests  2336 passed (2336)` three runs; `npm run build` `✓ built in 260ms`.
- P2 2 (AC 2 / AC 6 wording): `tasks/TASK_GUIDE_T173.md` AC 2 now says a radio group of the presets, with the reason (D2 = A); AC 6 says
  T166's control applies where a field is a list (this form has none).
- Left open for the owner (P3): stale card after a failed reload; an unconfirmed saved account shows as Default account until Save is
  refused; no live region for Next runs; `fieldOf` export and `getDiff` for a non-diff GET; the listed test gaps; the job card shows the
  repo's folder name only.

## Demonstration

- **BEFORE** (`main` `cec2d4db`, built into the scratchpad, same rig with the fake `crontab` line, `before-375.png` / `before-1280.png`):
  "Agent jobs" is one six-column table; at 375 it is squeezed, "Next" is cut and scrolls sideways inside the frame (UX-18); with no job
  it said "No agent jobs found." (UX-07). No way to make, pause, run or delete a job.
- **AFTER** (`03d079f3` and later, `empty-*`, `form-*`, `list-*`, `output-*`, `paused-*`, `confirm-*`, `deleted-*`): an empty state with
  an example and New job; a form with presets, schedule kinds and the next 3 runs from the server; each own job a card with What, When,
  Next/Last run, result, Output, Edit, Pause/Resume, Run now, Delete (confirmed); jobs made elsewhere read-only, rows at 375.
- **DELTA**: the screen goes from read-only to managing the app's own jobs through T172's eight routes; UX-18 and UX-07 fixed.
- **WITNESS**: 15 new page tests; the Supervisor's and the reviewer's real runs at 375 and 1280 with the fake systemd tools (calls logged:
  `daemon-reload`, `enable --now`, `disable --now`, `start --no-block`, `journalctl -n 50`; no unit file left after Delete).

## Auto decisions

Mode: auto

Tag `[admin]`, Risk Medium: the Supervisor decides alone, each with its reason.

| # | Decision | How | Reason |
|---|---|---|---|
| 1 | What to run is a radio group, not T166's control; guide AC 2 / AC 6 amended at review | RULE | the owner's D2 = A (2026-12-09) allows only presets; a typeable command would always be refused |
| 2 | Own jobs as cards, others in the old table with label/value rows under 40rem | SIMPLER OPTION | seven facts and five actions per job; the old table's column test stays as it is |
| 3 | Run now on one click with `confirmed: true`; only Delete asks first | RULE | guide SC 4 and T172's route body |
| 4 | Fix review P2 1 (repo name first) and P2 2 (guide wording) now, with a new reviewer | RULE | small, in scope; any code change after a review needs a new review |
| 5 | Leave the review's P3s open for the owner | SAFER OPTION | none breaks a criterion; each is new scope or a rare path |
| 6 | The reviewer did `code-review`/`security-review` by hand (qa-expert has no Skill tool); the Supervisor also ran both Skills | RULE | Stage 4 needs the Skill calls in the trace |

Memory: nothing new (the rig-as-script-file, reviewer-own-folder and never-run-real-tools notes already cover this run).

---
Paused: done not moved — Gate 5: no test run in memory/event-trace/T173.jsonl; report incomplete: decision line; report incomplete: Checks:; report incomplete: Not done:

## Reviewer (second, on fb4b14b7)

Reviewer: fresh context, Sonnet 5.5, 2026-12-09, from the repo only, on `fb4b14b7` (`main...fb4b14b7`; focus `c37001d1..fb4b14b7`, checked against the whole
diff). No `Skill` tool in this context: `skills/code-review/SKILL.md`, `skills/code-review/references/security-reviewer.md` and `skills/ux-evaluate/SKILL.md`
were read and followed by hand (personas: correctness, testing, maintainability, standards, over-engineering, security, ux-evaluate; no performance, migration or api
persona: no query, schema or route in either diff). Only this file was changed. Safety rule kept: the app was started only by a copy of `tasks/T173_real_run.sh` in my
own folder (`/tmp/claude-1000/s/132083067259/scratchpad/reviewer2/rig2.sh`, `drive2.mjs`, DevTools port 9345, `TMPDIR` inside that folder), `env -i`, throwaway `HOME`,
`XDG_CONFIG_HOME`, `EASY_PERSONAL_HOME`, empty agent root, fake `systemctl`/`journalctl`/`claude`/`easy-brain`/`crontab` first on `PATH`. The real `systemctl --user`,
`easy-brain` and `claude` were never run. No hook or gate refused a command. No process of mine is left running.

### Scope of the fixes (`c37001d1..fb4b14b7`)

Code: `web/src/JobEditor.jsx` (+4 lines: `folderName`, each Repo option reads `<folder> (<path>)`), `web/src/JobsView.test.jsx` (the option name and one `toHaveDisplayValue`
assertion). Docs: `tasks/TASK_GUIDE_T173.md` AC 2 and AC 6, this file's fix/demonstration/auto sections. Nothing in `rust/`, `src/`, `skills/`, `.claude/`, `PROJECT_KANBAN.md`.
The option's `value` is still the full path (`value={r}`), so the POST body is unchanged; only the shown text changed.

### Verification output

`(cd web && npm test && npm run build)`, run by me:

```
 Test Files  63 passed (63)
      Tests  2336 passed (2336)
✓ built in 282ms
(!) Some chunks are larger than 500 kB after minification.   <- the usual warning
```

`git status --short` empty after it. `npx vitest run src/JobsView.test.jsx` three times in a row: `Tests  22 passed (22)` each time.
`python3 scripts/lane_check.py tasks/TASK_GUIDE_T173.md main...fb4b14b7`: `lane: C2, 7 files, 1113 lines, EXCEEDS (lines 1113 > 500); unpredicted: tasks/T173_drive.mjs,
tasks/T173_real_run.sh, tasks/TASK_GUIDE_T173.md, web/src/JobEditor.jsx, web/src/JobsView.test.jsx, web/src/app.css` (warn-only; same cause as the first review: test file, new form, rig).
Entry point `web/src/JobsView.jsx` present. Stale-reference sweep: "No agent jobs found" only in this file, the guide's UX table and the one negative test assertion. Not re-run by me: the
Supervisor's "red first" run of the new assertion on the old `JobEditor.jsx` (the assertion `toHaveDisplayValue('r1 (/home/me/r1)')` cannot pass on the old option text, so the claim is plausible).

### Reviewer's real run (copy of the Supervisor's rig, two repos, the second with a long path)

The rig's workspace holds two repos: `<tmp>/fake-home/repo` and `<tmp>/fake-home/workspace/pets/some-owner/a-rather-long-repository-name`; the driver picks the last option. Output (same at 1280 and 375 unless said):

```
next runs: Thursday, December 10 at 08:00 AM | Friday, December 11 at 08:00 AM | Saturday, December 12 at 08:00 AM
repo select: display=a-rather-long-repository-name (<tmp>/fake-home/workspace/pets/some-owner/a-rather-long-repository-name)
  options=Choose a repo ;; repo (<tmp>/fake-home/repo) ;; a-rather-long-repository-name (<tmp>/.../a-rather-long-repository-name)   select width 327 (1280) / 309 (375)
custom refused: schedule is not a calendar systemd can read          focus after save: Edit: Morning check
output: ...host claude[1]: done / (hidden: looks like a secret) / A line that looked like a secret is hidden.
after pause: focus Resume: Morning check; status Morning check is paused.   after run now: Morning check started.
after delete: focus New job; status Morning check is deleted.           under 44px at 375: none (form), none (list)
sideways scroll: false on every shot at both widths          calls: list-timers, show-environment, daemon-reload, enable --now, journalctl -n 50, disable --now, start --no-block, daemon-reload (fakes only)
== unit files left: timers.target.wants (empty)
```

Screenshots (scratch, all in `/tmp/claude-1000/s/132083067259/scratchpad/reviewer2/shots/`), read: `form-375.png`, `form-1280.png`, `list-375.png`, `empty-375.png`; the others were produced and
their sideways-scroll flag checked.

### ux-evaluate (read by hand, own screenshots at 375 and 1280; focus: the changed Repo select)

| # | User story | Flow / state | Width | Verdict | Screenshot | Reason |
|---|---|---|---|---|---|---|
| 1 | make a job | New job, pick a repo | 375 / 1280 | pass | `shots/form-375.png`, `form-1280.png` | the closed select reads `a-rather-long-repository-name (/t` at 375 and `a-rather-long-repository-name (/tmp` at 1280: the repo name is in view, only the path tail is clipped; before the fix the same select showed `/tmp/claude-1000/...` with no name |
| 2 | understand jobs | empty | 375 | pass | `shots/empty-375.png` | two-line text with the 08:00 example, New job under it, in the first screen |
| 3 | check a job | a card | 375 | pass | `shots/list-375.png` | card What/When/Next/Last/result, actions in one wrap, the cron job as label/value rows, nothing cut |
| 4 | phone | rows become cards | 375 | pass | `shots/list-375.png` | no sideways scroll on any shot (scrollWidth = width) |
| B-a | baseline | form | 375 / 1280 | pass | `form-*` | Save job is the only filled button, at the form's end, in the first 1200 px at 1280 and reached at the end of the 375 page; New job in view on `empty-375` |
| B-b | baseline | form | 375 / 1280 | pass | `form-*` | title, New job, Name, What to run, When, Next runs, Save |
| B-c | baseline | form | 375 / 1280 | pass | `form-*` | fieldsets, hints, two-column grid at 1280 and one column at 375 |
| B-d | baseline | form, list | 375 | pass | rig line "under 44px at 375: none" | measured by getBoundingClientRect on buttons, selects, inputs, textarea, radio labels (at 1280 the buttons are 32 px high, not required) |
| B-e | baseline | form | 375 | pass | `form-375.png` | body, labels, hints and next runs read clearly on the dark page |
| B-f | baseline | empty, error, success | 375 / 1280 | pass | `empty-375`, `form-bad-*`, `list-375` | empty text with New job, the Custom error by the field, "Job saved." |
| B-g | baseline | after an action | 375 / 1280 | pass | `list-375`, rig lines | status line after save, pause, run now, delete |
| B-h | baseline | 375 | 375 | pass | `form-375.png` | radios stack, one column, no clipped control; the Repo select's closed text is cut at the path tail, a native select whose open list wraps the full option |
| B-i | baseline | default | 375 / 1280 | pass | `form-*`, `list-375` | one green accent, one button style, Delete in the danger colour |

ux-evaluate: 14 pass, 0 fail, 0 not checked, 0 not checkable. Overall: pass.

### Is each first-review P2 fixed?

| First-review finding | Fixed? | Evidence |
|---|---|---|
| P2 1: the Repo select clips the repo name (`JobEditor.jsx` 179-186) | Yes | `JobEditor.jsx:84` `folderName`, `:186` option text `<folder> (<path>)`, `value={r}` unchanged; test asserts the option name `r2 (/home/me/r2)` and the display value `r1 (/home/me/r1)`; my own screenshots at both widths show the name first with a long path (see ux row 1). A residual case is P3 2 below |
| P2 2: guide AC 2 / AC 6 say "T166's control" but the code ships a radio group | Yes | `TASK_GUIDE_T173.md` AC 2 now says "a radio group of T172's presets (amended 2026-12-09 at review: the owner's D2 = A ...; the free input is the Prompt field)", AC 6 "T166's control where a field is a list; this form has none". D2 = A is at `TASK_GUIDE_T172.md:34` (presets only, free text only as a preset's prompt). The amendment is the Supervisor's, recorded in the guide and in Auto decision 1; the owner is told in the close-out |

### Findings

#### P0 — Must Fix
None.

#### P1 — Should Fix
None.

#### P2 — Recommended
None.

#### P3 — Optional
| File | Line | Finding | Confidence | Action |
|---|---|---|---|---|
| `web/src/JobEditor.jsx` / `web/src/JobsView.jsx` | 84 / 19 | Failure scenario: none at run time. The fix adds a `folderName` that is the same one-liner as the one already in `JobsView.jsx:19` (this task) and in `FlowEditor.jsx:19`, `SettingsView.jsx:15`; `SessionPanel.jsx:371` already exports one (`ChangesView.jsx`, `TermWindow.jsx` import it). A change to the rule (for example a trailing slash or a Windows path) would have to be made in several places, and the card text and the option text could drift apart. | 100 | Import `folderName` from `SessionPanel.jsx` in both files, or leave and say it is accepted (the repo already tolerates copies) |
| `web/src/JobEditor.jsx` | 186 | Failure scenario: two workspace repos with the same folder name under different parents (`~/work/app`, `~/oss/app`) both read `app (/home/<user>/...` in the closed select at 375 (about 36 characters fit, `form-375.png`), so the part that tells them apart is cut; the open list shows the full text, and the job card then shows only `app`. Narrower than the first review's P2 1 (the name is now in view), not a regression. | 75 (long temp path seen; real paths inferred) | Accept, or show the full path in a hint under the select once a repo is chosen |

Still open from the first review, unchanged by these fixes and left to the owner by the Supervisor (not recounted here): stale card after a failed re-read, an unconfirmed saved
account shows as Default account, no live region for Next runs, `fieldOf` exported unused and `getDiff` for a non-diff GET, and the listed test gaps.

#### Needs validation
None.

#### Security review (by hand, `security-reviewer.md`, whole diff, fix delta in focus)

Boundary and flow unchanged from the first review: a page in the owner's browser (token + Host/Origin guard of T172, untouched) to routes that write unit files and run `systemctl`.
The fix delta adds no route, no guard change, no new input and no new sink: the Repo option text is built from paths the server listed (`/api/workspaces`) and rendered as a React
text node; `value` stays the raw path, so the request body does not change (the rig's create at both widths got through with the same body shape and the fake `systemctl` was called with
the job's own unit name only). A repo path with markup or a leading `-` is shown as text and, as before, validated by the server. Result: no lead, no finding, no hardening note beyond P3 above.

### Whole-diff re-check against the first review

The first review's rejected security leads (text injection, selector injection through `job.id`, secret in prompt or output, one-click Run now, client-built body) hold: none of
those files changed in the fix commit. The first review's Supervisor-choice table still holds; the one letter-of-guide difference (radio group) is now written into the guide.

Verdict: PASS

## Evidence

| Check | Result | Notes / output snippet |
|-------|--------|------------------------|
| **New test(s) cover Acceptance Criteria (file paths pasted)** | ☑ pass | `web/src/JobsView.test.jsx` `describe('Scheduled jobs made by the app (T173)')` (15 tests) and the changed empty-message test |
| tests | ☑ pass | `(cd web && npm test && npm run build)` on `fb4b14b7`: `Test Files  63 passed (63)`, `Tests  2336 passed (2336)`; build ok (Supervisor three runs, and the second reviewer) |
| verify | ☑ pass | auto-run by hook, session 448f01cc-e776-450b-b0c7-d5f227014855, commit 5b6c14ff82f26ef80c97464f86c59167b8574af9, log .claude/verify-runs/T173-5b6c14ff82f2.log — pass; done not moved: Gate 5: no test run in memory/event-trace/T173.jsonl |
| UI: Visual regression | ☑ pass | BEFORE/AFTER shots at 375 and 1280 (Demonstration above): only the Scheduled screen changed; the rail, top bar and side cards are the same |
| UI: Design-system compliance | ☑ pass | `app.css` T173 rules use existing tokens only (`--color-*`, `--space-*`, `--radius-sm`, `--fs-cell`); the solid button reuses the Workflow rule |
| UI: Responsiveness | ☑ pass | no sideways scroll on any shot at 375 and 1280; nothing under 44 px at 375 (measured by the Supervisor and both reviewers); the other-jobs table is label/value rows at 375 |
| **Companion score (easy-verifier)** | ☑ N/A | not run (C2; the score skill is optional) |
