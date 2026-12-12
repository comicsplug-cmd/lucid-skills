---
type: principle
---

# One Mutable Reference

**At any given time there is one mutable reference or any number of immutable references.**

The rule outlaws the data race at compile time: writers exclude readers, readers exclude writers, by construction.

→ Choose the reference kind the access needs; never hold both kinds of one value at once.

Stated by [Borrowing](../Borrowing.md).
Sourced from [The Rust Book: References and Borrowing](../Knowledge/Standards/rust-borrowing.md).
