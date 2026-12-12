---
type: principle
---

# Same Shape

**Batch and streaming share one pipeline shape; only the bound on the input differs.**

Two shapes for one logical pipeline means two implementations drifting apart, and the streaming one is always the untested one.

→ Design the pipeline once over its inputs; switch the bound, not the logic.

Stated by [Batch and Streaming](../Batch and Streaming.md).
Sourced from [Apache Beam: Batch and Streaming](../Knowledge/Standards/beam-batch-streaming.md).
