---
type: principle
---

# Live Needs Per-Frame Control

**Live-streaming and conferencing need low-level control over encoding, per frame.**

Heavy media processing including live-streaming requires per-frame control; batch converters cannot react frame by frame.

→ Use per-frame APIs for live paths; reserve file converters for file-shaped work.

Stated by [Delivery](../Delivery.md).
Sourced from [MDN: WebCodecs API](../Knowledge/Standards/mdn-webcodecs.md).
