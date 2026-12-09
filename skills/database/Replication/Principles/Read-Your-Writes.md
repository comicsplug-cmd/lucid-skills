---
type: principle
---

# Read-Your-Writes

**Read-your-writes is a position, not a duration.**

A time window is a guess that fails under load; the write's LSN is the exact thing the replica must have replayed.

→ Store the LSN with the write and wait for the replica to pass it.

Stated by [Replication](../Replication.md).
