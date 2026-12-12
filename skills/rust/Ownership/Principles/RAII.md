---
type: principle
---

# RAII

**Cleanup is acquired with the value and runs automatically when it goes out of scope.**

The Drop trait lets you customize what happens when a value is about to go out of scope: code to release resources like files or network connections runs whenever a value goes out of scope, and the compiler inserts it automatically — cleanup is a property of the type, not a discipline the caller must remember.

→ Implement Drop for every type that owns files, locks, sockets, or buffers; never make callers remember to release.

Stated by [Ownership](../Ownership.md).
Sourced from [The Rust Book: Running Code on Cleanup with the Drop Trait](../Knowledge/Standards/rust-drop.md).
