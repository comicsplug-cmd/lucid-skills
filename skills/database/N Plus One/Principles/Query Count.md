---
type: principle
---

# Query Count

**A constant query count is not a constant cost.**

An ORM that batches ten thousand ids into one IN list has fixed the count and grown the statement.

→ Bound the batch size and watch the parameter list as well as the count.

Stated by [N Plus One](../N Plus One.md).
