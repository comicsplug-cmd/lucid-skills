---
type: knowledge
kind: practitioner
url: https://microservices.io/patterns/data/transactional-outbox.html
---

# Chris Richardson: Transactional outbox pattern

The event commits with the state so rollback cannot silently drop it.

<https://microservices.io/patterns/data/transactional-outbox.html>

## Locator

> The participants in this pattern are: Sender - the service that sends the message Database - the database that stores the business entities and message outbox Message outbox - if it’s a relational database, this is a table that stores the messages to be sent.
> — Pattern: Transactional outbox, microservices.io

Cited by [Consistency Models](../../Consistency Models.md).
