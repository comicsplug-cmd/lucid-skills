---
type: component
domain: database
---

# N Plus One

## Principles (5)

- [Aggregate](Principles/Aggregate.md)
- [Correct Results](Principles/Correct Results.md)
- [Eager Loading](Principles/Eager Loading.md)
- [Query Count](Principles/Query Count.md)
- [Round Trip](Principles/Round Trip.md)

## Knowledge

### Standards

- [PostgreSQL 19 documentation](Knowledge/Standards/pg-docs.md)

### Practitioner

- [Use The Index, Luke](Knowledge/Practitioner/use-index-luke.md)

## Where this bends

The ORM batches by default — the count is constant and the cost is a huge IN list, not a loop.

→ [Use The Index, Luke](Knowledge/Practitioner/use-index-luke.md)
