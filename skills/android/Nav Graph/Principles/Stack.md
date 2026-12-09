---
type: principle
---

# Stack

**The back stack is data, not a side effect.**

A destination reached by a notification has no history, so Back exits instead of returning to the parent.

→ Synthesize the stack the user would have walked and pop to it explicitly.

Stated by [Nav Graph](../Nav Graph.md).
