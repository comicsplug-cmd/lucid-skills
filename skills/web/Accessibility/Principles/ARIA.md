---
type: principle
---

# ARIA

**ARIA fills a gap; it does not add behaviour.**

A role changes what is announced but not what the element does, so a div with role="button" can be announced as a button while staying unreachable by keyboard.

→ Where the platform has no element, implement role, states, key map and focus management together.

Stated by [Accessibility](../Accessibility.md).
