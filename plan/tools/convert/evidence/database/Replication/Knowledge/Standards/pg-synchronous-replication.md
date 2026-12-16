---
type: knowledge
kind: standard
url: https://www.postgresql.org/docs/current/warm-standby.html
---

# PostgreSQL: Warm Standby and Synchronous Replication

Synchronous commit makes a transaction visible on the standby before returning.

<https://www.postgresql.org/docs/current/warm-standby.html>

## Locator

> It should be noted that log shipping is asynchronous, i.e., the WAL records are shipped after transaction commit.
> — PostgreSQL 26.2: Warm Standby

Cited by [Replication](../../Replication.md).
