---
type: principle
---

# Determines

**The sink determines the encoding, not the value.**

The same string is safe in HTML text and executable inside a script block because different characters are special in each.

→ Escape at the point of output for the context it lands in.

Stated by [Output Encoding](../Output Encoding.md).
