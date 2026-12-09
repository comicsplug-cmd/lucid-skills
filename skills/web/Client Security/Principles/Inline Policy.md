---
type: principle
---

# Inline Policy

**A policy that permits inline script permits every inline script.**

A nonce distinguishes the one snippet you meant to allow; unsafe-inline removes the distinction for all sinks on the page at once.

→ Use a per-response nonce or a hash even when a legacy template makes it inconvenient.

Stated by [Client Security](../Client Security.md).
