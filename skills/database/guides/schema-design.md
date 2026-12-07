---
id: schema-design
component: schema-design
domain: database
summary: Put the invariants in the schema, so the application cannot violate them.
load_when: Designing a table, adding a column, or reviewing a schema that has drifted — "how should I store this".
sources: [pg-docs]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## What good looks like

The database rejects bad data on its own. A second application, a migration script, or a console session
cannot write a row that breaks an invariant, because the constraint is in the table.

## How to

1. Every table has a primary key. A surrogate integer or UUID is fine; a natural key is better when it is
   genuinely immutable and short.
2. Declare foreign keys with an explicit delete action: `ON DELETE RESTRICT` by default, `CASCADE` only
   where the child has no meaning without the parent. An undeclared FK is an orphan row waiting for a
   cleanup job that nobody wrote.
3. Make columns `NOT NULL` unless null carries a distinct meaning. A nullable column that is "never
   actually null" is a constraint the application enforces inconsistently.
4. Express invariants as `CHECK` constraints: `CHECK (qty > 0)`, `CHECK (ends_at > starts_at)`. They cost
   nothing to read and catch the bug at the write.
5. Choose types that cannot hold the wrong value: `timestamptz` not `timestamp`, `numeric` for money
   (never `float`), an enum or lookup table for a closed set, a functional unique index for
   case-insensitive keys.
6. Prefer a lookup table over an enum type when the set changes without a deploy — enum values can be
   added but not removed, and the removal is a table rewrite.
7. Name consistently: `snake_case`, singular or plural table names, one convention across the schema.

## Worked example

```sql
CREATE TABLE invoice (
  id          bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  tenant_id   bigint NOT NULL REFERENCES tenant(id) ON DELETE RESTRICT,
  reference   text   NOT NULL,
  total_cents bigint NOT NULL CHECK (total_cents >= 0),
  currency    char(3) NOT NULL,
  issued_at   timestamptz NOT NULL DEFAULT now(),
  paid_at     timestamptz,
  CONSTRAINT invoice_reference_unique UNIQUE (tenant_id, reference),
  CONSTRAINT paid_after_issued CHECK (paid_at IS NULL OR paid_at >= issued_at)
);
```

Uniqueness is per tenant, so two tenants can both use `INV-001`. Money is integer cents, so it cannot
drift. `paid_at` is nullable because "not yet paid" is a real state.

## Variations

- **JSONB** for genuinely schemaless attributes — a webhook payload, a per-tenant extension field. Keep
  the columns you query in real columns and index the JSON path you filter on.
- **Soft delete** (`deleted_at`) when history must survive. It costs a partial index on every read path
  and a rule that every query remembers the filter — a hard delete plus an audit table is often simpler.
- **UUIDv7** when ids must be generated client-side or across shards. It is time-ordered, so it avoids
  the index fragmentation of UUIDv4.

## Signals you got it wrong

- A cleanup job that deletes orphan rows — the foreign key was missing.
- `total` as `float` — rounding drift that appears in a reconciliation months later.
- The same email address in two rows with different case — no functional unique index.
