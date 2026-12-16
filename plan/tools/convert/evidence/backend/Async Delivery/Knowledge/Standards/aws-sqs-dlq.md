---
type: knowledge
kind: standard
url: https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/sqs-dead-letter-queues.html
---

# AWS: Using dead-letter queues in Amazon SQS

Unprocessable messages are isolated for inspection after a receive count is exhausted.

<https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/sqs-dead-letter-queues.html>

## Locator

> Amazon SQS supports dead-letter queues (DLQs), which source queues can target for messages that are not processed successfully.
> — Using dead-letter queues in Amazon SQS, AWS Documentation

> The maxReceiveCount is the number of times a consumer can receive a message from a source queue before it is moved to a dead-letter queue.
> — Using policies for dead-letter queues, AWS Documentation

Cited by [Async Delivery](../../Async Delivery.md).
