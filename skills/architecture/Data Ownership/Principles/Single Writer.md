---
type: principle
---

# Single Writer

**Two writers to a fact produce two truths.**

Their updates race and the last one silently overwrites the other's contribution.

→ Assign one writer per entity and route every other access through its API or events.

Stated by [Data Ownership](../Data Ownership.md).
