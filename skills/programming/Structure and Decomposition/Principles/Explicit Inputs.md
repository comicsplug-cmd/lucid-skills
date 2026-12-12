---
type: principle
---

# Explicit Inputs

**A function receives its inputs as arguments and returns its result.**

Inputs arriving through globals or hidden state make the unit depend on its caller, so it cannot be reused or tested alone.

→ Pass state in and return results out; make hidden dependencies into arguments.

Stated by [Structure and Decomposition](../Structure and Decomposition.md).
Sourced from [Exercism Python: Functions](../Knowledge/Practitioner/exercism-functions.md).
