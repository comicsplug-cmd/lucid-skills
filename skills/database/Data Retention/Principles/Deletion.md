---
type: principle
---

# Deletion

**Deleting a row is not deleting the data.**

The row has copies in the search index, the cache, the warehouse and the backup, each with its own lifetime and owner.

→ Trace every derived copy on the erasure path before calling the deletion done.

Stated by [Data Retention](../Data Retention.md).
