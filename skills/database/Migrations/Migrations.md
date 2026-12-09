---
type: component
domain: database
---

# Migrations

## Principles (5)

- [Atomic Deploy](Principles/Atomic Deploy.md)
- [Batch](Principles/Batch.md)
- [Both Schemas](Principles/Both Schemas.md)
- [Lock Duration](Principles/Lock Duration.md)
- [Rollback](Principles/Rollback.md)

## Knowledge

### Standards

- [Explicit Locking](Knowledge/Standards/pg-locking.md)
- [PostgreSQL 19 documentation](Knowledge/Standards/pg-docs.md)

### Practitioner

- [Percona Blog](Knowledge/Practitioner/percona.md)
- [Use The Index, Luke](Knowledge/Practitioner/use-index-luke.md)

## Where this bends

The deploy is not atomic across instances — old and new code run against both schemas, and the expand step is the design.

→ [Percona Blog](Knowledge/Practitioner/percona.md), [Use The Index, Luke](Knowledge/Practitioner/use-index-luke.md)
