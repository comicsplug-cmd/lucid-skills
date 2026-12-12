---
type: principle
---

# Zero Is Success

**Exit code zero is the only success signal; every other code names a failure.**

Partial work reported as success poisons every automation downstream; the exit code is the one bit of output scripts always read.

→ Reserve zero for completed work; partial work exits non-zero under its documented code.

Stated by [Exit Codes](../Exit Codes.md).
Sourced from [CLI Guidelines (clig.dev)](../Knowledge/Practitioner/clig-guidelines.md).
