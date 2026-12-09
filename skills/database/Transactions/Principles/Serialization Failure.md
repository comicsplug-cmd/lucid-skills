---
type: principle
---

# Serialization Failure

**A serialization failure is a normal outcome.**

Under SERIALIZABLE the database rejects one writer by design, so the application must treat 40001 as a retry rather than an error.

→ Retry the whole transaction with backoff and an idempotent body.

Stated by [Transactions](../Transactions.md).
