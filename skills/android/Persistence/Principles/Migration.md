---
type: principle
---

# Migration

**A migration is a claim about every version before it.**

A user skipping three releases runs every migration in order, so one destructive step erases data no matter how careful the latest one was.

→ Write each migration as if the user came from the oldest supported version, and test the chain rather than the last hop.

Stated by [Persistence](../Persistence.md).
