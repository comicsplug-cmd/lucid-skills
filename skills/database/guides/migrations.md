---
id: migrations
component: migrations
domain: database
summary: Change a live schema in steps that never lock the table for long.
load_when: Adding a column, changing a type, backfilling, or renaming anything in production — "I need to change a column without downtime".
bends_when: the deploy is not atomic across instances — old and new code run against both schemas, and the expand step is the design
sources: [pg-locking, pg-docs, percona, use-index-luke]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A deploy is not atomic across instances.** Old and new code run against the same database at once, so a schema change that breaks either one is an outage. → Split the change into expand, migrate, switch and contract deploys.

**Lock duration is the resource being spent.** `ACCESS EXCLUSIVE` on a live table blocks every reader, and a long `ALTER` queues the whole application behind it. → Know the lock each statement takes and bound its wait with a timeout.

**A batch is a unit of reversibility.** One `UPDATE` over ten million rows cannot be stopped, rolled back cheaply, or resumed after a failure. → Backfill in batches with commits between them.

**A rollout needs both schemas to be valid at every instant.** Dual-writing is what makes the switch a read change rather than a data migration. → Write both columns before reading the new one.

**A rollback that drops data is a second incident.** The column now holds writes the old code never saw, so reversing the schema discards them. → Write the reverse as a separate, data-preserving migration.

## What good looks like

A deploy runs against a live database without an outage, the old code keeps working while the new code
rolls out, and the change reverses without data loss.

## How to

1. Use **expand → migrate → contract**, one step per deploy, so no change breaks a running reader:

   | Step | Action | Deploy |
   |---|---|---|
   | expand | add the nullable column or table | old code works |
   | dual-write | write both, read old | old code works |
   | backfill | copy in batches | both valid |
   | switch | read the new column | new code |
   | contract | drop the old column | old code gone |

2. Know which statements take `ACCESS EXCLUSIVE`. `ALTER TABLE ... ADD COLUMN ... DEFAULT` on older
   versions rewrote the table; `ALTER COLUMN TYPE` still does. `SET NOT NULL` scans unless a validated
   `CHECK` proves it.
3. Create indexes `CONCURRENTLY`, outside a transaction block. A plain `CREATE INDEX` blocks writes for
   the build.
4. Backfill in batches with a `LIMIT` and a commit between batches. One `UPDATE` over ten million rows
   holds locks, bloats the table, and cannot be stopped.
5. Set `lock_timeout` on every migration (`SET lock_timeout = '3s'`). A migration that cannot get its
   lock fails fast and retries, instead of queueing every other query behind it.
6. Write migrations forward-only, with the reverse written separately. A `down` that drops a column is
   not a rollback; it is a second data-loss event.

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

Four deploys, no outage — where a single `RENAME COLUMN` breaks every running instance.

## Variations

- **Adding `NOT NULL`** safely: a validated `CHECK (col IS NOT NULL) NOT VALID`, `VALIDATE CONSTRAINT`
  (weaker lock), then `SET NOT NULL` — now instant.
- **Large backfills** as a background job with a progress table, not a migration. Migrations finish in
  seconds.
- **`ALTER TYPE` on an enum** is cheap for adding a value; removing one needs a new type and a rewrite —
  the argument for a lookup table.

## Where this bends

Assumes the deploy is atomic. Across instances both schemas are live, so the expand step is the design. `pg-locking`

## Signals you got it wrong

- A migration that ran for 40 minutes and blocked every write — no `lock_timeout`, no batching.
- `CREATE INDEX` without `CONCURRENTLY` on a live table — writes blocked for the build.
- A deploy that needed downtime because schema and code changed together.
- A rollback that "worked" because it dropped the column, losing the data written since.
