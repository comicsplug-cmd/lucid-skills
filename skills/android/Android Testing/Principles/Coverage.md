---
type: principle
---

# Coverage

**Coverage counted twice is coverage lost once.**

The same flow on Robolectric and instrumentation with different fakes yields two suites that disagree rather than two checks that agree.

→ Assert each behaviour at one layer and let the layers differ by what they can observe.

Stated by [Android Testing](../Android Testing.md).
