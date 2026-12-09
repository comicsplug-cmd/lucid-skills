---
type: principle
---

# Opacity

**Opacity is a boundary, not an encoding.**

A client that decodes a base64 token has coupled itself to your storage layout.

→ Keep the token opaque and make end-of-collection an explicit empty token.

Stated by [Pagination](../Pagination.md).
