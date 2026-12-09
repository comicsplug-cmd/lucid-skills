---
type: principle
---

# Double Paint

**A client-rendered page pays for its first paint twice.**

The document arrives, then JavaScript arrives, then the content appears; an indexable or above-the-fold page cannot afford the second wait.

→ Server-render the shell for anything that must be seen or crawled before JS.

Stated by [Rendering Strategy](../Rendering Strategy.md).
