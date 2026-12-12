---
type: principle
---

# Chunks to Frames

**Codecs transform encoded chunks into frames and frames back into encoded chunks.**

The VideoDecoder and VideoEncoder interfaces transform EncodedVideoChunk objects into VideoFrame objects and vice versa; encoded data and frames are different worlds with a codec between them.

→ Keep encoded chunks and decoded frames in separate types; convert only at the codec boundary.

Stated by [Codecs](../Codecs.md).
Sourced from [MDN: WebCodecs API](../Knowledge/Standards/mdn-webcodecs.md).
