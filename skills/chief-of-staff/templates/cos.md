# COS.md — the per-project file

The only artifact the Chief of Staff creates inside a project. It is simultaneously:

- the **project brief**,
- the **checklist** of everything the project must do,
- the **contract table**,
- the **decision log**,
- and the **resume point** for the next session.

One file, at the project root. If it is absent, CoS creates it. Its location *is* the project
identity — there is no registry of projects.

## Rules

1. **One writer per session.** The `session` field is the guard. A second session reads but does not
   write; it must say so rather than silently racing.
2. **`execution_mode` is approved, not assumed.** The user grants it, it is recorded under
   `## Permissions` with a date, and CoS does not change it mid-project without asking again. In
   `inline` mode CoS is doing the work itself — that is a fact the file must carry, not a detail.
3. **State lives here; HTML is a projection.** `aiskill render` produces a dashboard. Never edit the
   HTML — edit this file and re-render.
4. **Update on every transition, never in a batch.** A checklist updated at the end is a summary, not
   a tracker.
5. **`completed-verified` requires evidence in this session.** Otherwise `completed-pending`. The
   renderer warns on a verified task with no evidence; treat the warning as a defect.
6. **Status may regress.** When a contract changes and a verified task is no longer valid, reopen it
   to `in-progress` with a dated note. A checklist that cannot move backwards lies.
7. **Nothing is deleted.** New work is appended; descoped work becomes `cancelled` with a decision
   line. A removed row is a silently dropped requirement.
8. **Keep it under ~150 lines.** Finished tasks collapse to one `## Archive` line each. If the file
   stops fitting in a cheap read, CoS stops reading it, and then it is dead weight.

## Status vocabulary

Fixed set. `aiskill render` rejects anything else.

| Status | Label | Hex | Meaning |
|---|---|---|---|
| `completed-verified` | Completed · Verified | `#22c55e` | Works, evidence exists in this session |
| `completed-pending` | Completed · Pending | `#3b82f6` | Implemented, not yet verified |
| `blocked` | Blocked | `#ef4444` | Needs an external unblock |
| `in-progress` | In Progress | `#eab308` | Active work |
| `needs-input` | Needs Input | `#a855f7` | Waiting on the user |
| `not-started` | Not Started | `#6b7280` | No work begun |
| `cancelled` | Cancelled | `#9ca3af` | Descoped — kept visible, never deleted |

Colour is carried by the CSS class **and** the label text. Never by colour alone, never by emoji.

## Template

```markdown
---
project: <slug>
objective: "<one sentence: what done means to the user>"
phase: scope                # scope | build | integrate | verify | done
status: active              # active | blocked | complete
approval: routine           # trivial | routine | gated-approved | unrecorded
execution_mode: spawn       # spawn | handoff | inline — approved by the user, not assumed
created: 2026-12-06
updated: 2026-12-06
session: sess-xxxx          # single-writer guard
---

## Brief

**Outcome:** <what the user gets>

**Constraints:** <platform, deadline, non-negotiables>

**Done when:**
- [ ] <project-level acceptance criterion, falsifiable>
- [ ] <project-level acceptance criterion, falsifiable>

## Permissions

How this project may summon agents, approved by the user.

| Granted | Mode | Scope | Consequence accepted |
|---|---|---|---|
| 2026-12-06 | `spawn` | all domain agents | — |

If the mode is `inline`, every task executed that way is forced to `completed-pending` and needs a
peer review. Record that consequence here at the time it is accepted — not later, and not by
implication.

## Tasks

```yaml
phases:
  - id: P1
    name: Frame
    tasks:
      - id: P1.1
        title: <task>
        owner: cos            # an agent id, or `cos` for work CoS does itself
        status: completed-verified
        accepts: "<falsifiable condition>"
        evidence: "<what proved it>"
  - id: P2
    name: Build
    tasks:
      - id: P2.1
        title: <task>
        owner: <domain-id>
        status: not-started
        accepts: "<falsifiable condition>"
        evidence: ""
        depends_on: [P1.1]
```

## Contracts

| contract | owner | consumers | ver |
|---|---|---|---|
| contracts/<name>.yaml | <domain-id> | <domain-id>, <domain-id> | v1 |

One owner per contract. Shared ownership is not ownership.

## Decisions

- 2026-12-06 · <decision> — <rationale>. Owner: <domain-id>. ADR-001
- 2026-12-06 · **Scope added:** <what> — requested by <who>.
- 2026-12-06 · **Scope removed:** <what> — reason. Task <id> set to `cancelled`.

## Open

- **Blocked:** <task> waiting on <what>.
- **Ask user:** <question that changes what we build>

## Archive

- P0.1 · <agent> · completed-verified · <one-line outcome>, 2026-12-05
```

## Compaction

When `## Tasks` exceeds roughly 25 rows, move every terminal task (`completed-verified`,
`cancelled`) to `## Archive` as a single line. Keep the live table to open work plus the current
phase. Archive lines keep the id, owner, status, and outcome — enough to reconstruct what happened
without keeping the full record.
