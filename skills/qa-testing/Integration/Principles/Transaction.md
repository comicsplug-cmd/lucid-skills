---
type: principle
---

# Transaction

**Transaction boundaries are where unit tests cannot reach.**

A constraint violation or a rollback is a property of the database, not of the code calling it.

→ Test the boundary explicitly against a real collaborator.

Stated by [Integration](../Integration.md).
