---
type: component
domain: database
---

# Indexing

## Principles (5)

- [Covering Index](Principles/Covering Index.md)
- [Expression](Principles/Expression.md)
- [Planner](Principles/Planner.md)
- [Query Shape](Principles/Query Shape.md)
- [Unread Index](Principles/Unread Index.md)

## Knowledge

### Standards

- [PostgreSQL 19 documentation](Knowledge/Standards/pg-docs.md)

### Practitioner

- [Use The Index, Luke](Knowledge/Practitioner/use-index-luke.md)

## Where this bends

The table is small or the column is low-cardinality — the planner ignores the index and you pay for the writes.

→ [Use The Index, Luke](Knowledge/Practitioner/use-index-luke.md)
