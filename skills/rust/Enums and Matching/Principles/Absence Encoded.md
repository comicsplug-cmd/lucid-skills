---
type: principle
---

# Absence Encoded

**Option encodes something-or-nothing as a type-level case, not a sentinel.**

Nothing is a case the type states; a sentinel value is a case the type hides and every reader must rediscover.

→ Return Option for absence and handle nothing in the same match as something.

Stated by [Enums and Matching](../Enums and Matching.md).
Sourced from [The Rust Book: Defining an Enum](../Knowledge/Standards/rust-enums.md).
