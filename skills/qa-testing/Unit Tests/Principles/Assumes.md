---
type: principle
---

# Assumes

**One assertion per test assumes the requirement is one fact.**

A stateful component's requirement is an order — create, then close, then read — and splitting removes the only thing that could fail.

→ Keep the sequence in one test when the order is the behaviour.

Stated by [Unit Tests](../Unit Tests.md).
