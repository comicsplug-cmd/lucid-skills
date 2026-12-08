---
id: transactions
component: transactions
domain: database
summary: Name the isolation level, and know which anomaly it still permits.
load_when: Two writers touch the same rows, or a read must be consistent across queries — "two people edited the same thing and one was lost".
bends_when: the anomaly is write skew — serialisable or an explicit lock is the only fix, and the isolation level then costs retries
sources: [pg-mvcc, pg-docs, percona, ddia]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## What good looks like

The isolation level is chosen deliberately, the anomaly it still allows is known, and the code handles
it — a retry loop where serialization can fail, a lock where a read must be stable.

## How to

1. What each level buys, in PostgreSQL terms:

   | Level | Prevents | Still permits |
   |---|---|---|
   | `READ COMMITTED` (default) | dirty read | non-repeatable read, phantom, lost update, write skew |
   | `REPEATABLE READ` | + non-repeatable read, phantom | write skew, serialization anomaly |
   | `SERIALIZABLE` | all of the above | nothing — but transactions fail and must retry |

2. Stay on `READ COMMITTED` for single-statement operations; the default is usually right.
3. Use `REPEATABLE READ` when several reads in one transaction must see one consistent snapshot — a
   report, an export, a balance computed from several tables.
4. Use `SERIALIZABLE` when an invariant spans rows: "the sum of allocations must not exceed the budget".
   Under `REPEATABLE READ` two transactions each see a valid state and both commit an invalid one — write
   skew, the anomaly people miss.
5. Handle serialization failures: `40001` is a normal outcome, not a bug. Retry the whole transaction
   with backoff, and make the transaction body idempotent.
6. Keep transactions short. A lock held across a network call is a queue forming behind it.

## Worked example

```sql
BEGIN ISOLATION LEVEL SERIALIZABLE;
  SELECT sum(amount) FROM allocation WHERE budget_id = $1;
  -- application checks the sum against the budget
  INSERT INTO allocation (budget_id, amount) VALUES ($1, $2);
COMMIT;   -- may raise 40001; retry the whole block
```

Under `READ COMMITTED` both calls read a sum below the budget and both insert. `SERIALIZABLE` turns one
into a retry.

## Variations

- **`SELECT ... FOR UPDATE`** to serialize on specific rows without raising the isolation level. Reads
  block writers and writers block readers on those rows — precise, and deadlock-prone if the lock order
  varies.
- **`FOR UPDATE SKIP LOCKED`** for a work queue: each worker claims a different row — the pattern for job
  tables.
- **Advisory locks** for coordination that is not row-shaped — a migration, a singleton task.
- **Optimistic concurrency** with a `version` column when contention is rare. Cheaper than a lock, and the
  conflict surfaces as an update affecting zero rows.

## Where this bends

Assumes the conflict lives inside one database. A check that spans an HTTP call or two services is outside
every isolation level; the invariant needs a constraint, not a setting. `ddia`

## Signals you got it wrong

- `SERIALIZABLE` set globally — every transaction can now fail, and nobody wrote a retry.
- A "read, check, write" under `READ COMMITTED` — a lost update or write skew.
- A deadlock between two transactions locking rows in different orders — order the locks.
- A transaction open across an HTTP call — locks held for someone else's latency.
