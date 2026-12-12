---
type: component
domain: rust
---

# Errors

## Principles (3)

- [Repairable Returns](Principles/Repairable Returns.md)
- [Interpretable Failures](Principles/Interpretable Failures.md)
- [Two Variants Handled](Principles/Two Variants Handled.md)

## Knowledge


### Standards

- [The Rust Book: Recoverable Errors with Result](Knowledge/Standards/rust-result.md)
- [The Rust Book: Defining an Enum](Knowledge/Standards/rust-enums.md)

## Where this bends

An unrecoverable failure bends return-the-value; panic stops the thread loudly, which is the correct answer exactly where no caller holds a repair.

→ [The Rust Book: Recoverable Errors with Result](Knowledge/Standards/rust-result.md)

