---
id: partitioning
component: partitioning
domain: database
summary: Partition on the key the queries filter by, and retire old data by detaching a partition rather than deleting rows.
load_when: A table has grown past what one index can serve, or retention means deleting millions of rows — "the delete job runs for six hours and bloat never recovers".
bends_when: the query omits the partition key — every partition is scanned and the table is slower than before
sources: [pg-docs, ddia]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**Partitioning pays off only when queries prune.** The planner skips children based on the predicate on the key, so a query filtering another column visits every one. → Choose the key from the actual query predicates.

**Pruning needs a literal predicate on the key.** Wrapping the partition column in a function removes the information the planner uses to skip children. → Filter on the bare key column.

**Partition count is a planning cost.** Each child adds work to every plan, so thousands of partitions make planning slower than the scan they avoid. → Size partitions in the dozens, not the thousands.

**Dropping metadata is cheaper than deleting rows.** `DETACH PARTITION` avoids the WAL, bloat and vacuum debt of a mass delete. → Retire time-series data by detaching the partition.

**A default partition is where unplanned data hides.** Rows that miss every range land there and can never prune, so the safety net becomes a growing exception. → Monitor it and create ranges ahead of time.

## What good looks like

A query filtering on the partition key touches one partition, and the plan says so. Retention is a `DETACH PARTITION` that completes in milliseconds. Partition count stays in the dozens, not the thousands.

## How to

1. Choose the key from the access pattern: time for range queries and retention, tenant for isolation, hash for even write distribution. A key no query filters on turns every read into a scan of all partitions.
2. Declarative range partitioning on the timestamp column: `PARTITION BY RANGE (created_at)`. Pruning needs a literal predicate on the key — `created_at > now() - interval '7 days'` prunes, `date(created_at) = …` does not.
3. Size partitions for the workload, usually monthly or weekly. Smaller partitions prune better; more of them cost planning time.
4. Index per partition, created on the partitioned parent so new partitions inherit it. An index on a partition created by hand is forgotten by the next partition.
5. Retire with `ALTER TABLE … DETACH PARTITION`, then archive or drop the detached table. `DELETE` of 40M rows produces WAL, bloat and a vacuum debt that outlives the job.
6. Keep a `DEFAULT` partition as a safety net, and monitor it — rows landing there mean the range was not created ahead of time, and they will never prune.
7. Treat sharding as a separate decision: it partitions across machines and costs cross-shard joins and transactions. Vertical scaling and read replicas come first.

## Worked example

```sql
CREATE TABLE events (id bigint, created_at timestamptz NOT NULL, …)
  PARTITION BY RANGE (created_at);
CREATE TABLE events_2026_12 PARTITION OF events
  FOR VALUES FROM ('2026-12-01') TO ('2027-01-01');

ALTER TABLE events DETACH PARTITION events_2025_12;  -- instant
```

## Variations

- **Hash partitioning** spreads writes evenly when no range predicate dominates; you lose range pruning and range detach.
- **List partitioning** suits a small, stable set of tenants, each with its own partition and its own retention.
- **Unique constraints must include the partition key** — a globally unique email cannot be enforced on a table partitioned by date.
- **Partition-wise joins** only happen when both sides are partitioned on the join key in a compatible way; otherwise it is a nested loop per partition.

## Where this bends

Assumes the query filters on the key. Without it every partition is scanned and the table is slower than before. `pg-docs`

## Signals you got it wrong

- The partition key is `created_at` and every query filters on `tenant_id`.
- A nightly `DELETE … WHERE created_at < …` on a partitioned table.
- Four thousand partitions, and planning time now exceeds execution time.
- Rows accumulating in the default partition because the next month was never created.
- An index added to one partition by hand and missing from the rest.
