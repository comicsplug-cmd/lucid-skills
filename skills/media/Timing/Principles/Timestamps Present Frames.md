---
type: principle
---

# Timestamps Present Frames

**Frames are presented when their timestamps say, held for their durations.**

A frame decoded early waits for its timestamp; a frame decoded late is dropped or repeated by the clock, not by the decoder's convenience.

→ Present by timestamp against a media clock; let late frames drop rather than drift.

Stated by [Timing](../Timing.md).
Sourced from [MDN: WebCodecs API](../Knowledge/Standards/mdn-webcodecs.md).
