---
type: principle
---

# Conflict Response

**A conflict response without current state is a conflict that loses the edit.**

Telling a client to refetch discards the unsaved change it was holding.

→ Return the current representation with 409 or 412 so the merge can happen at the client.

Stated by [Concurrency Control](../Concurrency Control.md).
