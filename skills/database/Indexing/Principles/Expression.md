---
type: principle
---

# Expression

**A function on the column is a different column.**

lower(email) cannot use an index on email because the stored values were never transformed.

→ Index the expression or store the normalised value.

Stated by [Indexing](../Indexing.md).
