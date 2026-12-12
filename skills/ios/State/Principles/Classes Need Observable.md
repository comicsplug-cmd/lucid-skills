---
type: principle
---

# Classes Need Observable

**A class used with @State must be marked @Observable for views to update.**

Classes do not carry the struct's automatic observation; without @Observable the view shows stale values while the class changes underneath.

→ Mark shared state classes @Observable, or keep their state in structs.

Stated by [State](../State.md).
Sourced from [Hacking with Swift: Sharing SwiftUI State with @Observable](../Knowledge/Practitioner/hws-state-observable.md).
