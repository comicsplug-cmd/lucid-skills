---
type: principle
---

# Round Trip

**Round trips, not query time, are the cost of a loop.**

Two hundred one-millisecond queries spend two hundred milliseconds in transit, which no index can remove.

→ Count queries per request, not just the duration of each.

Stated by [N Plus One](../N Plus One.md).
