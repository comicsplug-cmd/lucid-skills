---
type: principle
---

# References Stay Valid

**References must always be valid.**

A reference to dropped data is the classic memory bug; validity is not a hope the programmer maintains but a property the checker proves.

→ End borrows before the owner moves or drops; let the borrow's scope bound the access.

Stated by [Borrowing](../Borrowing.md).
Sourced from [The Rust Book: References and Borrowing](../Knowledge/Standards/rust-borrowing.md).
