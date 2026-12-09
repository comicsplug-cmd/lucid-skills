---
type: principle
---

# Server Cache

**A server cache is a cache, not a store.**

It is keyed by resource and invalidated on mutation; copying it into a global store creates a second truth that no invalidation reaches.

→ Read from the cache and refetch rather than mirroring it.

Stated by [State and Data](../State and Data.md).
