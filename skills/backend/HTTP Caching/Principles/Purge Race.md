---
type: principle
---

# Purge Race

**Purging races every request in flight.**

A purge is a point-in-time edit to a distributed store whose readers already hold the old key.

→ Version the key in the URL and let the old entry expire on its own.

Stated by [HTTP Caching](../HTTP Caching.md).
