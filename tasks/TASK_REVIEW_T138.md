# TASK_REVIEW — T138: Workflow tab: "time on this step" starts only when the step shown changes

## Auto decisions

Mode: auto
1. Task taken from the board row (owner deferral 2026-11-27); findings R1-R5 are the scope — FACT: tasks/TASK_REVIEW_T113.md:54 "it becomes follow-up task T138 with R2-R5"
2. R1 fixed statelessly: an own cause on the same step as the fallback placement keeps the fallback's earlier start, only when the row's streams never stood on another own node — DEBATED: stateless fallback (Advocate 1: A, tasks/TASK_GUIDE_T113.md:35 AC 5 needs replay agreement; Advocate 2: A, a carry in `Session.placed` breaks because the warm replay reads one file at a time). Accepted limit: once the session's stage or newest call moves off the step, the start falls to the own cause's start ⚠ decided for you — please review
3. R2 fixed by re-mapping the stream's call stay when the meta file gives its type — DEBATED: re-map (Advocate 1: A; Advocate 2: A). Accepted limit: earlier calls in the stay are not re-split, and a call that did not count under `sub-agent` is not recovered ⚠ decided for you — please review
4. R4 and R5 recorded, no code — RULE: tasks/TASK_REVIEW_T113.md § Fourth review (P3 table, action "none needed now")
