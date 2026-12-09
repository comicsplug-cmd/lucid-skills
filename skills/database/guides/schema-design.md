---
id: schema-design
component: schema-design
domain: database
summary: Put the invariants in the schema, so the application cannot violate them.
load_when: Designing a table, adding a column, or reviewing a schema that has drifted — "how should I store this".
bends_when: the invariant spans two tables — no constraint expresses it and the application is the only enforcement
sources: [pg-docs, use-index-luke, modernsql]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A constraint is the only rule that survives every writer.** Application code, migration scripts and console sessions all bypass a rule kept in one application. → Put the invariant in the table where it can be enforced.

**A missing foreign key becomes a cleanup job.** The database accepts the orphan now and a script has to find it later. → Declare the relation with an explicit delete action at design time.

**A type that admits the wrong value is a bug deferred.** `float` accepts a price and `timestamp` accepts a moment with no zone, so the error appears in a report months later. → Choose types that cannot hold the wrong value.

**Nullability is a decision about meaning.** A column that is "never actually null" has a rule living in application code. → Mark it `NOT NULL` unless null is a distinct state.

**An invariant spanning tables has no single constraint to live in.** This is the point where the database cannot carry the rule and the application becomes the enforcement. → Name that boundary and put the cross-table check in one place, with a test.

## What good looks like

The database rejects bad data on its own. A second application, a migration script, or a console session
cannot write a row that breaks an invariant, because the constraint is in the table.

## How to

1. Every table has a primary key. A surrogate integer or UUID is fine; a natural key is better when
   genuinely immutable and short.
2. Declare foreign keys with an explicit delete action: `RESTRICT` by default, `CASCADE` only
   where the child has no meaning without the parent. An undeclared FK is an orphan row waiting for a
   cleanup job nobody wrote.
3. Make columns `NOT NULL` unless null carries a distinct meaning; a nullable column that is "never
   actually null" is a constraint the application enforces inconsistently.
4. Express invariants as `CHECK` constraints — `qty > 0`, `ends_at > starts_at`. They cost nothing to
   read and catch the bug at the write.
5. Choose types that cannot hold the wrong value: `timestamptz` not `timestamp`, `numeric` for money
   (never `float`), an enum or lookup table for a closed set, a functional unique index for
   case-insensitive keys.
6. Prefer a lookup table over an enum when the set changes without a deploy — values can be added but
   not removed, and removal is a table rewrite.
7. Name consistently: `snake_case`, singular or plural table names, one convention across the schema.

## Worked example

```sql
CREATE TABLE invoice (
  id          bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  tenant_id   bigint NOT NULL REFERENCES tenant(id) ON DELETE RESTRICT,
  reference   text   NOT NULL,
  total_cents bigint NOT NULL CHECK (total_cents >= 0),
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
  queried columns real, and index the JSON path you filter on.
- **Soft delete** (`deleted_at`) when history must survive. It costs a partial index on every read path
  and a rule every query must remember — a hard delete plus an audit table is often simpler.
- **UUIDv7** when ids are generated client-side or across shards; time-ordered, so it avoids UUIDv4's
  index fragmentation.

## Where this bends

Assumes the invariant fits a constraint. Where it spans two tables no constraint expresses it; the application is the only enforcement. `pg-docs`

## Signals you got it wrong

- A cleanup job deleting orphan rows — the foreign key was missing.
- `total` as `float` — rounding drift that appears in a reconciliation months later.
- The same email address in two rows with different case — no functional unique index.
