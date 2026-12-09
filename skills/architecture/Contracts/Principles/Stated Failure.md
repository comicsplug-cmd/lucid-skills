---
type: principle
---

# Stated Failure

**Unstated failure behaviour gets invented by every caller.**

If the contract omits timeouts and retry policy, each consumer guesses differently and the guesses multiply load on a failing provider.

→ Put timeout, retry and overload behaviour in the contract itself.

Stated by [Contracts](../Contracts.md).
