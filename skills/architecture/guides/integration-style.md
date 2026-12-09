---
id: integration-style
component: integration
domain: architecture
summary: Choose synchronous when the caller needs the answer, asynchronous when it does not, and never share a database between services.
load_when: Connecting two services or deciding how they talk — "should this be an API call or an event".
bends_when: the async path needs the answer to continue — the workflow becomes a synchronous call with extra steps
sources: [fowler, aws-wa]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**The choice follows the caller's need for the answer.** A caller that cannot continue without a result has a synchronous dependency regardless of what the queue is called. → Choose sync when the answer is required now and async when work can reconcile later.

**Availability multiplies along a synchronous chain.** Three services at 99.9 percent give 99.7, and the latencies add, so each hop is a discount on both numbers. → Count the hops and give every call a timeout, bounded retry with jitter and a fallback.

**A consumer that rejects unknown fields turns every producer change into an outage.** Additive schema changes are meant to be safe and strict parsing makes them the opposite. → Version asynchronous schemas and tolerate added fields.

**A shared database is the strongest coupling available.** Two services reading and writing the same tables share a schema and a transaction boundary, so neither can deploy alone. → Couple to a contract and draw the boundary where the transaction ends.

**Mixed orchestration and choreography per workflow hides the owner.** When some steps are commanded and others react, nobody can say who owns the sequence. → Choose one model per workflow from who knows the order.

## What good looks like

Each boundary is either a synchronous contract with a timeout or an asynchronous message with a versioned schema, and the choice is written down. The two sides deploy independently, and one being down does not stop the other from doing its own work.

## How to

1. Choose by the caller's need. A synchronous call when the caller cannot continue without the answer; an event when it can proceed and reconcile later.
2. Count the hops. Three services at 99.9% availability in a chain give 99.7%, and the p99 latency is the sum. Every synchronous dependency is a discount on both numbers.
3. Give every call a timeout, a bounded retry with jitter, and a defined fallback. A call with no timeout holds a thread until the caller gives up.
4. Version asynchronous schemas and tolerate added fields. A consumer that rejects unknown fields turns every producer change into an outage.
5. Choose orchestration when one owner knows the sequence; choose choreography when each service reacts to facts it already owns. Mixed models per workflow are the usual failure.
6. Couple to the contract, not the model. A shared database between services is the strongest coupling available and the hardest to undo.
7. Draw the boundary where the transaction ends. Two services inside one transaction are one service with a network in the middle.

## Worked example

```
checkout ──sync──▶ pricing      (needs the total to render)
checkout ──event─▶ fulfilment   (does not need it to complete the order)
```

The order is placed whether or not fulfilment is awake; the customer sees the total immediately.

## Variations

- **API gateway aggregation** reduces round trips for a client but becomes a coupling point for every downstream change.
- **A backend-for-frontend** owns composition per client, which keeps the client simple and duplicates a little logic per channel.
- **Event sourcing** makes the event log the source of truth; it is a data-model decision, not an integration pattern, and it is expensive to reverse.
- **Shared kernel** (a library both sides import) couples deploys even when the network boundary is clean.

## Where this bends

Assumes the async path can stay async. Where it needs the answer to continue, the workflow becomes a synchronous call with extra steps. `fowler`

## Signals you got it wrong

- Six synchronous calls in one request path, each with its own retry, multiplying the load on a failing dependency.
- Two services reading and writing the same tables, each convinced it owns the invariant.
- An event schema changed in place, and a consumer silently dropping the new field.
- A queue with no dead-letter destination, so a poison message blocks the partition forever.
- Retries with no jitter across a fleet, arriving as a synchronised spike.
