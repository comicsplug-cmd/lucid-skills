---
type: principle
---

# Transcode by Default

**Transcoding is the default; streams are copied only when explicitly told to copy.**

ffmpeg will transcode all audio, video, and subtitle streams unless you specify -c copy for them; an unexamined pipeline rewrites streams nobody asked to change.

→ Decide per stream: transcode, copy, or drop — and write the decision in the command.

Stated by [Codecs](../Codecs.md).
Sourced from [FFmpeg Documentation](../Knowledge/Standards/ffmpeg-documentation.md).
