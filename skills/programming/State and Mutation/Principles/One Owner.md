---
type: principle
---

# One Owner

**Each piece of state has exactly one owner at a time.**

Two owners write at different times and the value becomes whichever write landed last; readers cannot tell which copy is current.

→ Name the owner of every value; transfer ownership explicitly when it moves.

Stated by [State and Mutation](../State and Mutation.md).
Sourced from [The Rust Book: What Is Ownership](../Knowledge/Standards/rust-ownership.md).
