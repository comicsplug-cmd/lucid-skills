---
type: component
domain: android
---

# Recomposition

## Principles (6)

- [During](Principles/During.md)
- [Frame](Principles/Frame.md)
- [Lambda](Principles/Lambda.md)
- [List](Principles/List.md)
- [Skipped](Principles/Skipped.md)

- [Frame Budget](Principles/Frame Budget.md)

## Knowledge

### Standards

- [Compose performance](Knowledge/Standards/compose-performance.md)
- [Compose state and state hoisting](Knowledge/Standards/compose-state.md)

- [Android Developers: Rendering Performance](Knowledge/Standards/android-rendering.md)

### Practitioner

- [Jaewoong Eum (skydoves)](Knowledge/Practitioner/skydoves.md)
- [Zach Klippenstein](Knowledge/Practitioner/zachklipp.md)

## Where this bends

The composable is stable but its lambda is not — the lambda captures a changing value and recomposition returns.

→ [Jaewoong Eum (skydoves)](Knowledge/Practitioner/skydoves.md), [Zach Klippenstein](Knowledge/Practitioner/zachklipp.md)
