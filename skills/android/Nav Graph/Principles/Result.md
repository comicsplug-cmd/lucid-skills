---
type: principle
---

# Result

**A result scoped to a screen must survive the screen's death.**

A companion object lives in the process, which may be gone when the result is read.

→ Store results in a saved-state handle owned by the graph.

Stated by [Nav Graph](../Nav Graph.md).
