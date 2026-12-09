---
type: principle
---

# Per-Key Ordering

**Ordering is something you buy per key.**

A global order serialises every partition, while a per-key order only needs the producer to agree on the key.

→ Choose the key the domain already treats as sequential and scope order to it.

Stated by [Async Delivery](../Async Delivery.md).
