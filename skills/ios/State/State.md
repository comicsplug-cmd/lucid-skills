---
type: component
domain: ios
---

# State

## Principles (3)

- [Struct State Updates Views](Principles/Struct State Updates Views.md)
- [Classes Need Observable](Principles/Classes Need Observable.md)
- [One Shared Copy](Principles/One Shared Copy.md)

## Knowledge


- [Apple: SwiftUI State](Knowledge/Standards/apple-swiftui-state.md)

### Practitioner

- [Hacking with Swift: Sharing SwiftUI State with @Observable](Knowledge/Practitioner/hws-state-observable.md)

## Where this bends

State shared by many views bends local @State; it belongs in a shared @Observable model, with views reading the one copy instead of holding synced copies.

→ [Hacking with Swift: Sharing SwiftUI State with @Observable](Knowledge/Practitioner/hws-state-observable.md)

