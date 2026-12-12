---
type: principle
---

# Containers Compose

**Views compose inside navigation containers, with links pushing destination views.**

A destination declared at the tap point keeps the navigation graph visible in code; wiring transitions elsewhere hides the graph in callbacks.

→ Declare each destination at its link, inside the container that owns the stack.

Stated by [SwiftUI Views](../SwiftUI Views.md).
Sourced from [Hacking with Swift: The Complete Guide to NavigationView](../Knowledge/Practitioner/hws-navigationview.md).
