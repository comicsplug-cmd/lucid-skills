---
type: principle
---

# Failing Region

**The region that can fail alone is the right boundary.**

Wrapping the whole app in one catch turns every failure into the same blank screen, while a boundary around one widget lets the rest survive.

→ Draw boundaries at independently failing regions rather than at the app root.

Stated by [Client Resilience](../Client Resilience.md).
