---
type: principle
---

# Severity

**Severity is a property of the advisory, risk is a property of the path.**

A high-severity flaw in an uncalled function does not reach the request; a medium one in the hot path does.

→ Triage by whether the vulnerable function is called with attacker-controlled input.

Stated by [Dependency Risk](../Dependency Risk.md).
