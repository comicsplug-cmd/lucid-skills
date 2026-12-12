---
type: principle
---

# Ownership Rules

**A value with more than one owner is a bug looking for a schedule.**

Unmanaged shared mutation is where state bugs live; stating the owner removes the schedule the bug waits for.

→ When a second owner appears, copy the value or transfer it; never share the write.

Stated by [State and Mutation](../State and Mutation.md).
Sourced from [The Rust Book: What Is Ownership](../Knowledge/Standards/rust-ownership.md).
