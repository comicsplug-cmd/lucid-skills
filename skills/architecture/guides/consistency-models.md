---
id: consistency-models
component: consistency
domain: architecture
summary: State the consistency each operation needs, and name the staleness window where you chose a weaker one.
load_when: Deciding between a transaction, a queue and a replica read — "the balance and the ledger disagree".
bends_when: the read spans aggregates — per-aggregate ordering helps nothing, and the snapshot has to be taken
sources: [developertoarchitect, aws-wa, fowler]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**Consistency is a per-operation requirement, not a system property.** A transfer and an activity feed in the same product need different guarantees, so one global answer is wrong for at least one of them. → State the requirement and the staleness window on each operation.

**At-least-once delivery makes every consumer a potential duplicate writer.** A redelivered message that appends corrupts the table even though nothing failed. → Deduplicate on event id and write with an upsert.

**Ordering survives transport only if the message carries its own sequence.** Queues redeliver and reorder, so arrival time is not evidence of event order. → Attach a monotonic key and let consumers detect a gap.

**Publishing inside a request loses events on rollback.** The row commits and the message does not, or the message sends and the row rolls back; either way the two disagree. → Write the row and the outbox event in one transaction and let a relay publish.

**A convergence nobody measures is an assumption.** Divergence from a dropped event or a slow replica stays invisible until a customer reports it. → Schedule reconciliation and record the result.

## What good looks like

Each use case names the consistency it requires, and the system provides that rather than the strongest available. Where eventual consistency is chosen, the user-visible window is written down and the interface accounts for it.

## How to

1. Write the requirement per operation, not per system: "a transfer is atomic" and "the activity feed may be five seconds stale" are different requirements in the same product.
2. Order operations with a monotonic key — a per-aggregate version, or timestamp plus sequence — so a consumer can detect a message that arrived out of order.
3. Make consumers idempotent. Deduplicate on event id and write with an upsert; at-least-once delivery is the default for every queue worth using.
4. Name the trade-off under partition: refuse writes and stay consistent, or accept divergence and reconcile. Choose per data type, not once for the system.
5. Use the transactional outbox: the row and the event are written in one transaction, and a relay publishes. Publishing inside the request and committing afterwards loses events on rollback.
6. Design the read path for staleness — a "last updated" timestamp, or read-your-own-write from the primary — rather than pretending the replica is current.
7. Reconcile on a schedule. A convergence you assume is a convergence you have not measured.

## Worked example

```sql
BEGIN;
  UPDATE account SET balance = balance - 100 WHERE id = 1;
  INSERT INTO outbox (id, type, payload) VALUES (gen_random_uuid(), 'debited', …);
COMMIT;   -- the relay publishes after commit, at least once
```

The transaction ends where the invariant ends; the event is a consequence, not a participant.

## Variations

- **Strong consistency** for money and inventory: the cost is latency and availability under partition, and it is usually worth paying.
- **CRDTs** for collaborative editing: convergence without coordination, at the cost of a data model that must be commutative.
- **Sagas** replace a distributed transaction with compensations; every step needs an inverse, and the inverse must be idempotent too.
- **Read-your-writes** via session pinning is cheaper than strong consistency everywhere, and fails when the user has two devices.

## Where this bends

Assumes the read fits one aggregate. Where it spans them, per-aggregate ordering helps nothing and a snapshot has to be taken. `fowler`

## Signals you got it wrong

- "We're eventually consistent" with no number attached to "eventually".
- A consumer that appends rather than upserts, so a redelivery duplicates the row.
- An event published before the transaction commits, and a phantom event after a rollback.
- A reconciliation job that has never run, in a system that depends on it.
- Two services writing the same table, each believing it owns the invariant.
