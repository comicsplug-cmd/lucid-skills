---
type: principle
---

# Noisy Tenant

**One tenant's batch job can starve every other customer.**

A shared queue turns one customer's load into everyone's latency.

→ Add per-tenant rate limits and queues and keep global data explicitly outside the tenant scope.

Stated by [Multi Tenancy](../Multi Tenancy.md).
