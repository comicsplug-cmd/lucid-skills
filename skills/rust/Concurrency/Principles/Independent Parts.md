---
type: principle
---

# Independent Parts

**Within a program, independent parts that run simultaneously are threads.**

Threads are the features that run independent parts simultaneously under operating-system management; independence is the design question to settle first.

→ Split work into independent parts before spawning threads; dependent parts belong in one thread.

Stated by [Concurrency](../Concurrency.md).
Sourced from [The Rust Book: Using Threads to Run Code Simultaneously](../Knowledge/Standards/rust-threads.md).
