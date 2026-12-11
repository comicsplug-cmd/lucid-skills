---
type: principle
priority: consult
---

# Default

**The default answer is the average answer, and the average answer is not shipped.**

The first answer that comes to mind is the average of everything already made in this craft, and it feels right because it is familiar. Name that default in one line before acting. Then name its well-known opposite: that is the second answer, and it is a default too. Refuse both unless the case truly asks for one, and move instead to a third answer that comes from a fact of this case — its project, audience, constraints or odd details. A choice that could only belong here is the goal; a choice that could belong anywhere is the default wearing new clothes. Do not swap one cliche for its opposite, and do not treat the escape as a habit: if the move you are making is the move you made last time, it is a default now. This loop governs only choices left open. Where no choice is open, or the user asked for the plain standard version, it passes silently. In this domain the loop is consulted at judgement points, above the floors named in the table below. The principles are divided between floors, which are never traded away, and guidance, which describes the standard treatment. Where a choice is genuinely open, name the default in one line, check it against the facts of this case, and move only where a case reason says to; concluding that the standard choice is right is a valid outcome when the reason is this case's, stated in one sentence.

## The default here

| Component | The default | The floor |
|---|---|---|
| [Android Accessibility](Android Accessibility/Android Accessibility.md) | The standard treatment (Idea: One idea earns one focus stop.) — until the bend: The content is a custom canvas — TalkBack sees one node, and the whole semantics tree has to be built by hand. | The component's floors; its bend states where the standard gives |
| [Android Testing](Android Testing/Android Testing.md) | The standard treatment (Coverage: Coverage counted twice is coverage lost once.) — until the bend: The defect is in the platform version — no JVM test can see it, and only the device matrix surfaces it. | The component's floors; its bend states where the standard gives |
| [App Security](App Security/App Security.md) | The standard treatment (Compromised: A compromised device is evidence, not an authorization decision.) — until the bend: The device is controlled by the attacker — pinning and obfuscation raise the cost, and the client stays untrusted. | The component's floors; its bend states where the standard gives |
| [App Size](App Size/App Size.md) | The standard treatment (Download: The download is not the APK on disk.) — until the bend: The growth is in native libraries — R8 and resource shrinking do nothing for a 40MB .so. | The component's floors; its bend states where the standard gives |
| [Background](Background/Background.md) | The standard treatment (Constraint: A constraint is a promise about conditions, a sleep is a guess.) — until the bend: The work must start now — WorkManager defers, and the constraint you set becomes the delay you get. | The component's floors; its bend states where the standard gives |
| [Lifecycle](Lifecycle/Lifecycle.md) | The standard treatment (Proven: State that survives rotation is not proven to survive the night.) — until the bend: The state is large — saved state is a Bundle with a transaction limit, and a 2MB list crashes on restore. | The component's floors; its bend states where the standard gives |
| [Nav Graph](Nav Graph/Nav Graph.md) | The standard treatment (Arguments: Arguments parsed in more than one place are one contract with several readers.) — until the bend: The app is dead and a notification opens a detail screen — the graph builds a stack the user never navigated. | The component's floors; its bend states where the standard gives |
| [Networking](Networking/Networking.md) | The standard treatment (Client: A client instance owns the connection pool.) — until the bend: The response is large and the connection is metered — the cache you enabled is on the wrong side of the bill. | The component's floors; its bend states where the standard gives |
| [Notifications](Notifications/Notifications.md) | The standard treatment (Channel: A channel is a user-owned switch.) — until the bend: The user muted the channel — the app cannot re-enable it, and the feature stops silently. | The component's floors; its bend states where the standard gives |
| [Permissions](Permissions/Permissions.md) | The standard treatment (Denials: The three denials are different situations.) — until the bend: The grant is revoked in Settings after first launch — the app keeps the state it cached and fails on the next use. | The component's floors; its bend states where the standard gives |
| [Persistence](Persistence/Persistence.md) | The standard treatment (Destructive: A destructive fallback converts a loud failure into a silent loss.) — until the bend: The user skips three versions — Room runs every migration in order, and one destructive step loses the data. | The component's floors; its bend states where the standard gives |
| [Platform](Platform/Platform.md) | The standard treatment (Behind: A change behind an unset flag never fires.) — until the bend: The behaviour change sits behind a flag you never set — the target SDK moves and the behaviour does not. | The component's floors; its bend states where the standard gives |
| [Recomposition](Recomposition/Recomposition.md) | The standard treatment (During: A value read during composition invalidates composition.) — until the bend: The composable is stable but its lambda is not — the lambda captures a changing value and recomposition returns. | The component's floors; its bend states where the standard gives |
| [State](State/State.md) | The standard treatment (Composable: A composable that fetches its own data cannot be rendered from a fixed input.) — until the bend: Two screens own the same fact — hoisting to the lowest common ancestor puts it in the Activity, which is a global. | The component's floors; its bend states where the standard gives |

→ Consult this principle at every judgement point in this domain: name the default, check it against the floors below and the facts of this case, and keep or move from it for a stated case reason.

Stated by [Android](SKILL.md).
