---
type: principle
---

# Cursor

**A cursor is a position in an ordering, not an offset.**

An offset skips rows inserted while the client was reading, so the pages drift.

→ Encode the last sort key in the token and seek from it.

Stated by [Pagination](../Pagination.md).
