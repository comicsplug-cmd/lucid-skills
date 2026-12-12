---
type: principle
---

# Bounded Means Done

**A bounded pipeline can say when it is finished; an unbounded one checkpoints instead of finishing.**

A pipeline that cannot state its completion rule cannot be monitored: nobody knows whether quiet means done or means stuck.

→ State every pipeline's completion rule: a final answer, or continuous running with checkpoints.

Stated by [Batch and Streaming](../Batch and Streaming.md).
Sourced from [Apache Beam: Batch and Streaming](../Knowledge/Standards/beam-batch-streaming.md).
