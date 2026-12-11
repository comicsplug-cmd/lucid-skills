---
type: knowledge
level: work
kind: practitioner
url: https://microservices.io/patterns/data/transactional-outbox.html
---

# Pattern: Transactional outbox

## Locator

> The solution is for the service that sends the message to first store the message in the database as part of the transaction that updates the business entities. A separate process then sends the messages to the message broker.

Work: "Pattern: Transactional outbox". Verified 2026-12-11 against the URL above.


Canonical write-up of the outbox pattern.

<https://microservices.io/patterns/data/transactional-outbox.html>

Cited by [Async Delivery](../../Async Delivery.md).
