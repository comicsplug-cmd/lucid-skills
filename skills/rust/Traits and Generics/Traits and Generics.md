---
type: component
domain: rust
---

# Traits and Generics

## Principles (3)

- [Shared Behavior](Principles/Shared Behavior.md)
- [Bounds Match Use](Principles/Bounds Match Use.md)
- [Restricted Parameters](Principles/Restricted Parameters.md)

## Knowledge


### Standards

- [The Rust Book: Defining Shared Behavior with Traits](Knowledge/Standards/rust-traits.md)
- [The Rust Book: Generic Data Types](Knowledge/Standards/rust-generics.md)

## Where this bends

A behaviour only one type will ever need bends trait extraction; a concrete method on the type is the honest shape until a second implementor appears.

→ [The Rust Book: Defining Shared Behavior with Traits](Knowledge/Standards/rust-traits.md)

