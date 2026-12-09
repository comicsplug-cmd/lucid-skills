---
type: principle
---

# Scope

**A scope outlives what it observes only by accident.**

A flow collected in a long-lived scope keeps updating a screen that is gone; a composable-scoped request dies at rotation.

→ Tie collection to the lifecycle and work to the owner that should survive it.

Stated by [Lifecycle](../Lifecycle.md).
