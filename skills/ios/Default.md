---
type: principle
priority: consult
---

# Default

**The average iOS app is UIKit habits carried into SwiftUI, fighting the declarative framework instead of describing the interface.**

The first SwiftUI app that comes to mind is written as if it were UIKit: views updated by hand, state pushed around imperatively, navigation wired view to view, and the framework's data flow fought at every step. Name that default in one line before writing. Then name its well-known opposite — the maximally declarative shell, every screen a computed expression with logic buried in view bodies — and refuse both unless the case truly asks for one. The opposite is a default too: it could belong to any app, and it fails the same way. Move instead to a third answer from a fact of this case: what changes, how often, and who owns the state that changes it. In this domain the loop is a `consult`: it binds where a choice is genuinely open, and where the platform's standard pattern fits it passes silently. An app whose views read as descriptions of its state is the goal; an app fought into the framework is the default wearing new clothes. Before showing the work, ask: could this be the answer to a different app? Is this UIKit again with SwiftUI syntax? Can I say why it fits here in one sentence? If the third answer is no, move it.

## The default here

| Component | The default | The floor |
|---|---|---|
| [Swift](Swift/Swift.md) | UIKit-era habits in Swift syntax, mutability everywhere | Language for logic, toolkit for interfaces; let by default
| [SwiftUI Views](SwiftUI Views/SwiftUI Views.md) | Views as controllers, imperative updates | Body describes the interface for current state
| [State](State/State.md) | Copies of state passed and resynced by hand | @State for structs; @Observable for shared classes
| [Navigation](Navigation/Navigation.md) | Manual stack wiring per transition | Links declare destinations inside a navigation container
| [Lists](Lists/Lists.md) | Slow lists optimised by guesswork | Profiled with Time Profiler, then fixed where measured
| [Persistence](Persistence/Persistence.md) | UserDefaults for everything, models by hand | @Model objects in SwiftData permanent storage
| [API Design](API Design/API Design.md) | Names clear in declaration, cryptic at the call site | Clarity at the point of use

→ Follow this principle first in every component of this domain: name the default in one line, refuse it and its well-known opposite, and move toward a fact of this case, with a one-sentence reason for every consequential choice.

Stated by [iOS](SKILL.md).
