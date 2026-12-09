---
type: principle
---

# Lost Update

**A lost update is invisible to both writers.**

Each writer's read was correct when it happened; the overwrite only becomes wrong in the interval between the read and the write.

→ Put the check in the write itself, comparing the version that was read.

Stated by [Concurrency Control](../Concurrency Control.md).
