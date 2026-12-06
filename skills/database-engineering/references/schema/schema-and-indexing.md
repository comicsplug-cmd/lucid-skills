# Schema and Indexing

## Keys

| Choice | Good for | Cost |
|---|---|---|
| `bigint` identity | Default for internal tables | Guessing ids is trivial — never expose without an authorization check |
| UUIDv4 | Distributed generation, unguessable ids | Random order destroys B-tree locality; inserts scatter across pages |
| UUIDv7 / ULID | Distributed generation with time ordering | Slightly larger, still fine |
| Natural key (email, ISBN) | Truly immutable and unique | Almost never immutable. Email changes; use a surrogate key plus a `UNIQUE` constraint |

Rule: surrogate primary key, plus a `UNIQUE` constraint on any real-world identifier. Never a natural
key as the primary key of a mutable entity.

## Constraints do the work

```sql
CREATE TABLE invoice (
  id           bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  customer_id  bigint NOT NULL REFERENCES customer(id),
  status       text   NOT NULL CHECK (status IN ('draft','open','paid','void')),
  total_minor  bigint NOT NULL CHECK (total_minor >= 0),
  currency     char(3) NOT NULL,
  issued_at    timestamptz NOT NULL DEFAULT now(),
  paid_at      timestamptz,
  CONSTRAINT paid_requires_timestamp
    CHECK ((status = 'paid') = (paid_at IS NOT NULL))
);
```

That last constraint encodes a rule that would otherwise be enforced by three code paths and violated
by the fourth.

## Normalization trade-offs

Normalize to 3NF first. Denormalize only when a measurement demands it, and then:

- Keep the source of truth normalized; denormalize into a derived column or a materialized view.
- Write down what keeps it in sync, and what happens when that process fails.
- Prefer a materialized view over a hand-maintained duplicate column: it can be rebuilt.

Denormalization is a performance decision with a correctness cost. State both.

## Index selection

An index is justified by a **query**, not by a column looking important.

| Index | Use |
|---|---|
| B-tree | Equality, ranges, `ORDER BY`. The default |
| Hash | Equality only. Rarely worth it over B-tree |
| GIN | `jsonb`, arrays, full-text, trigram search |
| GiST | Geometric, range types |
| Partial | `WHERE status = 'open'` — small, and exactly the hot subset |
| Covering (`INCLUDE`) | Avoids the heap fetch for index-only scans |

### Selectivity

An index on a column with two distinct values (a boolean) is usually ignored by the planner: scanning
half the table via an index is slower than a sequential scan. Instead:

- Partial index on the minority value: `CREATE INDEX ON job (created_at) WHERE status = 'queued'`.
- Or index the combination that is actually selective.

### Composite index order

`(customer_id, issued_at)` serves `WHERE customer_id = ? ORDER BY issued_at`. It also serves
`WHERE customer_id = ?` alone. It does **not** serve `WHERE issued_at > ?` alone — the leading column
must be constrained. Leftmost-prefix rule.

### Costs

Every index is write amplification and disk. An index with zero scans in `pg_stat_user_indexes` after a
month is a candidate for removal. Unused indexes are the most common silent write-latency tax.

## Reading a plan

```sql
EXPLAIN (ANALYZE, BUFFERS) SELECT ...;
```

Read in this order:

1. **Estimated versus actual rows.** A large discrepancy means stale statistics (`ANALYZE`) or a
   correlation the planner cannot see. This is the root cause of most bad plans.
2. **Scan type.** `Seq Scan` on a large table with a selective filter is the classic missing-index
   signal.
3. **Join type.** `Nested Loop` with a large outer row count is quadratic. `Hash Join` is usually what
   you want for large sets.
4. **`Sort` with `external merge`** — the sort spilled to disk; increase `work_mem` for that query or
   add an index that provides the order.
5. **`Buffers: shared read`** high relative to `hit` means cache misses; the working set does not fit.

## N+1

The symptom: one query for the list, then one per row. Ten rows is fine; ten thousand is an outage.

- Fix with a join, a batched `WHERE id = ANY($1)`, or a dataloader that coalesces per request.
- In an ORM, eager-load deliberately and verify with query logging — not by trusting the ORM's default.
- Count queries per request in tests. A budget ("no endpoint issues more than 5 queries") catches
  regressions before production does.
