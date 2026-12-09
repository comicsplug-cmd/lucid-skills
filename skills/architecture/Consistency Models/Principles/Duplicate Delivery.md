---
type: principle
---

# Duplicate Delivery

**At-least-once delivery makes every consumer a potential duplicate writer.**

A redelivered message that appends corrupts the table even though nothing failed.

→ Deduplicate on event id and write with an upsert.

Stated by [Consistency Models](../Consistency Models.md).
