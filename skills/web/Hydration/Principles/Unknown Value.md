---
type: principle
---

# Unknown Value

**A value read from the client cannot be known by the server.**

A timestamp, a random id or a read of window produces a tree the server could not have sent, so the mismatch is an impossible contract rather than a rendering bug.

→ Compute the value after mount or pass it from the server as a prop.

Stated by [Hydration](../Hydration.md).
