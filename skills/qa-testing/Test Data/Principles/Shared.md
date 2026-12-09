---
type: principle
---

# Shared

**Shared state is a coupling between tests that none of them declared.**

Two tests that pass alone and fail together are reading or writing the same row.

→ Create and clean the state each test needs.

Stated by [Test Data](../Test Data.md).
