---
type: principle
---

# Constants Lose Eventually

**A worse growth rate eventually beats any constant-factor advantage.**

Big O bounds the growth rate while discarding constant factors; a fast quadratic still loses to a slow linear once the input grows past the crossover the constants bought. Optimising constants inside the wrong growth class rents time the asymptotics will reclaim.

→ Fix the growth class first whenever inputs can grow; tune constants only inside the right class.

Stated by [Complexity](../Complexity.md).
Sourced from [Wikipedia: Big O Notation](../Knowledge/Practitioner/wikipedia-big-o.md).
