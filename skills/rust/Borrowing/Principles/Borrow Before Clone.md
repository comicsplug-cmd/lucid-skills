---
type: principle
---

# Borrow Before Clone

**Borrowing shares access without sharing ownership, and cloning shares neither cheaply.**

Cloning to satisfy the checker pays memory and time for what a reference states for free; the clone also forks the value's story.

→ Reach for a reference first; clone only where a second owner is the design.

Stated by [Borrowing](../Borrowing.md).
Sourced from [The Rust Book: References and Borrowing](../Knowledge/Standards/rust-borrowing.md).
