---
type: component
domain: programming
---

# State and Mutation

## Principles (4)

- [One Owner](Principles/One Owner.md)
- [Single Storage](Principles/Single Storage.md)
- [Flat State](Principles/Flat State.md)
- [Ownership Rules](Principles/Ownership Rules.md)

## Knowledge


### Standards

- [The Rust Book: What Is Ownership](Knowledge/Standards/rust-ownership.md)

### Practitioner

- [React Docs: Choosing the State Structure](Knowledge/Practitioner/react-state-structure.md)

## Where this bends

State that must change in lockstep in two places bends the one-owner rule; keep both copies, derive one from the other on every write, and treat resync as part of the write.

→ [React Docs: Choosing the State Structure](Knowledge/Practitioner/react-state-structure.md)

