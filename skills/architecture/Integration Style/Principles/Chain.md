---
type: principle
---

# Chain

**Availability multiplies along a synchronous chain.**

Three services at 99.9 percent give 99.7, and the latencies add, so each hop is a discount on both numbers.

→ Count the hops and give every call a timeout, bounded retry with jitter and a fallback.

Stated by [Integration Style](../Integration Style.md).
