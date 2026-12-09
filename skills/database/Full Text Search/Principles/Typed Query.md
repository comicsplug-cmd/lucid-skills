---
type: principle
---

# Typed Query

**A query the user typed is not a query string.**

Apostrophes and operators in the input turn a concatenated tsquery into a syntax error or an injection surface.

→ Parse input into the query with a search parser.

Stated by [Full Text Search](../Full Text Search.md).
