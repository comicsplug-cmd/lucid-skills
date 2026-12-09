---
type: principle
---

# Pruning

**Partitioning pays off only when queries prune.**

The planner skips children based on the predicate on the key, so a query filtering another column visits every one.

→ Choose the key from the actual query predicates.

Stated by [Partitioning](../Partitioning.md).
