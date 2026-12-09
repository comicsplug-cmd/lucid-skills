---
type: principle
---

# Metadata Deletion

**Dropping metadata is cheaper than deleting rows.**

DETACH PARTITION avoids the WAL, bloat and vacuum debt of a mass delete.

→ Retire time-series data by detaching the partition.

Stated by [Partitioning](../Partitioning.md).

## Also stated in

- [Data Retention](../../Data Retention/Principles/Metadata Deletion.md)
