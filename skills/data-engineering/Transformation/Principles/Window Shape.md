---
type: principle
---

# Window Shape

**Row-wise transformations state their window: whole table, partition, or running frame.**

An unstated window makes an aggregate ambiguous: the same query means a total, a group subtotal, or a running sum depending on a clause nobody can see.

→ Name the partition and ordering of every window calculation in the model.

Stated by [Transformation](../Transformation.md).
Sourced from [Mode SQL Tutorial: Window Functions](../Knowledge/Practitioner/mode-window-functions.md).
