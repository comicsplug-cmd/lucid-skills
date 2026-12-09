---
id: nav-graph
component: navigation
domain: android
summary: Put every destination in one graph, type the arguments, and let deep links resolve to the same entry point as a tap.
load_when: Adding a screen or a deep link — "the back stack is wrong after the notification opens a detail page".
bends_when: the app is dead and a notification opens a detail screen — the graph builds a stack the user never navigated
sources: [android-navigation, lifecycle, manuel-vivo, android-weekly]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**A destination is identified by a route, not by the path taken to it.** A deep link and a tap must
resolve to the same screen with the same arguments. → Declare the deep link on the destination and let
the graph own the entry point.

**The back stack is data, not a side effect.** A destination reached by a notification has no history,
so Back exits instead of returning to the parent. → Synthesize the stack the user would have walked and
pop to it explicitly.

**Arguments parsed in more than one place are one contract with several readers.** A string passed
through three screens is validated three times or not at all. → Type arguments at the graph boundary
and read them once at the destination.

**A result scoped to a screen must survive the screen's death.** A companion object lives in the
process, which may be gone when the result is read. → Store results in a saved-state handle owned by
the graph.

**A start destination that depends on login is a stack you cannot predict.** The same link lands on
different histories depending on when it is opened. → Keep the start destination stable and express
login as a route within the graph.

## What good looks like

A deep link lands on the same screen, with the same back stack, as navigating there by hand. Arguments are typed and validated at the graph boundary. A result comes back through a saved-state handle rather than a global.

## How to

1. One nav graph per top-level flow, composed from feature graphs. A single 40-destination graph becomes a merge conflict on every feature.
2. Type arguments in the graph (`argType="uuid"`, `argType="integer"`) and read them from the bundle once, at the destination. A stringly-typed argument fails at runtime in a screen nobody tested.
3. Declare deep links on the destination, with `autoVerify` for App Links. The system then resolves the URI to that destination and synthesises the back stack.
4. Use `NavBackStackEntry.savedStateHandle` for results between destinations. A shared ViewModel scoped to the activity keeps the value alive after the flow ends.
5. Pop explicitly: `popUpTo(startDestination) { inclusive = false }` for a completed flow, so Back does not return to a checkout the user already paid.
6. Test the deep link path directly — `adb shell am start -a android.intent.action.VIEW -d "app://detail/42"` — because that path skips every screen the developer normally walks through.
7. Keep the start destination stable across app launches; a start destination that depends on login state makes the back stack non-deterministic.

## Worked example

```xml
<destination android:id="@+id/detail">
  <argument android:name="id" app:argType="string" />
  <deepLink app:uri="https://example.com/item/{id}" />
</destination>
```

The same `{id}` fills the argument whether the user tapped a row or followed a link from an email.

## Variations

- **Nested graphs** scope a flow and let you pop the whole flow at once; the nesting also decides where `popUpTo` stops.
- **Compose Navigation** moves the same model into code — `composable("detail/{id}")` with typed arguments — but the back-stack rules are unchanged.
- **Bottom navigation** needs `saveState`/`restoreState` per tab, or switching tabs resets each one's stack.
- **Multiple activities** are still correct for separate tasks (a share target, a widget entry); the graph then owns only the in-activity flow.

## Where this bends

Assumes the user navigated here. A notification opens a detail screen in a dead app, and the graph builds a stack nobody walked. `android-navigation`

## Signals you got it wrong

- Deep linking straight into a detail screen with an empty back stack, so Back exits the app.
- Arguments passed as one JSON string and parsed in three places.
- `popUpTo` missing on the post-payment screen, so Back returns to payment.
- A result stored in a companion object and read after process death.
- A notification that opens the app's launcher activity instead of the item it names.
