---
type: principle
---

# Duration Is Display Time

**A frame's duration is how long it displays after aspect-ratio adjustment.**

Duration is display time, distinct from decode time; conflating them shows frames for the wrong lengths.

→ Carry duration with every frame from decode to display; drop or repeat by timestamp arithmetic.

Stated by [Timing](../Timing.md).
Sourced from [MDN: VideoFrame](../Knowledge/Standards/mdn-videoframe.md).
