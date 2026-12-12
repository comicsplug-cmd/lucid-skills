---
type: principle
---

# Closed Cases

**A concept with a fixed set of cases gets a type with exactly those cases.**

A string standing for four cases admits a fifth that no code handles; the type with four variants makes the fifth unwritable.

→ Enumerate the cases in the type; let new cases fail compilation until handled.

Stated by [Types and Data Modeling](../Types and Data Modeling.md).
Sourced from [The Rust Book: Defining an Enum](../Knowledge/Practitioner/rust-enums.md).
