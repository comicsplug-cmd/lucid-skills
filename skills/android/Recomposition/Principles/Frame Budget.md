---
type: principle
---

# Frame Budget

**Frames render in under 16ms to achieve 60 frames per second.**

UI rendering is generating a frame and displaying it; to help ensure that a user's interaction with the app is smooth, the app must render frames in under 16ms to achieve 60 frames per second. Work that does not fit the frame does not become free — it becomes dropped frames the user feels as jank.

→ Measure frame times in the render pipeline, and move work that cannot fit the frame budget off it.

Stated by [Recomposition](../Recomposition.md).
Sourced from [Android Developers: Rendering Performance](../Knowledge/Standards/android-rendering.md).
