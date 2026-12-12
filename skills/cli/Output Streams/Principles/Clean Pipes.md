---
type: principle
---

# Clean Pipes

**Output for a pipe carries no decoration, prompts or progress noise.**

A downstream program receives the bytes as-is; decoration meant for eyes becomes parse failures in machines.

→ Detect non-terminal stdout and emit clean output there; decorate only for terminals.

Stated by [Output Streams](../Output Streams.md).
Sourced from [CLI Guidelines (clig.dev)](../Knowledge/Practitioner/clig-guidelines.md).
