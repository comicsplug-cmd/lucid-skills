---
type: principle
---

# Bounds Match Use

**Trait bounds specify that a generic type can be any type with certain behavior.**

A bound wider than the behaviour used admits types the function cannot handle as intended and hides the real requirement.

→ Bound generics by exactly the behaviour the function uses, nothing more.

Stated by [Traits and Generics](../Traits and Generics.md).
Sourced from [The Rust Book: Defining Shared Behavior with Traits](../Knowledge/Standards/rust-traits.md).
