---
type: principle
---

# Independent Rollback

**Schema and code in one step cannot be rolled back independently.**

A deploy that writes a new shape leaves the old artifact unable to read it.

→ Expand the schema, backfill, switch reads, then contract in separate steps.

Stated by [Evolution](../Evolution.md).
