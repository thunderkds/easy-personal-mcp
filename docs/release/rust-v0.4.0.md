# Release plan — `rust-v0.4.0` (the Rust app: app sessions, Live like Claude, Terminal, one `.deb` for Ubuntu 22.04, 24.04, 26.04)

> **This is a plan and a recommendation. The operator executes it.** The owner asked for it on 2026-11-24 ("build the app for ubuntu version 22, 24 and 26 [admin]", then "let run"). Nothing here was run except the package build and install proof in section 3. No version was bumped, no tag made, nothing pushed or published.

**Proposed tag:** `rust-v0.4.0` (the Python app keeps its own `v0.x` tags). **Crate version:** `0.4.0` (`rust/Cargo.toml`, `rust/crates/app/tauri.conf.json`, `rust/Cargo.lock`). All three read `0.3.0` today. **Commit to tag:** the commit that bumps them, named in the Release Log row once it exists and is approved.
**Deployment target** (`rust/PROJECT_SPEC.md`): local machine only, Ubuntu. Install by the cutover `cargo install` (A) or the `.deb` (B), as `docs/release/rust-v0.3.0.md` section 4 says.

**Why 0.4.0 and not a rebuild of 0.3.0:** `rust-v0.3.0` is tagged on `277ee55`. HEAD is 455 commits (no merges) past it. A `.deb` built now is labelled `0.3.0` but is not the tagged code. A new minor version keeps the label true.

---

## 1. Release scope summary

Since `rust-v0.3.0` (`277ee55`): 455 commits, cards T077–T135 (T077 is the Watch view; the rest is new). Titles are from `PROJECT_KANBAN.md` and `rust/PROJECT_KANBAN.md`.

| Tasks | What it delivers |
|---|---|
| T077, T083–T085, T088 | Watch view, 60 s refresh, tray "Recent alerts", leak-gate hardening |
| T079–T082 | Load-flaky tests hardened |
| T087, T089, T093, T097 | `.deb` package; **one `.deb` for 22.04, 24.04 and 26.04** (built in a 22.04 container); icon and `StartupWMClass` |
| T094, T110–T112 | Waiting sessions: "your turn" state, reply to idle sessions from the app (`hook ask` on `Stop`) |
| T102–T107 | App sessions: start, talk, interrupt, stop, permission prompts, Resume/fork/Continue, answer bridge (`hooks install|remove|status`) |
| T113–T119, T122, T124–T129 | Live like Claude: transcript route, one panel, filters, past sessions, sub-agent logs, steer a session, allow-always and plan cards, new session in Live |
| T108 | Kit workflow drawn as a node graph |
| T114 | Fix: "Claude Code was not found" in the desktop app |
| T120, T121, T123 | UI: Inter and Plex Mono, larger text, UX audit and fix pass |
| T131, T132 | Board Run (one click starts an app session in the workspace repo); create and remove an Agents account |
| T130, T133–T135 | **Terminal in the app**: PTY sessions and WebSocket (`/api/term/{id}`), xterm.js panel, Expand and Pop out |

Not in this release: T063 (remove the Python app), the 2026-11-14 handoff leftovers (T050/T060), anything not Done on the boards.

## 2. Release notes (for people)

**`easy-personal-rs` 0.4.0. Linux (Ubuntu 22.04, 24.04, 26.04).**

**Features**
- Terminal in the app: the real `claude` in a terminal panel beside Chat; sessions end when the tray ends. Expand it, or Pop out to its own window (T130, T133–T135).
- App sessions you can work with: start, talk, stop, answer permission prompts, resume, fork, steer model, mode and effort, allow always, plan cards (T102–T107, T126–T128).
- Reply to a waiting session from the app, and a "your turn" state in Live (T094, T110–T112).
- Live like Claude: transcripts, sub-agent logs, past sessions, filters, names (T115–T119, T122, T124–T125).
- Board Run and Agents account create/remove (T131, T132). Kit workflow as a node graph (T108).
- Watch view refresh, tray "Recent alerts" (T077, T083, T088).

**Fixes**
- Desktop app finds `claude` in `~/.local/bin` and `~/.claude` (T114). An app session started from Live shows its content (T129).

**Internal**
- One `.deb` installs on Ubuntu 22.04, 24.04 and 26.04 (T093). New text and UI fonts, UX pass (T120–T123). Load-flaky tests hardened (T079–T082).

## 3. Smoke test (defined BEFORE the deploy step)

Run from the repo root, on the commit that bumps the version:

```bash
rust/packaging/build-deb.sh --docker                                  # PASS: exit 0, "built: .../easy-personal-rs_0.4.0_amd64.deb"
EP_DEB_EXPECT_BASE=jammy rust/packaging/test_deb.sh                   # PASS: last line "PASS: ...easy-personal-rs_0.4.0_amd64.deb"
EP_INSTALL_IMAGES="ubuntu:22.04 ubuntu:24.04 ubuntu:26.04" rust/packaging/test_deb_install.sh
                                                                       # PASS: "PASS: ... installs on: ubuntu:22.04 ubuntu:24.04 ubuntu:26.04"
(cd rust && cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check)   # PASS: exit 0
(cd rust && cargo test --workspace) && npm --prefix web test           # PASS: 0 failed
```

**Observed 2026-11-24, on `2a491e5` (version still 0.3.0):** the first three lines passed, exit 0. The `.deb` is 8.3 MB, `Depends` has `libc6 (>= 2.34)`, no `t64` name, and a clean `apt-get install` plus `easy-personal-rs --version` printed `0.3.0` on Ubuntu 22.04.5 (glibc 2.35), 24.04.5 (glibc 2.39) and 26.04. The last two lines were **not run**.

**Not covered by any script:** opening the window, the tray, and the Terminal panel on a real desktop of each Ubuntu version (T097's real-machine smoke is still open). Do one run on the owner's 26.04 machine before publishing; 22.04 and 24.04 have only the install proof.

## 4. Deployment plan (operator)

**Pre-deploy checks**
1. A commit on `main` bumps the three version fields to `0.4.0`, and `cargo build --locked` shows no `Cargo.lock` drift. Confirm `KNOWN_MIGRATION` (`rust/crates/core/src/store.rs`) is still 11, or that any new migration is in this plan.
2. Every in-scope card is Done with its `tasks/TASK_REVIEW_Txxx.md`; `PROJECT_KANBAN.md` and `rust/PROJECT_KANBAN.md` are committed and pushed.
3. The smoke test in section 3 passes in full, and a real-desktop check is done on 26.04.
4. `easy-personal-rs store-check --full` is healthy, then back up the store (`rust/docs/CUTOVER.md` Step 0.3) to `~/.easy-personal/store.sqlite.before-0.4.0`.
5. Working tree is clean for the release commit. The harness edits now uncommitted on `main` are not part of it.

**Ordered steps**
- **A. Cutover install:** as in `docs/release/rust-v0.3.0.md` section 4, step A.
- **B. Package:** `sudo apt install ./rust/target/deb/easy-personal-rs_0.4.0_amd64.deb`. *Reverse:* `sudo apt remove easy-personal-rs`, then re-register A's path.

**Publish (operator only, on the owner's word):**
`git tag -a rust-v0.4.0 <approved commit> -m "easy-personal-rs 0.4.0"`; `git push origin main rust-v0.4.0`; with `gh` logged in: `gh release create rust-v0.4.0 rust/target/deb/easy-personal-rs_0.4.0_amd64.deb --title "easy-personal-rs 0.4.0 (Rust, Ubuntu 22.04/24.04/26.04)" --notes-file docs/release/rust-v0.4.0.md`. *Reverse:* `gh release delete rust-v0.4.0 --yes`; `git push origin :refs/tags/rust-v0.4.0`; `git tag -d rust-v0.4.0`. Run the secret scan of the push first. The build writes `rust/target/deb/`, which is git-ignored.

**Post-deploy health check** (the pass condition is the gate)

| Check | Command | Pass condition |
|---|---|---|
| Version | `easy-personal-rs --version` | `easy-personal-rs 0.4.0` |
| Store | `easy-personal-rs store-check --full` | healthy, exit 0 |
| Doctor | `easy-personal-rs doctor` | exit 0; launcher line names the launcher beside the installed binary |
| Dashboard | `curl -s -o /dev/null -w '%{http_code}'` on the URL `dashboard` prints | `200` |
| Terminal | open Terminal in the app, type `/help`, close the app | panel draws and answers; `pgrep -af claude` shows no leftover |
| MCP | `claude mcp list` | `easy-personal` Connected |
| Timer | `systemctl --user list-timers easy-personal-ingest.timer` | listed, next run set |

## 5. Rollback plan

**Trigger (any one):** a health-check line fails; `store-check --full` is not healthy; the MCP server does not connect; the Terminal leaves `claude` processes behind; the timer's run fails.

**Reverse steps, in order**
1. Reinstall the previous build: A — `cargo install` from `rust-v0.3.0`; B — `sudo apt remove easy-personal-rs`, then install the `rust-v0.3.0` package (rebuild it from that tag; the file in `rust/target/deb/` is overwritten by each build).
2. If the store is suspect: stop every `easy-personal*` process (by PID), restore `~/.easy-personal/store.sqlite.before-0.4.0` as `rust/docs/CUTOVER.md` "Rollback" says, run `store-check --full`.
3. If `hooks install` was run: `easy-personal-rs hooks remove` (a hook left in `~/.claude*/settings.json` points at the program).
4. Undo the publication (the reverse line under *Publish*).
5. No migration to reverse while `KNOWN_MIGRATION` stays 11.

## 6. Pre-flight GO gate (recommendation)

| Gate | State |
|---|---|
| Stage 5 evidence green for every in-scope task | Not re-checked for all 59 cards; the Done rows on both boards say yes |
| Rollback plan with triggers and exact reverse steps | Yes (section 5) |
| Post-deploy health check with a concrete pass condition | Yes (section 4) |
| Deploy command known | Yes: cutover install and the package |
| Production approval recorded for the version and commit | **No.** No commit carries `0.4.0` yet, so there is nothing to approve |

**Verdict: NO-GO for now.** The blocking item is the missing version bump and the approval of that exact `0.4.0 @ <commit>`. The package itself built and installed on all three Ubuntu versions. Also open: the full test run, and a real-desktop check of window, tray and Terminal. **This is a recommendation; the operator executes.**

## 7. Risks to watch

- **Terminal and app sessions are new and high-risk:** a PTY runs the real `claude`, with hooks in the user's `~/.claude*` config. Watch for leftover `claude` processes and stray hook entries.
- **Only 26.04 gets a desktop check.** 22.04 builds against older WebKitGTK; the install proof does not show the window works there.
- **The package overwrites itself:** every `build-deb.sh` run replaces `rust/target/deb/easy-personal-rs_<version>_amd64.deb`. Copy the release file away before a second build.
- **No signing, no apt repository:** users install by hand.
