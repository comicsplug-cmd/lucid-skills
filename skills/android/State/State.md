---
type: component
domain: android
---

# State

## Principles (5)

- [Composable](Principles/Composable.md)
- [Immutable](Principles/Immutable.md)
- [Lowest](Principles/Lowest.md)
- [Separate](Principles/Separate.md)
- [Value](Principles/Value.md)

## Knowledge

### Standards

- [Compose state and state hoisting](Knowledge/Standards/compose-state.md)

### Practitioner

- [Jaewoong Eum (skydoves)](Knowledge/Practitioner/skydoves.md)
- [Zach Klippenstein](Knowledge/Practitioner/zachklipp.md)

## Where this bends

Two screens own the same fact — hoisting to the lowest common ancestor puts it in the Activity, which is a global.

→ [Jaewoong Eum (skydoves)](Knowledge/Practitioner/skydoves.md), [Zach Klippenstein](Knowledge/Practitioner/zachklipp.md)
