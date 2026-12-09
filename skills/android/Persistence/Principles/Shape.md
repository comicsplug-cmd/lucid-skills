---
type: principle
---

# Shape

**A shape change and its backfill have different lifetimes.**

Adding a required column in one release forces every reader to handle null until the data is filled.

→ Add nullable, backfill, then tighten in a later release — or backfill inside the migration that adds the column.

Stated by [Persistence](../Persistence.md).
