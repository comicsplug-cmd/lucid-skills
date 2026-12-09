---
type: principle
---

# Inherited Ordering

**Pagination inherits the filter's ordering.**

A sort with ties gives the cursor no unique place to resume, so the pages disagree.

→ Make the default sort total by adding a unique tiebreaker.

Stated by [Filtering](../Filtering.md).
