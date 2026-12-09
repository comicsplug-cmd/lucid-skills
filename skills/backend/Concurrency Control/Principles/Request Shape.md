---
type: principle
---

# Request Shape

**The request shape decides whether a write can be lost.**

A whole-object write cannot preserve a field the sender never saw; a field-level patch can.

→ Send the fields that changed and keep the version check as the backstop.

Stated by [Concurrency Control](../Concurrency Control.md).
