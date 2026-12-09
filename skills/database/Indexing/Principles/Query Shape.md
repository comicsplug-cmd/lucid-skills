---
type: principle
---

# Query Shape

**An index is a structure for one query shape.**

A composite on (a, b) answers a alone but not b alone, because the order is the algorithm.

→ Build composite indexes in the order the query filters and sorts.

Stated by [Indexing](../Indexing.md).
