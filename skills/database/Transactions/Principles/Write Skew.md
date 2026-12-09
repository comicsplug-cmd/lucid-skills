---
type: principle
---

# Write Skew

**Write skew comes from two valid snapshots, not from bad code.**

Each transaction reads a state that is true when it reads it, and both commit a combination that is false.

→ Use SERIALIZABLE or an explicit lock when an invariant spans rows.

Stated by [Transactions](../Transactions.md).
