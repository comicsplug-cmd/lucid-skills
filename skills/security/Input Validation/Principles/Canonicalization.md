---
type: principle
---

# Canonicalization

**Canonicalization must precede comparison.**

Decoding and normalization change the string being checked, so comparing first lets an encoded traversal through a prefix test.

→ Decode, normalize, resolve, then compare.

Stated by [Input Validation](../Input Validation.md).
