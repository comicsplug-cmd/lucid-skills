---
type: principle
---

# Fake

**A fake at the boundary replaces one dependency, not the architecture.**

Faking the repository tests the use case; faking the HTTP client tests a library that is already tested.

→ Define fakes at interfaces the app owns, with one fake per boundary.

Stated by [Android Testing](../Android Testing.md).
