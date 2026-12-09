---
name: scope-roadmap
description: Keep a project's scope, roadmap and top documents true to what shipped — draft and refresh docs/roadmap.md, check the scope lines of PROJECT_SPEC.md against the board, and check README.md and PROJECT_SPEC.md for drift. Invoke from the pm agent at Stage 2, on demand, or after a merge. Writes only docs/roadmap.md; every other change is a proposed edit.
---

# scope-roadmap

The `pm` agent runs this skill. It writes one file, `docs/roadmap.md`. For every other file it
produces proposed edits; the Supervisor applies an edit only after the user approves it.

## Proposed-edit format

Every change to a file the agent does not own is one row of this table, in the agent's report:

| File | Line | Current text | Proposed text | Reason | Source |
|---|---|---|---|---|---|
| `PROJECT_SPEC.md` | 42 | "Out of scope: export" | "Out of scope: PDF export" | CSV export shipped | T031 Done on the board |

- `Current text` is quoted exactly. `Proposed text` is the full replacement line.
- `Source` is a file path, a board task ID or a commit. No source: mark the row `(inferred)`.
- One row per line. No row when nothing drifted.

## Checks

### Roadmap

**Needed when**: the project has more than one milestone or more than one release ahead. A one-release project needs no roadmap; say so and write no file.

**Required content**:
- An `Approved by:` line at the top, empty in a draft. The Supervisor fills it (user name and date) after the user approves.
- A milestone table: `Milestone | Goal (one line) | Board tasks | Status | Source`. Status is one of planned, in progress, shipped.
- Milestones in the order of the priorities the board already holds. The agent sets no priority.
- A Mermaid `timeline` skeleton. Use dates only when a source gives them; else name the order only.

```mermaid
timeline
  title Roadmap
  section Milestone 1
    Goal : T001, T002
  section Milestone 2
    Goal : T010
```

- A `Sources` list at the end.

**Sources to read**: `PRD.md`, `PROJECT_SPEC.md`, `PROJECT_KANBAN.md`. On refresh: the merged diff and the board rows it closed.

### Scope check

**Needed when**: always on demand and on refresh; at Stage 2 only if `PROJECT_SPEC.md` has scope lines.

**Required content**:
- Each shipped feature (Done on the board) that the scope lines do not cover → a proposed edit that adds it to scope.
- Each out-of-scope line that a Done task contradicts → a proposed edit that removes or narrows it.
- Each scope line no task covers, Done or open → listed as "scope with no task", no edit; the user decides.

**Sources to read**: `PROJECT_SPEC.md` scope and out-of-scope lines, `PRD.md`, `PROJECT_KANBAN.md`.

### Top-document check

**Needed when**: always on demand and on refresh.

**Required content**:
- Each claim in `README.md` or `PROJECT_SPEC.md` that names a file, command, feature or count → checked against the repo.
- A claim the repo does not back → a proposed edit with the true text.
- A shipped feature that `README.md` does not mention → a proposed edit only if `README.md` lists features of that kind.

**Sources to read**: `README.md`, `PROJECT_SPEC.md`, the files and commands they name; on refresh, the merged diff.

## Done when

- The roadmap is drafted (or refreshed) with its `Approved by:` line, or the report says why no roadmap is needed, or why `docs/architecture/roadmap.md` blocks it.
- Both checks ran, and the report holds one proposed-edit table or the line "No drift found".
