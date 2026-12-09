---
type: principle
---

# Replication

**Replication copies corruption as faithfully as it copies data.**

Every replica of a logically corrupted database holds the same wrong rows, so failover cannot repair it.

→ Keep a backup older than the corruption and make backup and restore the floor of the plan.

Stated by [Disaster Recovery](../Disaster Recovery.md).
