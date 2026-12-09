---
type: principle
---

# Batch

**A batch is a unit of reversibility.**

One UPDATE over ten million rows cannot be stopped, rolled back cheaply, or resumed after a failure.

→ Backfill in batches with commits between them.

Stated by [Migrations](../Migrations.md).
