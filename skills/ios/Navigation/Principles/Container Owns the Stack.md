---
type: principle
---

# Container Owns the Stack

**The navigation container owns the stack; links push and the back path returns.**

Hand-managed stacks duplicate the container's job and lose its back behaviour, animations and state restoration.

→ Let the container manage the stack; add destinations, do not rebuild the path.

Stated by [Navigation](../Navigation.md).
Sourced from [Hacking with Swift: The Complete Guide to NavigationView](../Knowledge/Practitioner/hws-navigationview.md).
