---
type: principle
---

# Tenant Test

**A single-tenant test suite cannot detect a missing filter.**

With one tenant in the database there is nothing to leak into.

→ Run every integration test with two tenants.

Stated by [Multi Tenancy](../Multi Tenancy.md).
