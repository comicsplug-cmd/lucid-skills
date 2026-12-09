---
type: principle
---

# Local Counter

**A counter in a process is a limit multiplied by the instance count.**

Each instance sees only its own traffic, so ten instances allow ten times the configured rate.

→ Keep the counter in shared state with an atomic increment.

Stated by [Rate Limiting](../Rate Limiting.md).
