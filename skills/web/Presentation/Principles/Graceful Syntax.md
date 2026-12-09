---
type: principle
---

# Graceful Syntax

**New syntax has to degrade to ignored rules.**

A browser that does not understand a layer or a container query skips the rule, so the usable layout must exist before the enhancement.

→ Ship the fallback first and guard the enhancement with @supports.

Stated by [Presentation](../Presentation.md).
