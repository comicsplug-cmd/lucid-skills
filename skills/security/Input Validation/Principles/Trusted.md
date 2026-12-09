---
type: principle
---

# Trusted

**A trusted caller can still carry untrusted data.**

An internal service that echoes user input makes its source address into an injection proxy.

→ Validate at every boundary, cap size and depth before parsing, and inspect uploaded bytes.

Stated by [Input Validation](../Input Validation.md).
