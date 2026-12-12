---
type: component
domain: programming
---

# Failure Handling

## Principles (4)

- [Specific Handling](Principles/Specific Handling.md)
- [Repairable as Values](Principles/Repairable as Values.md)
- [Nothing Swallowed](Principles/Nothing Swallowed.md)
- [Cleanup Guaranteed](Principles/Cleanup Guaranteed.md)

## Knowledge


### Standards

- [Python Tutorial: Errors and Exceptions](Knowledge/Standards/python-exceptions.md)

### Practitioner

- [The Rust Book: Recoverable Errors with Result](Knowledge/Practitioner/rust-result.md)

## Where this bends

A failure at a boundary whose caller cannot act bends the repairable-value rule; stop there, log with context, and let the process end loudly instead of returning a value nobody can use.

→ [The Rust Book: Recoverable Errors with Result](Knowledge/Practitioner/rust-result.md)

