---
type: principle
---

# Visible Exits

**A loop's exit condition can be found without tracing its body.**

An exit buried mid-body turns every reading of the loop into a search for the way out.

→ Put the exit test at the loop's head; reserve interior exits for the exceptional path.

Stated by [Control Flow](../Control Flow.md).
Sourced from [CS50x Notes: Conditionals and Loops](../Knowledge/Practitioner/cs50-conditionals.md).
