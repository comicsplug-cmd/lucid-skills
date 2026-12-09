---
type: principle
---

# Filter Forgotten

**A forgotten WHERE clause is a leak waiting for a support ticket.**

Application-level filtering depends on every new query remembering the tenant.

→ Enforce below the application with row-level security or a repository that cannot build a query without a tenant.

Stated by [Multi Tenancy](../Multi Tenancy.md).
