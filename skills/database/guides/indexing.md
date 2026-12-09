---
id: indexing
component: indexing
domain: database
summary: Design the index around the query, with the columns in the order the query uses them.
load_when: A query is slow, or a table is about to grow past a few thousand rows — "the search got slow once we had more data".
bends_when: the table is small or the column is low-cardinality — the planner ignores the index and you pay for the writes
sources: [use-index-luke, pg-docs]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**An index is a structure for one query shape.** A composite on `(a, b)` answers `a` alone but not `b` alone, because the order is the algorithm. → Build composite indexes in the order the query filters and sorts.

**The planner, not the author, decides whether an index is used.** It chooses from statistics, so a stale estimate makes a good index invisible while its write cost remains. → Refresh statistics before concluding the index is useless.

**A function on the column is a different column.** `lower(email)` cannot use an index on `email` because the stored values were never transformed. → Index the expression or store the normalised value.

**An unused index is a write cost with no reader.** Every insert maintains it, so ten near-duplicate indexes tax every write for no query. → Drop indexes that no plan has touched in a month.

**A covering index trades space for a heap visit.** Including the selected columns lets the index answer without returning to the table. → Add INCLUDE columns for the hot query, not for every query.

## What good looks like

Every frequent query has an index that serves it end to end, and every index is used by something. An
index nobody reads is pure cost.

## How to

1. Index the columns you filter and join on. Foreign keys are not indexed automatically in PostgreSQL —
   the child side of every FK needs one, or a parent delete scans the child table.
2. Build composite indexes in the order the query uses them: **equality columns first, then the range
   column, then anything you only need for the output**.
3. A composite index on `(a, b)` serves a query filtering on `a` alone, not one filtering on `b` alone.
4. Keep functions off the indexed column. `WHERE lower(email) = $1` cannot use an index on `email`;
   either index the expression (`CREATE INDEX ON t (lower(email))`) or store it normalized.
5. Add the columns a query selects to the index (`INCLUDE`) so the heap is never visited — a covering
   index.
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
  column — which an insert-only table gives you.
- **Hash** for equality-only lookups on wide values. Rarely worth it over btree.
- **No index** on a small table or a low-cardinality column. A boolean index is read as a scan with
  extra steps; the planner knows, and you should not fight it.
- **Expression index** when the query shape is fixed and normalization is not an option.

## Where this bends

Assumes the planner will use it. Statistics decide that, and on a table whose shape changed recently the
index is ignored while the write cost is still paid. `pg_stat_user_indexes` is the evidence. `pg-docs`

## Signals you got it wrong

- A sequential scan on a large table with a filter — no index, or a function wrapped around the column.
- Every parent delete times out — the child FK has no index.
- Ten indexes on one table and writes are slow — several are unused duplicates of each other.
- A query that got slower after adding an index — statistics are stale; run `ANALYZE`.
