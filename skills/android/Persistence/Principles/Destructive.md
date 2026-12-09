---
type: principle
---

# Destructive

**A destructive fallback converts a loud failure into a silent loss.**

fallbackToDestructiveMigration() turns a missing migration into data deletion instead of a crash that would be caught before release.

→ Reserve it for debug builds, and make a missing migration a test failure in release.

Stated by [Persistence](../Persistence.md).
