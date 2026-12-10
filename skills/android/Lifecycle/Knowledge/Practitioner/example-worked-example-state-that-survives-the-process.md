---
type: knowledge
kind: example
url: https://androidweekly.net
---

# Worked example: state that survives the process

```kotlin
// Keep context out of the ViewModel; keep what the user would miss in
// SavedStateHandle, not in a field that dies with the process.
class SearchViewModel(private val saved: SavedStateHandle) : ViewModel() {
    val query: StateFlow<String> = saved.getStateFlow("query", "")
    val scroll: StateFlow<Int> = saved.getStateFlow("scroll", 0)

    fun onQuery(q: String) { saved["query"] = q }   // survives rotation AND death
    fun onScroll(y: Int) { saved["scroll"] = y }
}
```

Test the two events separately:

- rotation: the emulator's rotate, or lock the orientation and change it
- process death: enable "Don't keep activities", or `adb shell am kill <pkg>`
  while the app is backgrounded, then restore it

A value that survives rotation is not proven to survive the night.

<https://androidweekly.net>

Cited by [Lifecycle](../../Lifecycle.md).
