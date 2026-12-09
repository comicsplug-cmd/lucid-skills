---
type: principle
---

# Slow Failure

**Slow holds resources while fast fails cleanly.**

A dependency that never answers consumes every thread and turns a partial problem into a full outage.

→ Enumerate down, slow, erroring and wrong separately and bound each call with a timeout and concurrency limit.

Stated by [Failure Modes](../Failure Modes.md).
