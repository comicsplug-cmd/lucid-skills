---
type: principle
---

# Committed Publish

**Publishing inside a request loses events on rollback.**

The row commits and the message does not, or the message sends and the row rolls back; either way the two disagree.

→ Write the row and the outbox event in one transaction and let a relay publish.

Stated by [Consistency Models](../Consistency Models.md).
