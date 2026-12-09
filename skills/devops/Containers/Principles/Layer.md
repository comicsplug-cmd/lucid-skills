---
type: principle
---

# Layer

**Layer order decides what a code change invalidates.**

Dependencies installed after the source copy are reinstalled on every edit.

→ Put dependency manifests and their install step before the source.

Stated by [Containers](../Containers.md).
