---
type: principle
---

# Cache

**A cache that misses on every call is a surcharge.**

Prefix caching charges for the write and only pays back on a hit.

→ Keep volatile values out of the prefix and measure the hit rate.

Stated by [Cost Latency](../Cost Latency.md).
