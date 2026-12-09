---
type: principle
---

# Tenant Key

**A cache key without the tenant serves one customer another's record.**

Identical user ids across tenants collide and the cache cannot tell them apart.

→ Put the tenant in every cache key, queue payload and log line.

Stated by [Multi Tenancy](../Multi Tenancy.md).
