---
type: principle
---

# Malformed

**A malformed body is an input the parser will receive.**

A 500 with a stack trace is an information leak as well as a robustness failure.

→ Feed every parser truncated, wrong-typed, and oversized input.

Stated by [Security Testing](../Security Testing.md).
