---
type: component
domain: rust
---

# Borrowing

## Principles (3)

- [One Mutable Reference](Principles/One Mutable Reference.md)
- [References Stay Valid](Principles/References Stay Valid.md)
- [Borrow Before Clone](Principles/Borrow Before Clone.md)

## Knowledge


### Standards

- [The Rust Book: References and Borrowing](Knowledge/Standards/rust-borrowing.md)
- [The Rust Book: What Is Ownership](Knowledge/Standards/rust-ownership.md)

## Where this bends

Self-referential structures bend borrowed access; the ownership has to be redesigned (indices, arenas, owned trees with handles) rather than borrowed around.

→ [The Rust Book: References and Borrowing](Knowledge/Standards/rust-borrowing.md)

