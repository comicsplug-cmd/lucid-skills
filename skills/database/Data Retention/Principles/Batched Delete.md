---
type: principle
---

# Batched Delete

**One large delete is a transaction, not a cleanup.**

It holds locks, produces WAL and leaves bloat that outlives the statement.

→ Delete in bounded, restartable batches with a pause.

Stated by [Data Retention](../Data Retention.md).
