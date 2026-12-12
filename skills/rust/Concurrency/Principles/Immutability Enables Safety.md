---
type: principle
---

# Immutability Enables Safety

**Immutability by default makes concurrent access safe by construction.**

Default immutability is a nudge toward the safety and easy concurrency Rust offers; shared immutable data needs no guard at all.

→ Prefer immutable shared data across threads; grant mutability only inside the owning thread.

Stated by [Concurrency](../Concurrency.md).
Sourced from [The Rust Book: Variables and Mutability](../Knowledge/Standards/rust-variables.md).
