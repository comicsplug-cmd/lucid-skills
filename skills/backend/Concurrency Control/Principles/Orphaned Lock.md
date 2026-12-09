---
type: principle
---

# Orphaned Lock

**A lock outlives the process that took it.**

A crashed holder cannot release a row lock or renew a lease, so the next writer waits on a dead owner.

→ Give every lock a timeout or a fencing token that invalidates the stale holder.

Stated by [Concurrency Control](../Concurrency Control.md).
