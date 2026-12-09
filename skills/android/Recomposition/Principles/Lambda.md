---
type: principle
---

# Lambda

**A lambda is part of the input, not a wrapper around it.**

A stable composable taking a lambda that captures a changing value still recomposes, because the lambda's identity changes with the capture.

→ Capture the minimum in the lambda or defer the read so invalidation stays in the smallest scope.

Stated by [Recomposition](../Recomposition.md).
