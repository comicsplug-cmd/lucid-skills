---
type: principle
---

# Sink

**The sink decides the control.**

SQL, shell, HTML, file paths and outbound URLs each have their own failure mode, so one escaping function cannot cover them.

→ Match each sink to its mechanism: parameterized queries, argument arrays, context escaping, canonicalized prefixes, host allow-lists.

Stated by [Input Validation](../Input Validation.md).
