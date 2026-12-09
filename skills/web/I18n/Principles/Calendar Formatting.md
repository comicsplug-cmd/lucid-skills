---
type: principle
---

# Calendar Formatting

**Formatting an instant says nothing about which calendar or week to show.**

The same locale may prefer a Buddhist calendar, and a week may start on Sunday or have a one-day weekend, while Intl faithfully renders the wrong grid.

→ Ask the locale for its calendar and week information before drawing a date grid.

Stated by [I18n](../I18n.md).
