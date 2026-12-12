---
type: principle
---

# Timestamp in Microseconds

**A video frame's timestamp is an integer indicating microseconds.**

VideoFrame.timestamp returns an integer indicating the timestamp of the video in microseconds; presentation time is data on the frame, not arrival order at the renderer.

→ Schedule display by frame timestamps; never by decode or arrival order.

Stated by [Timing](../Timing.md).
Sourced from [MDN: VideoFrame](../Knowledge/Standards/mdn-videoframe.md).
