---
type: principle
---

# Freshness Contract

**Each request type has its own freshness contract.**

Hashed assets never change and can be cache-first; HTML and current data cannot, so one strategy for all of them is wrong for at least one.

→ Choose the caching strategy per request type from how stale the answer may be.

Stated by [Offline](../Offline.md).
