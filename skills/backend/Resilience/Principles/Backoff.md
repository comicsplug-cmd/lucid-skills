---
type: principle
---

# Backoff

**Backoff assumes the outage ends soon.**

A dependency down for an hour turns every retry into amplified load with no prospect of success.

→ Add a breaker that fails fast and probes, separate from the retry policy.

Stated by [Resilience](../Resilience.md).
