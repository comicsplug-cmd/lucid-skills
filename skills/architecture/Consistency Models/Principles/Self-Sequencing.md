---
type: principle
---

# Self-Sequencing

**Ordering survives transport only if the message carries its own sequence.**

Queues redeliver and reorder, so arrival time is not evidence of event order.

→ Attach a monotonic key and let consumers detect a gap.

Stated by [Consistency Models](../Consistency Models.md).
