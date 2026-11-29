# TASK_REVIEW — T141: Shorter or no `Stop` hold for sessions nobody is watching

> Paused at Stage 0 on 2026-11-29 for the hold rule; resumed the same day on the owner's "A".

## Auto decisions

Mode: auto
1. Cause, found by reading source: `hook ask` holds a `Stop` while any `/api/live` stream is open, and the page opens that stream for the whole app — FACT: web/src/App.jsx:135 "<LiveProvider>"; rust/crates/app/src/answer_bridge.rs:730 "if self.subscribers.load(Ordering::SeqCst) == 0 || !self.listed_soon(session_id, true) {"; rust/crates/app/src/answer_bridge.rs:137 "base: Duration::from_secs(90),"
2. Hold rule: A, hold only a marked or attended session — FACT: PRD.md:363 "Decided by the owner 2026-11-29" (the owner's reply "A" to the paused question; Advocates: 1: A, 2: A, 3: B)
Checks: none yet
Memory: nothing new
Not done: merge (admin: after the auto verify pass); auto verify: not started

## Debate notes

DEBATE `Stop` hold rule → unsettled (Advocate 1: A; Advocate 2: A; Advocate 3: B). The owner set the current hybrid rule (`PRD.md` question 42, 2026-11-18); no written rule picks between A and B.

Supervisor's recommendation (not a decision): A. B still delays every unwatched turn end by 15 s.

| | A: marked or attended | B: 15 s base |
|---|---|---|
| Unmarked session nobody watches | no wait | 15 s |
| Reply to an unmarked session opened after its turn ended | lost | possible within 15 s |
| Panel left open in a background window | no new hold after the report goes stale (A1: 60 s, A2: 30 s) | still up to 10 min (needs a visibility check as a follow-up) |
| Marked session | up to 10 min | up to 10 min |
| Size | server remembers "looking" reports, page sends them on focus, mark toggle fix, PRD and tests | one constant, tests, PRD, README |
| Untested | `document.hasFocus()` in the app webview | the 15 s value |

Both options: the *your turn* popup fires after 60 s (`rust/crates/app/src/alerts.rs:37`), so clicking it would find no hold for an unmarked, unviewed session.

Found on the way: an idle, unmarked *your turn* row can read "mark it below" (`web/src/Composer.jsx:264`) while `markable` hides the toggle (`web/src/Composer.jsx:205`). Read from code, not run.
