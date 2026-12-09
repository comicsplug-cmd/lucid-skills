---
type: principle
---

# Replica

**A replica is a copy at a point in time, not the same database.**

Every read from it is a decision about how much staleness is acceptable.

→ Classify reads by tolerance and route the rest to the primary.

Stated by [Replication](../Replication.md).
