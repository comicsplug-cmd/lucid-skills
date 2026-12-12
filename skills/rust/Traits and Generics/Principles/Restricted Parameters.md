---
type: principle
---

# Restricted Parameters

**Generic parameters restricted to implementing types compile only where the behaviour exists.**

Restricting T to PartialOrd makes comparisons compile for i32 and char and fail for types without ordering — the bound is the contract.

→ Restrict generic parameters to the traits the code actually exercises.

Stated by [Traits and Generics](../Traits and Generics.md).
Sourced from [The Rust Book: Generic Data Types](../Knowledge/Standards/rust-generics.md).
