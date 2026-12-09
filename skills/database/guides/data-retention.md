---
id: data-retention
component: retention
domain: database
summary: Decide what is deleted, when, and by whom — and make deletion a job with a schedule, not a support request.
load_when: Handling deletion or an erasure request — "a customer asked us to delete their account and we don't know what that touches".
bends_when: the derived copies outlive the source — search, cache and warehouse each carry their own deletion problem
sources: [pg-docs, percona]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**Deleting a row is not deleting the data.** The row has copies in the search index, the cache, the warehouse and the backup, each with its own lifetime and owner. → Trace every derived copy on the erasure path before calling the deletion done.

**A lifetime left implicit becomes forever.** Tables grow by default, so the absence of a policy is itself a policy of indefinite retention. → State a lifetime for every table.

**One large delete is a transaction, not a cleanup.** It holds locks, produces WAL and leaves bloat that outlives the statement. → Delete in bounded, restartable batches with a pause.

**The cheapest deletion drops metadata.** Detaching a partition is instant where deleting forty million rows is hours of work. → Design time-series retention around partitions from the start.

**A promise of erasure is bounded by the slowest copy.** Immutable backups cannot be edited, so "immediately" is false the moment a backup window exists. → State the live deletion and the backup expiry as two separate numbers.

## What good looks like

Every table has a stated lifetime, and deletion is a scheduled job with a measured duration. An erasure request is a known procedure with a checklist, not an archaeology project. Backups have their own expiry that outlives the deletion by a stated interval.

## How to

1. Classify tables by lifetime before writing the policy: operational (days), customer data (life of the account), financial records (years, by regulation), audit (years), ephemeral (hours).
2. Delete in bounded batches with a sleep, not one `DELETE` of ten million rows. A single statement holds locks, bloats the table and fills the WAL.
3. Prefer partition detach for time-series data — `DROP` of a detached partition is instant where a delete is an hour.
4. Write the erasure path down: which tables hold the subject, which hold it in a derived form (search index, cache, warehouse, backups), and who signs off.
5. Handle derived copies explicitly. Deleting the row and leaving the search document, the cache entry and the analytics event is the most common failure, and it is invisible until an audit.
6. Keep a tombstone where referential integrity needs it — an id and a deleted-at, no personal data — rather than orphaning rows.
7. State the backup window. You cannot delete from an immutable backup, so the promise is "gone from the live system now, from backups within N days".

## Worked example

```sql
-- bounded, restartable
DELETE FROM events
WHERE id IN (SELECT id FROM events WHERE created_at < now() - interval '90 days' LIMIT 5000);
-- run until 0 rows, with a pause between batches
```

## Variations

- **Legal hold** suspends deletion for specific subjects; the retention job needs an exclusion list, not a code change.
- **Soft delete** (`deleted_at`) suits user-facing undo and complicates every query; a partial index on live rows keeps it workable.
- **Crypto-shredding** deletes the key rather than the rows, which makes erasure provable in an immutable store.
- **Warehouse copies** are the usual gap: the pipeline keeps history that the source deleted.

## Where this bends

Assumes deleting the row deletes the data. Search, cache and warehouse each carry a derived copy with its own deletion problem. `percona`

## Signals you got it wrong

- No table has a stated lifetime, and the database grows forever.
- A nightly `DELETE` that takes six hours and leaves bloat nobody vacuums.
- An erasure request handled by a script someone wrote once.
- Search, cache and analytics still holding the record after the row is gone.
- A privacy policy promising deletion "immediately" with a 35-day backup window.
