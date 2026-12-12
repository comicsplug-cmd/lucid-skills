---
type: principle
---

# Two Variants Handled

**Result has two variants, Ok and Err, and the caller handles both.**

Handling only Ok is the unwrap habit in disguise: the Err case exists in the type whether the call site admits it or not.

→ Match both variants at every Result; unwrap only where failure is genuinely impossible here.

Stated by [Errors](../Errors.md).
Sourced from [The Rust Book: Recoverable Errors with Result](../Knowledge/Standards/rust-result.md).
