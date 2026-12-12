---
type: principle
---

# Model Defines Data

**A SwiftData model class defines the data the framework loads and saves.**

The @Model class is the single declaration of what persists; hand-written saving code re-decides the schema at every call site.

→ Declare each persisted type once as an @Model class and let the framework own loading and saving.

Stated by [Persistence](../Persistence.md).
Sourced from [Hacking with Swift: Introduction to SwiftData and SwiftUI](../Knowledge/Practitioner/hws-swiftdata-intro.md).
