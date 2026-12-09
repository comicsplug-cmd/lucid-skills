---
type: principle
---

# Fan-out

**A fan-out join is a silent multiplication.**

Joining two one-row-per-order tables on a non-unique key doubles revenue and the chart still renders.

→ Name the grain in the model and test uniqueness on its key.

Stated by [Modelling](../Modelling.md).
