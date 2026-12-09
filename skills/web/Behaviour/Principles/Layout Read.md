---
type: principle
---

# Layout Read

**Layout reads and writes cannot be interleaved.**

Reading offsetHeight after writing style.top inside a loop forces a synchronous reflow per iteration, turning a cheap batch into a frame-bound stall.

→ Read in one pass and write in the next.

Stated by [Behaviour](../Behaviour.md).
