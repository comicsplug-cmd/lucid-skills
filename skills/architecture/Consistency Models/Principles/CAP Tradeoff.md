---
type: principle
---

# CAP Tradeoff

**A distributed store gives at most two of consistency, availability, and partition tolerance.**

The CAP theorem states that any distributed data store can provide at most two of the three guarantees. Partition tolerance is not optional in a network — when a partition happens, the choice between cancelling the operation and answering stale is made by the design, in advance or in crisis.

→ Choose the two guarantees per operation before a partition chooses for you, and state the choice in the data model.

Stated by [Consistency Models](../Consistency Models.md).
Sourced from [Wikipedia: CAP Theorem](../Knowledge/Practitioner/wikipedia-cap-theorem.md).
