---
id: async-delivery
component: async-delivery
domain: backend
summary: Move work off the request path without losing or duplicating it.
load_when: Publishing an event, writing to a queue, or handling a webhook — "the job disappears if the server restarts".
bends_when: the consumer must run exactly once — at-least-once delivery plus a non-idempotent handler is a duplicate every time
sources: [outbox, rfc9110]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## What good looks like

The write and the event announcing it either both happen or neither does, and a consumer that sees the
same message twice produces the result of seeing it once.

## How to

1. State the delivery guarantee. At-least-once is the realistic default; exactly-once is not achievable
   across a network boundary in the general case.
2. Write the event into an `outbox` table **in the same transaction** as the state change. A publish
   call after the commit leaves a window where the write succeeds and the event is lost.
3. A relay reads the outbox and publishes, marking rows sent — the transactional outbox pattern.
4. Make every consumer idempotent: dedupe on the message id, or write behind a natural unique key.
5. Choose ordering deliberately. Per-key ordering is achievable; global ordering costs throughput and
   is rarely what the domain needs.
6. Give the dead-letter path an owner. A message that fails five times is a decision, not a retry.

## Worked example

```
BEGIN;
  INSERT INTO orders(id, status) VALUES ('ord_8f2c', 'open');
  INSERT INTO outbox(id, topic, payload)
    VALUES ('evt_1', 'order.created', '{"id":"ord_8f2c"}');
COMMIT;

-- relay, separate process
SELECT id, topic, payload FROM outbox
 WHERE sent_at IS NULL ORDER BY id LIMIT 100;
```

## Variations

- **Change data capture** (logical replication) instead of an outbox table when the application's
  transaction cannot be touched. The database log is the outbox; the cost is coupling to a replication
  slot and its retention.
- **Webhooks out** are at-least-once with retries over hours. Sign the payload and include an event id,
  so a receiver can verify and dedupe.
- **Webhooks in** are the same problem reversed: verify the signature, dedupe on the event id, and
  acknowledge before doing slow work.
- **Work that must be visible in the response** is a synchronous call. Queueing it moves the latency
  rather than removing it.

## Where this bends

Assumes at-least-once is enough. Where the consumer must run exactly once, a non-idempotent handler duplicates on every redelivery. `outbox`

## Signals you got it wrong

- Events published after `COMMIT` from application code — some are lost on crash, silently.
- Consumers creating duplicates under redelivery — no dedupe key.
- An outbox that grows without bound — the relay is behind, or `sent_at` is never set.
- A dead-letter queue nobody reads — equivalent to dropping the message, with extra storage.
- A consumer that acks before writing — the message is gone and the work was never done.
