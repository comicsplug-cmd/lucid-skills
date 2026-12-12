---
type: principle
---

# One Owner

**Each value in Rust has exactly one owner at a time.**

Values moved between owners leave the previous owner unable to use them; the compiler enforces the single story of who holds the value now.

→ Name the owner of each value; when it moves, the old name stops working by design.

Stated by [Ownership](../Ownership.md).
Sourced from [The Rust Book: What Is Ownership](../Knowledge/Standards/rust-ownership.md).
