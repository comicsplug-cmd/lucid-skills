---
type: principle
---

# Signals Predictable

**Interruption by signal exits with behaviour callers can predict.**

Signals are how schedulers and users stop tools; unpredictable exits on signal break cleanup, logging and retry logic around them.

→ Handle termination signals so state is left consistent and the exit is attributable.

Stated by [Exit Codes](../Exit Codes.md).
Sourced from [CLI Guidelines (clig.dev)](../Knowledge/Practitioner/clig-guidelines.md).
