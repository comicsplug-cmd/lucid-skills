---
type: principle
---

# Behind

**A change behind an unset flag never fires.**

Moving the level does not alter behaviour the flag still gates, so the app can pass the store check and still run the old path.

→ Read the behaviour changes between your two levels and check the flag that controls each one.

Stated by [Platform](../Platform.md).
