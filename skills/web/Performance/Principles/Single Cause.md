---
type: principle
---

# Single Cause

**Each of the three metrics has one cause at a time.**

LCP is one element arriving late, INP is one handler doing too much synchronously, CLS is one element with no reserved space; hunting "performance" broadly finds none of them.

→ Identify the specific element or handler before applying a fix.

Stated by [Performance](../Performance.md).
