---
type: principle
---

# Nothing Swallowed

**A caught failure is handled, logged, or re-raised; it is never dropped.**

A dropped failure leaves the caller believing an operation succeeded, and the damage surfaces far from its cause.

→ Log the failure with context and re-raise it, or handle it completely; an empty handler is a defect.

Stated by [Failure Handling](../Failure Handling.md).
Sourced from [Python Tutorial: Errors and Exceptions](../Knowledge/Standards/python-exceptions.md).
