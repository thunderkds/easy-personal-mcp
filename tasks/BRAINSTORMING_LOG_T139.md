# BRAINSTORMING_LOG — T139: place agents on the owner's own flows
**Date**: 2026-12-01 · **Tier**: Standard · **Mode**: `[admin]` (direction taken by `docs/claude-md/tracks.md` row 4)

## The problem space
The live service (`rust/crates/core/src/live.rs`) places each agent of a session on the two built-in flows only
(`workflow::place_why`, static `&'static str` tables). A session whose repo is assigned to an own flow (FR-119,
`flows.json`) is drawn on that flow by the page, which reads `agents[].steps[flow.id]`, but the snapshot has no
such key, so nothing is ever highlighted there and the page says "Agent positions are shown on the built-in flows only".
The time at a step (`first_ts`) is counted on the session's built-in home flow, not on the own flow.

Facts checked in the code:
- `flows.rs` `store()` notes that another process (the window beside `serve`) may write `flows.json` too.
- `LiveFeed::system()` polls every 100 ms with `tail.poll_store(...)`; `dir_of` is the store path's folder.
- `keep_call` keeps a stream's newest call only when it matters to `plain` (`call_matters`); `call_stay` nodes are
  `Vec<Option<&'static str>>`, one per non-kit built-in flow.
- `placeSession` (web) already picks the own flow from `projects[session.project]` and reads `steps[flow.id]` with `Object.hasOwn`.

## The alternatives
| Path | Shape | Pros | Cons |
|---|---|---|---|
| A. Feed reloads the file (recommended) | The live-feed step stats `flows.json` (size, mtime, inode) and on a change hands the parsed own flows and `projects` to `LiveTail::set_own_flows`. Each stream keeps a second newest call and stay for its session's own flow only. Rows get one extra `steps` key, and `first_ts` is counted on the own flow when there is one. | A write by either process or by hand is seen within one step. Built-in state is untouched (AC 6). Core reads no file. | A second call/stay per stream. A flow edit re-points kept calls (like the T138 retype), so a call that matches only the new signals counts from the next such call. |
| B. Push after a route write | `flows.rs` calls into the shared tail after each `PUT`/`DELETE`. | Fewer stats. | Misses writes from the other process and edits by hand (AC 3 fails). The routes need the feed handle. |
| C. One owned flow table | Turn the built-in `Flow` into owned data and fold own flows into `call_matters` and `call_steps`. | About 50% less special-case code. | A call that only an own flow matches becomes the kept newest call and moves `plain` placement (breaks AC 6). It also rewrites the T113/T138 code that took four review rounds. |

## Adversarial review
- A: a stat every 100 ms costs little, but it is limited to once every second. If the file is unreadable or invalid, the tail gets no own flows and falls back to the built-ins (AC 3). If a repo is re-assigned, the session's own node is recomputed; the times are kept, as for a retype.
- B: silently stale for the second process. Rejected.
- C: regresses built-in placement. Rejected.

## Precedence on an own flow (same order as FR-118)
1. The agent's own stage, at the step whose `signals.stages` holds it.
2. Its own newest matching call, at the first step whose `tools`, `commands` or `skills` (plus the skills of its `stages`) match.
3. Its sub-agent type, when exactly one step lists it.
4. The session's stage.
5. The session's newest matching call.

## Surgical scope
Touch: `core/src/workflow.rs` (an `OwnFlow` type and its `place`; the built-in table stays as it is), `core/src/live.rs`,
`app/src/live_feed.rs` (the reload in `system()`), `core/tests/live_placement.rs`, `web/src/WorkflowView.jsx` and its test, `PRD.md` FR-118.
Must not touch: the built-in table, `FlowEditor.jsx`, `.claude/settings*.json`, hooks.

## Edge-case checklist
- An own flow named like a built-in is impossible (validated). An own flow named `constructor` is already handled by the page.
- A session whose project is unknown has no own flow.
- A flow is deleted while the session runs: the session goes back to easy-kit or plain, and `state_version` moves once.
- Only step ids and the flow id leave the core (NFR-002).

## Recommended path
**A.** Next actions: implement test-first in `live_placement.rs` (own-flow call, deleted flow, time on the own flow), then the page.
