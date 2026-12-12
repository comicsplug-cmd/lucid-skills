---
type: principle
---

# Stable Format on Stdout

**Machine-readable output goes to stdout in a stable, documented format.**

Scripts parse what the tool emits today; a format that drifts with decoration changes breaks callers silently.

→ Document the machine format as an interface and version it like one.

Stated by [Machine-Readable Output](../Machine-Readable Output.md).
Sourced from [CLI Guidelines (clig.dev)](../Knowledge/Practitioner/clig-guidelines.md).
