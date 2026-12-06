---
name: architecture
scope: Where modules end, what crosses the seam, how systems change.
description: |
  How-to guidance for drawing boundaries and proving the seam, publishing contracts between
  components, assigning data ownership, recording decisions as ADRs, drawing diagrams at a
  stated level, and evolving a system without a rewrite. Use when deciding where a module or
  service ends, choosing between a monolith and services, documenting a decision, or planning
  a migration.
---

# Architecture

Six guides. Search, then read the one that matches.

```sh
lucid search "where to split service boundary" --domain architecture
lucid retrieve architecture/boundaries
```

ISO/IEC/IEEE 42010 is at Edition 2 (2022), which supersedes the 2011 edition — cite the year, because the
vocabulary changed with it. Its value is the terms (stakeholder, concern, viewpoint, view), not a notation.

The C4 model gives four levels — context, container, component, code — plus landscape, dynamic and
deployment diagrams. Pick the level from the question; a diagram without a stated level is a drawing.

Structure is here. The contract's wire format is `backend`; the schema inside a boundary is `database`;
how it deploys is `devops`.
