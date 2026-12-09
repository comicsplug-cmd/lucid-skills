---
type: principle
---

# Partition Count

**Partition count is a planning cost.**

Each child adds work to every plan, so thousands of partitions make planning slower than the scan they avoid.

→ Size partitions in the dozens, not the thousands.

Stated by [Partitioning](../Partitioning.md).
