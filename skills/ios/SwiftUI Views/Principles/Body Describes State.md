---
type: principle
---

# Body Describes State

**A SwiftUI view's body describes the interface for the current state.**

Views updated imperatively drift from the state they display; a descriptive body re-renders from state and cannot go stale.

→ Change state and let the body redraw; never poke views into agreement by hand.

Stated by [SwiftUI Views](../SwiftUI Views.md).
Sourced from [Hacking with Swift: Sharing SwiftUI State with @Observable](../Knowledge/Practitioner/hws-state-observable.md).
