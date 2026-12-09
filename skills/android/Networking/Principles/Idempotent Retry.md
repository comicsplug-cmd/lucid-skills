---
type: principle
---

# Idempotent Retry

**A retry is safe only where repetition is harmless.**

The transport knows whether a socket failed, not whether a POST created an order.

→ Retry idempotent requests with backoff and jitter, and cap the attempts.

Stated by [Networking](../Networking.md).

## Also stated in

- Web — Client Resilience
