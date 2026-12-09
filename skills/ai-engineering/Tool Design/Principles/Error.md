---
type: principle
---

# Error

**An error is the only feedback the model gets after a failed call.**

A bare 500 says nothing about what to change, so the next call repeats the first.

→ Return an actionable message with the correction and a hint about the next call.

Stated by [Tool Design](../Tool Design.md).
