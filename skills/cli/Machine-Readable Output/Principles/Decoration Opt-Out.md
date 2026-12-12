---
type: principle
---

# Decoration Opt-Out

**Color and decoration respect NO_COLOR and the terminal at the other end.**

Color forced into a pipe or onto a user's explicit opt-out turns a helpful tool into a hostile one for scripts and eyes alike.

→ Disable color when NO_COLOR is set, when TERM is dumb, when --no-color is passed, and when stdout is not a terminal.

Stated by [Machine-Readable Output](../Machine-Readable Output.md).
Sourced from [CLI Guidelines (clig.dev)](../Knowledge/Practitioner/clig-guidelines.md).
