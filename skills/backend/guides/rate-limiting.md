---
id: rate-limiting
component: rate-limiting
domain: backend
summary: Count in shared state per tenant, return 429 with a retry window, and decide what happens when the limiter is down.
load_when: Adding quotas or a client is hammering an endpoint — "one customer's script is taking the API down for everyone".
bends_when: the client is a legitimate batch job — a per-second limit turns an hour of work into a day
sources: [bytebytego, rfc9110]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A counter in a process is a limit multiplied by the instance count.** Each instance sees only its own traffic, so ten instances allow ten times the configured rate. → Keep the counter in shared state with an atomic increment.

**The unit being limited should match the cost being controlled.** A request is not a unit of work: a search costs more than a lookup. → Price the endpoint and key the limit on the tenant that consumes it.

**A 429 without a retry window invites a tight loop.** A client told no with no when retries immediately and makes the overload worse. → Return `Retry-After` and the quota headers with every refusal.

**One client shape does not describe all traffic.** An interactive script and a batch job have similar request rates but different useful windows. → Choose an algorithm and window that fit the workload, and document the batch path.

## What good looks like

A client that exceeds its quota learns so before it wastes more work, and the limit applies to the tenant rather than to whichever server answered. One noisy client cannot consume another's capacity.

## How to

1. Pick the algorithm to fit the traffic: fixed window is simple and bursts at the boundary, sliding window smooths it, a token bucket allows a defined burst, a leaky bucket smooths output. Name which you chose.
2. Keep the counter in shared state — Redis with an atomic increment and expiry — or the effective limit becomes the configured limit times the instance count.
3. Answer with `429` plus `Retry-After`, and send `RateLimit-Limit`, `RateLimit-Remaining` and `RateLimit-Reset` so a well-behaved client can pace itself instead of retrying blind.
4. Key on identity, not address: a tenant id or API key. IP limits punish an office behind one NAT and miss a client on a thousand addresses.
5. Price the endpoint, not the request. A search costs more than a lookup, and a single cost model per endpoint prevents the cheap endpoint from being used to exhaust the budget.
6. Decide the failure mode when the limiter store is unavailable — fail open and accept a burst, or fail closed and stop traffic — and write the choice down. Most systems want open with an alert.
7. Apply backpressure where the work queues too. A limiter in front of an unbounded queue moves the overload one layer down.

## Worked example

```
key    tenant:{id}:{route-class}
algo   token bucket, capacity 60, refill 1/s
reply  429 + Retry-After: 12 + RateLimit-Remaining: 0
```

A burst of 60 is allowed, then one request per second, which matches how a retry loop actually behaves.

## Variations

- **Concurrency limits** (max in-flight requests) protect a slow dependency better than a rate limit; they bound resource use rather than arrival rate.
- **Fair sharing** across tenants needs a per-tenant bucket and a global cap, or one large tenant starves the rest.
- **Quota tiers** are a product decision expressed as the same mechanism with different numbers, not a second implementation.
- **Edge limiting** absorbs volumetric traffic before it reaches the application; it cannot enforce per-tenant business quotas.

## Where this bends

Assumes one client shape. A legitimate batch job under a per-second limit turns an hour of work into a day. `bytebytego`

## Signals you got it wrong

- A counter in process memory, so ten instances allow ten times the limit.
- `429` with no `Retry-After`, and clients that retry immediately in a tight loop.
- Limits keyed on IP, so a shared office is throttled and a botnet is not.
- The limiter's own outage becoming a full outage because the check fails closed with no fallback.
- A rate limit on requests while the expensive endpoint is called once per thousand cheap ones.
