---
type: knowledge
kind: standard
url: https://www.postgresql.org/docs/current/warm-standby.html
---

# PostgreSQL: Replication Slots

Slots retain WAL for a replica; an abandoned slot retains it forever.

<https://www.postgresql.org/docs/current/warm-standby.html>

## Locator

> If replication slots will be used, ensure that max_replication_slots is set sufficiently high as well.
> — PostgreSQL 26.2: Replication Slots

Cited by [Replication](../../Replication.md).
