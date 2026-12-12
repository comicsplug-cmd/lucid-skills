---
type: component
domain: ios
---

# SwiftUI Views

## Principles (4)

- [Body Describes State](Principles/Body Describes State.md)
- [Containers Compose](Principles/Containers Compose.md)
- [Interactivity Signalled](Principles/Interactivity Signalled.md)

- [Dynamic Type](Principles/Dynamic Type.md)

## Knowledge


- [Apple: Human Interface Guidelines — Accessibility](Knowledge/Standards/apple-hig-accessibility.md)

### Practitioner

- [Hacking with Swift: Sharing SwiftUI State with @Observable](Knowledge/Practitioner/hws-state-observable.md)
- [Hacking with Swift: The Complete Guide to NavigationView](Knowledge/Practitioner/hws-navigationview.md)

## Where this bends

A view with heavy computation in its body bends describe-don't-compute; move the computation into the model it reads, so the body stays a description.

→ [Hacking with Swift: Sharing SwiftUI State with @Observable](Knowledge/Practitioner/hws-state-observable.md)

