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


### Examples

- [Worked example: read a plan before rewriting](Knowledge/Practitioner/example-worked-example-read-a-plan-before-rewriting.md)

## Where this bends

The plan is estimated, not measured — the row count is a guess from stale statistics and ANALYZE changes the answer.

→ [Brent Ozar](Knowledge/Practitioner/brentozar.md), [Use The Index, Luke](Knowledge/Practitioner/use-index-luke.md)

## Support

`EXPLAIN ANALYZE` is engine-specific: PostgreSQL uses `EXPLAIN (ANALYZE, BUFFERS)`,
MySQL `EXPLAIN ANALYZE`, SQL Server `SET STATISTICS IO ON`. The plan shape
differs; the discipline does not.
