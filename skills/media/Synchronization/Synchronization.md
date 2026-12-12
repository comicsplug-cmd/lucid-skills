---
type: component
domain: media
---

# Synchronization

## Principles (3)

- [Shared Timestamp Clock](Principles/Shared Timestamp Clock.md)
- [Duration Holds the Frame](Principles/Duration Holds the Frame.md)
- [Flow Joins at Links](Principles/Flow Joins at Links.md)

## Knowledge


### Standards

- [MDN: VideoFrame](Knowledge/Standards/mdn-videoframe.md)
- [GStreamer: Elements](Knowledge/Standards/gstreamer-elements.md)

## Where this bends

Streams recorded on separate clocks bend shared-clock sync; timestamp alignment then needs an offset measured at capture, stored with the media.

→ [MDN: VideoFrame](Knowledge/Standards/mdn-videoframe.md)

