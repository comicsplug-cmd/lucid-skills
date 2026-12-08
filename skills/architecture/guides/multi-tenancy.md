---
id: multi-tenancy
component: multi-tenancy
domain: architecture
summary: State the isolation model, then carry the tenant through every query, cache key and job.
load_when: Designing for more than one customer on one deployment — "a customer saw another customer's data in a report".
bends_when: the tenant is resolved from a header — a proxy that strips it merges tenants silently
sources: [aws-wa, fowler-bliki]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## What good looks like

The isolation model is written down, and the tenant travels with every query, cache key and background job. One tenant's load cannot degrade another's. Adding a tenant is a configuration step, not a deploy.

## How to

1. Choose the model deliberately: shared schema with a `tenant_id`, schema-per-tenant, or database-per-tenant. Each buys isolation with operational cost, and the choice is per data class, not per product.
2. Enforce below the application — row-level security, or a repository layer that cannot build a query without a tenant. An application-level `WHERE` that someone forgets is a cross-tenant leak with a support ticket attached.
3. Put the tenant in every cache key, queue payload and log line. A cache keyed on `user:4471` rather than `tenant:12:user:4471` serves the wrong tenant's record on a collision.
4. Isolate noisy neighbours: per-tenant rate limits and per-tenant queues, so one customer's batch job does not starve the rest.
5. Plan the migration path — pooled to silo, or the reverse — and know the per-tenant cost of moving. Tenants outgrow models.
6. Run every integration test with two tenants. A single-tenant suite cannot detect a missing filter, because there is nothing to leak.
7. Name what is global — reference data, feature flags, pricing — and keep it explicitly outside the tenant scope rather than accidentally shared.

## Worked example

```sql
ALTER TABLE invoice ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON invoice
  USING (tenant_id = current_setting('app.tenant_id')::uuid);
```

The database refuses a query without a tenant, which is the only enforcement that survives a new developer.

## Variations

- **Silo per tenant** suits regulated customers and small tenant counts; it multiplies migrations by the number of databases.
- **Tenant-aware connection routing** keeps silo isolation while sharing code, at the cost of a router that must never guess wrong.
- **Per-tenant encryption keys** make deletion provable — destroying the key destroys the data.
- **Hierarchical tenants** (organisation, workspace, project) need the scope defined once and applied at the same level everywhere.

## Where this bends

Assumes the tenant is in the data. Where it is resolved from a header, a proxy that strips it merges tenants silently. `aws-wa`

## Signals you got it wrong

- `tenant_id` present in some queries and absent in the reporting ones.
- A cache key without the tenant, discovered by a customer.
- One queue for every tenant, and one large customer's backlog.
- Integration tests that create a single tenant.
- An admin query that joins across tenants because "only support runs it".
