---
type: principle
---

# Idempotent Retry

**Retry is only safe where repeating is safe.**

A retried GET with backoff converges; a retried POST without an idempotency key duplicates the write.

→ Retry only idempotent requests, with a cap and jitter.

Stated by [Client Resilience](../Client Resilience.md).

## Also stated in

- Android — Networking
