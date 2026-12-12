---
type: principle
---

# Duration Holds the Frame

**Each frame holds for its duration, so streams meet at presentation times.**

A frame's duration is its display lifetime after adjustments; synchronization is the discipline of those lifetimes overlapping correctly.

→ Hold and drop frames by timestamp and duration; never by decode order.

Stated by [Synchronization](../Synchronization.md).
Sourced from [MDN: VideoFrame](../Knowledge/Standards/mdn-videoframe.md).
