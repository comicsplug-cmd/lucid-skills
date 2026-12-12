---
type: principle
---

# Repairable Returns

**Most errors are not serious enough to require the program to stop entirely.**

A missing file is a reason to create it, not to terminate; stopping over repairable failures trades local repairs for total outages.

→ Return recoverable failures as Result values to the caller holding the repair.

Stated by [Errors](../Errors.md).
Sourced from [The Rust Book: Recoverable Errors with Result](../Knowledge/Standards/rust-result.md).
