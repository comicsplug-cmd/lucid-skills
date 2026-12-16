---
type: knowledge
kind: standard
url: https://www.postgresql.org/docs/current/warm-standby.html
---

# PostgreSQL: Monitoring Replication

Replication lag is measured in bytes and in time, and they mean different things.

<https://www.postgresql.org/docs/current/warm-standby.html>

## Locator

> You can calculate this lag by comparing the current WAL write location on the primary with the last WAL location received by the standby.
> — PostgreSQL 26.2: Monitoring Replication

Cited by [Replication](../../Replication.md).
