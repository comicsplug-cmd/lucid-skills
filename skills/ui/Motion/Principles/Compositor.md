---
type: principle
---

# Compositor

**What animates decides whether the frame is free.**

Width, height, top and left force layout on every frame, while transform and opacity stay on the compositor.

→ Animate only properties the compositor can handle so the explanation does not cost frames.

Stated by [Motion](../Motion.md).
