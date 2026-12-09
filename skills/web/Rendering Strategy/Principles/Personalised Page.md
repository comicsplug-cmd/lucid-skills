---
type: principle
---

# Personalised Page

**Personalised HTML in a shared cache is a data leak.**

A cache keyed only by path serves one reader's page to the next, so per-user output must be marked private or assembled outside the shared layer.

→ Separate shared HTML from per-user fragments and keep personalised responses out of the cache.

Stated by [Rendering Strategy](../Rendering Strategy.md).
