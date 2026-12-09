---
type: principle
---

# Scan

**A substring scan is not a search index.**

LIKE '%term%' cannot rank and cannot use a B-tree, so it reads the whole table and returns whatever order it finds.

→ Build a lexeme index for the text fields that matter.

Stated by [Full Text Search](../Full Text Search.md).
