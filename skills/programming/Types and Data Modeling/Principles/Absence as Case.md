---
type: principle
---

# Absence as Case

**Absence of a value is one case of its type, handled like every case.**

Absence smuggled beside the type — null, a sentinel, an empty value — is missed by every reader who trusts the type.

→ Encode absence in the type and handle it in the same switch as the present cases.

Stated by [Types and Data Modeling](../Types and Data Modeling.md).
Sourced from [The Rust Book: Defining an Enum](../Knowledge/Practitioner/rust-enums.md).
