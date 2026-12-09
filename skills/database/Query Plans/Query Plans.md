---
type: component
domain: database
---

# Query Plans

## Principles (5)

- [Deepest Node](Principles/Deepest Node.md)
- [Estimate](Principles/Estimate.md)
- [Hint](Principles/Hint.md)
- [Statistics](Principles/Statistics.md)
- [Time Distribution](Principles/Time Distribution.md)

## Knowledge

### Standards

- [Using EXPLAIN](Knowledge/Standards/pg-explain.md)
- [PostgreSQL 19 documentation](Knowledge/Standards/pg-docs.md)

### Practitioner

- [Brent Ozar](Knowledge/Practitioner/brentozar.md)
- [Use The Index, Luke](Knowledge/Practitioner/use-index-luke.md)

## Where this bends

The plan is estimated, not measured — the row count is a guess from stale statistics and ANALYZE changes the answer.

→ [Brent Ozar](Knowledge/Practitioner/brentozar.md), [Use The Index, Luke](Knowledge/Practitioner/use-index-luke.md)
