---
type: principle
---

# Robustness

**Be conservative in what you send, liberal in what you accept.**

The robustness principle (Postel's law): be conservative in what you do, be liberal in what you accept from others — senders conform completely to specifications, receivers accept non-conforming messages where they safely can. Strict sending keeps the ecosystem parseable; liberal receiving keeps old peers working.

→ Emit strictly to spec, and parse tolerantly, ignoring unknown fields wherever ignoring them is safe.

Stated by [HTTP](../HTTP.md).
Sourced from [Wikipedia: Robustness Principle](../Knowledge/Practitioner/wikipedia-robustness-principle.md).
