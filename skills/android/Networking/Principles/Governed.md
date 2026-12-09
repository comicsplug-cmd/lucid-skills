---
type: principle
---

# Governed

**A cache is governed by the server's Cache-Control.**

Enabling a disk cache without respecting those headers gives either stale content or no offline behaviour.

→ Configure the cache deliberately and make the server's policy the offline contract.

Stated by [Networking](../Networking.md).
