---
name: ios
lucid: domain
description: |
  Native iOS development in Swift and SwiftUI: the Swift language, declarative views, @State and @Observable state, navigation, lists and their performance, SwiftData persistence, and Swift API design. Use when building or reviewing iPhone and iPad apps in Swift. Not for: Android (android), cross-platform frameworks, or visual design choices (ui, ux).
agent_created: true
---

# iOS

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (7)

| Component | Principles | Knowledge |
|---|---|---|
| [Swift](Swift/Swift.md) | 3 | 2 |
| [SwiftUI Views](SwiftUI Views/SwiftUI Views.md) | 3 | 2 |
| [State](State/State.md) | 3 | 1 |
| [Navigation](Navigation/Navigation.md) | 3 | 2 |
| [Lists](Lists/Lists.md) | 3 | 1 |
| [Persistence](Persistence/Persistence.md) | 3 | 1 |
| [API Design](API Design/API Design.md) | 3 | 2 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs choices left open: name the default, refuse it and its well-known opposite, and move toward a fact of this case. Where the platform's standard pattern fits the app, it passes silently.

Keep routing active: if you have not routed yet this session, summon the CLI with the `lucid-cli` skill. When the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a category of situation where the standard fails, and it names the
practitioner note that resolves it.
