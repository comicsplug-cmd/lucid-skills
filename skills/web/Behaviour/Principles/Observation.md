---
type: principle
---

# Observation

**Observing a change is cheaper than polling for it.**

A scroll handler reading geometry every frame forces layout repeatedly, while an observer reports only when the thing actually changed.

→ Use IntersectionObserver and ResizeObserver for "did this change", and rAF for "draw this now".

Stated by [Behaviour](../Behaviour.md).
