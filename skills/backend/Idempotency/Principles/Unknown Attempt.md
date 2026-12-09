---
type: principle
---

# Unknown Attempt

**A retry cannot tell whether the first attempt landed.**

The response was lost, not necessarily the request, and the client has no way to distinguish the two.

→ Make the key the identity of the request so a repeat resolves to the original result.

Stated by [Idempotency](../Idempotency.md).
