---
type: principle
---

# Drift

**Copies drift even when every step succeeds.**

A dropped event, a replay or a partial failure leaves a projection quietly wrong.

→ Run periodic reconciliation against the owner and treat it as part of the system.

Stated by [Data Ownership](../Data Ownership.md).
