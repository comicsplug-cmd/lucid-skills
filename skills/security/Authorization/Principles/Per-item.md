---
type: principle
---

# Per-item

**A per-item check on a list turns one decision into N.**

The loop is both the leak and the latency, and filtering in code after fetching is the same bug.

→ Push the scope into the query so the database returns only the objects the caller may see.

Stated by [Authorization](../Authorization.md).
