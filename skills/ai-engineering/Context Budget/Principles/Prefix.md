---
type: principle
---

# Prefix

**Prefix caching has a boundary at the first volatile token.**

A timestamp near the top invalidates everything after it, so a long shared prefix can cost less than a short changing one.

→ Order stable content first and volatile content last.

Stated by [Context Budget](../Context Budget.md).
