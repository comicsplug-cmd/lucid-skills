---
type: principle
---

# Retry Multiplication

**Retries multiply across layers.**

A client, gateway and service each retrying three times turn one request into twenty-seven.

→ Retry at one layer and make the operation safe to repeat.

Stated by [Resilience](../Resilience.md).
