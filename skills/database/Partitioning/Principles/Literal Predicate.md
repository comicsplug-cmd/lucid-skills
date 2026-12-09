---
type: principle
---

# Literal Predicate

**Pruning needs a literal predicate on the key.**

Wrapping the partition column in a function removes the information the planner uses to skip children.

→ Filter on the bare key column.

Stated by [Partitioning](../Partitioning.md).
