---
id: data-ownership
component: data-ownership
domain: architecture
summary: One writer per fact, and every other reader owns a copy it knows is stale.
load_when: Two components need the same data, or a service wants to read another's tables — "two parts both want to own the same data".
bends_when: the fact is a derived total — two writers recompute it and the last one wins with a different answer
sources: [aws-wa, fowler-strangler]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**Two writers to a fact produce two truths.** Their updates race and the last one silently overwrites the other's contribution. → Assign one writer per entity and route every other access through its API or events.

**A copy without a stated lag is a second source of truth.** Consumers cannot tell whether they are reading current data or an old projection, so every disagreement becomes an argument. → Publish the staleness bound beside every replica and projection.

**A join across service databases couples their schemas more tightly than an API.** It makes an internal column rename a cross-team incident. → Cross boundaries through contracts or event-carried state rather than joins.

**A derived total recomputed by two writers converges on two answers.** Neither copy is wrong locally, but the business has no single number. → Keep aggregate maintenance with the owner of its inputs and let readers consume the result.

**Copies drift even when every step succeeds.** A dropped event, a replay or a partial failure leaves a projection quietly wrong. → Run periodic reconciliation against the owner and treat it as part of the system.

## What good looks like

Each fact has exactly one writer, and every other component reads it through a contract or through a copy
whose staleness is bounded and stated.

## How to

1. Assign one writer per entity. Multiple writers to one table is the most common distributed bug, and it
   stays hidden until two writes race.
2. Cross a boundary through the owner's API or an event stream, not a join. A query that joins two
   services' tables couples their schemas more tightly than any API would.
3. When you copy, state the staleness bound: "replica lags up to 2s", "projection catches up in under a
   minute". An unbounded copy is a second source of truth.
4. Choose the consistency you need per read. A balance needs the owner; a product list can tolerate a
   minute-old copy.
5. For multi-step writes across boundaries, use a saga with explicit compensations. Two-phase commit holds
   locks across a network, so a partition becomes an outage.
6. Own the reconciliation job. Copies drift — from a dropped event, a replayed one, a partial failure — and
   a periodic diff against the owner is what finds it.

## Worked example

| Data | Writer | Readers | How | Staleness |
|---|---|---|---|---|
| order status | orders | checkout, support | event `order.updated` | < 5s |
| customer email | identity | orders | API call at write time | 0 |
| product price | catalogue | search, checkout | nightly projection | 24h |

Support reads a 5-second-old status and shows "processing" for a moment. Checkout reads the price from a
day-old projection, which is why the price is re-verified at payment — the copy is fine for browsing and
not for charging.

## Variations

- **Event-carried state transfer** where the reader needs the data on every request: carry the fields in
  the event so no read-back is needed.
- **Read replica** inside one boundary when the data is genuinely shared and the owner is the same team —
  cheap, and not a distributed system.
- **Owner-published view** (a materialised projection the owner maintains) when several readers need the
  same join and rebuilding it per reader is waste.

## Where this bends

Assumes the fact has one writer. A derived total with two is recomputed twice, and the last one wins with a different answer. `aws-wa`

## Signals you got it wrong

- Two services with write access to one table.
- A report that joins across three service databases.
- A copy with no reconciliation job and no stated lag.
- "Just this once" direct database access, in a comment dated two years ago.
