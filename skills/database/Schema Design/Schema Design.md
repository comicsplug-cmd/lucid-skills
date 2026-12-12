---
type: component
domain: database
---

# Schema Design

## Principles (6)

- [Admitted Value](Principles/Admitted Value.md)
- [Constraint Rule](Principles/Constraint Rule.md)
- [Foreign Key](Principles/Foreign Key.md)
- [Nullability](Principles/Nullability.md)
- [Spanning Invariant](Principles/Spanning Invariant.md)

- [Normalization](Principles/Normalization.md)

## Knowledge

### Standards

- [PostgreSQL 19 documentation](Knowledge/Standards/pg-docs.md)

### Practitioner

- [Use The Index, Luke](Knowledge/Practitioner/use-index-luke.md)
- [Modern SQL](Knowledge/Practitioner/modernsql.md)

- [Wikipedia: Database Normalization](Knowledge/Practitioner/wikipedia-database-normalization.md)

## Where this bends

The invariant spans two tables — no constraint expresses it and the application is the only enforcement.

→ [Use The Index, Luke](Knowledge/Practitioner/use-index-luke.md), [Modern SQL](Knowledge/Practitioner/modernsql.md)
