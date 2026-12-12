---
type: principle
---

# Flow Joins at Links

**Synchronization failures appear where independently flowing elements join.**

Data flows through linked source, filter and sink elements; joins are where independent flows must agree on time.

→ Align timestamps at every join between flows; measure drift where streams meet.

Stated by [Synchronization](../Synchronization.md).
Sourced from [GStreamer: Elements](../Knowledge/Standards/gstreamer-elements.md).
