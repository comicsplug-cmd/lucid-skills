---
type: principle
---

# Lifetimes Ensure Validity

**Lifetimes ensure references stay valid as long as they are needed.**

The guarantee is constructive: references valid as long as needed, by the checker's proof rather than the programmer's vigilance.

→ Let lifetime parameters state the relationship; do not clone to silence a lifetime error.

Stated by [Lifetimes](../Lifetimes.md).
Sourced from [The Rust Book: Validating References with Lifetimes](../Knowledge/Standards/rust-lifetimes.md).
