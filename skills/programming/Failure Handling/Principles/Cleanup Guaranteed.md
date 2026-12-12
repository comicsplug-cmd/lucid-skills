---
type: principle
---

# Cleanup Guaranteed

**Cleanup runs on every path out of a unit, failure included.**

Resources released only on the success path leak exactly when the program is already in trouble.

→ Release resources in a finally-style construct that runs on success and failure alike.

Stated by [Failure Handling](../Failure Handling.md).
Sourced from [Python Tutorial: Errors and Exceptions](../Knowledge/Standards/python-exceptions.md).
