---
type: principle
---

# Viewmodel

**A ViewModel holding an Activity context is a leak with a delay.**

The ViewModel outlives the activity it captured, so that activity cannot be collected.

→ Keep context out of ViewModels, or use the application context when a resource is unavoidable.

Stated by [Lifecycle](../Lifecycle.md).
