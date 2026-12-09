---
id: scaling
component: scale
domain: architecture
summary: Find the one bottleneck by measurement, fix it with the cheapest lever, and know the unit cost of growth.
load_when: Traffic is growing or a launch is coming — "we need to handle ten times the load".
bends_when: the bottleneck is a shared lock — more instances add contention and the system gets slower as it scales
sources: [highscalability, developertoarchitect, aws-wa]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**Scaling the wrong resource is expensive and changes nothing.** A saturated connection pool is unaffected by more application instances. → Instrument each tier and name the saturated resource before adding capacity.

**Cheap levers precede expensive ones because they change less.** An index or a cache alters a query path; sharding alters the data model and every cross-shard operation. → Try index, cache, batch and denormalise before a bigger machine or more machines.

**Capacity is a formula, not an adjective.** A claim about last year's peak cannot be planned against or priced. → Write requests per second per instance times instances, with headroom for a lost zone.

**Some bottlenecks get worse with more instances.** A shared lock or a single-writer database turns added concurrency into contention. → Identify stateful tiers and partition or resize them rather than replicating the stateless ones.

**Technical scale without unit economics is a different failure.** Cross-zone traffic and per-request calls can raise cost per request while the system stays up. → Track cost per request, tenant and gigabyte alongside throughput.

## What good looks like

The bottleneck is measured and named — CPU, memory, IOPS, connections, lock contention, or one single-threaded component. Capacity is planned against a number, and the cost of the next order of magnitude is known before it arrives.

## How to

1. Measure before scaling. Instrument the tiers and find the saturated resource; scaling everything else is expensive and changes nothing.
2. Try the cheap levers in order: index, cache, batch, denormalise, then a bigger machine, then more machines. Horizontal scaling moves complexity into the application, which is a real cost.
3. Write capacity as a formula: requests per second per instance × instances, with headroom for the loss of one availability zone. A number, not an adjective.
4. Scale stateless tiers horizontally and stateful tiers by partitioning or by size. Say which tier is which — most "we scale horizontally" claims hide a single-writer database.
5. Watch the non-linear costs: cross-zone traffic, fan-out queries, N+1 over a network, cache stampedes at deploy, and connection pools multiplied by instance count.
6. Plan for 2x on the current architecture and for 10x on a different one. Name which one you are buying, because they have different lead times.
7. Attach unit economics: cost per request, per tenant, per gigabyte. A system that scales technically and not economically is not scaled.

## Worked example

```
current   40 rps/instance × 6 = 240 rps at 60% CPU
target    2x  → 480 rps  → 10 instances, same architecture
          10x → 2400 rps → needs read replicas + a partitioned queue
```

The second row is a different project, and saying so early is the point.

## Variations

- **Queue-based load levelling** absorbs spikes at the cost of latency; it converts a capacity problem into a backlog problem, which is easier to reason about.
- **Read replicas** scale reads and not writes; a write-bound system gains nothing.
- **Sharding** buys write scale and costs cross-shard queries, transactions and rebalancing.
- **Serverless** scales per request until a concurrency quota, a connection limit or a cold start becomes the new bottleneck.

## Where this bends

Assumes the bottleneck scales. Where it is a shared lock, more instances add contention and throughput falls. `highscalability`

## Signals you got it wrong

- Autoscaling on CPU when the saturated resource is database connections.
- "Just add instances" applied to a single-writer database.
- p99 latency rising with traffic while p50 stays flat — a queue forming somewhere nobody instrumented.
- Cost per request rising as volume grows, usually cross-zone traffic or a per-request external call.
- A capacity plan expressed as "it handled Black Friday last year".
