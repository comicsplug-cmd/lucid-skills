---
type: principle
---

# Live Inputs Read Alike

**A media converter reads live grabbing and recording devices through the same input path as files.**

ffmpeg reads a wide variety of inputs including live devices; live capture must not become a special pipeline architecture of its own.

→ Route live and file inputs through the same pipeline shape; differ only at the source.

Stated by [Streams](../Streams.md).
Sourced from [FFmpeg Documentation](../Knowledge/Standards/ffmpeg-documentation.md).
