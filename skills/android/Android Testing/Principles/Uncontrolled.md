---
type: principle
---

# Uncontrolled

**Uncontrolled time is a second system under test.**

Thread.sleep bets on scheduling while animations and async state settle on their own clocks.

→ Advance the test clock and wait on explicit conditions so a failure names the behaviour.

Stated by [Android Testing](../Android Testing.md).
