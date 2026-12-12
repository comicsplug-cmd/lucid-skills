---
type: principle
---

# Spawned Closures

**A new thread is created by passing a closure to thread::spawn.**

The spawn call is where a unit of independent work crosses into simultaneous execution; what it captures decides what it may touch.

→ Pass each thread a closure owning or borrowing exactly what its work needs.

Stated by [Concurrency](../Concurrency.md).
Sourced from [The Rust Book: Using Threads to Run Code Simultaneously](../Knowledge/Standards/rust-threads.md).
