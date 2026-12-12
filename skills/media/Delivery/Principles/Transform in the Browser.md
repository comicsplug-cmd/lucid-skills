---
type: principle
---

# Transform in the Browser

**Browser pipelines transform encoded chunks into frames entirely in the page.**

VideoDecoder and VideoEncoder transform chunks to frames and back inside the browser; delivery no longer implies a server round trip.

→ Push chunk-to-frame transforms to the client where the frames are consumed.

Stated by [Delivery](../Delivery.md).
Sourced from [MDN: WebCodecs API](../Knowledge/Standards/mdn-webcodecs.md).
