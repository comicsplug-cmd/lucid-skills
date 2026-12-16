---
type: knowledge
kind: practitioner
url: https://microservices.io/patterns/data/transactional-outbox.html
---

# Chris Richardson: Transactional outbox pattern

The event is written to an outbox table in the same transaction as the state, then relayed.

<https://microservices.io/patterns/data/transactional-outbox.html>

## Locator

> A service command typically needs to create/update/delete aggregates in the database and send messages/events to a message broker.
> — Pattern: Transactional outbox, microservices.io

Cited by [Async Delivery](../../Async Delivery.md).
