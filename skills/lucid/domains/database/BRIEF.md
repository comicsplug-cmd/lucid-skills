---
name: database
scope: Schema, indexes, transactions, migrations, and query cost.
description: |
  How-to guidance for relational schema design, index selection, reading query
  plans, transaction isolation and the anomalies each level permits, zero-downtime
  migrations, and eliminating N+1 queries. Use when designing a table, adding an
  index, diagnosing a slow query, choosing an isolation level, or changing a
  schema in production.
---

# Database

Six guides. Search, then read the one that matches.

```sh
lucid search "composite index column order" --domain database
lucid retrieve database/indexing
```

PostgreSQL 19 is the current major release (2026-11-19); 18 reaches EOL in 2030. Version-specific
behaviour is flagged in the guides where it matters — check before citing a feature to a colleague on an
older cluster.

Schema, indexes and transactions belong here. The API contract above them is `backend`; connection
credentials are `security`; backups and failover are `devops`.
