# Decision Records

## When an ADR is required

An ADR is for decisions that are **expensive to reverse**. Not every choice deserves one.

| Requires an ADR | Does not |
|---|---|
| A boundary or service split | A function name |
| A data ownership change | A library version bump |
| A public contract shape | An internal refactor behind a contract |
| A storage or messaging technology | A lint rule |
| An authentication or trust model | A UI component choice |
| A migration strategy | A test fixture |

Rule of thumb: if reversing it would take more than a day, or more than one team, write it down.

## Format

Short. One screen. The value is in the alternatives, not the prose.

```markdown
# ADR-014 — Invoices own their own match state

Status:   accepted · 2026-12-06 · supersedes ADR-009
Owners:   backend-engineering (implementation), software-architecture (contract)

## Context
Matching currently writes into the orders table. Two teams now need to change match
rules independently, and every change requires an orders deploy.

## Decision
Invoices own match state. Orders reference a match id and never write match fields.

## Alternatives rejected
- Shared table with a rule engine: keeps one deploy for two teams (rejected: the
  original problem).
- Event-only projection: eventual consistency breaks the invoice view (rejected:
  quality-attribute scenario 2 requires read-your-writes).

## Consequences
+ Match rules ship without an orders deploy.
+ One writer per table.
− Invoice service must expose a match summary for the orders view.
− Backfill required; see migration plan.

## Revisit if
Match volume exceeds 5k/s, or a second consumer needs the same projection.
```

## Status values

| Status | Meaning |
|---|---|
| `proposed` | Written, not agreed; may be implemented behind a flag |
| `accepted` | In force |
| `superseded by ADR-nnn` | Replaced; kept for history |
| `deprecated` | No longer recommended, still running |
| `rejected` | Considered and declined — keep it, it prevents a repeat |

Never delete an ADR. A rejected decision that disappears gets proposed again by the next person.

## Location and naming

```
docs/adr/
├── README.md          index, newest first
├── 0001-record-architecture-decisions.md
├── 0014-invoices-own-match-state.md
└── ...
```

One file per decision, numbered, never renumbered. The index lists number, title, status, date — and is
the only file a reader needs to scan.

## The index

| # | Decision | Status | Date |
|---|---|---|---|
| 014 | Invoices own match state | accepted | 2026-12-06 |
| 013 | Postgres over event store for ledger | accepted | 2026-11-18 |
| 012 | Split ingest from reporting | superseded by 014 | 2026-10-02 |

## How ADRs interact with agents

- The agent that owns the surface writes the ADR; `software-architecture` arbitrates when ownership is
  unclear.
- A contract change without an ADR is a contract change nobody agreed to.
- CoS reads the ADR index when scoping work, because it records what is already decided. Re-deciding an
  accepted ADR inside a task is scope creep with extra steps.
- An ADR that cites a quality-attribute scenario should link to it; a decision without a scenario is a
  preference.

## Review

Review the index quarterly, or when a `Revisit if` condition is met. Two questions:

1. Which accepted decisions have a `Revisit if` condition that is now true?
2. Which decisions have no owner left in the organisation?

A decision whose owner has left is not decided; it is inherited.
