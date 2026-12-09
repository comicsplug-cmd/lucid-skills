---
type: component
domain: database
---

# Transactions

## Principles (5)

- [Accepted Anomalies](Principles/Accepted Anomalies.md)
- [Isolation Boundary](Principles/Isolation Boundary.md)
- [Lock Latency](Principles/Lock Latency.md)
- [Serialization Failure](Principles/Serialization Failure.md)
- [Write Skew](Principles/Write Skew.md)

## Knowledge

### Standards

- [Transaction Isolation](Knowledge/Standards/pg-mvcc.md)
- [PostgreSQL 19 documentation](Knowledge/Standards/pg-docs.md)

### Practitioner

- [Percona Blog](Knowledge/Practitioner/percona.md)
- [Designing Data-Intensive Applications](Knowledge/Practitioner/ddia.md)

## Where this bends

The anomaly is write skew — serialisable or an explicit lock is the only fix, and the isolation level then costs retries.

→ [Percona Blog](Knowledge/Practitioner/percona.md), [Designing Data-Intensive Applications](Knowledge/Practitioner/ddia.md)
