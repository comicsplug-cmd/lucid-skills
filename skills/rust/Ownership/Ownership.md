---
type: component
domain: rust
---

# Ownership

## Principles (4)

- [One Owner](Principles/One Owner.md)
- [Immutable by Default](Principles/Immutable by Default.md)
- [Shadowing Transforms](Principles/Shadowing Transforms.md)

- [RAII](Principles/RAII.md)

## Knowledge


### Standards

- [The Rust Book: What Is Ownership](Knowledge/Standards/rust-ownership.md)
- [The Rust Book: Variables and Mutability](Knowledge/Standards/rust-variables.md)

- [The Rust Book: Running Code on Cleanup with the Drop Trait](Knowledge/Standards/rust-drop.md)

## Where this bends

A value genuinely shared across threads bends one-owner; the ownership moves into a synchronised container (a mutex, a channel), and the single owner becomes the container.

→ [The Rust Book: What Is Ownership](Knowledge/Standards/rust-ownership.md)

