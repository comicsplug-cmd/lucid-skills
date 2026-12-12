---
type: principle
---

# Measure While Running

**List performance is measured while the app runs, not inferred from reading the code.**

Update cost appears under real data and real scrolling; a code reading sees the algorithm, not the frame drops.

→ Reproduce the slow update in the simulator under the profiler before changing the list.

Stated by [Lists](../Lists.md).
Sourced from [Hacking with Swift: Fix Slow List Updates in SwiftUI](../Knowledge/Practitioner/hws-list-updates.md).
