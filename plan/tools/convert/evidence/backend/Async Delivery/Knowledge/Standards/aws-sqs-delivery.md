---
type: knowledge
kind: standard
url: https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/standard-queues-at-least-once-delivery.html
---

# AWS: Amazon SQS at-least-once delivery

Redundant copies mean a message can be delivered more than once.

<https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/standard-queues-at-least-once-delivery.html>

## Locator

> On rare occasions, one of the servers that stores a copy of a message might be unavailable when you receive or delete a message.
> — Amazon SQS at-least-once delivery, AWS Documentation

> If this occurs, the copy of the message isn't deleted on the server that is unavailable, and you might get that message copy again when you receive messages.
> — Amazon SQS at-least-once delivery, AWS Documentation

Cited by [Async Delivery](../../Async Delivery.md).
