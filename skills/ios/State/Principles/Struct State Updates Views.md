---
type: principle
---

# Struct State Updates Views

**When @State on a struct changes, SwiftUI updates the view automatically.**

Struct state carries its own observation; manual view refresh duplicates what the framework already does on change.

→ Hold view-local state in @State structs and let changes redraw the view.

Stated by [State](../State.md).
Sourced from [Hacking with Swift: Sharing SwiftUI State with @Observable](../Knowledge/Practitioner/hws-state-observable.md).
