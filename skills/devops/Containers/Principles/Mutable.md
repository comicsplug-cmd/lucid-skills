---
type: principle
---

# Mutable

**A mutable tag is not a version.**

A tag can resolve to different bytes tomorrow, so the same Dockerfile produces a different image.

→ Pin the base by digest and keep layers minimal.

Stated by [Containers](../Containers.md).
