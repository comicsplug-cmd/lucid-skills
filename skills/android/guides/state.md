---
id: state
component: state
domain: android
summary: One owner for state, hoisted to the lowest common ancestor, and the UI renders it.
load_when: Deciding where state lives, or a screen's state is spread across layers — "the screen resets when I rotate my phone".
bends_when: two screens own the same fact — hoisting to the lowest common ancestor puts it in the Activity, which is a global
sources: [compose-state, skydoves, zachklipp]
verified: 2026-12-07
recheck_by: 2027-12-07
---

## Principles

**A value with two owners will disagree with itself.** Two screens holding the same fact leave one
lagging the other, and hoisting to their common ancestor can land in the Activity — a process-wide
global. → Give the fact one writer in a scope that outlives configuration but not the app.

**The lowest common ancestor is the only place one value can serve every reader.** Hoist higher and
uninterested layers must thread it; hoist lower and siblings keep copies. → Hoist to the lowest point
covering all readers, and no further.

**Immutable state makes a frame a single coherent value.** A `val` data class replaced wholesale gives
every frame one snapshot; state shared by reference makes the result depend on mutation order. → Replace
the state object on change rather than mutating it in place.

**A composable that fetches its own data cannot be rendered from a fixed input.** A repository call or
`Context` inside the composable hides an input, so it cannot be previewed or tested in isolation. → Pass
state down and events up, and let the composable render whatever it is given.

**Separate flows produce half-updated frames.** Several StateFlows let a screen observe one change before
the other, showing content from one and error from another. → Expose one `StateFlow<UiState>` with a
sealed state, so impossible combinations cannot be represented.

## What good looks like

A screen's state has one owner, the composables that display it take it as a parameter, and events go
up as lambdas. Any composable renders in isolation from a fixed state, which is what makes it
previewable and testable.

## How to

1. **Hoist to the lowest common ancestor** of everything that reads the state. Higher than needed and
   you thread parameters through layers that do not care; lower and siblings keep copies.
2. **Keep the state immutable.** A `data class` with `val` fields, replaced wholesale on change.
   Mutable state shared by reference makes recomposition depend on mutation order.
3. **Pass state down, events up.** `fun Screen(state: UiState, onEvent: (Event) -> Unit)`. The
   composable never calls the repository and never mutates the state it was given.
4. **Put the owner in a ViewModel** when it must survive configuration changes, and expose it as a
   single `StateFlow<UiState>` rather than several flows — several means several frames of half-updated
   UI.
5. **Model the impossible.** A sealed interface for loading, content and error makes "content and error
   at once" unrepresentable — removing a whole class of bug rather than a case.
6. **Hoist only what is read elsewhere.** Animation and scroll offsets belong to the composable;
   hoisting everything produces a ViewModel that knows about pixels.

## Worked example

```kotlin
sealed interface OrdersUiState {
    data object Loading : OrdersUiState
    data class Content(val orders: List<Order>, val refreshing: Boolean) : OrdersUiState
    data class Failed(val message: String, val retryable: Boolean) : OrdersUiState
}

@Composable
fun OrdersScreen(state: OrdersUiState, onRetry: () -> Unit, onOpen: (OrderId) -> Unit) {
    when (state) {
        Loading -> Spinner()
        is Content -> OrdersList(state.orders, state.refreshing, onOpen)
        is Failed -> ErrorPane(state.message, state.retryable, onRetry)
    }
}
```

`OrdersScreen` is a pure function of `state`. Every branch is a preview, and the error path does not
need a network stub to look at.

## Variations

- **Compose Multiplatform** — the same hoisting rules apply; the ViewModel is shared and only the
  platform entry point differs.
- **Legacy Views** — the equivalent is a `ViewModel` exposing `LiveData` or `StateFlow`, with the
  Fragment observing rather than holding. The ownership rule is the same, the mechanism is not.
- **Forms** — keep per-field state local while typing and commit on submit or debounce. Hoisting
  every keystroke recomposes the whole screen per character.

## Where this bends

Assumes one screen owns the fact. Where two do, hoisting puts it in the Activity — a global. `compose-state`

## Signals you got it wrong

- Two sources of truth for one value, and a bug where one lags the other.
- A composable that takes a repository or `Context` to fetch its own data.
- A preview needing a fake network.
- State that resets on navigate-away-and-back, with no stated reason.
