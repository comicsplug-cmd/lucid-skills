---
type: principle
---

# Late Breaker

**A circuit breaker that opens late has already queued the outage.**

Waiting for certainty about health means requests piled up while the dependency was clearly unhealthy.

→ Fail fast once the signal is clear and shed low-priority load to protect the core.

Stated by [Failure Modes](../Failure Modes.md).
