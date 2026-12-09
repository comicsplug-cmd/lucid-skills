---
type: principle
---

# Lock Duration

**Lock duration is the resource being spent.**

ACCESS EXCLUSIVE on a live table blocks every reader, and a long ALTER queues the whole application behind it.

→ Know the lock each statement takes and bound its wait with a timeout.

Stated by [Migrations](../Migrations.md).
