---
id: migrations
component: migrations
domain: database
summary: Change a live schema in steps that never lock the table for long.
load_when: Adding a column, changing a type, backfilling, or renaming anything in production — "I need to change a column without downtime".
sources: [pg-locking, pg-docs]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## What good looks like

A deploy runs against a live database without an outage, the old code keeps working while the new code
rolls out, and the change reverses without data loss.

## How to

1. Use **expand → migrate → contract**, one step per deploy, so no single change breaks a running reader:

   | Step | Action | Deploy |
   |---|---|---|
   | expand | add the new nullable column, or the new table | old code still works |
   | dual-write | write both, read the old | old code still works |
   | backfill | copy in batches | both valid |
   | switch | read the new column | new code |
   | contract | drop the old column | after the old code is gone |

2. Know which statements take `ACCESS EXCLUSIVE`. `ALTER TABLE ... ADD COLUMN ... DEFAULT` on older
   versions rewrote the table; `ALTER COLUMN TYPE` still does. `SET NOT NULL` scans the table unless a
   validated `CHECK` proves it.
3. Create indexes `CONCURRENTLY`, outside a transaction block. A plain `CREATE INDEX` blocks writes for
   the duration of the build.
4. Backfill in batches with a `LIMIT` and a commit between batches. One `UPDATE` over ten million rows
   holds locks, bloats the table, and cannot be stopped halfway.
5. Set `lock_timeout` on every migration (`SET lock_timeout = '3s'`). A migration that cannot get its lock
   fails fast and can be retried, instead of queueing every other query behind it.
6. Write migrations forward-only in production, with the reverse written separately. A `down` that drops
   a column is not a rollback; it is a second data-loss event.

## Worked example

Renaming `name` to `full_name` without downtime:

```sql
-- 1. expand
ALTER TABLE person ADD COLUMN full_name text;
-- 2. dual-write, then backfill
UPDATE person SET full_name = name WHERE full_name IS NULL AND id BETWEEN $1 AND $2;
-- 3. switch reads, deploy, watch
-- 4. contract, once no code reads name
ALTER TABLE person DROP COLUMN name;
```

Four deploys, no outage — where a single `RENAME COLUMN` breaks every running instance at once.

## Variations

- **Adding `NOT NULL`** safely: add a validated check constraint `CHECK (col IS NOT NULL) NOT VALID`,
  `VALIDATE CONSTRAINT` (takes a weaker lock), then `SET NOT NULL` — now instant.
- **Large backfills** as a background job with a progress table, not a migration. Migrations finish in
  seconds.
- **`ALTER TYPE` on an enum** is cheap for adding a value; removing one needs a new type and a rewrite.
  That asymmetry is the argument for a lookup table.

## Signals you got it wrong

- A migration that ran for 40 minutes and blocked every write — no `lock_timeout`, no batching.
- `CREATE INDEX` without `CONCURRENTLY` on a live table — writes blocked for the build.
- A deploy that needed downtime because schema and code changed together.
- A rollback that "worked" because it dropped the column, losing the data written since.
