---
type: principle
---

# Serial Fraction

**Speedup is capped by the serial fraction: half serial means at most twice as fast.**

Amdahl's law demonstrates the theoretical maximum speedup of an overall system: if exactly 50% of the work can be parallelized, the best possible speedup is 2 times; if 95% can be parallelized, it is 20 times. The serial residue, not the worker count, sets the ceiling.

→ Measure the serial fraction before parallelizing, and shrink it before adding workers past the cap.

Stated by [Complexity](../Complexity.md).
Sourced from [Wikipedia: Amdahl's Law](../Knowledge/Practitioner/wikipedia-amdahl.md).
