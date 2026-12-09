---
type: component
domain: database
---

# Partitioning

## Principles (5)

- [Default Partition](Principles/Default Partition.md)
- [Literal Predicate](Principles/Literal Predicate.md)
- [Metadata Deletion](Principles/Metadata Deletion.md)
- [Partition Count](Principles/Partition Count.md)
- [Pruning](Principles/Pruning.md)

## Knowledge

### Standards

- [PostgreSQL 19 documentation](Knowledge/Standards/pg-docs.md)

### Practitioner

- [Designing Data-Intensive Applications](Knowledge/Practitioner/ddia.md)

## Where this bends

The query omits the partition key — every partition is scanned and the table is slower than before.

→ [Designing Data-Intensive Applications](Knowledge/Practitioner/ddia.md)
