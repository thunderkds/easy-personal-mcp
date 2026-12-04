# TASK_REVIEW — T153: Live chat 3 — Chat frame

> Sibling of `tasks/TASK_GUIDE_T153.md`. Filled by the reviewer (fresh context, did not write the code) at Stage 4.

## Known before the review (note by the Supervisor, 2026-12-04)

**One test failure without an explanation.** In one full run of `npm test`, `web/src/LiveTerm.test.jsx` › "the page asked to open a started terminal session (wantedApp term:<id>): its panel opens once it is listed" failed (1 failed, 2042 passed). Only a comment in `web/src/LiveRename.test.jsx` had changed since the full run before it, which passed. The error text of the failure was not kept. The 6 full runs after it all passed (2043 of 2043 each).

A timing race in the test (it reads `FakeSocket.last` right after the lazily loaded panel shows) is only a guess. It is not proven, and it is not ruled out that the change of this ticket has a part in it. A comparison with `main` under load was refused by the auto-mode gate ("cannot tell") and was not run in any form; the owner decided to go on without it. The reviewer is asked to look at this failure.
