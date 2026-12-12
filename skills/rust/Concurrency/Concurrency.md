---
type: component
domain: rust
---

# Concurrency

## Principles (3)

- [Independent Parts](Principles/Independent Parts.md)
- [Immutability Enables Safety](Principles/Immutability Enables Safety.md)
- [Spawned Closures](Principles/Spawned Closures.md)

## Knowledge


### Standards

- [The Rust Book: Using Threads to Run Code Simultaneously](Knowledge/Standards/rust-threads.md)
- [The Rust Book: Variables and Mutability](Knowledge/Standards/rust-variables.md)

## Where this bends

Shared mutable state bends independent-parts; move the state behind a channel or a lock with a single owning thread, instead of sharing the mutation.

→ [The Rust Book: Using Threads to Run Code Simultaneously](Knowledge/Standards/rust-threads.md)

