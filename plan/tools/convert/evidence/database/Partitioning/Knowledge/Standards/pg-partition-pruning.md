---
type: knowledge
kind: standard
url: https://www.postgresql.org/docs/current/ddl-partitioning.html
---

# PostgreSQL: Table Partitioning — Partition Pruning

Pruning eliminates partitions only when the predicate allows it.

<https://www.postgresql.org/docs/current/ddl-partitioning.html>

## Locator

> CREATE INDEX ON measurement (logdate); Ensure that the enable_partition_pruning configuration parameter is not disabled in postgresql.conf.
> — PostgreSQL 5.11: Table Partitioning

Cited by [Partitioning](../../Partitioning.md).
