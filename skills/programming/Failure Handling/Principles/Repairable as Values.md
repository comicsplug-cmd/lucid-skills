---
type: principle
---

# Repairable as Values

**A failure the caller can repair returns as a value to that caller.**

Stopping the program over a repairable failure trades a local repair for a total outage; returning it puts the decision with the caller holding the repair.

→ Return failure as a value where the caller holds the repair; stop where nobody does.

Stated by [Failure Handling](../Failure Handling.md).
Sourced from [The Rust Book: Recoverable Errors with Result](../Knowledge/Practitioner/rust-result.md).
