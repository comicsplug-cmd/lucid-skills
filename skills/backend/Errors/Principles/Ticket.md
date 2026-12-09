---
type: principle
---

# Ticket

**Diagnosis needs a ticket number, not a stack trace.**

The support engineer has the request, not the process memory, and the caller should not receive internals.

→ Put a trace id in the body and keep internals in the logs.

Stated by [Errors](../Errors.md).
