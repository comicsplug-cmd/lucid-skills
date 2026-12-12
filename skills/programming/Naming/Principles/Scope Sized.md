---
type: principle
---

# Scope Sized

**The wider a name's scope, the more the name must say.**

A loop-local name is read beside its assignment; a module-level name is read alone, far from both.

→ Size names to their scope: short inside the loop, explicit at module level.

Stated by [Naming](../Naming.md).
Sourced from [Google Python Style Guide: Naming](../Knowledge/Practitioner/google-pyguide-naming.md).
