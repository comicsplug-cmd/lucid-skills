---
type: principle
---

# Exhaustive Matching

**Matching on an enum covers every variant, and the compiler proves the coverage.**

A missing case falls through silently in flag-based code; in enum matching the compiler rejects the match until every variant is handled.

→ Match exhaustively and let a new variant break every match site until it is handled.

Stated by [Enums and Matching](../Enums and Matching.md).
Sourced from [The Rust Book: Recoverable Errors with Result](../Knowledge/Standards/rust-result.md).
