---
type: principle
---

# Covering Index

**A covering index trades space for a heap visit.**

Including the selected columns lets the index answer without returning to the table.

→ Add INCLUDE columns for the hot query, not for every query.

Stated by [Indexing](../Indexing.md).
