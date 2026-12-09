---
type: principle
---

# Unread Index

**An unused index is a write cost with no reader.**

Every insert maintains it, so ten near-duplicate indexes tax every write for no query.

→ Drop indexes that no plan has touched in a month.

Stated by [Indexing](../Indexing.md).
