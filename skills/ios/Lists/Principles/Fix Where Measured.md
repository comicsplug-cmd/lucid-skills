---
type: principle
---

# Fix Where Measured

**A list fix lands where the profile pointed, and the profile is re-taken after it.**

Optimising the wrong layer leaves the hotspot untouched and risks regressions in code that was never slow.

→ Change the measured hotspot, then profile again to confirm the cost actually moved.

Stated by [Lists](../Lists.md).
Sourced from [Hacking with Swift: Fix Slow List Updates in SwiftUI](../Knowledge/Practitioner/hws-list-updates.md).
