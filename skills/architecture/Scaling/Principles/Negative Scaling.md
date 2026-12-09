---
type: principle
---

# Negative Scaling

**Some bottlenecks get worse with more instances.**

A shared lock or a single-writer database turns added concurrency into contention.

→ Identify stateful tiers and partition or resize them rather than replicating the stateless ones.

Stated by [Scaling](../Scaling.md).
