---
type: principle
---

# Eager Loading

**Eager loading can trade a loop for a fan-out.**

A join across a one-to-many relation duplicates the parent for every child and can return ten thousand rows for fifty.

→ Fetch children in one query by parent id and assemble in memory when the join duplicates.

Stated by [N Plus One](../N Plus One.md).
