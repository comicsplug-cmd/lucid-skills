---
type: principle
---

# Messaging to Stderr

**Log messages and errors go to stderr, never stdout.**

Messaging on stdout mixes with data and corrupts every pipe it passes through; stderr keeps the data stream parseable.

→ Route logs, progress and errors to stderr; keep stdout for the result alone.

Stated by [Output Streams](../Output Streams.md).
Sourced from [CLI Guidelines (clig.dev)](../Knowledge/Practitioner/clig-guidelines.md).
