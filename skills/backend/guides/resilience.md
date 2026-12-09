---
id: resilience
component: resilience
domain: backend
summary: Timeouts, retries, and backoff that stop a blip becoming an outage.
load_when: Calling a dependency, or setting limits on an endpoint others call — "one slow service takes everything down".
bends_when: the dependency is down for an hour — backoff still amplifies, and only the breaker helps
sources: [rfc9110, aws-retries]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A call without a deadline waits for the slowest possible failure.** The network will eventually answer or not, and nothing in the caller bounds which. → Give every hop a timeout and make the budget shrink inward.

**Retries multiply across layers.** A client, gateway and service each retrying three times turn one request into twenty-seven. → Retry at one layer and make the operation safe to repeat.

**Synchronised retries arrive as a wave.** Clients that failed together back off by the same schedule and hit the recovering service at once. → Add jitter so the retries spread out.

**Backoff assumes the outage ends soon.** A dependency down for an hour turns every retry into amplified load with no prospect of success. → Add a breaker that fails fast and probes, separate from the retry policy.

## What good looks like

Every network call has a deadline, retries happen only where they are safe, and a slow dependency sheds
load instead of absorbing it until everything times out together.

## How to

1. Set a timeout on every hop. A call with no deadline waits as long as the slowest possible failure.
2. Make the budget decrease inward. If the edge allows 3s, the service gets 2.5s and its dependency 2s.
   Equal timeouts at every layer mean the inner call is still running after the client has given up.
3. Retry only idempotent operations (RFC 9110 §9.2.2): `GET`, `PUT`, `DELETE`, and `POST` carrying an
   idempotency key. Retrying a bare `POST` duplicates writes.
4. Back off exponentially with jitter. Without jitter, every client that failed at the same instant
   retries at the same instant, and the recovering service meets a synchronised wave.
5. Cap attempts (3-5) and cap total elapsed time, not only per-attempt.
6. Retry at one layer. Retries at the client, the gateway, and the service multiply into 27 calls for
   one request.
7. Shed load explicitly — `429` with `Retry-After`, or `503` — rather than queueing until the queue
   itself times out.

## Worked example

```
attempt 1: fail → wait 100ms * 2^0 + rand(0, 100ms)
attempt 2: fail → wait 100ms * 2^1 + rand(0, 100ms)
attempt 3: fail → give up, 503 with Retry-After: 2
```

## Variations

- **Circuit breaker** when a dependency fails hard: fail fast for a cooldown, then probe. Worth it when
  the failure mode is slow rather than immediate.
- **Hedged requests** for tail latency on read-only calls: send a second request at p95 and take the
  first response. Doubles load on the slow path, so reserve it for reads with a strict budget.
- **`Retry-After`** in seconds or as an HTTP-date — both valid. Be consistent, and honour it as a client.
- **Retrying inside a transaction** that already wrote: the retry re-runs the write. Use an idempotency
  key, or move the retry outside the transaction.

## Where this bends

Assumes the failure is short. Down for an hour, backoff still amplifies and only the breaker helps. `aws-retries`

## Signals you got it wrong

- Timeouts identical at every layer — the client gives up while the database is still working.
- A retry storm after a deploy: a synchronised wave, so jitter is missing or seeded identically.
- p99 latency flat at exactly the timeout value — requests are hitting the ceiling, not completing.
- A queue that grows during an incident and never drains — load is being absorbed, not shed.
- Error rate spikes as a dependency recovers — retries are compounding instead of backing off.
