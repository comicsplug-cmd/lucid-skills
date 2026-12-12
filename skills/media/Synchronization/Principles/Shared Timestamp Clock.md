---
type: principle
---

# Shared Timestamp Clock

**Audio and video synchronize by timestamps on a shared media clock, not by arrival.**

Frames carry timestamps in microseconds and durations; alignment against one clock is arithmetic, alignment by arrival is hope.

→ Convert every stream's timestamps to one clock before mixing; keep offsets with the media.

Stated by [Synchronization](../Synchronization.md).
Sourced from [MDN: VideoFrame](../Knowledge/Standards/mdn-videoframe.md).
