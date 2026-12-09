---
type: component
domain: database
---

# Pooling

## Principles (5)

- [Connection](Principles/Connection.md)
- [Held Time](Principles/Held Time.md)
- [Long-Lived Process](Principles/Long-Lived Process.md)
- [Pool Size](Principles/Pool Size.md)
- [Sum](Principles/Sum.md)

## Knowledge

### Standards

- [PgBouncer features](Knowledge/Standards/pgbouncer.md)
- [PostgreSQL 19 documentation](Knowledge/Standards/pg-docs.md)

### Practitioner

- [Percona Blog](Knowledge/Practitioner/percona.md)

## Where this bends

The compute is serverless — every invocation wants a connection and no pool size survives that.

→ [Percona Blog](Knowledge/Practitioner/percona.md)
