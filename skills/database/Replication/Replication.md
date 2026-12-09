---
type: component
domain: database
---

# Replication

## Principles (5)

- [Failover](Principles/Failover.md)
- [Lag](Principles/Lag.md)
- [Read-Your-Writes](Principles/Read-Your-Writes.md)
- [Replica](Principles/Replica.md)
- [Slot](Principles/Slot.md)

## Knowledge

### Standards

- [PostgreSQL 19 documentation](Knowledge/Standards/pg-docs.md)

### Practitioner

- [Percona Blog](Knowledge/Practitioner/percona.md)
- [Jepsen analyses](Knowledge/Practitioner/jepsen.md)
- [Designing Data-Intensive Applications](Knowledge/Practitioner/ddia.md)

## Where this bends

The write and the read sit in different transactions — read-your-writes needs the LSN, not a time window.

→ [Percona Blog](Knowledge/Practitioner/percona.md), [Jepsen analyses](Knowledge/Practitioner/jepsen.md), [Designing Data-Intensive Applications](Knowledge/Practitioner/ddia.md)
