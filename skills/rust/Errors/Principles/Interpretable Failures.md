---
type: principle
---

# Interpretable Failures

**A function that fails for an interpretable reason returns that reason to its caller.**

The caller who can respond to a failure needs the failure as data; a panic denies it the chance to interpret anything.

→ Propagate failures as values with their reason intact; reserve panic for the unrecoverable.

Stated by [Errors](../Errors.md).
Sourced from [The Rust Book: Recoverable Errors with Result](../Knowledge/Standards/rust-result.md).
