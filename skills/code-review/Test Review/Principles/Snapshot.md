---
type: principle
---

# Snapshot

**A snapshot records shape, not correctness.**

It fails on any change and passes on a wrong output that keeps the shape, so it cannot distinguish a regression from an intended change.

→ Review the snapshot diff as the assertion itself.

Stated by [Test Review](../Test Review.md).
