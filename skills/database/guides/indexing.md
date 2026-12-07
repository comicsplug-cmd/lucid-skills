---
id: indexing
component: indexing
domain: database
summary: Design the index around the query, with the columns in the order the query uses them.
load_when: A query is slow, or a table is about to grow past a few thousand rows — "the search got slow once we had more data".
sources: [use-index-luke, pg-docs]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## What good looks like

Every frequent query has an index that serves it end to end, and every index is used by something. An
index nobody reads is a write cost and a maintenance cost for nothing.

## How to

1. Index the columns you filter and join on. Foreign keys are not indexed automatically in PostgreSQL —
   the child side of every FK needs one, or every parent delete scans the child table.
2. Build composite indexes in the order the query uses them: **equality columns first, then the range
   column, then anything you only need for the output**.
3. A composite index on `(a, b)` also serves a query filtering on `a` alone. It does not serve one
   filtering on `b` alone — that is a different index.
4. Keep functions off the indexed column. `WHERE lower(email) = $1` cannot use an index on `email`;
   either index the expression (`CREATE INDEX ON t (lower(email))`) or store a normalized column.
5. Add the selected columns to the index (`INCLUDE`) when a query needs only a few, so the heap is never
   visited. That is a covering index.
6. Use a partial index for a hot subset: `CREATE INDEX ON invoice (tenant_id) WHERE paid_at IS NULL`
   is a fraction of the size and serves the "unpaid invoices" screen exactly.
7. Drop unused indexes. `pg_stat_user_indexes.idx_scan = 0` over a month is the evidence.

## Worked example

```sql
-- query
SELECT id, total_cents FROM invoice
 WHERE tenant_id = $1 AND issued_at >= $2
 ORDER BY issued_at DESC LIMIT 50;

-- index that serves it: equality, then range, then the covering columns
CREATE INDEX invoice_tenant_issued
    ON invoice (tenant_id, issued_at DESC)
    INCLUDE (total_cents);
```

Reverse the first two columns and the index no longer filters before sorting — it degrades to a scan of
one tenant's whole history.

## Variations

- **GIN** for `jsonb`, arrays, and full-text. Larger and slower to write, and the right tool for
  containment queries (`@>`, `?`).
- **BRIN** for append-only time series. Tiny, and effective when physical order correlates with the
  column — which is exactly what an insert-only table gives you.
- **Hash** for equality-only lookups on wide values. Rarely worth it over btree.
- **No index** on a small table or a low-cardinality column. A boolean index is read as a scan with
  extra steps; the planner knows, and you should not fight it.
- **Expression index** when the query shape is fixed and normalization is not an option.

## Signals you got it wrong

- A sequential scan on a large table with a filter — no index, or a function wrapped around the column.
- Every parent delete times out — the child FK has no index.
- An index on `(status)` where status has three values — the planner ignores it and you pay for writes.
- Ten indexes on one table and writes are slow — several are unused duplicates of each other.
- A query that got slower after adding an index — statistics are stale; run `ANALYZE`.
