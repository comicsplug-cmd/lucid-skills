---
type: principle
---

# Locale Rules

**A rule the locale already carries is a rule you must not reimplement.**

Plural categories, collation and currency placement differ in ways a count === 1 branch or string concatenation gets wrong.

→ Use Intl's formatters and rules instead of hand-built branches.

Stated by [I18n](../I18n.md).
