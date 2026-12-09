---
type: principle
---

# Filter Plan

**A filter is a query plan before it is an API feature.**

A grammar can express a predicate that no index can answer, and the database will scan.

→ Pair each allowed filter with an index and read the plan before shipping it.

Stated by [Filtering](../Filtering.md).
