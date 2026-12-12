---
type: principle
---

# Bin Manages State

**A bin performs state changes on its elements and forwards their bus messages.**

State changes and bus messages are managed by the bin for its contained elements; managing N elements from outside is N chances to forget one.

→ Let the bin own state transitions and message forwarding for its elements.

Stated by [Pipelines](../Pipelines.md).
Sourced from [GStreamer: Bins](../Knowledge/Practitioner/gstreamer-bins.md).
