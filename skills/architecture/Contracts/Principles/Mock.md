---
type: principle
---

# Mock

**A test against a mock proves the mock.**

Passing consumer expectations against a stub says nothing about the provider that will serve production.

→ Verify registered expectations against the provider in CI, where the fix is cheap.

Stated by [Contracts](../Contracts.md).
