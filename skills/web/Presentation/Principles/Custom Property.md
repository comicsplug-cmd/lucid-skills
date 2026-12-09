---
type: principle
---

# Custom Property

**A custom property is a theming channel a component cannot close.**

Styles from another origin cannot be reached by selector, but a property inherited from :root still crosses the boundary.

→ Put theme values in custom properties rather than in rules that must be overridden.

Stated by [Presentation](../Presentation.md).
