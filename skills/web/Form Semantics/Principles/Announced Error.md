---
type: principle
---

# Announced Error

**An error in the DOM is the only error a screen reader can hear.**

Red text added visually, or a message left in placeholder, leaves the field unnamed or the failure unreported.

→ Tie the message with aria-describedby, set aria-invalid, and announce async errors in a live region.

Stated by [Form Semantics](../Form Semantics.md).
