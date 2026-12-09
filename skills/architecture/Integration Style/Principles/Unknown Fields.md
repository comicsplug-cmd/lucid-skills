---
type: principle
---

# Unknown Fields

**A consumer that rejects unknown fields turns every producer change into an outage.**

Additive schema changes are meant to be safe and strict parsing makes them the opposite.

→ Version asynchronous schemas and tolerate added fields.

Stated by [Integration Style](../Integration Style.md).
