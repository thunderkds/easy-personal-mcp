# TASK_GUIDE — T[NNN]: [Task Title]
**Date**: [YYYY-MM-DD]
**Track**: middle (`docs/claude-md/tracks.md` `## Middle track`)
**Complexity Level**: [C1 | C2]
**Risk Level**: [Low | Medium]
**Priority**: [P0 | P1 | P2]
**Assigned agent**: [role]

> The short guide of the middle track. It has the sections the guide hook requires (Requirement,
> Acceptance Criteria, Verification Command) and a Test Plan. The Evidence table lives in
> `tasks/TASK_REVIEW_T[NNN].md`, filled by the `Reviewer: T[NNN]` spawn. If the task moves up to the
> extended track, fill the full `templates/TASK_GUIDE_template.md` instead.

---

## Requirement

[The user's request, quoted, and what it means in this codebase. One short paragraph.]

## Acceptance Criteria

1. [An observable pass/fail statement.]

## Verification Command

```
[The exact command that runs the new tests and the full suite.]
```

## Test Plan

[The new test file and the Acceptance Criteria each test covers. Written first and seen to fail.]
