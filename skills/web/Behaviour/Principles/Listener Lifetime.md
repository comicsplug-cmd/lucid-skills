---
type: principle
---

# Listener Lifetime

**A listener belongs to the lifetime of the node it serves.**

One attached in a render and never released leaves ten listeners after ten renders, and a click logs ten times.

→ Register with an AbortController signal and abort it on teardown.

Stated by [Behaviour](../Behaviour.md).
