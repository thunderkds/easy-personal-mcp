# PACK.md — PM
**Pack**: `pm`
**Domain**: Project scope, roadmap and upkeep of the top documents (`README.md`, `PROJECT_SPEC.md`)
**Core framework version tested**: 1.18+

---

## When to use this pack

Select when the project's scope, roadmap or top documents drift from what shipped, and nobody keeps them current. The core agents write code and the Supervisor keeps the board. This pack adds one role that keeps a roadmap and reports drift in scope and top documents as exact proposed edits. It sits beside `tech-lead`: `tech-lead` keeps architecture documents, `pm` keeps scope and roadmap.

**Select this pack when your project involves:**
- More than one milestone or release ahead (a roadmap helps)
- A `PROJECT_SPEC.md` scope or out-of-scope list that the board has outgrown
- A `README.md` that new readers rely on, and that falls behind after merges
- A stakeholder who asks "what ships next" more often than "how is it built"

**Do NOT select if:** the project has one release and a short `README.md`. The Supervisor's own upkeep covers it.

---

## What this pack adds

| Resource | Type | Purpose |
|----------|------|---------|
| `pm` | Agent | Drafts `docs/roadmap.md` for approval, checks scope and top documents, reports proposed edits |
| `scope-roadmap` | Skill | The roadmap template, the scope check, the top-document check and the proposed-edit format |

**Boundary from core agents:**
- The Supervisor keeps `PRD.md`, `PROJECT_SPEC.md`, `README.md` and `PROJECT_KANBAN.md`. `pm` reads them and never edits them. It reports each change as a proposed edit; the Supervisor applies it after you approve.
- `pm` owns `docs/roadmap.md` only.
- `pm` writes no code, moves no board card, merges nothing and sets no priority. You decide priorities.
- With the `tech-lead` pack: if `docs/architecture/roadmap.md` exists, `pm` writes no second roadmap. It reports both, and you pick one owner. The guard runs both ways: if `docs/roadmap.md` exists, `tech-lead` links to it and writes no roadmap of its own.

---

## Agents installed

### `pm`
**File**: `packs/pm/agents/pm.md`
Drafts `docs/roadmap.md` with an empty `Approved by:` line first. Every milestone and every proposed edit names its source; statements that no source backs carry `(inferred)`.

---

## Skills installed

### `scope-roadmap`
**File**: `packs/pm/skills/scope-roadmap/SKILL.md`
The roadmap template (milestone table and a Mermaid `timeline`), the scope check, the top-document check, and the proposed-edit table: `File | Line | Current text | Proposed text | Reason | Source`.

---

## User guide

### 1. Activate the pack

Every project ships this pack inactive in `packs/`. No CLI loads it until it is activated (ADR-0002). Recommended by `select-packs`, activated on client approval: run `/select-packs`, or ask your Supervisor. The skill copies two paths into the kit folders. To copy by hand instead, first check that neither `agents/pm.md` nor `skills/scope-roadmap` exists: do not overwrite an existing one, because these commands replace it.

```sh
cp packs/pm/agents/pm.md agents/
cp -r packs/pm/skills/scope-roadmap skills/
```

The skill refuses the whole pack when one of the two names already holds other content.

### 2. When to spawn `pm`

| Trigger | When | Result |
|---|---|---|
| Stage 2 | New project, after `PROJECT_SPEC.md` is locked | A draft `docs/roadmap.md` for your approval |
| On demand | You ask for it | The scope check and the top-document check; a draft roadmap if none exists |
| Refresh | After a merge | The affected roadmap lines updated; proposed edits for any drift |

The pipeline does not spawn `pm` on its own. Ask your Supervisor for it.

### 3. The approval step

1. The agent writes a draft `docs/roadmap.md` with an empty `Approved by:` line.
2. You read it and change any milestone or order.
3. You tell the Supervisor it is approved. The Supervisor fills the `Approved by:` line (your name and the date) and commits it.
4. For proposed edits: you approve each row; the Supervisor applies the approved rows to the named file.
5. A refresh that changes an approved roadmap empties its `Approved by:` line. The report lists the changed lines; you approve them again, as in step 3.
6. In `[auto]` mode the agent stops after the draft and the final report lists it for your approval.

### 4. Example spawn

```
Agent({ subagent_type: "pm", prompt: "T0xx: on demand — run the scope check and the top-document check; draft docs/roadmap.md if none exists. Draft only; wait for approval." })
```

### 5. Rules the agent follows

- Roadmap first. A roadmap it wrote in this run is never approved.
- It never edits `PRD.md`, `PROJECT_SPEC.md`, `README.md` or `PROJECT_KANBAN.md`.
- It writes no code, moves no board card, merges nothing and sets no priority.
- Every milestone and proposed edit names its source. Unbacked statements carry `(inferred)`.
- One roadmap: none at `docs/roadmap.md` if `docs/architecture/roadmap.md` exists.
