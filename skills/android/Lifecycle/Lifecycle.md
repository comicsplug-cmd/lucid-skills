---
type: component
domain: android
---

# Lifecycle

## Principles (5)

- [Proven](Principles/Proven.md)
- [Rotation](Principles/Rotation.md)
- [Saved](Principles/Saved.md)
- [Scope](Principles/Scope.md)
- [Viewmodel](Principles/Viewmodel.md)

## Knowledge

### Standards

- [Android lifecycle and saved state](Knowledge/Standards/lifecycle.md)

### Practitioner

- [CommonsWare — Busy Coder's Guide to Android](Knowledge/Practitioner/commonsware-android.md)
- [Manuel Vivo](Knowledge/Practitioner/manuel-vivo.md)
- [Android Weekly](Knowledge/Practitioner/android-weekly.md)


### Examples

- [Worked example: state that survives the process](Knowledge/Practitioner/example-worked-example-state-that-survives-the-process.md)

## Where this bends

The state is large — saved state is a Bundle with a transaction limit, and a 2MB list crashes on restore.

→ [CommonsWare — Busy Coder's Guide to Android](Knowledge/Practitioner/commonsware-android.md), [Manuel Vivo](Knowledge/Practitioner/manuel-vivo.md), [Android Weekly](Knowledge/Practitioner/android-weekly.md)

## Support

Saved state is a Bundle with a transaction limit: large objects crash on
restore, and a multi-megabyte list is enough. Save identifiers and scroll
positions, then re-fetch the data.
