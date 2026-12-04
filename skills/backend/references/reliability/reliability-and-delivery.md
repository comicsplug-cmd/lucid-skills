# Reliability and Delivery

## Delivery semantics

| Guarantee | Reality |
|---|---|
| At-most-once | Messages can be lost. Rarely acceptable |
| **At-least-once** | The realistic default. Duplicates are guaranteed eventually |
| Exactly-once | Not achievable end-to-end. Achievable as "effectively once" via idempotent consumers |

Design for at-least-once and make the consumer idempotent. Every claim of exactly-once delivery is
really deduplication somewhere in the pipeline.

### Consumer idempotency

- Key on a stable business identifier (`order_id`), not a message id that changes on redelivery — or on
  both, with the business id as the unique constraint.
- Store processed ids in the same transaction as the effect, so a crash between effect and record does
  not double-process.
- Make the effect itself idempotent where possible: `UPSERT` instead of `INSERT`, set-state instead of
  increment.

## The outbox pattern

The problem: "write the row and publish the event" is two systems. Either can fail after the other
succeeds.

```
BEGIN;
  INSERT INTO orders (...);
  INSERT INTO outbox (id, topic, payload, created_at) VALUES (...);
COMMIT;
-- a separate relay reads outbox, publishes, marks published
```

Guarantees: no event without the row, no row without an event. Cost: a relay process and at-least-once
publication, which the consumer already handles.

Do not publish inside the request handler without this, and do not use a distributed transaction unless
the platform genuinely provides one.

## Timeouts

Set them everywhere, and make them decrease down the stack.

```
client 10s → gateway 8s → service 6s → database 4s → upstream 3s
```

- A service timeout longer than its caller's means the caller gave up first and the work is wasted.
- Default timeouts are usually "infinite"; that is a thread and connection leak waiting for load.
- A timeout on a non-idempotent write means the write may still land. Pair it with idempotency keys.

## Retries

Retry only when all four hold:

1. The operation is **idempotent** or safely deduplicated.
2. The failure is **transient** — timeouts, connection resets, `429`, `503`. Not `400`, `401`, `422`.
3. There is a **cap**: attempts and total elapsed time.
4. There is **jitter**, so retries from many clients do not synchronize into a thundering herd.

Exponential backoff with full jitter is the safe default: `sleep = random(0, min(cap, base * 2^n))`.

Never retry inside a loop that also retries at a higher layer — retries multiply: three layers of
three attempts is twenty-seven requests.

## Circuit breaking and backpressure

- **Circuit breaker** stops calling a failing dependency after a threshold, fails fast for a cooldown,
  then probes. It protects the caller's capacity, not the callee's.
- **Bulkheads**: separate connection pools or worker pools per dependency, so one slow dependency
  cannot consume every thread.
- **Backpressure**: bound every queue. An unbounded queue converts an overload into a memory
  exhaustion and a much longer outage. When the queue is full, reject with `429`/`503` — shedding load
  is a feature.

## Observability contract

Specify per endpoint, before shipping:

| Signal | Content |
|---|---|
| **Logs** | Structured, one line per request or event, with correlation id, route, status, duration, and the tenant/user id — never a secret or full PII (`standards/security-baseline.md` §7) |
| **Metrics** | Request count, error count, duration histogram, plus a domain metric that reflects whether the feature works |
| **Traces** | One span per hop, with the database call as a child span so an N+1 is visible |

Alert on symptoms users feel (error rate, latency above budget, queue age), not on causes (CPU). A
dashboard nobody looks at is not observability; an alert that fires weekly and is ignored is worse than
none.

## Rate limiting

- Limit per identity *and* per IP; either alone is trivially bypassed or punishes shared networks.
- Return `429` with `Retry-After`, and say which limit was hit.
- Token bucket for bursts, sliding window for sustained abuse.
- Protect expensive endpoints specifically — search, export, and anything that triggers a job.
