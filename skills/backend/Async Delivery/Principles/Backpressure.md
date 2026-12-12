---
type: principle
---

# Backpressure

**Producers are paced by consumers: flow control prevents a fast sender overwhelming a slow receiver.**

Flow control is the process of managing the rate of data transmission between two nodes to prevent a fast sender from overwhelming a slow receiver. An unbounded buffer between a fast producer and a slow consumer does not absorb the mismatch — it converts it into memory pressure and then into collapse.

→ Apply backpressure at every queue edge: bounded buffers, demand signals from the consumer, and a drop-or-shed policy decided before the flood arrives.

Stated by [Async Delivery](../Async Delivery.md).
Sourced from [Wikipedia: Flow Control (Data)](../Knowledge/Practitioner/wikipedia-flow-control.md).
