---
type: principle
---

# Composable

**A composable that fetches its own data cannot be rendered from a fixed input.**

A repository call or Context inside the composable hides an input, so it cannot be previewed or tested in isolation.

→ Pass state down and events up, and let the composable render whatever it is given.

Stated by [State](../State.md).
