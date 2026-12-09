---
type: principle
---

# Validator

**A validator turns a revalidation into a few bytes.**

An ETag lets the cache ask whether anything changed instead of fetching the body again.

→ Emit a validator and honour If-None-Match with a 304.

Stated by [HTTP Caching](../HTTP Caching.md).
