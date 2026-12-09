# BRAINSTORMING_LOG.md
**Generated**: 2026-12-09
**Task / Context**: T172, Scheduled jobs 1 (server)
**Skill**: `Skill({ skill: "brainstorming" })`
**Tier**: Lightweight. The owner already made the two architectural choices (D1 = A systemd user timers, D2 = A presets only, 2026-12-09), so only the inner shape was left open. This note covers that, with one recommended path.

---

## The Problem Space

The app must write to the owner's scheduler and start programs on a schedule without a person there. These limits are fixed:
- no shell anywhere, from the request to `ExecStart`;
- no write to a job the app did not make;
- only the fixed `systemctl --user` calls;
- tests never touch the owner's user systemd.

## Questions for the User

1. `easy-personal save-report …` (named in D2-A) is no command of either CLI. Which scheduled report, if any? (PRD question 56; the preset is cut from T172.)

## Alternative Paths (the inner shape)

| Option | Name | Summary | Invasiveness | Code Volume | Regression Risk | Recommended? |
|---|---|---|---|---|---|---|
| A | Marker in the unit files | The service holds the settings as one JSON comment line. "Own" = the marker is there and rendering it again gives both files byte for byte | Low (two new files; `jobs.rs` skips its own prefix) | ~900 lines with tests | Low | ✅ Yes |
| B | Side file of settings | `~/.easy-personal/jobs/<id>.json` plus the units | Low | ~1,000 lines | Medium (two sources can drift; a hand edit is unseen) | |
| C | Prompt through stdin file | Like A, but the prompt sits in a third file read through `StandardInput=file:` | Low | ~950 lines | Low | |

**50 % less code**: no side store (A), no preview route (cut). The preview route is kept because AC 3 asks for it and T173 needs it.

## Adversarial Review

- **A**: an escaping slip in `ExecStart` could split the prompt or add a line. Fix: every word is double-quoted; `\`, `"`, `$`, `%` and every control character are escaped; a test parses the line back by systemd's rules. The JSON comment line is compact, so a line break in it is `\n`.
- **B**: a hand edit of the unit leaves the settings file looking valid, so the page would overwrite the owner's edit.
- **C**: one more file to write, rename and remove, and the prompt is still on disk.

## Edge Cases (into the guide)

- No user systemd: the `show-environment` probe fails, so create answers 503 and writes nothing.
- `enable` fails after the files are written: the files are removed and `daemon-reload` runs again.
- Two creates with the same name: 409. Two writes at once: 409 (one at a time).
- An id that is not 8 lowercase hex characters: 404. It can never name a path outside the unit folder.
- The app started from the menu with a short `PATH`: `claude` is found as `find_claude` finds it, `easy-brain` as the Brain routes find it. The unit holds absolute paths.

## Surgical Scope

Touch: `core/jobs.rs` (skip the own prefix), the new `core/jobs_write.rs`, the new `app/jobs_routes.rs`, `api.rs`, `main.rs`, `schedule_cmd.rs` (share `unit_dir`), `PRD.md`, the DDR, the READMEs.
Must not touch: the owner's systemd folder and crontab, `.claude/`, `skills/`, `web/` (T173).

## Recommended Path

A. Next actions: tests first (core render and parse, then routes with fake tools), then the code, then the review.
