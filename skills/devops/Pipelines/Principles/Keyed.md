---
type: principle
---

# Keyed

**A cache keyed on something that can change without the key caches a stale result.**

Dependency downloads keyed by a lockfile hash are safe; caches keyed by branch are not.

→ Key caches on their inputs and scope pipeline tokens to the job that needs them.

Stated by [Pipelines](../Pipelines.md).
