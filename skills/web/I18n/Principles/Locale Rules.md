---
type: principle
---

# Locale Rules

**Rules the locale already carries are rules you should not reimplement.**

Plural categories, collation and currency placement differ in ways a count === 1 branch or string concatenation gets wrong.

→ Use Intl's formatters and rules instead of hand-built branches.

Stated by [I18n](../I18n.md).
