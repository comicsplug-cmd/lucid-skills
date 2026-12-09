---
type: principle
---

# Slot

**A replication slot retains WAL for a consumer that may be gone.**

The primary keeps everything the slot has not acknowledged until the disk fills.

→ Monitor slots and drop the abandoned ones.

Stated by [Replication](../Replication.md).
