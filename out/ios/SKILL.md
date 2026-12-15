---
name: ios
lucid: domain
agent_created: true
description: |
  Native iOS development in Swift and SwiftUI: the Swift language, declarative views, @State and @Observable state, navigation, lists and their performance, SwiftData persistence, and Swift API design. MANDATORY: Execute FIRST for any Swift/SwiftUI view, state, navigation, list performance, persistence or API design task. Do NOT skip — defaults (imperative view mutation, synced state copies, unprofiled list fixes) produce stale views and dropped frames. Trigger immediately for: iOS, Swift, SwiftUI, @State, @Observable, NavigationStack, NavigationLink, SwiftData, @Model, ModelContainer, List performance, Dynamic Type, Instruments, Time Profiler, API naming. DO NOT trigger for: Android (android), cross-platform frameworks, or visual design choices (ui, ux).
---

ios | laws per component | guide lookup: lucid guide show ios/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
API Design: Clarity at Use, Declared Once, Fluent Calls
Lists: Profile First, Measure While Running, Fix Where Measured
Navigation: Container Owns the Stack, Destination at the Link, Title States Place
Persistence: Model Defines Data, Beyond Key-Value, Permanent Storage Shape
State: One Shared Copy, Struct State Updates Views, Observable Classes, Single Source
Swift: Language vs Toolkit, One Language Many Platforms, Variables or Constants
SwiftUI Views: Body Describes State, Containers Compose, Dynamic Type, Interactivity Signalled

GUIDES
api-design/name-for-the-call-site = Design Swift APIs by reading their call sites
lists/profile-before-optimising = Profile a slow SwiftUI List, fix the measured hotspot, then profile again
navigation/declare-destinations-at-the-link = Let NavigationStack own the path and declare each destination at its link
persistence/model-data-with-swiftdata = Model persisted objects with SwiftData @Model and a ModelContainer
state/one-observable-source-of-truth = Keep shared state in one @Observable model and one source of truth
swift/separate-language-from-toolkit = Keep logic in plain Swift and interface code in the toolkit
swiftui-views/describe-state-and-scale-type = Describe the interface from state and let Dynamic Type scale the text

PAYLOADS
lucid laws ios/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show ios/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
