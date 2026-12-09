---
type: principle
---

# Cache Key

**A cache key must contain every input the response depends on.**

A header that changes the representation but not the key produces the wrong representation under the right URL.

→ Declare each such header in Vary and check the key against the real dependencies.

Stated by [HTTP Caching](../HTTP Caching.md).
