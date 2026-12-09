---
type: principle
---

# Reserved Space

**Space reserved before the bytes arrive is what prevents layout shift.**

The browser derives the aspect ratio from width and height attributes, so an image without them moves the page when it loads.

→ Set intrinsic dimensions on every image.

Stated by [Media](../Media.md).
