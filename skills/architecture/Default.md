---
type: principle
priority: consult
---

# Default

**The default answer is the average answer, and the average answer is not shipped.**

The first answer that comes to mind is the average of everything already made in this craft, and it feels right because it is familiar. Name that default in one line before acting. Then name its well-known opposite: that is the second answer, and it is a default too. Refuse both unless the case truly asks for one, and move instead to a third answer that comes from a fact of this case — its project, audience, constraints or odd details. A choice that could only belong here is the goal; a choice that could belong anywhere is the default wearing new clothes. Do not swap one cliche for its opposite, and do not treat the escape as a habit: if the move you are making is the move you made last time, it is a default now. This loop governs only choices left open. Where no choice is open, or the user asked for the plain standard version, it passes silently. In this domain the loop is consulted at judgement points, above the floors named in the table below. The principles are divided between floors, which are never traded away, and guidance, which describes the standard treatment. Where a choice is genuinely open, name the default in one line, check it against the facts of this case, and move only where a case reason says to; concluding that the standard choice is right is a valid outcome when the reason is this case's, stated in one sentence.

## The default here

| Component | The default | The floor |
|---|---|---|
| [ADR](ADR/ADR.md) | An ADR per service scaffold, recording the obvious choice | An ADR records forces and the rejected alternative, dated |
| [Boundaries](Boundaries/Boundaries.md) | Draw boxes first, assign tables to them later | A boundary is proven by replacing one side; one writer per fact |
| [Consistency Models](Consistency Models/Consistency Models.md) | Strong consistency everywhere, or eventual everywhere, by default | Consistency is a per-operation requirement with a measured convergence |
| [Contracts](Contracts/Contracts.md) | Version the URI and call it compatibility | Compatibility proven per change; stated failure behaviour; tolerant readers |
| [Data Ownership](Data Ownership/Data Ownership.md) | Every service reads every table, joined across databases when needed | Single writer per fact; copies carry a stated lag |
| [Diagrams](Diagrams/Diagrams.md) | A full-system picture with unlabelled arrows, accurate for one afternoon | One question per diagram; the boundary is the content; versioned |
| [Evolution](Evolution/Evolution.md) | Rewrite behind a flag, cut over on a Friday | Reversible steps, dual paths with end dates, independent rollback |
| [Failure Modes](Failure Modes/Failure Modes.md) | Happy-path diagram only; timeouts added after the first outage | Degradation states rendered by the interface; abort conditions stated |
| [Integration Style](Integration Style/Integration Style.md) | Synchronous REST chains three services deep, because that is the template | Style follows the caller's need for the answer; no shared database by default |
| [Multi Tenancy](Multi Tenancy/Multi Tenancy.md) | One pool, one schema, tenant column added in the migration | Tenant key in every cache key and query; noisy-tenant isolation costed |
| [Scaling](Scaling/Scaling.md) | Add instances, then a cache, then Kubernetes, in that order | Capacity from a formula; cheapest lever first; unit economics stated |

→ Consult this principle at every judgement point in this domain: name the default, check it against the floors below and the facts of this case, and keep or move from it for a stated case reason.

Stated by [Architecture](SKILL.md).
