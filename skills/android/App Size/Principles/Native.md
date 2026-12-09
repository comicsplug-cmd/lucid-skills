---
type: principle
---

# Native

**Native libraries are outside the shrinking pipeline.**

R8 and resource shrinking rewrite bytecode and resources, not a 40MB .so; the ABI split is the lever that removes it.

→ Split by ABI and strip debug symbols before blaming the code.

Stated by [App Size](../App Size.md).
