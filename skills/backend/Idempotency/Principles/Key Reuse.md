---
type: principle
---

# Key Reuse

**A key reused with a different body is a client bug, not a new request.**

Returning the first response hides a corrupted caller; treating it as new defeats the key.

→ Store a fingerprint of the payload and reject a mismatch.

Stated by [Idempotency](../Idempotency.md).
