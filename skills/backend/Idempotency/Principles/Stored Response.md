---
type: principle
---

# Stored Response

**The response is part of the idempotency record.**

A retry that arrives before the first has finished is a duplicate execution in progress.

→ Store the status and body after completion and return 409 while it is in flight.

Stated by [Idempotency](../Idempotency.md).
