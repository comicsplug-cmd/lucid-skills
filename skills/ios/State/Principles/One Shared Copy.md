---
type: principle
---

# One Shared Copy

**Shared state lives in one @Observable model, not in synced @State copies per view.**

Copies of shared state diverge at the first missed sync; one observable model is the single fact every view reads.

→ Share through one observable model; views read it, none of them own a copy.

Stated by [State](../State.md).
Sourced from [Hacking with Swift: Sharing SwiftUI State with @Observable](../Knowledge/Practitioner/hws-state-observable.md).
