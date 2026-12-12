---
type: principle
---

# Sources Generate

**Source elements generate data for use by a pipeline, from disk, a sound card, or a live device.**

Reading from disk or from a sound card are the same architectural role; confusing the source's nature with the pipeline's is a category error.

→ Treat live devices and files as interchangeable sources behind one interface.

Stated by [Streams](../Streams.md).
Sourced from [GStreamer: Elements](../Knowledge/Standards/gstreamer-elements.md).
