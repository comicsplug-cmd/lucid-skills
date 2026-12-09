---
type: principle
---

# Delivery Semantics

**Delivery is a promise about attempts, not about outcomes.**

At-least-once guarantees the message arrives, not that it arrives once; the network cannot distinguish a lost acknowledgement from a lost message.

→ Give every consumer a dedupe key and make the handler produce the same result on replay.

Stated by [Async Delivery](../Async Delivery.md).
