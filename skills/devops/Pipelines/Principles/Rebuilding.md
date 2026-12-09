---
type: principle
---

# Rebuilding

**Rebuilding per environment changes the artifact.**

The bytes that passed staging are not the bytes that reach production, so the smoke test stops being evidence.

→ Build once and promote the same digest with provenance.

Stated by [Pipelines](../Pipelines.md).
