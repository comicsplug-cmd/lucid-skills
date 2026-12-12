---
type: principle
---

# Immutable by Default

**Variables are immutable by default; mutation is granted deliberately.**

Default immutability is a nudge toward the safety and easy concurrency Rust offers; every mut is a decision a reader can audit.

→ Grant mut where mutation earns its place; leave every other binding immutable.

Stated by [Ownership](../Ownership.md).
Sourced from [The Rust Book: Variables and Mutability](../Knowledge/Standards/rust-variables.md).
