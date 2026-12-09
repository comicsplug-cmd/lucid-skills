---
type: principle
---

# Dual Write

**A commit and a publish are two different durability domains.**

The database can commit while the broker never hears about it; a publish call after commit leaves a window no retry can close.

→ Put the event in the same transaction as the state change and let a relay publish it.

Stated by [Async Delivery](../Async Delivery.md).
