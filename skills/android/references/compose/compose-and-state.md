# Compose and State

## The screen contract

```kotlin
data class SettingsUiState(
    val loading: Boolean = true,
    val displayName: String = "",
    val emailError: String? = null,
    val saveState: SaveState = SaveState.Idle,
) {
    sealed interface SaveState {
        data object Idle : SaveState
        data object Saving : SaveState
        data object Saved : SaveState
        data class Failed(val message: String) : SaveState
    }
}

sealed interface SettingsEvent {
    data class DisplayNameChanged(val value: String) : SettingsEvent
    data object Save : SettingsEvent
}

class SettingsViewModel(private val repo: SettingsRepository) : ViewModel() {
    private val _state = MutableStateFlow(SettingsUiState())
    val state: StateFlow<SettingsUiState> = _state.asStateFlow()

    fun onEvent(event: SettingsEvent) = when (event) {
        is SettingsEvent.DisplayNameChanged ->
            _state.update { it.copy(displayName = event.value) }
        SettingsEvent.Save -> save()
    }
}
```

Why this shape:

- **One state object.** Parallel `MutableStateFlow`s drift out of sync and produce impossible
  combinations on screen.
- **Events, not setters.** The UI says what happened; the ViewModel decides what it means.
- **A sealed save state.** `loading: Boolean` plus `error: String?` allows "loading and failed",
  which is not a real state.

## State hoisting

| Composable | Takes | Purpose |
|---|---|---|
| Stateless | data + `(Event) -> Unit` | Testable, previewable, reusable |
| Stateful wrapper | `viewModel` | The single connection point |

Hoist to the **lowest common ancestor** of everything that reads the state. Hoisting to the screen
root makes every keystroke recompose the whole screen; hoisting too low duplicates state.

```kotlin
@Composable
fun SettingsScreen(vm: SettingsViewModel = viewModel()) {
    val state by vm.state.collectAsStateWithLifecycle()
    SettingsContent(state, vm::onEvent)          // stateless
}

@Composable
fun SettingsContent(state: SettingsUiState, onEvent: (SettingsEvent) -> Unit) { /* ... */ }
```

## Recomposition

A composable recomposes when a parameter changes by `equals`. Two consequences:

1. **Unstable parameter types recompose every time.** `List<T>` is unstable because the interface
   could be backed by a mutable implementation. Use `kotlinx.collections.immutable.ImmutableList`, or
   annotate the holder `@Immutable` when it truly is.
2. **Lambdas capture.** A lambda allocated per recomposition with a changing capture is unstable; pass
   a method reference (`vm::onEvent`) or a remembered lambda.

Rules:

- **`remember` for expensive derived values**, keyed on their inputs.
- **`derivedStateOf` for values derived from frequently-changing state** that only sometimes needs to
  trigger recomposition (e.g. "scroll position > 0").
- **`key` in lazy lists** so item state follows the item, not the index.
- **Never mutate state inside composition.** That is what `LaunchedEffect` and event callbacks are
  for.

## Side effects

| API | Use |
|---|---|
| `LaunchedEffect(key)` | Suspend work tied to a key; cancels and restarts when the key changes |
| `DisposableEffect(key)` | Register/unregister a listener; the `onDispose` block is mandatory |
| `SideEffect` | Publish state to a non-Compose system on every successful composition |
| `rememberCoroutineScope()` | Launch from a callback (e.g. click), scoped to the composition |

## Previews

Every screen gets previews for: loading, empty, populated, error, and the longest realistic content.
A preview that needs a ViewModel is a preview that will rot. This is the practical reason the
stateless-first rule exists.

## Accessibility in Compose

- `Modifier.semantics { contentDescription = ... }` on icons without a text label.
- `Modifier.clearAndSetSemantics {}` on decorative wrappers so screen readers skip them.
- Merge semantics for a clickable row (`Modifier.semantics(mergeDescendants = true)`) so it is one
  target, not five.
- Minimum 48dp touch target: `Modifier.sizeIn(minWidth = 48.dp, minHeight = 48.dp)`.
- Test with TalkBack and with the system font scale at 200%.
