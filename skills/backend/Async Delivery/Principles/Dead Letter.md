---
type: principle
---

# Dead Letter

**A dead letter is a decision deferred to a named owner.**

A message that fails five times will fail a sixth, so retrying it spends storage to postpone a judgement.

→ Assign the queue an owner and a review path before the first retry is configured.

Stated by [Async Delivery](../Async Delivery.md).
