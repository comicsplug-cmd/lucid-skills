---
type: principle
---

# Container Is Not Codec

**A container format holds streams; it is not itself the codec that compresses them.**

DVD-Video is not a directly accessible, linear container format in the traditional sense — naming the container says nothing about the streams inside it.

→ Name container and codec separately in every format decision; one without the other is half a specification.

Stated by [Containers](../Containers.md).
Sourced from [FFmpeg Formats Documentation](../Knowledge/Standards/ffmpeg-formats.md).
