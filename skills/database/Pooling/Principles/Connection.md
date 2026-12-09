---
type: principle
---

# Connection

**A connection is a scarce server process, not a client convenience.**

Each backend consumes memory and contends for shared structures, so raising max_connections degrades every query.

→ Bound the total connections across every service.

Stated by [Pooling](../Pooling.md).
