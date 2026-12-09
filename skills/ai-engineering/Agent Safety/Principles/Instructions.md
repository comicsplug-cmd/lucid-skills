---
type: principle
---

# Instructions

**Instructions in data are instructions to the model.**

Retrieved text and tool results join the same token stream as the system prompt, and the model has no channel tag that makes one authoritative.

→ Keep the instruction channel separate where the API offers one and treat fetched text as attacker-controlled.

Stated by [Agent Safety](../Agent Safety.md).
