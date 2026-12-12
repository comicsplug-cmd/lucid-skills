---
type: principle
---

# One Variant

**An enum value can only be one of its variants at a time.**

A version four or a version six address, not both: the enum makes the exclusive case structural instead of a flag pair that can disagree.

→ Model exclusive cases as variants of one enum, never as parallel booleans.

Stated by [Enums and Matching](../Enums and Matching.md).
Sourced from [The Rust Book: Defining an Enum](../Knowledge/Standards/rust-enums.md).
