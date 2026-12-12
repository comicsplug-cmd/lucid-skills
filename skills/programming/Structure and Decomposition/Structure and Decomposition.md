---
type: component
domain: programming
---

# Structure and Decomposition

## Principles (4)

- [One Task](Principles/One Task.md)
- [Explicit Inputs](Principles/Explicit Inputs.md)
- [Reusable Units](Principles/Reusable Units.md)
- [Composition](Principles/Composition.md)

## Knowledge


### Standards

- [Python Tutorial: Defining Functions](Knowledge/Standards/python-defining-functions.md)

### Practitioner

- [Exercism Python: Functions](Knowledge/Practitioner/exercism-functions.md)

## Where this bends

A one-line unit called from one place bends the reuse rule; inline it and let the caller read straight through. The boundary earns its cost when a second caller, or a test, needs the unit alone.

→ [Exercism Python: Functions](Knowledge/Practitioner/exercism-functions.md)

