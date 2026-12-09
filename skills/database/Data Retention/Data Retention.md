---
type: component
domain: database
---

# Data Retention

## Principles (5)

- [Batched Delete](Principles/Batched Delete.md)
- [Deletion](Principles/Deletion.md)
- [Implicit Lifetime](Principles/Implicit Lifetime.md)
- [Metadata Deletion](Principles/Metadata Deletion.md)
- [Slowest Copy](Principles/Slowest Copy.md)

## Knowledge

### Standards

- [PostgreSQL 19 documentation](Knowledge/Standards/pg-docs.md)

### Practitioner

- [Percona Blog](Knowledge/Practitioner/percona.md)

## Where this bends

The derived copies outlive the source — search, cache and warehouse each carry their own deletion problem.

→ [Percona Blog](Knowledge/Practitioner/percona.md)
