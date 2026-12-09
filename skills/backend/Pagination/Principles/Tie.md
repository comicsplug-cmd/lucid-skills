---
type: principle
---

# Tie

**An ordering with ties is not a position.**

ORDER BY created_at leaves rows sharing a timestamp in an arbitrary order that can change between queries.

→ Add a unique column to the sort and the token.

Stated by [Pagination](../Pagination.md).
