# Migrations and Transactions

## Expand-contract

The only migration pattern that works on a table with live traffic and multiple app versions running
at once.

| Phase | Database | Application |
|---|---|---|
| **1. Expand** | Add the new column/table as nullable, with no default rewrite | Nothing yet |
| **2. Dual-write** | — | Write both old and new; read old |
| **3. Backfill** | Batch update, throttled | — |
| **4. Switch reads** | — | Read new; keep writing both |
| **5. Contract** | Drop old column/table | Stop writing old (deploy first) |

Never combine 5 with the code change that stops using the column. Between the deploy and the drop,
old instances are still running.

### Why not "just add a NOT NULL column with a default"

On modern PostgreSQL a constant default is metadata-only and fast. A volatile default, or any
`UPDATE` across a large table, takes a lock and rewrites every row. Know which one you are doing.

## Safe operation reference

| Operation | Lock | Safe approach |
|---|---|---|
| Add nullable column | Brief | Direct |
| Add column with constant default | Brief (modern PG) | Direct, verify the version |
| Add `NOT NULL` | Full scan | Add `CHECK ... NOT VALID`, then `VALIDATE CONSTRAINT`, then set `NOT NULL` |
| Add index | Blocks writes | `CREATE INDEX CONCURRENTLY` |
| Drop index | Brief | `DROP INDEX CONCURRENTLY` |
| Change column type | Rewrite | Add new column, dual-write, backfill, switch |
| Rename column | Brief | Avoid; or expand-contract with a view |
| Add foreign key | Full scan + lock | `NOT VALID`, then `VALIDATE CONSTRAINT` |
| Backfill | Row locks | Batches of 500–5000 with a pause; monitor replication lag |

## Rollback

Every migration ships with a rollback, and the rollback is tested — not written from memory during an
incident.

- **Additive changes**: rollback is a drop. Cheap.
- **Destructive changes**: there is no rollback. Take a snapshot first and verify it restores.
- **Backfills**: write the reverse script before running the forward one.
- **Data transforms**: keep the original column until the new one is verified in production, then drop
  in a later release.

A rollback that has never been executed is a hypothesis. Say so if it is untested.

## Transactions

Keep them short. A transaction holds locks and, in some engines, a connection.

- No network calls inside a transaction. A slow third-party API inside a transaction holds locks for the
  duration of that API's worst day.
- No user interaction inside a transaction.
- Choose the isolation level deliberately:

| Level | Prevents | Still allows | Use |
|---|---|---|---|
| Read committed | Dirty reads | Non-repeatable reads, phantoms | Default; fine for most OLTP |
| Repeatable read | Non-repeatable reads | Serialization failures (retry) | Multi-statement consistency |
| Serializable | All of the above | — (fails, must retry) | Money movement, invariant-critical logic |

Under `repeatable read` and `serializable`, the engine may abort a transaction. The application **must**
retry on serialization failure, or the feature fails under concurrency in a way tests rarely catch.

## Deadlocks

Cause: two transactions acquire the same locks in different orders.

- **Fix the order.** Always lock rows in a deterministic order (by primary key ascending).
- Keep transactions short so the window is small.
- On deadlock, retry the whole transaction with backoff. Do not retry a single statement.
- Detect the pattern in logs; a recurring deadlock is a design problem, not bad luck.

## Soft delete and retention

- `deleted_at timestamptz` plus a partial index `WHERE deleted_at IS NULL` keeps the hot set small.
- Every query must filter. One missed filter is a data leak; enforce with a view or a policy, not with
  discipline.
- `UNIQUE` constraints must include the deleted rows' handling — a soft-deleted row still occupies its
  unique key unless the constraint is partial.
- Retention: decide the period, automate the purge, and test that the purge does not lock the table.
  Batch deletes, never one unbounded `DELETE`.

## Verifying a migration

1. Run forward on a copy with realistic volume.
2. Run the rollback on that copy.
3. Run forward again — the migration must be re-runnable if it claims to be idempotent.
4. Check lock waits and replication lag during the run.
5. Record the timings. A 4-minute migration is a different operational decision from a 4-second one.
