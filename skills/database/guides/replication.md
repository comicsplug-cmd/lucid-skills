---
id: replication
component: replication
domain: database
summary: Route reads by how much staleness they tolerate, and give the user their own write from the primary.
load_when: Adding a read replica, or a user sees data that is one second old — "I saved it and it's not there when I refresh".
bends_when: the write and the read sit in different transactions — read-your-writes needs the LSN, not a time window
sources: [pg-docs, percona, jepsen, ddia]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**A replica is a copy at a point in time, not the same database.** Every read from it is a decision about how much staleness is acceptable. → Classify reads by tolerance and route the rest to the primary.

**Read-your-writes is a position, not a duration.** A time window is a guess that fails under load; the write's LSN is the exact thing the replica must have replayed. → Store the LSN with the write and wait for the replica to pass it.

**Lag measured in bytes says nothing about staleness.** Without the write rate, a stalled replica on a quiet system looks healthy. → Measure and alert on replay lag in seconds.

**An untested failover is a plan, not a capability.** The data-loss window and the outage duration are only known by promoting a standby and measuring. → Rehearse failover and record the numbers.

**A replication slot retains WAL for a consumer that may be gone.** The primary keeps everything the slot has not acknowledged until the disk fills. → Monitor slots and drop the abandoned ones.

## What good looks like

Reads that tolerate lag go to a replica; reads that must see the write go to the primary. Lag is measured in time and alerted on. Failover has been rehearsed, and the data-loss window is a number someone wrote down.

## How to

1. Classify reads by requirement, not convenience: feeds, reports and search tolerate seconds of lag; the record the user just saved does not.
2. Read your own writes explicitly. Pin the session to the primary for a short window after a write, or read the write's LSN and wait for the replica to replay past it.
3. Measure lag in time — `pg_stat_replication.replay_lag` — and alert on seconds. Lag in bytes is meaningless without knowing the write rate.
4. Know what the mode costs: asynchronous replication loses the tail on failover; synchronous replication adds a round trip to every commit and stalls writes when a standby is slow.
5. Rehearse failover. Promote, repoint, measure the outage, and record it. An untested failover is a plan, not a capability.
6. Check the replica-only gaps: sequences are replicated but `nextval` on a replica is not what you think, advisory locks are node-local, and unlogged tables are empty.
7. Watch replication slots. A slot for a replica that no longer exists retains WAL until the primary fills its disk.

## Worked example

```sql
-- after a write, wait for the replica to catch up
SELECT pg_current_wal_lsn() AS lsn \gset
-- on the replica
SELECT pg_last_wal_replay_lsn() >= :'lsn' AS caught_up;
```

Cheaper than pinning everything to the primary, and it degrades to a timeout rather than a wrong read.

## Variations

- **Logical replication** replicates selected tables, survives major-version upgrades, and permits a different schema on the subscriber — at the cost of no DDL replication.
- **Cascading replicas** reduce load on the primary but lengthen the lag chain; a two-hop replica can be seconds behind.
- **Multi-primary** removes the failover step and adds conflict resolution, which is a much harder problem than it looks.
- **Connection-level read splitting** (a pooler that routes by statement) is convenient and wrong for read-your-writes unless it understands transactions.

## Where this bends

Assumes a time window is enough. Read-your-writes needs the LSN; a lag threshold is a guess that fails under load. `jepsen`

## Signals you got it wrong

- A dashboard reading from a replica and quietly showing data from a minute ago.
- Lag monitored in bytes, so a stalled replica on a quiet system looks healthy.
- A failover runbook that has never been executed, with an estimated RTO nobody measured.
- An orphaned replication slot holding 200GB of WAL.
- "Just add a replica" applied to a write-heavy table, with no change to the read path.
