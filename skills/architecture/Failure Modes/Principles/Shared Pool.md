---
type: principle
---

# Shared Pool

**One pool for every dependency lets the slowest set the throughput of all.**

Search waiting on threads takes the ones checkout needs.

→ Isolate with bulkheads, a separate pool or queue per dependency.

Stated by [Failure Modes](../Failure Modes.md).
